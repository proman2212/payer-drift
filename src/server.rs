//! Local HTTP server: the embedded dashboard plus a small JSON API.
//! It binds to loopback by default because remittances contain PHI.

use crate::assets;
use crate::check::{Filing, Learned};
use crate::detect::Config;
use crate::ingest;
use crate::model::Dataset;
use crate::report;
use crate::synth;
use crate::workstate::{Patch, WorkState};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

pub struct Inner {
    pub ds: Dataset,
    pub report_json: Arc<String>,
    /// What claims are checked against, kept from the last rebuild.
    pub learned: Option<Arc<Learned>>,
    pub cfg: Config,
    pub seed: u64,
    pub work: WorkState,
    /// Where the worklist is saved; `None` leaves it to the browser.
    pub work_path: Option<PathBuf>,
    /// Asked for with --worklist, so the demo saves there too. Otherwise the
    /// synthetic practice keeps its work in the browser, apart from real work.
    pub work_explicit: bool,
    /// Fee schedules sent while the demo is loaded. They wait for the first
    /// remittance file, which replaces the demo, since a fee schedule is
    /// compared with the user's own remittances.
    pub pending: Vec<(String, String)>,
}

/// Said when only fee schedules are sent over the demo practice.
pub const NEEDS_REMITTANCES: &str = "a fee schedule is compared with your own remittances: add it together with your 835s or remittance CSV";
pub const NEEDS_REMITTANCES_SENT: &str = "claims sent are matched with the remittances that answer them: add them together with your 835s or remittance CSV";
pub const NEEDS_REMITTANCES_ACKS: &str = "999 and 277CA acknowledgments are matched with the claims sent and the remittances that answer them: add them together with your 837s and 835s";

impl Inner {
    fn work_file(&self) -> Option<&PathBuf> {
        self.work_path
            .as_ref()
            .filter(|_| self.work_explicit || !self.ds.synthetic)
    }
}

pub type Shared = Arc<RwLock<Inner>>;

pub fn rebuild(inner: &mut Inner) {
    let rep = report::build(&inner.ds, &inner.cfg);
    inner.report_json = Arc::new(serde_json::to_string(&rep).unwrap_or_else(|_| "{}".into()));
    inner.learned = Some(Arc::new(Learned::new(&inner.ds, &rep)));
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
    let last = q.rebuild.unwrap_or(1) == 1;
    if g.ds.synthetic {
        if let Some(kind) = ingest::companion(&text) {
            let (status, ok, warnings) = if last {
                g.pending.clear();
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    false,
                    vec![
                        match kind {
                            ingest::Format::Sent => NEEDS_REMITTANCES_SENT,
                            ingest::Format::Ack => NEEDS_REMITTANCES_ACKS,
                            _ => NEEDS_REMITTANCES,
                        }
                        .to_string(),
                    ],
                )
            } else {
                g.pending.push((name.clone(), text));
                (StatusCode::OK, true, Vec::new())
            };
            return (
                status,
                Json(serde_json::json!({
                    "ok": ok,
                    "name": name,
                    "format": kind.label(),
                    "warnings": warnings,
                })),
            )
                .into_response();
        }
        // First real file replaces the synthetic practice.
        g.ds = Dataset::new("Uploaded files");
        for (n, t) in std::mem::take(&mut g.pending) {
            ingest::add_text(&mut g.ds, &n, &t);
        }
    }
    let format = ingest::add_text(&mut g.ds, &name, &text);
    let ok = format.is_some();
    let warnings =
        g.ds.files
            .last()
            .map(|f| f.warnings.clone())
            .unwrap_or_default();
    if last {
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
    g.pending.clear();
    rebuild(&mut g);
    Json(serde_json::json!({ "ok": true })).into_response()
}

#[derive(Deserialize)]
struct ClaimFile {
    name: String,
    text: String,
}

/// The files to check, alone, or with the dashboard's filing limits.
#[derive(Deserialize)]
#[serde(untagged)]
enum CheckBody {
    Files(Vec<ClaimFile>),
    With {
        files: Vec<ClaimFile>,
        #[serde(default)]
        filing: Option<Filing>,
    },
}

/// Check claims about to be sent against what was learned. Nothing is kept.
/// The filing limits are the ones sent, else the worklist's saved ones.
async fn check_claims(State(s): State<Shared>, Json(body): Json<CheckBody>) -> Response {
    let (files, sent_filing) = match body {
        CheckBody::Files(f) => (f, None),
        CheckBody::With { files, filing } => (files, filing),
    };
    if sent_filing.as_ref().is_some_and(|f| {
        !(1..=3650).contains(&f.filing_days)
            || f.payer_filing.values().any(|d| !(1..=3650).contains(d))
    }) {
        return (
            StatusCode::BAD_REQUEST,
            "filing limits must be 1 to 3650 days",
        )
            .into_response();
    }
    let (learned, filing) = match s.read() {
        Ok(g) => (
            g.learned.clone(),
            sent_filing.unwrap_or_else(|| Filing::from(&g.work.settings)),
        ),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let Some(learned) = learned else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|f| (f.name.as_str(), f.text.as_str()))
        .collect();
    let res = learned.check_with(&files, chrono::Local::now().date_naive(), &filing);
    let mut out = Json(res).into_response();
    out.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    out
}

/// Make the fixes chosen on the check page in the claims files, and send
/// the corrected files back. Nothing is kept.
async fn fix_claims(Json(files): Json<Vec<crate::fix::FileEdits>>) -> Response {
    let mut out = Json(crate::fix::apply_all(&files)).into_response();
    out.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    out
}

fn worklist_body(g: &Inner) -> serde_json::Value {
    match g.work_file() {
        Some(p) => serde_json::json!({
            "enabled": true,
            "saved_to": p.display().to_string(),
            "state": g.work,
        }),
        None => serde_json::json!({ "enabled": false }),
    }
}

async fn get_worklist(State(s): State<Shared>) -> Response {
    match s.read() {
        Ok(g) => Json(worklist_body(&g)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn post_worklist(State(s): State<Shared>, Json(patch): Json<Patch>) -> Response {
    let mut g = match s.write() {
        Ok(g) => g,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let Some(path) = g.work_file().cloned() else {
        return (StatusCode::CONFLICT, Json(worklist_body(&g))).into_response();
    };
    let before = g.work.clone();
    if let Err(e) = g.work.apply(patch) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }
    if let Err(e) = g.work.save(&path) {
        g.work = before;
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("could not save {}: {e}", path.display()) })),
        )
            .into_response();
    }
    Json(worklist_body(&g)).into_response()
}

async fn health() -> &'static str {
    "ok"
}

/// Requests must come from the dashboard itself. On loopback the Host header
/// must name this machine, which stops DNS-rebinding pages from reading the
/// API, and a request that changes anything must come from the same origin.
#[derive(Clone, Copy)]
struct Guard {
    loopback: bool,
}

fn host_name(h: &str) -> &str {
    if let Some(rest) = h.strip_prefix('[') {
        return rest.split(']').next().unwrap_or("");
    }
    h.rsplit_once(':').map_or(h, |(name, _)| name)
}

fn allowed(guard: Guard, method: &Method, headers: &HeaderMap) -> bool {
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if guard.loopback && !matches!(host_name(host), "127.0.0.1" | "localhost" | "::1") {
        return false;
    }
    if method == Method::GET || method == Method::HEAD {
        return true;
    }
    match headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        Some(origin) => origin
            .split_once("://")
            .is_some_and(|(_, rest)| rest.trim_end_matches('/') == host),
        None => true,
    }
}

async fn guard(State(g): State<Guard>, req: Request, next: Next) -> Response {
    if allowed(g, req.method(), req.headers()) {
        next.run(req).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

pub fn router(state: Shared, loopback: bool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/assets/app.css", get(css))
        .route("/assets/app.js", get(js))
        .route("/assets/fonts/{name}", get(font))
        .route("/api/report", get(report_json))
        .route("/api/ingest", post(ingest_file))
        .route("/api/demo", post(load_demo))
        .route("/api/check", post(check_claims))
        .route("/api/fix", post(fix_claims))
        .route("/api/worklist", get(get_worklist).post(post_worklist))
        .route("/healthz", get(health))
        .layer(DefaultBodyLimit::max(256 * 1024 * 1024))
        .layer(middleware::from_fn_with_state(Guard { loopback }, guard))
        .with_state(state)
}

pub async fn serve(
    ds: Dataset,
    addr: SocketAddr,
    seed: u64,
    work_path: Option<PathBuf>,
    work_explicit: bool,
) -> anyhow::Result<()> {
    let work = match &work_path {
        Some(p) => WorkState::load(p).map_err(|e| {
            anyhow::anyhow!("could not read the worklist file {}: {e}", p.display())
        })?,
        None => WorkState::default(),
    };
    let mut inner = Inner {
        ds,
        report_json: Arc::new(String::new()),
        learned: None,
        cfg: Config::default(),
        seed,
        work,
        work_path,
        work_explicit,
        pending: Vec::new(),
    };
    rebuild(&mut inner);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let local = listener.local_addr()?;
    eprintln!("\n  Payer Drift is running at  http://{local}\n");
    match (inner.work_file(), &inner.work_path) {
        (Some(p), _) => eprintln!("  Worklist is saved to {}\n", p.display()),
        (None, Some(p)) => eprintln!(
            "  Worklist is kept in the browser for the demo; with your own files it is saved to {}\n",
            p.display()
        ),
        (None, None) => eprintln!("  Worklist is kept in the browser only (--no-save)\n"),
    }
    if !local.ip().is_loopback() {
        eprintln!("  warning: bound to a non-loopback address; remittance data contains PHI.\n");
    }
    let state: Shared = Arc::new(RwLock::new(inner));
    axum::serve(listener, router(state, local.ip().is_loopback()))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(host: &str, origin: Option<&str>) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        if let Some(o) = origin {
            h.insert(header::ORIGIN, HeaderValue::from_str(o).unwrap());
        }
        h
    }

    #[test]
    fn guard_blocks_other_sites() {
        let g = Guard { loopback: true };
        assert!(allowed(g, &Method::GET, &headers("127.0.0.1:7835", None)));
        assert!(allowed(g, &Method::GET, &headers("localhost:7835", None)));
        assert!(allowed(g, &Method::GET, &headers("[::1]:7835", None)));
        // DNS rebinding: a foreign name pointing at loopback.
        assert!(!allowed(
            g,
            &Method::GET,
            &headers("evil.example:7835", None)
        ));
        let same = headers("127.0.0.1:7835", Some("http://127.0.0.1:7835"));
        assert!(allowed(g, &Method::POST, &same));
        let cross = headers("127.0.0.1:7835", Some("https://evil.example"));
        assert!(!allowed(g, &Method::POST, &cross));
        let open = Guard { loopback: false };
        assert!(allowed(open, &Method::GET, &headers("10.0.0.5:7835", None)));
    }
}
