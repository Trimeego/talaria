//! Sign-in helpers (ADR 0022): commands the user names in `signin-helpers.json` beside the state file
//! that renew a credential somewhere running programs already read it (a file cache, an app's own
//! approval). An agent whose command failed on an expired credential may ask for one by id; only the
//! user starts it, in a Talaria terminal, so a password prompt, a Touch ID approval or a browser trip
//! has a real terminal. Talaria learns only the exit status. Nothing here is vendor-specific, and the
//! file's text, the helpers' output and an agent's reason are never logged.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::project_tools::{expand, is_executable, quote};

pub const FILE_NAME: &str = "signin-helpers.json";
/// The longest reason an agent may give (one line).
pub const MAX_REASON: usize = 200;

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    helpers: Vec<Raw>,
}

#[derive(Deserialize)]
struct Raw {
    id: String,
    label: String,
    program: String,
    #[serde(default)]
    argv: Vec<String>,
}

/// One helper, checked: a plain id, a label, a program by absolute path and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helper {
    pub id: String,
    pub label: String,
    pub program: PathBuf,
    pub argv: Vec<String>,
}

/// The helpers that passed the checks, and what was wrong with the others (ids and kinds of fault
/// only, never the file's text).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub helpers: Vec<Helper>,
    pub problems: Vec<String>,
}

impl Config {
    pub fn helper(&self, id: &str) -> Option<&Helper> {
        self.helpers.iter().find(|h| h.id == id)
    }
}

/// An id: letters, digits, `-`, `_`, `.`, at most 64, not starting with a dot.
pub fn plain_id(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 64
        && !t.starts_with('.')
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Text that goes on one typed line or one label: no control characters (a newline would end the
/// line early, ADR 0015).
fn clean(t: &str, max: usize) -> bool {
    !t.is_empty() && t.len() <= max && !t.chars().any(char::is_control)
}

/// A reason an agent gave, if it is one line of at most `MAX_REASON` characters.
pub fn reason_ok(t: &str) -> bool {
    t.chars().count() <= MAX_REASON && !t.chars().any(char::is_control)
}

/// A reason cut to what may be shown: its first line, at most `MAX_REASON` characters, no control
/// characters. None when nothing is left.
pub fn one_line_reason(t: &str) -> Option<String> {
    let line: String = t
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_REASON)
        .collect();
    let line = line.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

/// Reads the file's text. A helper with a fault is left out and named in `problems`; the program
/// must exist and be executable now.
pub fn parse(text: &str, home: &Path) -> Result<Config, String> {
    let file: File = serde_json::from_str(text).map_err(|e| {
        // Never the parser's own words: they can quote the file.
        format!(
            "{FILE_NAME} is not valid (line {}, column {}).",
            e.line(),
            e.column()
        )
    })?;
    let mut out = Config::default();
    for (n, raw) in file.helpers.into_iter().enumerate() {
        if !plain_id(&raw.id) {
            out.problems.push(format!(
                "Helper {}: its id must be letters, digits, - _ or . (at most 64).",
                n + 1
            ));
            continue;
        }
        let id = raw.id;
        if out.helper(&id).is_some() {
            out.problems
                .push(format!("Helper {id}: another helper has this id."));
            continue;
        }
        if !clean(&raw.label, 80) {
            out.problems.push(format!(
                "Helper {id}: give it a label of one line (at most 80 characters)."
            ));
            continue;
        }
        let program = expand(&raw.program, home);
        if !program.is_absolute() || !program.to_str().is_some_and(|p| clean(p, 500)) {
            out.problems.push(format!(
                "Helper {id}: its program must be an absolute path or start with ~/."
            ));
            continue;
        }
        if raw.argv.iter().any(|a| !clean(a, 500)) {
            out.problems.push(format!(
                "Helper {id}: an argument is empty, too long or has a line break."
            ));
            continue;
        }
        if !is_executable(&program) {
            out.problems.push(format!(
                "Helper {id}: its program is not there or cannot be run."
            ));
            continue;
        }
        out.helpers.push(Helper {
            id,
            label: raw.label,
            program,
            argv: raw.argv,
        });
    }
    Ok(out)
}

/// The helpers in `dir/signin-helpers.json`; no file is no helpers and no problem.
pub fn load(dir: &Path, home: &Path) -> Config {
    match std::fs::read_to_string(dir.join(FILE_NAME)) {
        Ok(text) => parse(&text, home).unwrap_or_else(|e| Config {
            helpers: Vec::new(),
            problems: vec![e],
        }),
        Err(_) => Config::default(),
    }
}

/// The line typed into the helper's terminal: Talaria's own runner (`talaria signin-run <id>`),
/// which reads the helper from the file, runs it on the terminal and reports its exit status. The
/// shell exits when it succeeds, so the terminal closes; a failure leaves it open with the output.
/// None when Talaria's path cannot go on one typed line.
pub fn run_line(talaria: &Path, id: &str) -> Option<String> {
    let exe = talaria.to_str().filter(|p| clean(p, 1000))?;
    plain_id(id).then(|| format!("{} signin-run {} && exit", quote(exe), quote(id)))
}

/// One open request: an agent (or a helper's failure path) asked the user to run a helper.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub helper: String,
    pub label: String,
    /// The agent's one line. Shown in Talaria only: never in a notification, the menu bar, the
    /// status socket or the log.
    pub reason: Option<String>,
    /// The asking terminal pane (`TALARIA_PANE`), to name it.
    pub terminal: Option<String>,
    pub at: f64,
    /// How many times it was asked (parallel commands fail together).
    pub asks: u32,
    /// The last run's exit status, when it failed.
    pub failed: Option<i32>,
}

/// The open requests, one per helper.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Requests {
    pub open: Vec<Request>,
}

impl Requests {
    /// Adds a request, or joins the open one for the same helper. True when it is new.
    pub fn ask(
        &mut self,
        helper: &Helper,
        reason: Option<String>,
        terminal: Option<String>,
        now: f64,
    ) -> bool {
        if let Some(r) = self.open.iter_mut().find(|r| r.helper == helper.id) {
            r.asks += 1;
            r.reason = reason.or(r.reason.take());
            r.terminal = terminal.or(r.terminal.take());
            return false;
        }
        self.open.push(Request {
            helper: helper.id.clone(),
            label: helper.label.clone(),
            reason,
            terminal,
            at: now,
            asks: 1,
            failed: None,
        });
        true
    }

    /// A run of `helper` ended: success closes its request, a failure stays with its status.
    pub fn finished(&mut self, helper: &str, exit: i32) {
        if exit == 0 {
            self.open.retain(|r| r.helper != helper);
        } else if let Some(r) = self.open.iter_mut().find(|r| r.helper == helper) {
            r.failed = Some(exit);
        }
    }

    /// The user turned it down. True when there was one.
    pub fn dismiss(&mut self, helper: &str) -> bool {
        let n = self.open.len();
        self.open.retain(|r| r.helper != helper);
        self.open.len() != n
    }
}

/// What the app keeps: the user's helpers (read again whenever asked) and the open requests.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    pub config: Config,
    pub requests: Requests,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("talaria-signin-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn exe(dir: &Path, name: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn parses_and_checks_helpers() {
        let home = scratch("parse");
        exe(&home, "renew");
        std::fs::write(home.join("plain"), "").unwrap();
        let text = r#"{ "helpers": [
            { "id": "cloud", "label": "Renew cloud sign-in", "program": "~/renew", "argv": ["--all"] },
            { "id": "cloud", "label": "Again", "program": "~/renew" },
            { "id": "../x", "label": "Bad id", "program": "~/renew" },
            { "id": "rel", "label": "Relative", "program": "renew" },
            { "id": "nl", "label": "Line", "program": "~/renew", "argv": ["a\nb"] },
            { "id": "gone", "label": "Missing", "program": "~/nope" },
            { "id": "noexec", "label": "Not runnable", "program": "~/plain" }
        ] }"#;
        let c = parse(text, &home).unwrap();
        assert_eq!(c.helpers.len(), 1);
        let h = c.helper("cloud").unwrap();
        assert_eq!(h.program, home.join("renew"));
        assert_eq!(h.argv, ["--all"]);
        assert_eq!(c.problems.len(), 6, "{:?}", c.problems);
        assert!(c.problems.iter().all(|p| !p.contains("a\nb")));
    }

    #[test]
    fn a_broken_file_names_where_never_what() {
        let home = scratch("broken");
        let e = parse(r#"{ "helpers": [ { "id": "s3cret-token" "#, &home).unwrap_err();
        assert!(e.contains("line 1"));
        assert!(!e.contains("s3cret"));
        assert_eq!(load(&home, &home), Config::default());
    }

    #[test]
    fn the_typed_line_runs_talarias_runner() {
        let line = run_line(
            Path::new("/Applications/Tal aria.app/Contents/MacOS/talaria"),
            "cloud",
        );
        assert_eq!(
            line.as_deref(),
            Some("'/Applications/Tal aria.app/Contents/MacOS/talaria' signin-run 'cloud' && exit")
        );
        assert!(run_line(Path::new("/x/talaria"), "a b").is_none());
        assert!(run_line(Path::new("/x/tal\naria"), "cloud").is_none());
    }

    #[test]
    fn requests_join_finish_and_dismiss() {
        let h = Helper {
            id: "cloud".into(),
            label: "Renew".into(),
            program: "/x".into(),
            argv: vec![],
        };
        let mut r = Requests::default();
        assert!(r.ask(&h, Some("expired".into()), Some("p1".into()), 1.0));
        assert!(!r.ask(&h, None, None, 2.0));
        assert_eq!(r.open.len(), 1);
        assert_eq!(r.open[0].asks, 2);
        assert_eq!(r.open[0].reason.as_deref(), Some("expired"));
        r.finished("cloud", 1);
        assert_eq!(r.open[0].failed, Some(1));
        r.finished("cloud", 0);
        assert!(r.open.is_empty());
        r.ask(&h, None, None, 3.0);
        assert!(r.dismiss("cloud"));
        assert!(!r.dismiss("cloud"));
        assert!(reason_ok("cloud sign-in failed"));
        assert_eq!(
            one_line_reason("expired\nsecret output").as_deref(),
            Some("expired")
        );
        assert_eq!(
            one_line_reason(&"x".repeat(300)).unwrap().chars().count(),
            MAX_REASON
        );
        assert_eq!(one_line_reason("  \n"), None);
        assert!(!reason_ok("a\nb"));
        assert!(!reason_ok(&"x".repeat(201)));
    }
}
