//! Hermes's dashboard REST API, on the same loopback listener as the gateway WebSocket (ADR 0014).
//!
//! Every request carries a single-use `native-http` ticket in `x-hermes-gateway-ticket`, minted by
//! `hermes [-p <profile>] gateway tickets --serve`: one long-lived process per profile that answers
//! one JSON line per request (Hermes's own route for native clients; a browser `Origin` would
//! disqualify the request, so none is sent). Tickets are credentials: memory only, never logged,
//! never in a `Debug`. Requests go only to a loopback origin. Response bodies are the user's data:
//! never logged.
//!
//! Rule: conversations stay on the WebSocket (generation-fenced, replayed); management screens
//! and dashboards use REST.

use std::{path::PathBuf, process::Stdio, sync::Arc, time::Duration};

use http_body_util::{BodyExt, Full, Limited};
use hyper::{body::Bytes, Request};
use hyper_util::rt::TokioIo;
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
};

/// The largest response body read (the biggest real answers, session lists, are far smaller).
const MAX_BODY: usize = 16 * 1024 * 1024;
const TICKET_TIMEOUT: Duration = Duration::from_secs(20);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestError {
    /// No `hermes` here, or the ticket process would not start or answer.
    Tickets(String),
    /// The gateway is not connected, or its origin is not loopback.
    NoOrigin,
    Transport(String),
    Timeout,
    /// The server's status and its `detail` (or a short reason).
    Status(u16, String),
    Parse(String),
}

impl std::fmt::Display for RestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RestError::Tickets(e) => write!(f, "Could not get a ticket from Hermes: {e}"),
            RestError::NoOrigin => f.write_str("Not connected to Hermes."),
            RestError::Transport(e) => write!(f, "Could not reach Hermes: {e}"),
            RestError::Timeout => f.write_str("Hermes did not answer in time."),
            RestError::Status(code, d) if d.is_empty() => write!(f, "Hermes answered {code}."),
            RestError::Status(_, d) => f.write_str(d),
            RestError::Parse(e) => write!(f, "Hermes's answer was not understood: {e}"),
        }
    }
}

/// A single-use ticket. Never shown.
struct Ticket(String);

impl std::fmt::Debug for Ticket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ticket(<redacted>)")
    }
}

struct Minter {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

/// How the ticket process is started.
#[derive(Debug, Clone)]
enum Launch {
    /// `hermes [-p profile] gateway tickets --serve` on this Mac; `hermes` found the usual way
    /// unless given (tests).
    Local {
        profile: Option<String>,
        hermes: Option<PathBuf>,
    },
    /// A ready command (ssh to a remote, `SshAttacher::tickets_command`).
    Command { program: PathBuf, args: Vec<String> },
}

/// Mints tickets for one profile, starting `hermes gateway tickets --serve` on first use and again
/// after it ends.
pub struct Tickets {
    launch: Launch,
    minter: Mutex<Option<Minter>>,
}

impl std::fmt::Debug for Tickets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tickets").finish_non_exhaustive()
    }
}

impl Tickets {
    /// `profile` must be a plain name (checked here: it reaches Hermes's command line).
    pub fn local(profile: Option<String>) -> Option<Self> {
        if profile
            .as_deref()
            .is_some_and(|p| !crate::attach::is_plain_profile_name(p))
        {
            return None;
        }
        Some(Self::new(Launch::Local {
            profile,
            hermes: None,
        }))
    }

    /// For tests: a given program in place of `hermes`.
    pub fn with_program(profile: Option<String>, hermes: PathBuf) -> Self {
        Self::new(Launch::Local {
            profile,
            hermes: Some(hermes),
        })
    }

    /// A ready command that serves tickets (a remote over ssh).
    pub fn command(program: PathBuf, args: Vec<String>) -> Self {
        Self::new(Launch::Command { program, args })
    }

    fn new(launch: Launch) -> Self {
        Self {
            launch,
            minter: Mutex::new(None),
        }
    }

    async fn start(&self) -> Result<Minter, RestError> {
        let mut cmd = match &self.launch {
            Launch::Local { profile, hermes } => {
                let hermes = match hermes {
                    Some(h) => h.clone(),
                    None => crate::hermes_cli::locate().await.ok_or_else(|| {
                        RestError::Tickets("Hermes was not found on this Mac.".into())
                    })?,
                };
                let mut cmd = Command::new(hermes);
                if let Some(p) = profile {
                    cmd.args(["-p", p]);
                }
                cmd.args(["gateway", "tickets", "--serve"]);
                cmd
            }
            Launch::Command { program, args } => {
                let mut cmd = Command::new(program);
                cmd.args(args);
                cmd
            }
        };
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env("NO_COLOR", "1")
            .process_group(0)
            .kill_on_drop(true);
        let mut child = cmd.spawn().map_err(|e| RestError::Tickets(e.to_string()))?;
        let stdin = child.stdin.take().expect("piped");
        let mut stdout = BufReader::new(child.stdout.take().expect("piped"));
        // The hello line: the protocol and the gateway it mints for. A remote login shell may print
        // a banner first: skip lines that are not JSON, a bounded number (never logged).
        let hello = tokio::time::timeout(TICKET_TIMEOUT, async {
            for _ in 0..64 {
                let mut line = String::new();
                let n = stdout
                    .read_line(&mut line)
                    .await
                    .map_err(|e| RestError::Tickets(e.to_string()))?;
                if n == 0 {
                    break;
                }
                if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                    if v.get("type").and_then(Value::as_str) == Some("hello") {
                        return Ok(v);
                    }
                }
            }
            Err(RestError::Tickets("no gateway serves this profile".into()))
        })
        .await
        .map_err(|_| RestError::Timeout)??;
        if hello.get("protocol").and_then(Value::as_u64) != Some(1) {
            return Err(RestError::Tickets("unsupported ticket protocol".into()));
        }
        Ok(Minter {
            _child: child,
            stdin,
            stdout,
            next: 1,
        })
    }

    /// Ends the ticket process; the next ticket starts a fresh one.
    async fn reset(&self) {
        *self.minter.lock().await = None;
    }

    async fn ticket(&self) -> Result<Ticket, RestError> {
        let mut slot = self.minter.lock().await;
        // One retry with a fresh process: the last one may have ended with its gateway.
        for attempt in 0..2 {
            if slot.is_none() {
                *slot = Some(self.start().await?);
            }
            let m = slot.as_mut().expect("just set");
            let id = m.next;
            m.next += 1;
            match ask(m, id).await {
                Ok(t) => return Ok(t),
                Err(e) if attempt == 0 => {
                    tracing::debug!("ticket process restarted: {e}");
                    *slot = None;
                }
                Err(e) => {
                    *slot = None;
                    return Err(e);
                }
            }
        }
        unreachable!()
    }
}

async fn ask(m: &mut Minter, id: u64) -> Result<Ticket, RestError> {
    let line = format!("{{\"id\":{id},\"purpose\":\"native-http\"}}\n");
    m.stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|e| RestError::Tickets(e.to_string()))?;
    m.stdin
        .flush()
        .await
        .map_err(|e| RestError::Tickets(e.to_string()))?;
    let mut reply = String::new();
    let n = tokio::time::timeout(TICKET_TIMEOUT, m.stdout.read_line(&mut reply))
        .await
        .map_err(|_| RestError::Timeout)?
        .map_err(|e| RestError::Tickets(e.to_string()))?;
    if n == 0 {
        return Err(RestError::Tickets("the ticket process ended".into()));
    }
    let v: Value = serde_json::from_str(reply.trim())
        .map_err(|_| RestError::Tickets("unreadable reply".into()))?;
    match (
        v.get("ok").and_then(Value::as_bool),
        v.get("ticket").and_then(Value::as_str),
    ) {
        (Some(true), Some(t)) if !t.is_empty() => Ok(Ticket(t.to_owned())),
        _ => Err(RestError::Tickets(
            v.get("error")
                .and_then(Value::as_str)
                .unwrap_or("refused")
                .to_owned(),
        )),
    }
}

/// Every REST route Talaria uses, with its method, as Hermes's route list names it. A Hermes
/// update that drops or renames one is caught by `missing_routes`: against the saved list in a unit
/// test, against a running Hermes in the live test. Add a route here before using it.
pub const ROUTES: &[(&str, &str)] = &[
    ("get", "/api/status"),
    ("get", "/api/cron/jobs"),
    ("post", "/api/cron/jobs"),
    ("put", "/api/cron/jobs/{job_id}"),
    ("delete", "/api/cron/jobs/{job_id}"),
    ("get", "/api/cron/jobs/{job_id}/runs"),
    ("post", "/api/cron/jobs/{job_id}/pause"),
    ("post", "/api/cron/jobs/{job_id}/resume"),
    ("post", "/api/cron/jobs/{job_id}/trigger"),
    ("post", "/api/cron/jobs/{job_id}/cancel"),
    ("get", "/api/providers/oauth"),
    ("post", "/api/providers/oauth/{provider_id}/start"),
    (
        "get",
        "/api/providers/oauth/{provider_id}/poll/{session_id}",
    ),
    ("delete", "/api/providers/oauth/sessions/{session_id}"),
    ("get", "/api/providers/custom-endpoints"),
    ("post", "/api/providers/custom-endpoints"),
    ("post", "/api/providers/custom-endpoints/validate"),
    ("delete", "/api/providers/custom-endpoints/{endpoint_id}"),
    (
        "post",
        "/api/providers/custom-endpoints/{endpoint_id}/activate",
    ),
    ("get", "/api/mcp/catalog"),
    ("post", "/api/mcp/catalog/install"),
    ("post", "/api/mcp/servers"),
    ("get", "/api/sessions/search"),
    ("get", "/api/analytics/usage"),
    ("get", "/api/analytics/models"),
    ("get", "/api/sessions/{session_id}"),
    ("post", "/api/model/set"),
    ("post", "/api/dashboard/agent-plugins/install"),
    ("post", "/api/dashboard/agent-plugins/{name}/update"),
];

/// A value for a URL query: every byte outside the unreserved set percent-encoded (so typed text
/// can never add a parameter, such as a second `profile=`).
pub fn query_value(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The `ROUTES` an OpenAPI document (Hermes's `/openapi.json`) does not offer, as `METHOD path`.
pub fn missing_routes(openapi: &Value) -> Vec<String> {
    ROUTES
        .iter()
        .filter(|(m, p)| openapi["paths"][*p].get(*m).is_none())
        .map(|(m, p)| format!("{} {p}", m.to_uppercase()))
        .collect()
}

/// The words of an error's `detail`: a string as is; FastAPI's validation list by its `msg`s only,
/// since its `input` fields echo what was sent (a task's prompt, say).
fn detail_text(d: &Value) -> String {
    match d {
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .filter_map(|i| i.get("msg").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("; "),
        _ => String::new(),
    }
}

/// `host:port` of the gateway listener named by its WebSocket URL, when it is loopback.
pub fn loopback_authority(ws_url: &str) -> Option<String> {
    let rest = ws_url
        .strip_prefix("ws://")
        .or_else(|| ws_url.strip_prefix("http://"))?;
    let authority = rest.split('/').next()?;
    let host = match authority.rsplit_once(':') {
        Some((h, port)) if port.parse::<u16>().is_ok() => h,
        _ => return None,
    };
    matches!(host, "127.0.0.1" | "localhost" | "[::1]").then(|| authority.to_owned())
}

/// A REST client for one connected gateway.
#[derive(Clone, Debug)]
pub struct Rest {
    authority: String,
    /// The profile every request names (`profile=`): a ticket is good for its own profile only,
    /// and a request naming none or another gets `profile_scope_mismatch`.
    profile: String,
    tickets: Arc<Tickets>,
}

impl Rest {
    /// `ws_url` is the gateway WebSocket Talaria dialed (only a loopback one is accepted);
    /// `profile` is Hermes's profile name (`default` for the default profile), plain.
    pub fn new(ws_url: &str, profile: &str, tickets: Arc<Tickets>) -> Result<Self, RestError> {
        let authority = loopback_authority(ws_url).ok_or(RestError::NoOrigin)?;
        if !crate::attach::is_plain_profile_name(profile) {
            return Err(RestError::Transport("not a plain profile name".into()));
        }
        Ok(Self {
            authority,
            profile: profile.to_owned(),
            tickets,
        })
    }

    /// Hermes's route list (`/openapi.json`), to check `ROUTES` against.
    pub async fn route_list(&self) -> Result<Value, RestError> {
        let ticket = self.tickets.ticket().await?;
        tokio::time::timeout(
            REQUEST_TIMEOUT,
            self.request("GET", "/openapi.json", None, ticket),
        )
        .await
        .map_err(|_| RestError::Timeout)?
    }

    pub async fn get(&self, path: &str) -> Result<Value, RestError> {
        self.send("GET", path, None).await
    }

    /// One request. `path` starts with `/api/`; `body` is sent as JSON.
    pub async fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, RestError> {
        self.send_within(method, path, body, REQUEST_TIMEOUT).await
    }

    /// `send` with its own time limit: some routes answer only when their work is done (a
    /// scheduled task's `trigger` holds the request for the whole run).
    pub async fn send_within(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        limit: Duration,
    ) -> Result<Value, RestError> {
        if !path.starts_with("/api/") || path.contains("profile=") {
            return Err(RestError::Transport("not an API path".into()));
        }
        let sep = if path.contains('?') { '&' } else { '?' };
        let path = format!("{path}{sep}profile={}", self.profile);
        for attempt in 0..2 {
            let ticket = self.tickets.ticket().await?;
            let r = tokio::time::timeout(limit, self.request(method, &path, body, ticket))
                .await
                .map_err(|_| RestError::Timeout)?;
            // A ticket process can outlive its gateway: a 401 means nothing ran, so one retry
            // with a fresh process is safe for any method.
            if attempt == 0 && matches!(r, Err(RestError::Status(401, _))) {
                self.tickets.reset().await;
                continue;
            }
            return r;
        }
        unreachable!()
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        ticket: Ticket,
    ) -> Result<Value, RestError> {
        let stream = TcpStream::connect(&self.authority)
            .await
            .map_err(|e| RestError::Transport(e.to_string()))?;
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|e| RestError::Transport(e.to_string()))?;
        tokio::spawn(async move {
            let _ = conn.await;
        });
        let bytes = match body {
            Some(b) => {
                Bytes::from(serde_json::to_vec(b).map_err(|e| RestError::Parse(e.to_string()))?)
            }
            None => Bytes::new(),
        };
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", &self.authority)
            .header("accept", "application/json")
            .header("x-hermes-gateway-ticket", ticket.0.as_str());
        if body.is_some() {
            req = req.header("content-type", "application/json");
        }
        let req = req
            .body(Full::new(bytes))
            .map_err(|e| RestError::Transport(e.to_string()))?;
        drop(ticket);
        let resp = sender
            .send_request(req)
            .await
            .map_err(|e| RestError::Transport(e.to_string()))?;
        let status = resp.status().as_u16();
        let body = Limited::new(resp.into_body(), MAX_BODY)
            .collect()
            .await
            .map_err(|e| RestError::Transport(e.to_string()))?
            .to_bytes();
        let value: Option<Value> = serde_json::from_slice(&body).ok();
        if !(200..300).contains(&status) {
            let detail = value
                .as_ref()
                .and_then(|v| v.get("detail"))
                .map(detail_text)
                .unwrap_or_default();
            return Err(RestError::Status(status, detail));
        }
        match value {
            Some(v) => Ok(v),
            None if body.is_empty() => Ok(Value::Null),
            None => Err(RestError::Parse("not JSON".into())),
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn query_values_cannot_add_parameters() {
        assert_eq!(query_value("a b&profile=x"), "a%20b%26profile%3Dx");
        assert_eq!(query_value("café"), "caf%C3%A9");
    }
    use super::*;

    #[test]
    fn only_a_loopback_listener_is_used() {
        assert_eq!(
            loopback_authority("ws://127.0.0.1:56963/api/ws").as_deref(),
            Some("127.0.0.1:56963")
        );
        assert_eq!(
            loopback_authority("ws://localhost:9119/api/ws").as_deref(),
            Some("localhost:9119")
        );
        assert_eq!(loopback_authority("ws://lab.example.com:9119/api/ws"), None);
        assert_eq!(loopback_authority("ws://10.0.0.2:9119/api/ws"), None);
        assert_eq!(loopback_authority("ws://127.0.0.1/api/ws"), None);
        assert_eq!(loopback_authority("wss://127.0.0.1:1/api/ws"), None);
    }

    #[test]
    fn validation_errors_never_echo_the_input() {
        let d =
            serde_json::json!([{"loc":["body","prompt"],"msg":"Field required","input":"secret"}]);
        assert_eq!(detail_text(&d), "Field required");
        assert_eq!(
            detail_text(&serde_json::json!("Job not found")),
            "Job not found"
        );
    }

    /// The routes Talaria uses are in the saved contract for the Hermes it targets.
    #[test]
    fn every_route_used_is_in_the_saved_contract() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../contracts/hermes-v0.23.5/dashboard-openapi.json"
        );
        let doc: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(missing_routes(&doc), Vec::<String>::new());
        assert_eq!(
            missing_routes(&serde_json::json!({"paths": {}})).len(),
            ROUTES.len()
        );
    }

    #[test]
    fn a_ticket_never_shows() {
        assert_eq!(
            format!("{:?}", Ticket("SECRET".into())),
            "Ticket(<redacted>)"
        );
    }

    /// A stub ticket process and a stub HTTP server: the ticket rides in the header, once each.
    #[tokio::test]
    async fn each_request_carries_a_fresh_ticket() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("talaria-rest-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tmp = dir.join(".hermes");
        let stub = dir.join("hermes");
        std::fs::write(
            &tmp,
            "#!/bin/sh\necho 'Welcome to lab'\necho '{\"protocol\":1,\"type\":\"hello\",\"endpoint\":{}}'\nn=0\nwhile read line; do n=$((n+1)); echo \"{\\\"id\\\":$n,\\\"ok\\\":true,\\\"ticket\\\":\\\"T$n\\\",\\\"expires_in\\\":30}\"; done\n",
        )
        .unwrap();
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).unwrap();
        // Renamed into place so no test forking meanwhile holds it open for writing.
        std::fs::rename(&tmp, &stub).unwrap();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let mut seen = Vec::new();
            for _ in 0..2 {
                let (mut s, _) = listener.accept().await.unwrap();
                let mut buf = vec![0u8; 4096];
                let n = tokio::io::AsyncReadExt::read(&mut s, &mut buf)
                    .await
                    .unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_lowercase();
                let t = req
                    .lines()
                    .find_map(|l| l.strip_prefix("x-hermes-gateway-ticket: "))
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                assert!(!req.contains("\norigin:"), "no Origin header");
                assert!(
                    req.starts_with("get /api/status?profile=default "),
                    "every request names its profile"
                );
                seen.push(t);
                let body = "{\"ok\":1}";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                tokio::io::AsyncWriteExt::write_all(&mut s, resp.as_bytes())
                    .await
                    .unwrap();
            }
            seen
        });
        let rest = Rest::new(
            &format!("ws://127.0.0.1:{port}/api/ws"),
            "default",
            Arc::new(Tickets::with_program(None, stub)),
        )
        .unwrap();
        assert_eq!(rest.get("/api/status").await.unwrap()["ok"], 1);
        assert_eq!(rest.get("/api/status").await.unwrap()["ok"], 1);
        assert_eq!(server.await.unwrap(), vec!["t1", "t2"]);
        assert!(rest.get("/openapi.json").await.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
