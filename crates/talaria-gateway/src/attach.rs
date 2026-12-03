//! `hermes gateway attach --json`: one call yields the WebSocket URL, subprotocols and a single-use ticket.
//!
//! The ticket is a secret: memory only, never logged, never persisted. It appears twice in the attach
//! output (the `ticket` field and inside `protocols` as `hermes-gateway-ticket.<ticket>`), so redaction
//! covers both.

use std::{future::Future, process::Stdio, time::Duration};

use serde::Deserialize;
use tokio::process::Command;

const TICKET_PROTOCOL_PREFIX: &str = "hermes-gateway-ticket.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachMode {
    /// First attach; the gateway owner may be started.
    Start,
    /// Reconnect; re-attach to the running owner without starting a replacement.
    Recover,
}

#[derive(Debug, thiserror::Error)]
pub enum AttachError {
    /// The gateway refused. `message` is shown to the user verbatim, with Retry.
    #[error("{message}")]
    Refused {
        message: String,
        exit_code: Option<i32>,
    },
    /// This Mac's login shell cannot find `hermes` (only the local attacher says this; an SSH remote
    /// without Hermes is a `Refused`). The app offers to install it.
    #[error("Hermes Agent is not installed on this Mac, or is not on your PATH.")]
    NotInstalled,
    #[error("could not run hermes: {0}")]
    Spawn(String),
    #[error("hermes gateway attach timed out")]
    Timeout,
    /// The machine could not be reached (network, sleep, a dropped tunnel). Retried with backoff;
    /// `0` is shown while waiting.
    #[error("{0}")]
    Unreachable(String),
    #[error("unreadable attach output: {0}")]
    Unreadable(String),
}

#[derive(Deserialize)]
struct Raw {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    protocols: Vec<String>,
    #[serde(default)]
    ticket: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    protocol: Option<String>,
}

/// A successful attach. Debug output redacts the ticket; there is no Serialize impl on purpose.
#[derive(Clone)]
pub struct AttachInfo {
    url: String,
    protocol: String,
    protocols: Vec<String>,
    ticket: String,
}

impl std::fmt::Debug for AttachInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttachInfo")
            .field("url", &self.url)
            .field("protocol", &self.protocol)
            .field("protocols", &"<redacted>")
            .field("ticket", &"<redacted>")
            .finish()
    }
}

impl AttachInfo {
    /// Parses attach stdout. `exit_code` is the child's status: non-zero or a missing ticket is a refusal.
    pub fn parse(stdout: &str, exit_code: Option<i32>) -> Result<Self, AttachError> {
        let raw: Raw = serde_json::from_str(stdout.trim())
            .map_err(|e| AttachError::Unreadable(format!("not JSON ({e})")))?;
        match (raw.ticket, raw.url, exit_code) {
            (Some(ticket), Some(url), Some(0) | None) if !ticket.is_empty() => {
                if !raw
                    .protocols
                    .iter()
                    .any(|p| p.starts_with(TICKET_PROTOCOL_PREFIX))
                {
                    return Err(AttachError::Unreadable(
                        "no ticket subprotocol offered".into(),
                    ));
                }
                Ok(Self {
                    url,
                    protocol: raw.protocol.unwrap_or_default(),
                    protocols: raw.protocols,
                    ticket,
                })
            }
            (_, _, code) => Err(AttachError::Refused {
                message: raw
                    .message
                    .unwrap_or_else(|| "gateway refused the attach".into()),
                exit_code: code,
            }),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn protocol(&self) -> &str {
        &self.protocol
    }

    /// The same attach, dialed at another address (the local end of an SSH tunnel).
    pub(crate) fn with_url(&self, url: String) -> Self {
        Self {
            url,
            ..self.clone()
        }
    }

    pub(crate) fn protocols(&self) -> &[String] {
        &self.protocols
    }

    /// Removes the ticket (and the subprotocol carrying it) from `text`.
    pub fn redact(&self, text: &str) -> String {
        text.replace(&self.ticket, "<TICKET>")
    }
}

/// Produces a fresh `AttachInfo` per dial; tickets are single use.
pub trait Attacher: Send + Sync + 'static {
    fn attach(
        &self,
        mode: AttachMode,
    ) -> impl Future<Output = Result<AttachInfo, AttachError>> + Send;
}

/// Letters, digits, `.`, `_` and `-`: what Hermes allows in a profile name, and safe in a shell command.
pub fn is_plain_profile_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Runs `hermes gateway attach` through the user's login shell so a uv or package-manager install is found.
#[derive(Debug, Clone)]
pub struct LocalAttacher {
    pub hermes: String,
    pub shell: String,
    pub timeout: Duration,
    /// Extra environment for the attach command, e.g. a `HERMES_HOME` for an isolated test gateway.
    pub env: Vec<(String, String)>,
    /// A named profile (`hermes -p NAME ...`); `None` is the default profile.
    pub profile: Option<String>,
}

impl Default for LocalAttacher {
    fn default() -> Self {
        Self {
            hermes: "hermes".into(),
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into()),
            timeout: Duration::from_secs(30),
            env: Vec::new(),
            profile: None,
        }
    }
}

impl LocalAttacher {
    fn command_line(&self, mode: AttachMode) -> String {
        let flag = match mode {
            AttachMode::Start => "--start",
            AttachMode::Recover => "--recover",
        };
        // The name reaches a shell, so only a plain profile name is let through.
        let profile = self
            .profile
            .as_deref()
            .filter(|p| is_plain_profile_name(p))
            .map(|p| format!(" -p {p}"))
            .unwrap_or_default();
        format!(
            "{}{profile} gateway attach --json {flag} --timeout {}",
            self.hermes,
            self.timeout.as_secs()
        )
    }
}

impl Attacher for LocalAttacher {
    async fn attach(&self, mode: AttachMode) -> Result<AttachInfo, AttachError> {
        // Never fall back to the default profile: that would be the wrong gateway.
        if self
            .profile
            .as_deref()
            .is_some_and(|p| !is_plain_profile_name(p))
        {
            return Err(AttachError::Refused {
                message: "That profile name is not valid.".into(),
                exit_code: None,
            });
        }
        match self.run(mode).await {
            // A fresh install puts `hermes` in ~/.local/bin, which a login shell started before the
            // installer edited the shell's startup files may not have on its PATH yet.
            Err(AttachError::NotInstalled) if self.hermes == "hermes" => match installed_launcher()
            {
                Some(path) => {
                    let mut me = self.clone();
                    me.hermes = path;
                    me.run(mode).await
                }
                None => Err(AttachError::NotInstalled),
            },
            other => other,
        }
    }
}

/// `~/.local/bin/hermes`, where Hermes's installer puts its launcher, quoted for the shell, when it is
/// there and executable.
fn installed_launcher() -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let home = std::env::var("HOME").ok()?;
    let path = std::path::Path::new(&home).join(".local/bin/hermes");
    let meta = std::fs::metadata(&path).ok()?;
    let path = path.to_str()?;
    (meta.is_file() && meta.permissions().mode() & 0o111 != 0 && !path.contains('\''))
        .then(|| format!("'{path}'"))
}

impl LocalAttacher {
    async fn run(&self, mode: AttachMode) -> Result<AttachInfo, AttachError> {
        let child = Command::new(&self.shell)
            .args(["-l", "-c", &self.command_line(mode)])
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output();
        let out = tokio::time::timeout(self.timeout + Duration::from_secs(5), child)
            .await
            .map_err(|_| AttachError::Timeout)?
            .map_err(|e| AttachError::Spawn(e.to_string()))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        // The login shell says "command not found" with status 127 and prints nothing on stdout.
        if out.status.code() == Some(127) && stdout.trim().is_empty() {
            return Err(AttachError::NotInstalled);
        }
        AttachInfo::parse(&stdout, out.status.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = r#"{"url":"ws://127.0.0.1:1/api/ws","protocol":"hermes-gateway-v1",
        "protocols":["hermes-gateway-v1","hermes-gateway-ticket.SECRET123"],"ticket":"SECRET123","state":"ready"}"#;

    #[test]
    fn parses_success_and_redacts_ticket_everywhere() {
        let info = AttachInfo::parse(OK, Some(0)).unwrap();
        let dbg = format!("{info:?}");
        assert!(!dbg.contains("SECRET123"), "{dbg}");
        assert_eq!(
            info.redact("dial failed for hermes-gateway-ticket.SECRET123"),
            "dial failed for hermes-gateway-ticket.<TICKET>"
        );
        assert_eq!(info.url(), "ws://127.0.0.1:1/api/ws");
    }

    #[test]
    fn refusal_keeps_message_verbatim() {
        let out =
            r#"{"state":"inaccessible","message":"gateway inaccessible: run hermes pm repair"}"#;
        match AttachInfo::parse(out, Some(3)) {
            Err(AttachError::Refused { message, exit_code }) => {
                assert_eq!(message, "gateway inaccessible: run hermes pm repair");
                assert_eq!(exit_code, Some(3));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn nonzero_exit_is_a_refusal_even_with_a_ticket() {
        assert!(matches!(
            AttachInfo::parse(OK, Some(2)),
            Err(AttachError::Refused { .. })
        ));
    }

    #[test]
    fn rejects_attach_without_a_ticket_subprotocol() {
        let out = r#"{"url":"ws://x","protocols":["hermes-gateway-v1"],"ticket":"T"}"#;
        assert!(matches!(
            AttachInfo::parse(out, Some(0)),
            Err(AttachError::Unreadable(_))
        ));
    }

    #[tokio::test]
    async fn a_mac_without_hermes_says_not_installed_and_not_a_refusal() {
        let a = LocalAttacher {
            hermes: "talaria-test-no-such-hermes".into(),
            shell: "/bin/sh".into(),
            timeout: Duration::from_secs(5),
            ..Default::default()
        };
        assert!(matches!(
            a.attach(AttachMode::Start).await,
            Err(AttachError::NotInstalled)
        ));
    }

    #[test]
    fn command_line_uses_recover_on_reconnect() {
        let a = LocalAttacher::default();
        assert!(a.command_line(AttachMode::Start).contains("--start"));
        assert!(a.command_line(AttachMode::Recover).contains("--recover"));
        assert!(!a.command_line(AttachMode::Recover).contains("--start"));
    }

    #[test]
    fn a_profile_selects_its_gateway_and_only_a_plain_name_reaches_the_shell() {
        let mut a = LocalAttacher::default();
        assert!(!a.command_line(AttachMode::Start).contains(" -p "));
        a.profile = Some("work".into());
        assert!(a
            .command_line(AttachMode::Start)
            .starts_with("hermes -p work gateway attach"));
        for bad in ["a b", "x;rm -rf /", "$(id)", "-p", "", "a\nb"] {
            a.profile = Some(bad.into());
            assert!(
                !a.command_line(AttachMode::Start).contains(" -p "),
                "{bad:?}"
            );
        }
    }
}
