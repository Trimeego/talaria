//! Runs Hermes's own command line on this Mac for what the gateway does not offer (ADR 0013:
//! `hermes cron edit|run`). The `hermes` program is found once through the user's login shell
//! (`command -v hermes`, as the attacher finds it), then run directly with an argument list: the
//! arguments (a task's prompt among them) never pass through a shell. Each run is its own process
//! group. Output is the user's own text: it is returned for the UI and never logged.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use tokio::process::Command;

/// Why a command did not succeed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// No `hermes` on this Mac.
    NotFound,
    Spawn(String),
    Timeout,
    /// It ran and failed: its last line of output, without terminal colours.
    Failed(String),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::NotFound => f.write_str("Hermes's command line was not found on this Mac."),
            CliError::Spawn(e) => write!(f, "Could not start Hermes: {e}"),
            CliError::Timeout => f.write_str("Hermes did not answer in time."),
            CliError::Failed(m) => f.write_str(m),
        }
    }
}

/// Where `hermes` is, by `TALARIA_HERMES` (tests), the login shell's PATH, or the installer's
/// `~/.local/bin/hermes`.
pub async fn locate() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("TALARIA_HERMES") {
        return Some(PathBuf::from(p)).filter(|p| executable(p));
    }
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let out = Command::new(shell)
        .args(["-l", "-c", "command -v hermes"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    let found = tokio::time::timeout(Duration::from_secs(15), out)
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .rev()
                .map(str::trim)
                .find(|l| l.starts_with('/'))
                .map(PathBuf::from)
        })
        .filter(|p| executable(p));
    found.or_else(|| {
        let home = std::env::var_os("HOME")?;
        Some(Path::new(&home).join(".local/bin/hermes")).filter(|p| executable(p))
    })
}

fn executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Runs `hermes <args>`. With a `timeout` the process is killed when it passes; without one it
/// runs to its end even if the caller goes away (`cron run` must not be cut off mid-run, which
/// would leave its run marked as claimed).
pub async fn run(
    hermes: &Path,
    args: &[String],
    timeout: Option<Duration>,
) -> Result<String, CliError> {
    let mut cmd = Command::new(hermes);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // No colours, and never a pager or a question.
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .process_group(0)
        .kill_on_drop(timeout.is_some());
    let child = cmd.output();
    let out = match timeout {
        Some(t) => tokio::time::timeout(t, child)
            .await
            .map_err(|_| CliError::Timeout)?,
        None => child.await,
    }
    .map_err(|e| CliError::Spawn(e.to_string()))?;
    let stdout = strip_ansi(&String::from_utf8_lossy(&out.stdout));
    if out.status.success() {
        return Ok(stdout);
    }
    let stderr = strip_ansi(&String::from_utf8_lossy(&out.stderr));
    let last = |s: &str| {
        s.lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .map(str::to_owned)
    };
    Err(CliError::Failed(
        stdout
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("Failed"))
            .map(str::to_owned)
            .or_else(|| last(&stderr))
            .or_else(|| last(&stdout))
            .unwrap_or_else(|| format!("Hermes stopped with {}", out.status)),
    ))
}

/// Text without terminal escape sequences.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for a test's stub (no tempfile crate here).
    struct Dir(PathBuf);
    impl Dir {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!(
                "talaria-cli-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&p).unwrap();
            Dir(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn stub(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join("hermes");
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[tokio::test]
    async fn arguments_arrive_untouched_without_a_shell() {
        let dir = Dir::new();
        // Prints each argument on its own line, NUL-free, as received.
        let h = stub(
            dir.path(),
            r#"for a in "$@"; do printf '[%s]\n' "$a"; done"#,
        );
        let args = vec![
            "cron".to_owned(),
            "edit".into(),
            "--prompt=$(id); `id` \"q\" 'x'\nline two".into(),
        ];
        let out = run(&h, &args, Some(Duration::from_secs(5))).await.unwrap();
        assert_eq!(
            out,
            "[cron]\n[edit]\n[--prompt=$(id); `id` \"q\" 'x'\nline two]\n"
        );
    }

    #[tokio::test]
    async fn a_failure_reports_hermess_own_line_without_colours() {
        let dir = Dir::new();
        let h = stub(
            dir.path(),
            r#"printf '\033[31mFailed to update job: Job not found\033[0m\n'; exit 1"#,
        );
        let e = run(&h, &[], Some(Duration::from_secs(5)))
            .await
            .unwrap_err();
        assert_eq!(
            e,
            CliError::Failed("Failed to update job: Job not found".into())
        );
        let h = stub(dir.path(), "echo boom >&2; exit 2");
        let e = run(&h, &[], Some(Duration::from_secs(5)))
            .await
            .unwrap_err();
        assert_eq!(e, CliError::Failed("boom".into()));
    }

    #[tokio::test]
    async fn a_slow_command_times_out() {
        let dir = Dir::new();
        let h = stub(dir.path(), "sleep 5");
        let e = run(&h, &[], Some(Duration::from_millis(200)))
            .await
            .unwrap_err();
        assert_eq!(e, CliError::Timeout);
    }

    #[test]
    fn escapes_are_removed() {
        assert_eq!(strip_ansi("\x1b[1;32mok\x1b[0m done"), "ok done");
    }
}
