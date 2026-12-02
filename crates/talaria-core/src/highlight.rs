//! Syntax highlighting with tree-sitter. Returns byte-range spans with a small class set; the UI
//! maps classes to colours. An unknown language, or any failure, yields `None` and the code is shown plain.

use std::{ops::Range, sync::OnceLock};

use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Keyword,
    String,
    Comment,
    Number,
    Function,
    Type,
    Constant,
    Property,
    Operator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub class: Class,
}

/// Capture names we recognise, in the order `HighlightConfiguration::configure` indexes them.
const NAMES: &[(&str, Class)] = &[
    ("keyword", Class::Keyword),
    ("string", Class::String),
    ("comment", Class::Comment),
    ("number", Class::Number),
    ("function", Class::Function),
    ("type", Class::Type),
    ("constructor", Class::Type),
    ("constant", Class::Constant),
    ("boolean", Class::Constant),
    ("property", Class::Property),
    ("attribute", Class::Property),
    ("operator", Class::Operator),
    ("escape", Class::String),
];

fn names() -> Vec<&'static str> {
    NAMES.iter().map(|n| n.0).collect()
}

fn build(
    lang: tree_sitter_language::LanguageFn,
    name: &str,
    highlights: &str,
) -> Option<HighlightConfiguration> {
    let mut c = HighlightConfiguration::new(lang.into(), name, highlights, "", "").ok()?;
    c.configure(&names());
    Some(c)
}

/// Maps a fence tag such as `rs` or `Python` to a canonical language, or `None`.
pub fn canonical(tag: &str) -> Option<&'static str> {
    Some(match tag.trim().to_ascii_lowercase().as_str() {
        "rust" | "rs" => "rust",
        "python" | "py" => "python",
        "javascript" | "js" | "jsx" | "typescript" | "ts" | "tsx" | "mjs" => "javascript",
        "json" | "jsonc" => "json",
        "bash" | "sh" | "shell" | "zsh" | "console" => "bash",
        "go" | "golang" => "go",
        "toml" => "toml",
        _ => return None,
    })
}

fn config(lang: &str) -> Option<&'static HighlightConfiguration> {
    static RUST: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static PYTHON: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static JS: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static JSON: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static BASH: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static GO: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    static TOML: OnceLock<Option<HighlightConfiguration>> = OnceLock::new();
    match lang {
        "rust" => RUST.get_or_init(|| {
            build(
                tree_sitter_rust::LANGUAGE.into(),
                "rust",
                tree_sitter_rust::HIGHLIGHTS_QUERY,
            )
        }),
        "python" => PYTHON.get_or_init(|| {
            build(
                tree_sitter_python::LANGUAGE.into(),
                "python",
                tree_sitter_python::HIGHLIGHTS_QUERY,
            )
        }),
        "javascript" => JS.get_or_init(|| {
            build(
                tree_sitter_javascript::LANGUAGE.into(),
                "javascript",
                tree_sitter_javascript::HIGHLIGHT_QUERY,
            )
        }),
        "json" => JSON.get_or_init(|| {
            build(
                tree_sitter_json::LANGUAGE.into(),
                "json",
                tree_sitter_json::HIGHLIGHTS_QUERY,
            )
        }),
        "bash" => BASH.get_or_init(|| {
            build(
                tree_sitter_bash::LANGUAGE.into(),
                "bash",
                tree_sitter_bash::HIGHLIGHT_QUERY,
            )
        }),
        "go" => GO.get_or_init(|| {
            build(
                tree_sitter_go::LANGUAGE.into(),
                "go",
                tree_sitter_go::HIGHLIGHTS_QUERY,
            )
        }),
        "toml" => TOML.get_or_init(|| {
            build(
                tree_sitter_toml_ng::LANGUAGE.into(),
                "toml",
                tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
            )
        }),
        _ => return None,
    }
    .as_ref()
}

/// Highlight spans for `code` in the language named by a fence tag. Spans are sorted, non-overlapping
/// and on char boundaries; the innermost capture wins.
pub fn highlight(tag: &str, code: &str) -> Option<Vec<Span>> {
    let cfg = config(canonical(tag)?)?;
    let mut hl = Highlighter::new();
    let events = hl
        .highlight(cfg, code.as_bytes(), None, None, |_| None)
        .ok()?;
    let mut spans = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for e in events {
        match e.ok()? {
            HighlightEvent::HighlightStart(h) => stack.push(h.0),
            HighlightEvent::HighlightEnd => {
                stack.pop();
            }
            HighlightEvent::Source { start, end } => {
                if let Some(&i) = stack.last() {
                    if start < end && code.is_char_boundary(start) && code.is_char_boundary(end) {
                        spans.push(Span {
                            range: start..end,
                            class: NAMES[i].1,
                        });
                    }
                }
            }
        }
    }
    Some(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes(code: &str, tag: &str) -> Vec<(String, Class)> {
        highlight(tag, code)
            .expect("known language")
            .into_iter()
            .map(|s| (code[s.range].to_owned(), s.class))
            .collect()
    }

    #[test]
    fn rust_keywords_strings_and_comments_get_classes() {
        let c = classes("fn main() { let s = \"hi\"; } // done", "rust");
        assert!(c.contains(&("fn".into(), Class::Keyword)), "{c:?}");
        assert!(c.contains(&("\"hi\"".into(), Class::String)), "{c:?}");
        assert!(c
            .iter()
            .any(|(t, k)| t.contains("done") && *k == Class::Comment));
    }

    #[test]
    fn fence_tags_map_to_languages_and_unknown_is_plain() {
        assert_eq!(canonical("RS"), Some("rust"));
        assert_eq!(canonical("ts"), Some("javascript"));
        assert!(highlight("klingon", "x").is_none());
        assert!(highlight("", "x").is_none());
    }

    #[test]
    fn every_language_builds_and_highlights_something() {
        for (tag, code) in [
            ("python", "def f():\n    return 'x'  # c\n"),
            ("javascript", "const a = 1; // c\n"),
            ("json", "{\"a\": 1, \"b\": \"x\"}"),
            ("bash", "echo \"hi\" # c\n"),
            ("go", "package main\nfunc main() { x := 1 }\n"),
            ("toml", "[a]\nb = \"c\"\n"),
        ] {
            let spans = highlight(tag, code).unwrap_or_else(|| panic!("{tag} did not build"));
            assert!(!spans.is_empty(), "{tag}: no spans");
        }
    }

    #[test]
    fn spans_are_ordered_and_split_multibyte_text_safely() {
        let code = "let s = \"héllo → wörld\"; // ünï\n";
        let spans = highlight("rust", code).unwrap();
        let mut last = 0;
        for s in &spans {
            assert!(s.range.start >= last);
            assert!(code.is_char_boundary(s.range.start) && code.is_char_boundary(s.range.end));
            last = s.range.end;
        }
    }
}
