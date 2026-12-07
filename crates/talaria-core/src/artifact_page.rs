//! Turning an HTML artifact into the page Talaria's web view loads (ADR 0016).
//!
//! The page is untrusted code, even when the user's own agent wrote it. It gets a Content Security
//! Policy that allows inline script and style but no network, frames, forms or base changes, placed
//! first in the document (after any doctype, so standards mode is kept; a page's own policy can only
//! narrow it further). Bundled libraries (`<script src="talaria:chart.js">`) are inlined, and the
//! artifact's data is set as `window.artifactData` before the page's own scripts run.

/// No network of any kind; inline script and style only; images, fonts and media from data or blob URLs.
pub const CSP: &str = "default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval'; \
style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; \
connect-src 'none'; frame-src 'none'; child-src 'none'; worker-src 'none'; object-src 'none'; \
form-action 'none'; base-uri 'none'; manifest-src 'none'";

/// A library a page can name as `<script src="talaria:NAME"></script>`.
pub struct Library<'a> {
    pub name: &'a str,
    pub source: &'a str,
}

/// Text that is safe inside an inline `<script>` element.
fn script_safe(js: &str) -> String {
    js.replace("</", "<\\/").replace("<!--", "<\\!--")
}

/// The data as a JS expression safe inside `<script>`: JSON with `<`, U+2028 and U+2029 escaped.
pub fn data_literal(json: &str) -> String {
    json.replace('<', "\\u003c")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// The length of a leading BOM, whitespace and `<!doctype …>`, if the page starts with one.
pub(crate) fn doctype_end(html: &str) -> usize {
    let start = html.len()
        - html
            .trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n'])
            .len();
    let rest = &html[start..];
    if rest.len() >= 9 && rest[..9].eq_ignore_ascii_case("<!doctype") {
        if let Some(end) = rest.find('>') {
            return start + end + 1;
        }
    }
    0
}

/// The page to load: policy and data first, named libraries inlined.
pub fn prepare(html: &str, data_json: Option<&str>, libs: &[Library]) -> String {
    let mut body = html.to_owned();
    for lib in libs {
        for quote in ['"', '\''] {
            let tag = format!("<script src={quote}talaria:{}{quote}></script>", lib.name);
            if body.contains(&tag) {
                body = body.replace(
                    &tag,
                    &format!("<script>{}</script>", script_safe(lib.source)),
                );
            }
        }
    }
    let at = doctype_end(&body);
    let data = data_json.map(data_literal).unwrap_or_else(|| "null".into());
    let head = format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">\
         <script>window.artifactData={data};</script>"
    );
    let mut out = String::with_capacity(body.len() + head.len());
    out.push_str(&body[..at]);
    out.push_str(&head);
    out.push_str(&body[at..]);
    out
}

/// The page for a browser, outside the sandbox (the user chose "Open in Browser"): libraries and
/// data inlined, no policy.
pub fn standalone(html: &str, data_json: Option<&str>, libs: &[Library]) -> String {
    let page = prepare(html, data_json, libs);
    let meta = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">");
    page.replacen(&meta, "", 1)
}

/// Script that hands a running page new data without reloading it.
pub fn data_update_script(data_json: &str) -> String {
    format!(
        "window.artifactData={};window.dispatchEvent(new CustomEvent('artifactdata',{{detail:window.artifactData}}));",
        data_literal(data_json)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_comes_first_but_after_the_doctype() {
        let p = prepare(
            "<!DOCTYPE html>\n<html><head><title>x</title></head></html>",
            None,
            &[],
        );
        assert!(p.starts_with("<!DOCTYPE html><meta http-equiv=\"Content-Security-Policy\""));
        assert!(p.contains("window.artifactData=null;"));
        let q = prepare("<p>hi</p>", Some("{\"n\":1}"), &[]);
        assert!(q.starts_with("<meta http-equiv"));
        assert!(q.contains("window.artifactData={\"n\":1};"));
        assert!(q.ends_with("<p>hi</p>"));
    }

    #[test]
    fn data_cannot_close_the_script_and_libraries_are_inlined() {
        let p = prepare("<p>x</p>", Some("{\"s\":\"</script><img src=x>\"}"), &[]);
        assert!(!p.contains("</script><img"));
        let lib = Library {
            name: "chart.js",
            source: "var a='</script>';",
        };
        let p = prepare(
            "<script src=\"talaria:chart.js\"></script><script src='talaria:other.js'></script>",
            None,
            &[lib],
        );
        assert!(p.contains("<script>var a='<\\/script>';</script>"));
        assert!(
            p.contains("talaria:other.js"),
            "an unknown library is left alone (and blocked)"
        );
        assert!(data_update_script("{\"n\":2}").contains("CustomEvent('artifactdata'"));
        let s = standalone("<p>x</p>", Some("[1]"), &[]);
        assert!(!s.contains("Content-Security-Policy") && s.contains("window.artifactData=[1];"));
    }
}
