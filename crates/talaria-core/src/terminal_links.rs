//! ⌘-click in a terminal: what is under the pointer and how to open it. A link opens in the default
//! browser, a text file (code, Markdown, AsciiDoc…) in the editor chosen in Settings → Editor, a PDF in
//! Preview, and any other file or a folder is revealed in the Finder. Nothing here is logged: the
//! line is terminal text.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What a ⌘-click found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A web or mail link.
    Url(String),
    /// A file or folder that exists on this Mac.
    File { path: PathBuf, kind: FileKind },
}

/// How a file is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Code, Markdown, AsciiDoc and other text: the chosen editor.
    Text,
    /// Preview.
    Pdf,
    /// Anything else, folders included: revealed in the Finder.
    Other,
}

/// Link schemes that open in the browser or mail app. Anything else (`file:`, `javascript:`, a
/// custom app's scheme) is not opened from terminal text.
const SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];

/// Extensions opened as text without looking inside.
const TEXT: &[&str] = &[
    "adoc",
    "asciidoc",
    "asc",
    "bash",
    "c",
    "cc",
    "cfg",
    "clj",
    "cmake",
    "conf",
    "cpp",
    "cs",
    "css",
    "csv",
    "cxx",
    "dart",
    "diff",
    "dockerfile",
    "el",
    "env",
    "erl",
    "ex",
    "exs",
    "fish",
    "go",
    "gradle",
    "graphql",
    "groovy",
    "h",
    "hh",
    "hpp",
    "hs",
    "htm",
    "html",
    "ini",
    "java",
    "jl",
    "js",
    "json",
    "jsonc",
    "jsx",
    "kt",
    "kts",
    "less",
    "lock",
    "log",
    "lua",
    "m",
    "markdown",
    "md",
    "mdx",
    "mjs",
    "cjs",
    "mk",
    "ml",
    "mm",
    "nix",
    "org",
    "patch",
    "php",
    "pl",
    "plist",
    "properties",
    "proto",
    "ps1",
    "py",
    "r",
    "rb",
    "rs",
    "rst",
    "sass",
    "scala",
    "scss",
    "sh",
    "sql",
    "svelte",
    "swift",
    "tex",
    "tf",
    "toml",
    "ts",
    "tsv",
    "tsx",
    "txt",
    "vim",
    "vue",
    "xml",
    "yaml",
    "yml",
    "zig",
    "zsh",
];

/// What is under character `col` (counted in chars) of `line`: an OSC 8 link the program attached
/// to the cell wins (`hyperlink`), then a link in the text, then a path that exists, relative to
/// `cwd` when not absolute.
pub fn target_at(
    line: &str,
    col: usize,
    hyperlink: Option<&str>,
    cwd: Option<&Path>,
    home: Option<&Path>,
) -> Option<Target> {
    if let Some(h) = hyperlink.map(str::trim).filter(|h| !h.is_empty()) {
        return link_target(h, cwd, home);
    }
    let word = word_at(line, col)?;
    link_target(word, cwd, home)
}

fn link_target(text: &str, cwd: Option<&Path>, home: Option<&Path>) -> Option<Target> {
    if let Some(url) = url_in(text) {
        return Some(Target::Url(url));
    }
    let path = path_in(text, cwd, home)?;
    let kind = kind_of(&path);
    Some(Target::File { path, kind })
}

/// The run of non-blank characters around `col`, without the brackets, quotes and punctuation
/// around it in prose (`(see notes.md).`).
pub fn word_at(line: &str, col: usize) -> Option<&str> {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let &(_, c) = chars.get(col)?;
    if c.is_whitespace() {
        return None;
    }
    let mut a = col;
    while a > 0 && !chars[a - 1].1.is_whitespace() {
        a -= 1;
    }
    let mut b = col;
    while b + 1 < chars.len() && !chars[b + 1].1.is_whitespace() {
        b += 1;
    }
    let start = chars[a].0;
    let end = chars.get(b + 1).map_or(line.len(), |&(i, _)| i);
    let word = trim_prose(&line[start..end]);
    (!word.is_empty()).then_some(word)
}

/// Drops what prose puts around a link or path: leading quotes and brackets, trailing punctuation,
/// and a closing bracket with no opening one inside (`(https://x.dev/a_(b))` keeps its own).
fn trim_prose(mut w: &str) -> &str {
    w = w.trim_start_matches(['(', '[', '{', '<', '"', '\'', '`', '«']);
    loop {
        let before = w;
        w = w.trim_end_matches(['.', ',', ';', '!', '?', '"', '\'', '`', '»', '>']);
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}')] {
            if w.ends_with(close) && w.matches(open).count() < w.matches(close).count() {
                w = &w[..w.len() - 1];
            }
        }
        if w == before {
            return w;
        }
    }
}

/// A link to open: one of `SCHEMES`, or a bare `www.` address (as https).
pub fn url_in(word: &str) -> Option<String> {
    let lower = word.to_ascii_lowercase();
    // A link may follow other text in the word (`url=https://…`).
    if let Some(at) = SCHEMES.iter().filter_map(|s| lower.find(s)).min() {
        let url = word[at..].trim_end_matches(':');
        let scheme = SCHEMES
            .iter()
            .find(|s| url.to_ascii_lowercase().starts_with(*s))?;
        return (url.len() > scheme.len() && !url.chars().any(char::is_control))
            .then(|| url.to_owned());
    }
    if lower.starts_with("www.") && word.len() > 4 && word[4..].contains('.') {
        return Some(format!("https://{word}"));
    }
    None
}

/// A path in `word` that exists: absolute, `~/…`, a `file://` URL or relative to `cwd`; a
/// `:line[:col]` after it (compilers, grep) and a diff's `a/` or `b/` are dropped when that is
/// what makes it exist.
pub fn path_in(word: &str, cwd: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let word = word.trim_end_matches(':');
    let mut tries = vec![word];
    let mut rest = word;
    // `src/main.rs:12:5` → `src/main.rs:12` → `src/main.rs`.
    for _ in 0..2 {
        match rest.rsplit_once(':') {
            Some((head, tail)) if !head.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) => {
                rest = head;
                tries.push(rest);
            }
            _ => break,
        }
    }
    let diffs: Vec<&str> = tries
        .iter()
        .filter_map(|t| t.strip_prefix("a/").or_else(|| t.strip_prefix("b/")))
        .collect();
    tries.extend(diffs);
    tries.into_iter().find_map(|t| existing(t, cwd, home))
}

fn existing(text: &str, cwd: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    if text.is_empty() || text.chars().any(char::is_control) {
        return None;
    }
    let path = if text.starts_with("file://") {
        PathBuf::from(talaria_rex::path_from_file_url(text)?)
    } else if text == "~" {
        home?.to_path_buf()
    } else if let Some(rest) = text.strip_prefix("~/") {
        home?.join(rest)
    } else if text.starts_with('/') {
        PathBuf::from(text)
    } else {
        cwd?.join(text)
    };
    // Only something that is there: `ok`, `done` and other words are not files.
    path.exists().then_some(path)
}

/// How to open `path`: by its extension, else by looking at its first bytes (a `Makefile`, a
/// `LICENSE`, a script without one are text).
pub fn kind_of(path: &Path) -> FileKind {
    if path.is_dir() {
        return FileKind::Other;
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    match ext.as_deref() {
        Some("pdf") => FileKind::Pdf,
        Some(e) if TEXT.contains(&e) => FileKind::Text,
        _ if looks_like_text(path) => FileKind::Text,
        _ => FileKind::Other,
    }
}

/// Whether the file's first 8 KB are UTF-8 without NULs (an empty file counts as text).
fn looks_like_text(path: &Path) -> bool {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(path) else {
        return false;
    };
    let mut buf = Vec::with_capacity(8192);
    if f.take(8192).read_to_end(&mut buf).is_err() || buf.contains(&0) {
        return false;
    }
    match std::str::from_utf8(&buf) {
        Ok(_) => true,
        // Cut in the middle of a character at the 8 KB mark.
        Err(e) => e.error_len().is_none() && buf.len() == 8192,
    }
}

/// Opens `target`, without a shell. `editor` is the program chosen in Settings → Editor; text opens
/// in the default text editor until one is chosen. Blocks briefly (an editor's command may take a
/// moment to fail). Errs with what to tell the user.
pub fn open(target: &Target, editor: Option<&Path>) -> Result<(), String> {
    match target {
        Target::Url(url) => run_open(&[url.as_str()])
            .then_some(())
            .ok_or_else(|| "macOS could not open that link.".to_owned()),
        Target::File { path, kind } => {
            let p = path.to_string_lossy();
            match kind {
                FileKind::Text => match editor {
                    Some(program) => crate::code_editors::open(program, path)
                        .then_some(())
                        .ok_or_else(|| {
                            format!(
                                "{} could not open the file. Check Settings → Editor.",
                                crate::code_editors::label(program)
                            )
                        }),
                    None => run_open(&["-t", &p])
                        .then_some(())
                        .ok_or_else(|| "macOS could not open the file.".to_owned()),
                },
                FileKind::Pdf => run_open(&["-a", "Preview", &p])
                    .then_some(())
                    .ok_or_else(|| "Preview could not open the file.".to_owned()),
                FileKind::Other => run_open(&["-R", &p])
                    .then_some(())
                    .ok_or_else(|| "The Finder could not show the file.".to_owned()),
            }
        }
    }
}

/// `/usr/bin/open` with `args` (a `--` keeps a path or link from reading as an option).
fn run_open(args: &[&str]) -> bool {
    let (opts, last) = args.split_at(args.len() - 1);
    Command::new("/usr/bin/open")
        .args(opts)
        .arg("--")
        .args(last)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("talaria-links-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        d
    }

    #[test]
    fn words_lose_the_prose_around_them() {
        let line = "see (https://example.dev/a_(b)), then notes.md.";
        assert_eq!(word_at(line, 8), Some("https://example.dev/a_(b)"));
        assert_eq!(word_at(line, line.find("notes").unwrap()), Some("notes.md"));
        assert_eq!(word_at(line, 3), None, "a space is nothing");
        assert_eq!(word_at(line, 999), None);
        assert_eq!(word_at("“quoted” ünïcode.rs", 10), Some("ünïcode.rs"));
    }

    #[test]
    fn links() {
        assert_eq!(
            url_in("https://example.dev/x?y=1").as_deref(),
            Some("https://example.dev/x?y=1")
        );
        assert_eq!(
            url_in("url=http://lab:8080/").as_deref(),
            Some("http://lab:8080/")
        );
        assert_eq!(
            url_in("www.example.dev").as_deref(),
            Some("https://www.example.dev")
        );
        assert_eq!(
            url_in("mailto:someone@example.dev").as_deref(),
            Some("mailto:someone@example.dev")
        );
        assert_eq!(url_in("https://"), None);
        assert_eq!(url_in("javascript:alert(1)"), None);
        assert_eq!(
            url_in("file:///etc/hosts"),
            None,
            "files go through path_in"
        );
        assert_eq!(url_in("www."), None);
    }

    #[test]
    fn paths_that_exist() {
        let d = temp("paths");
        let home = d.clone();
        std::fs::write(d.join("src/main.rs"), "fn main() {}\n").unwrap();
        let cwd = Some(d.as_path());
        let main = d.join("src/main.rs");
        assert_eq!(path_in("src/main.rs", cwd, None), Some(main.clone()));
        assert_eq!(path_in("src/main.rs:12:5", cwd, None), Some(main.clone()));
        assert_eq!(path_in("src/main.rs:12:", cwd, None), Some(main.clone()));
        assert_eq!(path_in("b/src/main.rs", cwd, None), Some(main.clone()));
        assert_eq!(
            path_in("~/src/main.rs", None, Some(&home)),
            Some(main.clone())
        );
        assert_eq!(
            path_in(&main.to_string_lossy(), None, None),
            Some(main.clone())
        );
        let url = format!("file://{}", main.to_string_lossy());
        assert_eq!(path_in(&url, None, None), Some(main.clone()));
        assert_eq!(path_in("done", cwd, None), None, "a word is not a file");
        assert_eq!(
            path_in("src/main.rs", None, None),
            None,
            "relative needs a folder"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn kinds() {
        let d = temp("kinds");
        let w = |n: &str, b: &[u8]| {
            std::fs::write(d.join(n), b).unwrap();
            d.join(n)
        };
        assert_eq!(kind_of(&w("README.adoc", b"= Title")), FileKind::Text);
        assert_eq!(kind_of(&w("notes.MD", b"# x")), FileKind::Text);
        assert_eq!(kind_of(&w("Makefile", b"all:\n\ttrue\n")), FileKind::Text);
        assert_eq!(kind_of(&w("paper.pdf", b"%PDF-1.7")), FileKind::Pdf);
        assert_eq!(
            kind_of(&w("logo.png", b"\x89PNG\r\n\x1a\n\0\0")),
            FileKind::Other
        );
        assert_eq!(kind_of(&w("blob", &[0xff, 0xfe, 0, 1])), FileKind::Other);
        assert_eq!(
            kind_of(&d.join("src")),
            FileKind::Other,
            "a folder is revealed"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_programs_own_link_wins() {
        let line = "Pull request #12";
        assert_eq!(
            target_at(line, 3, Some("https://example.dev/pr/12"), None, None),
            Some(Target::Url("https://example.dev/pr/12".into()))
        );
        assert_eq!(target_at(line, 3, None, None, None), None);
        assert_eq!(
            target_at("open https://example.dev now", 8, None, None, None),
            Some(Target::Url("https://example.dev".into()))
        );
    }
}
