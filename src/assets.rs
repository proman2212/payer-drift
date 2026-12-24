//! The dashboard is compiled into the binary: no files to deploy, no CDN,
//! no network access needed at runtime.

pub const INDEX_HTML: &str = include_str!("../ui/index.html");
pub const APP_CSS: &str = include_str!("../ui/app.css");
pub const APP_JS: &str = include_str!("../ui/app.js");

pub const FONTS: &[(&str, &[u8])] = &[
    ("geist.woff2", include_bytes!("../ui/fonts/geist.woff2")),
    (
        "geist-mono.woff2",
        include_bytes!("../ui/fonts/geist-mono.woff2"),
    ),
    (
        "instrument-serif.woff2",
        include_bytes!("../ui/fonts/instrument-serif.woff2"),
    ),
    (
        "instrument-serif-italic.woff2",
        include_bytes!("../ui/fonts/instrument-serif-italic.woff2"),
    ),
];

pub fn font(name: &str) -> Option<&'static [u8]> {
    FONTS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// The demo practice's next batch of claims, for "Try the sample batch".
pub const CLAIMS_SAMPLE: &str = include_str!("../examples/claims-sample.837");

/// The page shell, with the CSV template and its column guide inlined so
/// the dashboard can offer both without another request.
pub fn shell() -> &'static str {
    static SHELL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let columns = serde_json::to_string(crate::csv::COLUMNS)
            .unwrap_or_else(|_| "[]".into())
            .replace("</", "<\\/");
        let template = crate::csv::TEMPLATE.replace("</", "");
        let claims_template = crate::claims::TEMPLATE.replace("</", "");
        let sample = CLAIMS_SAMPLE.replace("</", "");
        let contract_template = crate::contract::TEMPLATE.replace("</", "");
        let demo_contract = crate::synth::demo_contract_csv().replace("</", "");
        INDEX_HTML.replace(
            "<!--pd:template-->",
            &format!(
                "<script type=\"text/csv\" id=\"pd-template\">\n{template}</script>\n<script type=\"application/json\" id=\"pd-columns\">{columns}</script>\n<script type=\"text/csv\" id=\"pd-claims-template\">\n{claims_template}</script>\n<script type=\"text/plain\" id=\"pd-claims-sample\">\n{sample}</script>\n<script type=\"text/csv\" id=\"pd-contract-template\">\n{contract_template}</script>\n<script type=\"text/csv\" id=\"pd-demo-contract\">\n{demo_contract}</script>"
            ),
        )
    });
    &SHELL
}

/// A self-contained HTML report: styles, script, fonts and data inlined.
pub fn standalone_html(report_json: &str) -> String {
    let mut css = APP_CSS.to_string();
    for (name, bytes) in FONTS {
        css = css.replace(
            &format!("url(\"fonts/{name}\")"),
            &format!("url(\"data:font/woff2;base64,{}\")", base64(bytes)),
        );
    }
    let safe_json = report_json.replace("</", "<\\/");
    let safe_js = APP_JS.replace("</script", "<\\/script");
    shell()
        .replace(
            r#"<link rel="stylesheet" href="assets/app.css">"#,
            &format!("<style>\n{css}\n</style>"),
        )
        .replace(
            "<!--pd:data-->",
            &format!(r#"<script type="application/json" id="pd-data">{safe_json}</script>"#),
        )
        .replace(
            r#"<script type="module" src="assets/app.js"></script>"#,
            &format!("<script type=\"module\">\n{safe_js}\n</script>"),
        )
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_reference() {
        assert_eq!(super::base64(b"Man"), "TWFu");
        assert_eq!(super::base64(b"Ma"), "TWE=");
        assert_eq!(super::base64(b"M"), "TQ==");
    }

    #[test]
    fn standalone_inlines_everything() {
        let html = super::standalone_html(r#"{"x":"</script>"}"#);
        assert!(!html.contains("assets/app.css"));
        assert!(!html.contains("assets/app.js"));
        assert!(html.contains("data:font/woff2;base64,"));
        assert!(html.contains(r#"{"x":"<\/script>"}"#));
    }
}
