//! The control socket: `talaria open`, `send` and `sessions` ask the running app to act. Owner-only
//! (0600, peer uid checked), one JSON request line and one JSON reply line per connection. Unlike the
//! status socket it can submit prompts, so it is a separate file the app may later gate further.

use std::{io, os::unix::fs::MetadataExt, path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::{mpsc, oneshot},
};

use crate::server::bind_owner_only;

/// A prompt is at most this long (bytes); the request line a little more.
pub const MAX_TEXT: usize = 64 * 1024;
const MAX_LINE: usize = MAX_TEXT + 1024;
/// How long the app has to answer before the client is told it did not. Opening a session the app
/// has not resumed can take a few seconds on a slow gateway.
pub const APP_PATIENCE: Duration = Duration::from_secs(30);
/// How long a sign-in request that waits is held before it is told to ask again (ADR 0022). Short
/// enough for an MCP client's tool timeout; asking again joins the open request.
pub const SIGNIN_WAIT: Duration = Duration::from_secs(180);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    /// Bring the app forward, on this session when given.
    Open {
        #[serde(default)]
        session_id: Option<String>,
    },
    /// Submit `text`: in `session_id`, in a new session, or in the session on screen.
    Send {
        text: String,
        #[serde(default)]
        session_id: Option<String>,
        #[serde(default)]
        new: bool,
    },
    /// Bring the app forward on a screen (`Panel::slug`).
    Screen { screen: String },
    /// Recent sessions across profiles.
    Sessions,
    /// A Claude Code hook says what kind of work it is doing (ADR 0017): names only.
    AgentEvent(talaria_core::buddy::AgentEvent),
    /// The user's sign-in helpers: ids and labels only (ADR 0022).
    SigninHelpers,
    /// Ask the user to run a sign-in helper. Only the user starts it; with `wait` the answer comes
    /// once the run ends (or after `SIGNIN_WAIT`, saying to ask again).
    RequestSignin {
        helper: String,
        #[serde(default)]
        reason: Option<String>,
        /// The asking pane's `TALARIA_PANE`.
        #[serde(default)]
        terminal: Option<String>,
        #[serde(default)]
        wait: bool,
    },
    /// `talaria signin-run` says how a helper's run ended.
    SigninDone { helper: String, exit: i32 },
}

impl Request {
    /// Refuses requests the app should never see: empty or oversized prompts, odd session ids.
    pub fn validate(&self) -> Result<(), String> {
        let id_ok = |id: &Option<String>| {
            id.as_deref().is_none_or(|i| {
                !i.is_empty()
                    && i.len() <= 200
                    && i.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c))
            })
        };
        match self {
            Request::Open { session_id } if !id_ok(session_id) => Err("bad session id".into()),
            Request::Send {
                text,
                session_id,
                new,
            } => {
                if text.trim().is_empty() {
                    Err("nothing to send".into())
                } else if text.len() > MAX_TEXT {
                    Err(format!("the prompt is over {MAX_TEXT} bytes"))
                } else if !id_ok(session_id) {
                    Err("bad session id".into())
                } else if *new && session_id.is_some() {
                    Err("give --session or --new, not both".into())
                } else {
                    Ok(())
                }
            }
            Request::Screen { screen }
                if talaria_core::manage::Panel::from_slug(screen).is_none() =>
            {
                Err("no such screen".into())
            }
            Request::AgentEvent(e) => {
                let long = [&e.terminal, &e.session, &e.event]
                    .into_iter()
                    .chain(&e.tool)
                    .any(|s| s.len() > 200);
                if long {
                    Err("too long".into())
                } else {
                    Ok(())
                }
            }
            Request::RequestSignin {
                helper,
                reason,
                terminal,
                ..
            } => {
                use talaria_core::signin_helpers::{plain_id, reason_ok, MAX_REASON};
                if !plain_id(helper) {
                    Err("bad helper id".into())
                } else if reason.as_deref().is_some_and(|r| !reason_ok(r)) {
                    Err(format!(
                        "the reason must be one line of at most {MAX_REASON} characters"
                    ))
                } else if !id_ok(terminal) {
                    Err("bad terminal id".into())
                } else {
                    Ok(())
                }
            }
            Request::SigninDone { helper, .. }
                if !talaria_core::signin_helpers::plain_id(helper) =>
            {
                Err("bad helper id".into())
            }
            _ => Ok(()),
        }
    }

    /// How long the app may take to answer this request, when not the usual.
    fn patience(&self) -> Option<Duration> {
        matches!(self, Request::RequestSignin { wait: true, .. }).then_some(SIGNIN_WAIT)
    }
}

/// One request for the app, with where its answer goes.
pub struct Call {
    pub request: Request,
    pub reply: oneshot::Sender<Value>,
}

pub fn default_control_path() -> std::path::PathBuf {
    crate::default_socket_path().with_file_name("control.sock")
}

/// Serves the control socket until the task is dropped, handing each valid request to the app.
pub async fn serve_control(
    path: &Path,
    app: mpsc::UnboundedSender<Call>,
    patience: Duration,
) -> io::Result<()> {
    let (listener, me) = bind_owner_only(path, "control").await?;
    loop {
        let (stream, _) = listener.accept().await?;
        match stream.peer_cred() {
            Ok(c) if c.uid() == me => {}
            _ => continue,
        }
        let app = app.clone();
        tokio::spawn(async move {
            let _ = client(app, stream, patience).await;
        });
    }
}

async fn client(
    app: mpsc::UnboundedSender<Call>,
    stream: UnixStream,
    patience: Duration,
) -> io::Result<()> {
    let (r, mut w) = stream.into_split();
    let mut lines = BufReader::new(r.take(MAX_LINE as u64)).lines();
    let reply = match lines.next_line().await {
        Ok(Some(line)) => answer(&app, &line, patience).await,
        Ok(None) => return Ok(()),
        Err(_) => json!({ "ok": false, "error": "request too long or not text" }),
    };
    w.write_all(reply.to_string().as_bytes()).await?;
    w.write_all(b"\n").await?;
    w.shutdown().await
}

async fn answer(app: &mpsc::UnboundedSender<Call>, line: &str, patience: Duration) -> Value {
    let request: Request = match serde_json::from_str(line) {
        Ok(r) => r,
        Err(e) => return json!({ "ok": false, "error": format!("bad request: {e}") }),
    };
    if let Err(e) = request.validate() {
        return json!({ "ok": false, "error": e });
    }
    let long = request.patience();
    let (tx, rx) = oneshot::channel();
    if app.send(Call { request, reply: tx }).is_err() {
        return json!({ "ok": false, "error": "Talaria is shutting down" });
    }
    match tokio::time::timeout(long.unwrap_or(patience), rx).await {
        Ok(Ok(v)) => v,
        _ if long.is_some() => json!({ "ok": false, "waiting": true,
            "error": "The user has not run the sign-in yet; ask again to keep waiting." }),
        _ => json!({ "ok": false, "error": "Talaria did not answer in time" }),
    }
}

/// Sends one request and returns the reply. For the CLI and tests.
pub async fn request(path: &Path, req: &Request) -> Result<Value, String> {
    let mut s = UnixStream::connect(path).await.map_err(|e| {
        format!("Talaria is not running, or its control socket is unreachable ({e})")
    })?;
    // A socket not owned by this user is not ours, whoever made it.
    let owner = std::fs::metadata(path).map_err(|e| e.to_string())?.uid();
    // SAFETY: getuid has no preconditions and cannot fail.
    if owner != unsafe { libc_getuid() } {
        return Err("the control socket belongs to another user".into());
    }
    let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    line.push('\n');
    s.write_all(line.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut r = BufReader::new(s);
    let mut out = String::new();
    r.read_line(&mut out).await.map_err(|e| e.to_string())?;
    serde_json::from_str(&out).map_err(|_| "Talaria sent an unreadable answer".to_owned())
}

unsafe extern "C" {
    #[link_name = "getuid"]
    fn libc_getuid() -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_parse_and_validate() {
        let r: Request = serde_json::from_str(r#"{"op":"send","text":"hi","new":true}"#).unwrap();
        assert_eq!(
            r,
            Request::Send {
                text: "hi".into(),
                session_id: None,
                new: true
            }
        );
        assert!(r.validate().is_ok());
        let both = Request::Send {
            text: "hi".into(),
            session_id: Some("s1".into()),
            new: true,
        };
        assert!(both.validate().is_err());
        let blank = Request::Send {
            text: "  ".into(),
            session_id: None,
            new: false,
        };
        assert!(blank.validate().is_err());
        let odd = Request::Open {
            session_id: Some("../../etc".into()),
        };
        assert!(odd.validate().is_err());
        let r: Request = serde_json::from_str(r#"{"op":"sessions"}"#).unwrap();
        assert_eq!(r, Request::Sessions);
        assert!(serde_json::from_str::<Request>(r#"{"op":"shell","cmd":"rm"}"#).is_err());
        let r: Request =
            serde_json::from_str(r#"{"op":"request_signin","helper":"cloud","wait":true}"#)
                .unwrap();
        assert!(r.validate().is_ok());
        assert_eq!(r.patience(), Some(SIGNIN_WAIT));
        let bad = |helper: &str, reason: Option<&str>, terminal: Option<&str>| {
            Request::RequestSignin {
                helper: helper.into(),
                reason: reason.map(Into::into),
                terminal: terminal.map(Into::into),
                wait: false,
            }
            .validate()
            .is_err()
        };
        assert!(bad("../x", None, None));
        assert!(bad("cloud", Some("two\nlines"), None));
        assert!(bad("cloud", None, Some("a b")));
        assert!(!bad("cloud", Some("expired"), Some("19a-2f-3")));
        // A request with no program or arguments: the agent names an id and nothing else.
        assert!(serde_json::from_str::<Request>(
            r#"{"op":"request_signin","helper":"cloud","program":"/bin/sh"}"#
        )
        .is_ok_and(|r| matches!(r, Request::RequestSignin { .. })));
    }
}
