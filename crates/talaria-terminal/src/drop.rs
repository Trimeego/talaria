//! Files dropped on a terminal: the text it types for them, as Terminal.app and Ghostty do. Each path is
//! shell-escaped, the paths are joined by spaces, and a space follows the last, so the next drop or word
//! does not run into it. The app pastes the text (bracketed when the program asked for that), so a
//! program such as Claude Code sees a paste of file references.
//!
//! A path holding a control character is left out: a newline is legal in a macOS file name, and in an
//! unbracketed shell it would run whatever follows it. The text is terminal input: never log it.

use std::path::Path;

/// How each path is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quoting {
    /// A backslash before each character a shell treats specially (Terminal.app, Ghostty).
    Backslash,
    /// The whole path in single quotes, `'` written as `'\''` (Option held while dropping).
    Single,
}

/// What a drop types, and how many paths were left out.
#[derive(Clone, PartialEq, Eq)]
pub struct DropText {
    pub text: String,
    pub skipped: usize,
}

// Hand-written: the text is terminal input and must not reach a log through `{:?}`.
impl std::fmt::Debug for DropText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DropText")
            .field("text", &format_args!("<{} bytes>", self.text.len()))
            .field("skipped", &self.skipped)
            .finish()
    }
}

/// The characters Ghostty escapes (`Ghostty.Shell.swift`), backslash first so it is not doubled twice.
const SPECIAL: &[char] = &[
    '\\', ' ', '(', ')', '[', ']', '{', '}', '<', '>', '"', '\'', '`', '!', '#', '$', '&', ';',
    '|', '*', '?', '\t',
];

/// `s` with a backslash before each character a shell treats specially.
pub fn shell_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        if SPECIAL.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `s` in single quotes, a `'` inside written as `'\''`.
pub fn single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

fn has_control(s: &str) -> bool {
    // A tab is escaped (or quoted), as Ghostty does; every other control character is refused.
    s.chars().any(|c| c.is_control() && c != '\t')
}

/// The text to type for `paths`. Empty when nothing is left to type.
pub fn drop_text<P: AsRef<Path>>(paths: &[P], quoting: Quoting) -> DropText {
    let mut parts = Vec::with_capacity(paths.len());
    let mut skipped = 0;
    for p in paths {
        let s = p.as_ref().to_string_lossy();
        if s.is_empty() || has_control(&s) {
            skipped += 1;
            continue;
        }
        parts.push(match quoting {
            Quoting::Backslash => shell_escape(&s),
            Quoting::Single => single_quote(&s),
        });
    }
    let mut text = parts.join(" ");
    if !text.is_empty() {
        text.push(' ');
    }
    DropText { text, skipped }
}

/// The bytes a paste of `text` sends: escape characters removed (a pasted `ESC[201~` could end a
/// bracketed paste early), framed in `ESC[200~ … ESC[201~` when the program asked for bracketed
/// paste, otherwise line feeds turned into carriage returns.
pub fn frame_paste(text: &str, bracketed: bool) -> Vec<u8> {
    let clean: String = text.chars().filter(|c| *c != '\u{1b}').collect();
    let mut out = Vec::with_capacity(clean.len() + 12);
    if bracketed {
        out.extend_from_slice(b"\x1b[200~");
        out.extend_from_slice(clean.as_bytes());
        out.extend_from_slice(b"\x1b[201~");
    } else {
        out.extend_from_slice(clean.replace("\r\n", "\r").replace('\n', "\r").as_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_paths_get_a_trailing_space_and_are_joined_by_spaces() {
        let d = drop_text(&["/tmp/a.txt"], Quoting::Backslash);
        assert_eq!(d.text, "/tmp/a.txt ");
        let d = drop_text(&["/tmp/a", "/tmp/b", "/tmp/c"], Quoting::Backslash);
        assert_eq!(d.text, "/tmp/a /tmp/b /tmp/c ");
        assert_eq!(d.skipped, 0);
        let none: [&str; 0] = [];
        assert_eq!(drop_text(&none, Quoting::Backslash).text, "");
    }

    #[test]
    fn every_special_character_is_escaped_once() {
        assert_eq!(
            shell_escape("/Users/test/My Files/a (1)[x]{y}<z>\"q\"'s'`!#$&;|*?.txt"),
            r#"/Users/test/My\ Files/a\ \(1\)\[x\]\{y\}\<z\>\"q\"\'s\'\`\!\#\$\&\;\|\*\?.txt"#
        );
        assert_eq!(shell_escape(r"a\b"), r"a\\b");
        assert_eq!(shell_escape("a\tb"), "a\\\tb");
        assert_eq!(
            shell_escape("/tmp/résumé 日本.pdf"),
            r"/tmp/résumé\ 日本.pdf"
        );
    }

    #[test]
    fn option_quotes_each_path_in_single_quotes() {
        let d = drop_text(
            &["/Users/test/My Files/it's.txt", "/tmp/b"],
            Quoting::Single,
        );
        assert_eq!(d.text, r"'/Users/test/My Files/it'\''s.txt' '/tmp/b' ");
    }

    #[test]
    fn names_with_control_characters_are_left_out_and_counted() {
        for bad in [
            "/tmp/x\ny",
            "/tmp/x\ry",
            "/tmp/x\u{15}y",
            "/tmp/x\u{1b}y",
            "/tmp/x\u{7f}y",
        ] {
            let d = drop_text(&[bad, "/tmp/ok"], Quoting::Backslash);
            assert_eq!(d.text, "/tmp/ok ");
            assert_eq!(d.skipped, 1);
        }
        let d = drop_text(&["/tmp/x\ny"], Quoting::Single);
        assert_eq!((d.text.as_str(), d.skipped), ("", 1));
        assert!(!format!("{d:?}").contains("tmp"));
    }

    #[test]
    fn pastes_are_bracketed_when_asked_and_never_carry_escape() {
        assert_eq!(frame_paste("a\u{1b}b", true), b"\x1b[200~ab\x1b[201~");
        assert_eq!(frame_paste("a\nb\r\nc", false), b"a\rb\rc");
    }

    /// The shell reads each escaped path back as the original (when /bin/sh is there).
    #[test]
    fn a_shell_reads_the_paths_back() {
        let paths = [
            "/Users/test/My Files/a b (1)!$&;'\".txt",
            "/tmp/résumé*?.pdf",
        ];
        for q in [Quoting::Backslash, Quoting::Single] {
            let d = drop_text(&paths, q);
            let Ok(out) = std::process::Command::new("/bin/sh")
                .arg("-c")
                .arg(format!("printf '%s\\n' {}", d.text))
                .output()
            else {
                return;
            };
            let got: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::to_owned)
                .collect();
            assert_eq!(got, paths, "{q:?}");
        }
    }
}
