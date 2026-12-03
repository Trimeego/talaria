//! Syntax highlighting with tree-sitter. Returns byte-range spans with a small class set; the UI
//! maps classes to colours. An unknown language, or any failure, yields `None` and the code is shown plain.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    ops::Range,
    sync::{Arc, Mutex, OnceLock},
};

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
                tree_sitter_rust::LANGUAGE,
                "rust",
                tree_sitter_rust::HIGHLIGHTS_QUERY,
            )
        }),
        "python" => PYTHON.get_or_init(|| {
            build(
                tree_sitter_python::LANGUAGE,
                "python",
                tree_sitter_python::HIGHLIGHTS_QUERY,
            )
        }),
        "javascript" => JS.get_or_init(|| {
            build(
                tree_sitter_javascript::LANGUAGE,
                "javascript",
                tree_sitter_javascript::HIGHLIGHT_QUERY,
            )
        }),
        "json" => JSON.get_or_init(|| {
            build(
                tree_sitter_json::LANGUAGE,
                "json",
                tree_sitter_json::HIGHLIGHTS_QUERY,
            )
        }),
        "bash" => BASH.get_or_init(|| {
            build(
                tree_sitter_bash::LANGUAGE,
                "bash",
                tree_sitter_bash::HIGHLIGHT_QUERY,
            )
        }),
        "go" => GO.get_or_init(|| {
            build(
                tree_sitter_go::LANGUAGE,
                "go",
                tree_sitter_go::HIGHLIGHTS_QUERY,
            )
        }),
        "toml" => TOML.get_or_init(|| {
            build(
                tree_sitter_toml_ng::LANGUAGE,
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

/// How many highlighted blocks [`highlight_cached`] keeps.
const CACHE_CAP: usize = 1024;

struct Cache {
    map: HashMap<u64, (Arc<[Span]>, u64)>,
    tick: u64,
}

/// [`highlight`], remembered: the UI draws every code block of a transcript on each frame, and
/// highlighting is far too slow to repeat (about 0.7 ms for 40 lines of Rust). Keyed by language and
/// text; the least recently used half goes when it fills (a streaming block makes a new key per delta).
pub fn highlight_cached(tag: &str, code: &str) -> Option<Arc<[Span]>> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let lang = canonical(tag)?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    lang.hash(&mut h);
    code.hash(&mut h);
    let key = h.finish();
    let cache = CACHE.get_or_init(|| {
        Mutex::new(Cache {
            map: HashMap::new(),
            tick: 0,
        })
    });
    {
        let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
        c.tick += 1;
        let tick = c.tick;
        if let Some((spans, used)) = c.map.get_mut(&key) {
            *used = tick;
            return Some(spans.clone());
        }
    }
    let spans: Arc<[Span]> = highlight(tag, code)?.into();
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.map.len() >= CACHE_CAP {
        let mut ages: Vec<u64> = c.map.values().map(|v| v.1).collect();
        ages.sort_unstable();
        let cut = ages[ages.len() / 2];
        c.map.retain(|_, v| v.1 > cut);
    }
    let tick = c.tick;
    c.map.insert(key, (spans.clone(), tick));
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
    fn cached_highlighting_matches_and_stays_bounded() {
        let code = "fn main() { let s = \"hi\"; }";
        let a = highlight_cached("rs", code).unwrap();
        assert_eq!(&*a, highlight("rust", code).unwrap().as_slice());
        let b = highlight_cached("rust", code).unwrap();
        assert!(Arc::ptr_eq(&a, &b), "the second ask is remembered");
        assert!(highlight_cached("klingon", code).is_none());
        for i in 0..(CACHE_CAP + 10) {
            highlight_cached("json", &format!("{{\"k\": {i}}}"));
        }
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
