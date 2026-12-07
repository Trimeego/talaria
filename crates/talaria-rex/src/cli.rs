//! The `rex` command line, with `--json`. Rex scopes block targets to a session, so every block call
//! names its session with `-s`. Session labels can repeat: a project's Rex session is remembered by id.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use crate::{path_from_file_url, Event, Terminal, Terminals};

const TIMEOUT: Duration = Duration::from_secs(10);
const TERMINAL_CREATOR: &str = "com.superlogical.terminal";

/// The `rex` binary.
#[derive(Debug, Clone)]
pub struct Rex {
    bin: PathBuf,
}

impl Rex {
    /// `TALARIA_REX`, then `rex` on the PATH, then the copy inside Rex's server bundle (an app started
    /// from the Finder has no shell PATH).
    pub fn find() -> Option<Self> {
        let bundled = std::env::var_os("HOME").map(|h| {
            Path::new(&h).join(
                "Library/Application Support/com.superlogical.rex/RexServer/Versions/Current/Rex Server.app/Contents/MacOS/rex",
            )
        });
        let on_path = std::env::var_os("PATH")
            .into_iter()
            .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
            .map(|d| d.join("rex"));
        std::env::var_os("TALARIA_REX")
            .map(PathBuf::from)
            .into_iter()
            .chain(on_path)
            .chain(bundled)
            .find(|p| p.is_file())
            .map(|bin| Self { bin })
    }

    pub fn at(bin: impl Into<PathBuf>) -> Self {
        Self { bin: bin.into() }
    }

    /// Whether an error only says the Rex server is not running (reads never start it): then there
    /// are simply no Rex terminals, which is not worth an error. Rex has worded it "not running",
    /// "no Rex server is running at …" and a refused connection.
    pub fn not_running(error: &str) -> bool {
        let e = error.to_ascii_lowercase();
        e.contains("not running")
            || e.contains("no rex server")
            || e.contains("autostart is disabled")
            || e.contains("connect")
    }

    /// A `rex` call that never starts a Rex server: reading must not launch Rex for the user.
    fn command(&self, args: &[&str]) -> Command {
        let mut c = self.command_starting(args);
        c.arg("--autostart=false");
        c
    }

    /// A `rex` call that may start the Rex server (only for opening a terminal the user asked for).
    fn command_starting(&self, args: &[&str]) -> Command {
        let mut c = Command::new(&self.bin);
        c.args(args)
            .arg("--color=never")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        c
    }

    /// Runs `rex <args>` and parses its output. An error is the first line Rex wrote to stderr
    /// (never the output: it can hold terminal text).
    async fn json(&self, args: &[&str]) -> Result<Value, String> {
        self.run_json(self.command(args)).await
    }

    async fn run_json(&self, mut cmd: Command) -> Result<Value, String> {
        let out = tokio::time::timeout(TIMEOUT, cmd.output())
            .await
            .map_err(|_| "Rex did not answer.".to_owned())?
            .map_err(|e| format!("Could not run rex: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let line = err.lines().next().unwrap_or("rex failed").trim();
            return Err(line.strip_prefix("Error: ").unwrap_or(line).to_owned());
        }
        serde_json::from_slice(&out.stdout)
            .map_err(|_| "Rex answered with something unexpected.".into())
    }

    async fn ok(&self, args: &[&str]) -> Result<(), String> {
        let out = tokio::time::timeout(TIMEOUT, self.command(args).output())
            .await
            .map_err(|_| "Rex did not answer.".to_owned())?
            .map_err(|e| format!("Could not run rex: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            let line = err.lines().next().unwrap_or("rex failed").trim();
            Err(line.strip_prefix("Error: ").unwrap_or(line).to_owned())
        }
    }

    /// Every terminal in every session, with its title, folder and status.
    pub async fn list(&self) -> Result<Terminals, String> {
        self.list_since(&Terminals::default()).await
    }

    /// Lists again after a structure change. A terminal already in `known` keeps its folder and status
    /// (events keep those current) instead of being read again.
    pub async fn list_since(&self, known: &Terminals) -> Result<Terminals, String> {
        let sessions = self.json(&["ls", "--json"]).await?;
        let mut list = Vec::new();
        for s in arr(&sessions, "sessions") {
            let (Some(sid), label) = (str_of(s, "session_id"), str_of(s, "label")) else {
                continue;
            };
            let windows = self
                .json(&["window", "ls", "-s", sid, "--json"])
                .await
                .unwrap_or(Value::Null);
            let blocks = match self.json(&["block", "ls", "-s", sid, "--json"]).await {
                Ok(b) => b,
                Err(_) => continue, // The session went away while listing.
            };
            for b in arr(&blocks, "blocks") {
                if str_of(b, "creator_name") != Some(TERMINAL_CREATOR) {
                    continue;
                }
                let Some(bid) = str_of(b, "block_id") else {
                    continue;
                };
                let mut t = Terminal::new(bid, sid);
                t.session_label = label.unwrap_or_default().to_owned();
                t.window_id = str_of(b, "window_id").map(str::to_owned);
                let window_label = arr(&windows, "windows")
                    .find(|w| str_of(w, "window_id") == t.window_id.as_deref())
                    .and_then(|w| str_of(w, "label"));
                t.title = str_of(b, "label")
                    .filter(|l| !l.is_empty())
                    .or(window_label)
                    .unwrap_or("Terminal")
                    .to_owned();
                match known.list.iter().find(|k| k.block_id == t.block_id) {
                    Some(k) => {
                        t.cwd = k.cwd.clone();
                        t.records = k.records.clone();
                        t.live_title = k.live_title.clone();
                    }
                    None => self.read_state(&mut t).await,
                }
                list.push(t);
            }
        }
        Ok(Terminals { list })
    }

    /// Reads one terminal's folder and status records.
    pub async fn read_state(&self, t: &mut Terminal) {
        let (sid, bid) = (t.session_id.clone(), t.block_id.clone());
        if let Ok(v) = self
            .json(&["block", "call", "-s", &sid, "-b", &bid, "pwd"])
            .await
        {
            t.cwd = v
                .get("pwd")
                .and_then(Value::as_str)
                .and_then(path_from_file_url);
        }
        if let Ok(v) = self
            .json(&["block", "call", "-s", &sid, "-b", &bid, "program_status"])
            .await
        {
            t.set_records(&v);
        }
    }

    /// Whether a session still exists.
    pub async fn has_session(&self, session: &str) -> bool {
        self.json(&["ls", "--json"])
            .await
            .is_ok_and(|v| arr(&v, "sessions").any(|s| str_of(s, "session_id") == Some(session)))
    }

    /// Opens a terminal in `dir`: a new tab in `session` when given, else a new Rex session named
    /// `label`. With `run`, types that command into the new shell (so the shell stays when it exits).
    /// Returns the session and block ids.
    pub async fn new_terminal(
        &self,
        session: Option<&str>,
        label: &str,
        tab: &str,
        dir: &str,
        run: Option<&str>,
    ) -> Result<(String, String), String> {
        let (sid, bid) =
            match session {
                Some(sid) => {
                    let v = self
                        .json(&[
                            "window",
                            "new",
                            tab,
                            "-s",
                            sid,
                            "-c",
                            dir,
                            "--focus=false",
                            "--json",
                        ])
                        .await?;
                    let bid = v
                        .get("block_ids")
                        .and_then(Value::as_array)
                        .and_then(|b| b.first())
                        .and_then(Value::as_str)
                        .ok_or("Rex made no terminal.")?;
                    (sid.to_owned(), bid.to_owned())
                }
                None => {
                    let v = self
                        .run_json(self.command_starting(&[
                            "new", label, "--window", tab, "-c", dir, "--json",
                        ]))
                        .await?;
                    let sid = str_of(&v, "session_id")
                        .ok_or("Rex made no session.")?
                        .to_owned();
                    let blocks = self.json(&["block", "ls", "-s", &sid, "--json"]).await?;
                    let bid = arr(&blocks, "blocks")
                        .find_map(|b| str_of(b, "block_id"))
                        .ok_or("Rex made no terminal.")?
                        .to_owned();
                    (sid, bid)
                }
            };
        if let Some(cmd) = run {
            // The shell needs a moment to draw its first prompt before input is read as a command.
            tokio::time::sleep(Duration::from_millis(400)).await;
            self.ok(&["send", "-s", &sid, "-b", &bid, &format!("{cmd}\n")])
                .await?;
        }
        Ok((sid, bid))
    }

    /// Brings Rex forward at a terminal. With Rex's Remote Control on, its app goes to that session and
    /// tab; otherwise the pane is focused in its tab and Rex is brought to the front as it is.
    pub async fn focus(&self, t: &Terminal) -> Result<(), String> {
        let _ = self.ok(&["focus", "-s", &t.session_id, &t.block_id]).await;
        let app = self
            .json(&["client", "ls", "--json"])
            .await
            .ok()
            .and_then(|v| {
                arr(&v, "clients")
                    .chain(v.as_array().into_iter().flatten())
                    .find(|c| c.pointer("/info/kind").and_then(Value::as_str) == Some("app"))
                    .and_then(|c| str_of(c, "client_id"))
                    .map(str::to_owned)
            });
        if let Some(app) = app {
            let mut args = vec![
                "-C".to_owned(),
                app,
                "do".into(),
                "session.select".into(),
                format!("session_id={}", t.session_id),
            ];
            if let Some(w) = &t.window_id {
                args.push(format!("window_id={w}"));
            }
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            // Refused unless Rex's Remote Control is on; the focus above still applies.
            let _ = self.ok(&args).await;
        }
        {
            let status = Command::new("/usr/bin/open")
                .args(["-b", "com.superlogical.rex"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .await
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("Could not bring Rex forward.".into());
            }
        }
        Ok(())
    }

    /// Follows every session's events. Reconnects when the stream ends (Rex restarted, say), sending
    /// `Event::Resync` on each (re)connect so the caller reads everything again. Lines are parsed and dropped:
    /// they are never logged (they carry clipboard text).
    pub fn follow(&self) -> mpsc::UnboundedReceiver<Event> {
        let (tx, rx) = mpsc::unbounded_channel();
        let rex = self.clone();
        tokio::spawn(async move {
            let mut backoff = Duration::from_secs(1);
            loop {
                if tx.is_closed() {
                    return;
                }
                let mut cmd = rex.command(&["events", "--all", "--json"]);
                cmd.stderr(Stdio::null());
                if let Ok(mut child) = cmd.spawn() {
                    if let Some(out) = child.stdout.take() {
                        let _ = tx.send(Event::Resync);
                        let mut lines = BufReader::new(out).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            backoff = Duration::from_secs(1);
                            if let Some(ev) = Event::parse(&line) {
                                if tx.send(ev).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                    let _ = child.kill().await;
                }
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
        });
        rx
    }
}

fn arr<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_array).into_iter().flatten()
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rex_server_that_is_not_running_is_recognised_however_rex_words_it() {
        assert!(Rex::not_running(
            "no Rex server is running at /tmp/rex/server.sock, and autostart is disabled"
        ));
        assert!(Rex::not_running("Rex is not running"));
        assert!(Rex::not_running("could not connect to the server"));
        assert!(!Rex::not_running("no such session: work"));
    }

    /// A stand-in `rex` answering the calls `list` makes, shaped like real output.
    fn fake_rex(dir: &Path) -> Rex {
        let script = r#"#!/bin/sh
case "$1 $2" in
  "ls --json") echo '{"sessions":[{"session_id":"session:1","label":"Kraft"}]}' ;;
  "window ls") echo '{"windows":[{"window_id":"window:1","label":"claude","focused_block_id":"block:1","layers":[]}]}' ;;
  "block ls") echo '{"blocks":[{"block_id":"block:1","label":"","creator_name":"com.superlogical.terminal","window_id":"window:1"},{"block_id":"block:2","label":"web","creator_name":"com.example.browser","window_id":"window:1"}]}' ;;
  "block call")
    case "$7" in
      pwd) echo '{"pwd":"file://lab.local/w/kraft/src","owner":{"pid":1,"name":"zsh"}}' ;;
      program_status) echo '{"records":[{"id":"","state":"blocked","kind":"permission","app":"claude-code","effective_app":"claude-code","updated_at":"2026-12-02T10:00:00-05:00"}]}' ;;
    esac ;;
  *) echo "Error: unexpected $*" >&2; exit 2 ;;
esac
"#;
        let bin = dir.join("rex");
        std::fs::write(&bin, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        Rex::at(bin)
    }

    #[tokio::test]
    async fn lists_terminals_with_folder_and_status() {
        let dir = std::env::temp_dir().join(format!("talaria-rex-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rex = fake_rex(&dir);
        let ts = rex.list().await.unwrap();
        assert_eq!(ts.list.len(), 1, "only terminal blocks");
        let t = &ts.list[0];
        assert_eq!(t.title, "claude", "a pane without a label takes its tab's");
        assert_eq!(t.session_label, "Kraft");
        assert_eq!(t.cwd.as_deref(), Some("/w/kraft/src"));
        assert_eq!(t.status().state, crate::State::Blocked);
        assert!(crate::is_under(t.cwd.as_deref().unwrap(), "/w/kraft"));
        assert_eq!(
            rex.json(&["kill", "x"]).await.unwrap_err(),
            "unexpected kill x --color=never --autostart=false"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
