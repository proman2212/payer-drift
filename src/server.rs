//! Local HTTP server: the embedded dashboard plus a small JSON API.
//! It binds to loopback by default because remittances contain PHI.

use crate::assets;
use crate::detect::Config;
use crate::ingest;
use crate::model::Dataset;
use crate::report;
use crate::synth;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

pub struct Inner {
    pub ds: Dataset,
    pub report_json: Arc<String>,
    pub cfg: Config,
    pub seed: u64,
}

pub type Shared = Arc<RwLock<Inner>>;

pub fn rebuild(inner: &mut Inner) {
    let rep = report::build(&inner.ds, &inner.cfg);
    inner.report_json = Arc::new(serde_json::to_string(&rep).unwrap_or_else(|_| "{}".into()));
}

fn with_headers(body: impl IntoResponse, ctype: &'static str, cache: &'static str) -> Response {
    let mut res = body.into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    res
}

async fn index() -> Response {
    let mut res = with_headers(assets::shell(), "text/html; charset=utf-8", "no-cache");
    res.headers_mut().insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src 'self'; frame-ancestors 'none'",
        ),
    );
    res
}

async fn css() -> Response {
    with_headers(assets::APP_CSS, "text/css; charset=utf-8", "no-cache")
}

async fn js() -> Response {
    with_headers(assets::APP_JS, "text/javascript; charset=utf-8", "no-cache")
}

async fn font(Path(name): Path<String>) -> Response {
    match assets::font(&name) {
        Some(b) => with_headers(b, "font/woff2", "public, max-age=31536000, immutable"),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn report_json(State(s): State<Shared>) -> Response {
    let json = s.read().map(|g| g.report_json.clone()).unwrap_or_default();
    with_headers(json.as_str().to_owned(), "application/json", "no-store")
}

#[derive(Deserialize)]
struct IngestQuery {
    name: Option<String>,
    rebuild: Option<u8>,
}

async fn ingest_file(
    State(s): State<Shared>,
    Query(q): Query<IngestQuery>,
    body: Bytes,
) -> Response {
    let text = String::from_utf8_lossy(&body).into_owned();
    let name = q.name.unwrap_or_else(|| "upload.835".into());
    let mut g = match s.write() {
        Ok(g) => g,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    if g.ds.synthetic {
        // First real file replaces the synthetic practice.
        g.ds = Dataset::new("Uploaded files");
    }
    let format = ingest::add_text(&mut g.ds, &name, &text);
    let ok = format.is_some();
    let warnings =
        g.ds.files
            .last()
            .map(|f| f.warnings.clone())
            .unwrap_or_default();
    if q.rebuild.unwrap_or(1) == 1 {
        rebuild(&mut g);
    }
    let status = if ok {
        StatusCode::OK
    } else {
        StatusCode::UNPROCESSABLE_ENTITY
    };
    (
        status,
        Json(serde_json::json!({
            "ok": ok,
            "name": name,
            "format": format.map(|f| f.label()),
            "warnings": warnings,
        })),
    )
        .into_response()
}

async fn load_demo(State(s): State<Shared>) -> Response {
    let mut g = match s.write() {
        Ok(g) => g,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    g.ds = synth::demo_dataset(g.seed);
    rebuild(&mut g);
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn health() -> &'static str {
    "ok"
}

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/assets/app.css", get(css))
        .route("/assets/app.js", get(js))
        .route("/assets/fonts/{name}", get(font))
        .route("/api/report", get(report_json))
        .route("/api/ingest", post(ingest_file))
        .route("/api/demo", post(load_demo))
        .route("/healthz", get(health))
        .layer(DefaultBodyLimit::max(256 * 1024 * 1024))
        .with_state(state)
}

pub async fn serve(ds: Dataset, addr: SocketAddr, seed: u64) -> anyhow::Result<()> {
    let mut inner = Inner {
        ds,
        report_json: Arc::new(String::new()),
        cfg: Config::default(),
        seed,
    };
    rebuild(&mut inner);
    let state: Shared = Arc::new(RwLock::new(inner));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let local = listener.local_addr()?;
    eprintln!("\n  Payer Drift is running at  http://{local}\n");
    if !local.ip().is_loopback() {
        eprintln!("  warning: bound to a non-loopback address; remittance data contains PHI.\n");
    }
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
