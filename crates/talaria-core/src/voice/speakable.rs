//! A reply made fit for the ear: its opening sentences, when they are plain prose. Code, tables, lists,
//! paths and addresses are never read out; the rest stays on the screen.

use crate::markdown::{self, Block, Span};

/// About ten seconds of speech.
const LONG: usize = 220;

/// The opening of a reply, or None when it opens with something not worth hearing.
pub fn opening(reply: &str) -> Option<String> {
    let blocks = markdown::parse(reply);
    let first = blocks
        .iter()
        .find(|b| !matches!(b, Block::Heading { .. } | Block::Rule))?;
    let Block::Paragraph(spans) = first else {
        return None;
    };
    let text = plain(spans)?;
    let mut out = String::new();
    let mut whole = true;
    for s in sentences(&text) {
        if !out.is_empty() && out.chars().count() + s.chars().count() > LONG {
            whole = false;
            break;
        }
        out.push_str(s);
    }
    let out = out.trim();
    if out.is_empty() || out.chars().count() > LONG * 2 {
        return None;
    }
    // "Here is what I found:" promises something that is not read out.
    let leads_on = out.ends_with(':');
    let mut out = out.trim_end_matches(':').to_owned();
    if !out.ends_with(['.', '?', '!']) {
        out.push('.');
    }
    if !whole || leads_on || blocks.len() > 1 {
        out.push_str(" The rest is on screen.");
    }
    Some(out)
}

/// The words, or None when they hold something no voice should spell out.
fn plain(spans: &[Span]) -> Option<String> {
    let mut out = String::new();
    for s in spans {
        out.push_str(&s.text);
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let odd = |w: &str| {
        w.contains("://")
            || w.matches('/').count() > 1
            || w.chars().count() > 30
            || w.contains(['{', '}', '<', '>', '=', '|', '\\'])
    };
    (!out.split(' ').any(odd)).then_some(out)
}

/// Splits after a full stop, question mark or exclamation mark that a space follows.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (i, _) in text.match_indices(' ') {
        if text[..i].ends_with(['.', '?', '!']) {
            out.push(&text[from..=i]);
            from = i + 1;
        }
    }
    out.push(&text[from..]);
    out
}

#[cfg(test)]
mod tests {
    use super::opening;

    #[test]
    fn short_prose_is_read_whole() {
        assert_eq!(
            opening("All **42** tests pass.").as_deref(),
            Some("All 42 tests pass.")
        );
    }

    #[test]
    fn a_long_reply_gives_its_opening_and_says_there_is_more() {
        let long = format!(
            "Two tests failed. {}",
            "Then a great deal happened. ".repeat(30)
        );
        let got = opening(&long).unwrap();
        assert!(got.starts_with("Two tests failed."));
        assert!(got.ends_with("The rest is on screen."));
        assert!(got.chars().count() < 280, "{got}");
        assert_eq!(
            opening("# Result\n\nHere is the fix:\n\n```rust\nfn main() {}\n```").as_deref(),
            Some("Here is the fix. The rest is on screen.")
        );
    }

    #[test]
    fn code_tables_lists_paths_and_links_are_not_read() {
        for t in [
            "",
            "```\nrm -rf /\n```",
            "- one\n- two",
            "| a | b |\n|---|---|\n| 1 | 2 |",
            "See /usr/local/bin/thing for it.",
            "Open https://example.com/a now.",
            "Set `x={1}` first.",
        ] {
            assert_eq!(opening(t), None, "{t}");
        }
    }
}
