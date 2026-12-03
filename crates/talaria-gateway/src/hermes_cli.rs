//! Finds Hermes's own command line on this Mac, through the user's login shell (`command -v
//! hermes`, as the attacher finds it), for the REST ticket process (ADR 0014).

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
