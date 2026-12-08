//! Hosting MCP Apps from project tools (ADR 0021): the protocol and the rules, with no I/O.
//!
//! A project tool may name an MCP server (`"mcp": [argv…]`, run by its pinned program) and an app
//! (`"app": "ui://…"`). Talaria is a small MCP client of that server only: it initializes with the
//! UI extension (`io.modelcontextprotocol/ui`, version 2026-01-26), lists its tools, reads the app's
//! resource and shows the page in the locked-down web view. The page speaks JSON-RPC to Talaria over
//! `postMessage`; [`PageBridge`] decides what each message may do: call one of its own server's tools
//! whose visibility includes "app", read its own server's `ui://` resources, open an http(s) link.
//! Before the first call the user allows the app (once per server name and version), and a tool that
//! may destroy something is confirmed by Talaria every time. Calls are rate limited, and only the
//! tool's name and the time are recorded. Nothing here logs arguments, results or what a page sends.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;

use serde_json::{json, Map, Value};

/// The MCP version Talaria speaks to servers.
pub const MCP_PROTOCOL: &str = "2025-06-18";
/// The UI extension and the version of it Talaria implements (pinned: the spec is young).
pub const UI_EXTENSION: &str = "io.modelcontextprotocol/ui";
pub const APPS_PROTOCOL: &str = "2026-01-26";
/// The resource type of an app's page.
pub const UI_MIME: &str = "text/html;profile=mcp-app";

/// The most a page message may hold (what the web view passes on at all).
pub const MAX_MESSAGE: usize = 256 * 1024;
/// The most a server line may hold; longer answers are dropped.
pub const MAX_LINE: usize = 16 * 1024 * 1024;
/// Calls one page may make in a second, and how many may wait on the server at once.
pub const CALLS_PER_SECOND: usize = 10;
pub const IN_FLIGHT: usize = 4;
/// Links a page may open: at most this many a minute, and never two within `LINK_GAP_SECS`.
pub const LINKS_PER_MINUTE: usize = 3;
pub const LINK_GAP_SECS: f64 = 2.0;
/// The longest text a `ui/message` may put in a new session's message box (characters).
pub const MAX_DRAFT: usize = 16 * 1024;
/// How long a call may wait on the server.
pub const CALL_TIMEOUT_SECS: u64 = 30;
/// How long a server stays up after its page closed.
pub const IDLE_SECS: u64 = 300;
/// How often Talaria asks an opted-in tool for its project's state.
pub const SUMMARY_SECS: u64 = 60;
/// How long that call may take.
pub const SUMMARY_TIMEOUT_SECS: u64 = 10;
/// The fewest seconds between two banners about one tool.
pub const ALERT_GAP_SECS: f64 = 600.0;
/// How many calls the Activity list keeps per app.
pub const ACTIVITY_KEPT: usize = 200;

/// JSON-RPC error codes the page may see.
pub mod code {
    /// A method Talaria does not offer (`ui/update-model-context`, `ui/download-file`, …).
    pub const METHOD_NOT_FOUND: i64 = -32601;
    /// Bad parameters, or something the page may not ask for (a model-only tool, another server's
    /// resource, a link that is not http(s)).
    pub const INVALID_PARAMS: i64 = -32602;
    /// The server failed, stopped or did not answer in time.
    pub const SERVER: i64 = -32000;
    /// The user said no (to the app, or to a destructive call).
    pub const DECLINED: i64 = -32001;
    /// Too many calls, or Talaria is already asking the user about one.
    pub const BUSY: i64 = -32002;
    /// A call before `ui/initialize`.
    pub const NOT_INITIALIZED: i64 = -32003;
}

// ---------------------------------------------------------------------------------------------
// Talaria as an MCP client: lines to and from the server.

/// A request line (no newline).
pub fn request(id: u64, method: &str, params: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string()
}

/// A notification line (no newline).
pub fn notification(method: &str, params: Option<Value>) -> String {
    match params {
        Some(p) => json!({ "jsonrpc": "2.0", "method": method, "params": p }),
        None => json!({ "jsonrpc": "2.0", "method": method }),
    }
    .to_string()
}

/// `initialize`'s params: the UI extension advertised, as the spec asks.
pub fn initialize_params(version: &str) -> Value {
    json!({
        "protocolVersion": MCP_PROTOCOL,
        "capabilities": {
            "extensions": { UI_EXTENSION: { "mimeTypes": [UI_MIME] } }
        },
        "clientInfo": { "name": "Talaria", "version": version }
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

impl RpcError {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// A line from the server.
#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    Response {
        id: u64,
        result: Result<Value, RpcError>,
    },
    /// The server asks Talaria something (`ping`, sampling, …): answer with [`answer_server`].
    Request {
        id: Value,
        method: String,
    },
    Notification {
        method: String,
    },
    /// Not a JSON-RPC message (a login shell's greeting, a stray print): skipped.
    Noise,
}

/// Reads one line from the server.
pub fn parse_line(line: &str) -> Incoming {
    let line = line.trim();
    if !line.starts_with('{') || line.len() > MAX_LINE {
        return Incoming::Noise;
    }
    let Ok(Value::Object(m)) = serde_json::from_str::<Value>(line) else {
        return Incoming::Noise;
    };
    if m.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Incoming::Noise;
    }
    match (m.get("method").and_then(Value::as_str), m.get("id")) {
        (Some(method), Some(id)) if !id.is_null() => Incoming::Request {
            id: id.clone(),
            method: method.to_owned(),
        },
        (Some(method), _) => Incoming::Notification {
            method: method.to_owned(),
        },
        (None, Some(id)) => {
            let Some(id) = id.as_u64() else {
                return Incoming::Noise;
            };
            let result = match (m.get("result"), m.get("error")) {
                (_, Some(e)) => Err(RpcError::new(
                    e.get("code")
                        .and_then(Value::as_i64)
                        .unwrap_or(code::SERVER),
                    short(e.get("message").and_then(Value::as_str).unwrap_or("error")),
                )),
                (Some(r), None) => Ok(r.clone()),
                (None, None) => Ok(Value::Null),
            };
            Incoming::Response { id, result }
        }
        (None, None) => Incoming::Noise,
    }
}

/// The answer to a server's request: `ping` is answered, anything else is not offered.
pub fn answer_server(id: &Value, method: &str) -> String {
    if method == "ping" {
        json!({ "jsonrpc": "2.0", "id": id, "result": {} })
    } else {
        json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": code::METHOD_NOT_FOUND, "message": "not offered by Talaria" } })
    }
    .to_string()
}

fn short(t: &str) -> String {
    t.chars().filter(|c| !c.is_control()).take(200).collect()
}

/// Who the server says it is (`serverInfo`): what the user allows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

impl ServerInfo {
    /// The key the user's yes is saved under: name and version, so a new version asks again.
    pub fn approval_key(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }
}

/// Reads `initialize`'s result. Err when it is not one, or its protocol is not one Talaria knows.
pub fn server_info(result: &Value) -> Result<ServerInfo, String> {
    let info = result.get("serverInfo");
    let field = |k: &str| {
        info.and_then(|i| i.get(k))
            .and_then(Value::as_str)
            .map(short)
            .unwrap_or_default()
    };
    let name = field("name");
    if name.trim().is_empty() {
        return Err("The tool's server did not say who it is.".into());
    }
    let proto = result
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !proto.starts_with("20") {
        return Err("The tool's server speaks a version of MCP Talaria does not know.".into());
    }
    Ok(ServerInfo {
        name,
        version: field("version"),
    })
}

/// A tool of the server, as the page may use it.
#[derive(Debug, Clone, PartialEq)]
pub struct AppTool {
    pub name: String,
    pub title: Option<String>,
    /// Who may call it: "model" and/or "app" (both when the server does not say).
    pub visibility: Vec<String>,
    pub read_only: bool,
    /// Confirmed by Talaria before every call. MCP's default for `destructiveHint` is true for a
    /// tool that is not read-only, so only an explicit false spares it.
    pub destructive: bool,
    pub resource_uri: Option<String>,
    /// The tool as listed (for `hostContext.toolInfo`).
    pub raw: Value,
}

impl AppTool {
    pub fn for_app(&self) -> bool {
        self.visibility.iter().any(|v| v == "app")
    }

    /// The name shown to the user: its title, else its name.
    pub fn label(&self) -> &str {
        self.title
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&self.name)
    }
}

/// Reads a `tools/list` result.
pub fn parse_tools(result: &Value) -> Vec<AppTool> {
    let Some(list) = result.get("tools").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|t| {
            let name = t.get("name")?.as_str()?.to_owned();
            if name.is_empty() || name.len() > 128 {
                return None;
            }
            let ui = t.get("_meta").and_then(|m| m.get("ui"));
            let visibility = match ui
                .and_then(|u| u.get("visibility"))
                .and_then(Value::as_array)
            {
                Some(v) => v
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|s| matches!(*s, "model" | "app"))
                    .map(str::to_owned)
                    .collect(),
                None => vec!["model".into(), "app".into()],
            };
            let ann = t.get("annotations");
            let hint = |k: &str| ann.and_then(|a| a.get(k)).and_then(Value::as_bool);
            let read_only = hint("readOnlyHint") == Some(true);
            let destructive = !read_only && hint("destructiveHint") != Some(false);
            let title = t
                .get("title")
                .or_else(|| ann.and_then(|a| a.get("title")))
                .and_then(Value::as_str)
                .map(short);
            let resource_uri = ui
                .and_then(|u| u.get("resourceUri"))
                .and_then(Value::as_str)
                .filter(|u| u.starts_with("ui://"))
                .map(str::to_owned);
            Some(AppTool {
                name,
                title,
                visibility,
                read_only,
                destructive,
                resource_uri,
                raw: t.clone(),
            })
        })
        .collect()
}

/// An app's page as read from its resource.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub html: String,
    pub prefers_border: bool,
}

/// Reads a `resources/read` result for `uri`: its HTML, which must be the app type. What the page
/// declares for network and permissions is ignored: no app reaches the network (see [`CSP`]).
pub fn parse_resource(result: &Value, uri: &str) -> Result<Page, String> {
    let contents = result
        .get("contents")
        .and_then(Value::as_array)
        .ok_or("The dashboard's page could not be read.")?;
    let c = contents
        .iter()
        .find(|c| c.get("uri").and_then(Value::as_str) == Some(uri))
        .or(contents.first())
        .ok_or("The dashboard's page is empty.")?;
    let mime = c.get("mimeType").and_then(Value::as_str).unwrap_or("");
    if !mime.replace(' ', "").eq_ignore_ascii_case(UI_MIME) {
        return Err("The tool's server did not answer with an MCP App page.".into());
    }
    let html = c
        .get("text")
        .and_then(Value::as_str)
        .ok_or("The dashboard's page has no text.")?
        .to_owned();
    let prefers_border = c
        .get("_meta")
        .and_then(|m| m.get("ui"))
        .and_then(|u| u.get("prefersBorder"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(Page {
        html,
        prefers_border,
    })
}

/// The policy every app page gets, whatever it declares: inline script and style, images from data
/// URLs, and nothing else: no network, frames, forms, workers or base changes.
pub const CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
img-src data:; font-src data:; connect-src 'none'; frame-src 'none'; child-src 'none'; \
worker-src 'none'; object-src 'none'; form-action 'none'; base-uri 'none'; manifest-src 'none'";

/// The page to load: the policy first (after any doctype, so standards mode is kept).
pub fn prepare(html: &str) -> String {
    let at = crate::artifact_page::doctype_end(html);
    let meta = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">");
    let mut out = String::with_capacity(html.len() + meta.len());
    out.push_str(&html[..at]);
    out.push_str(&meta);
    out.push_str(&html[at..]);
    out
}

// ---------------------------------------------------------------------------------------------
// The page and Talaria.

/// What Talaria tells the page in `ui/initialize`'s answer.
#[derive(Debug, Clone)]
pub struct HostFacts {
    pub version: String,
    pub dark: bool,
    pub locale: String,
    pub time_zone: String,
    /// The tool that names this app's resource, as listed.
    pub tool: Option<Value>,
    /// Talaria's colours and fonts as MCP Apps style variables (`--color-background-primary`…),
    /// so a page can look like the window it is in.
    pub styles: Map<String, Value>,
}

/// `ui/initialize`'s result.
pub fn initialize_result(h: &HostFacts) -> Value {
    let mut ctx = json!({
        "theme": if h.dark { "dark" } else { "light" },
        "displayMode": "inline",
        "availableDisplayModes": ["inline"],
        "platform": "desktop",
        "locale": h.locale,
        "timeZone": h.time_zone,
        "userAgent": format!("Talaria/{}", h.version),
    });
    if let Some(t) = &h.tool {
        ctx["toolInfo"] = json!({ "tool": t });
    }
    if !h.styles.is_empty() {
        ctx["styles"] = json!({ "variables": h.styles });
    }
    json!({
        "protocolVersion": APPS_PROTOCOL,
        "hostInfo": { "name": "Talaria", "version": h.version },
        "hostCapabilities": { "serverTools": {}, "openLinks": {} },
        "hostContext": ctx,
    })
}

/// A JSON-RPC answer for the page.
pub fn reply(id: &Value, result: Result<Value, RpcError>) -> Value {
    match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err(e) => {
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": e.code, "message": e.message } })
        }
    }
}

/// Script that hands the page one message (as a `message` event from `window.parent`).
pub fn deliver_script(message: &Value) -> String {
    let json = crate::artifact_page::data_literal(&message.to_string());
    format!("window.__talariaMcp&&window.__talariaMcp({json});")
}

/// What a page message asks for, once [`PageBridge::decide`] has checked it.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Answer the page at once.
    Reply(Value),
    /// Answer `ui/initialize` (the host facts are the UI's to fill in).
    Initialize {
        id: Value,
    },
    /// The page is ready: send what was held back (and `ui/notifications/tool-input`).
    Initialized,
    /// Call the server's tool. `ask` says whether the user must answer first.
    Call {
        id: Value,
        tool: String,
        arguments: Map<String, Value>,
        ask: Ask,
    },
    /// Read one of the server's own `ui://` resources.
    Read {
        id: Value,
        uri: String,
    },
    /// Open an http(s) link with the user's browser.
    OpenLink {
        id: Value,
        url: String,
    },
    /// A `file://` link: open the file (only one inside the tool's root, checked by the UI with
    /// [`file_in_root`]) as a ⌘-click in a terminal would.
    OpenFile {
        id: Value,
        path: PathBuf,
    },
    /// `ui/message`: start a session in the project with `text` in its message box, unsent (the
    /// user reads it and sends it, or not).
    Message {
        id: Value,
        text: String,
    },
    /// The page asked to be closed.
    Teardown,
    Ignore,
}

/// Whether a call needs the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    No,
    /// The app is not allowed yet (its first call).
    Allow,
    /// A tool that may destroy something: confirmed every time.
    Confirm,
}

/// One page's conversation with Talaria: handshake, limits, and what is waiting.
#[derive(Debug, Default)]
pub struct PageBridge {
    /// `ui/initialize` answered.
    pub initialized: bool,
    /// `ui/notifications/initialized` arrived: Talaria may now send to the page.
    pub ready: bool,
    /// When the last calls went out (seconds), for the per-second limit.
    sent: VecDeque<f64>,
    /// Calls waiting on the server.
    pub in_flight: usize,
    /// A call waiting on the user's answer (it takes no server slot).
    pub asking: bool,
    /// The user said "Not now" to allowing the app: its calls are refused without asking again
    /// until the page loads anew or the user allows it from the header.
    pub declined: bool,
    /// When the page last opened links (seconds).
    links: VecDeque<f64>,
    /// When the page last asked for a session (seconds); limited like links.
    messages: VecDeque<f64>,
    /// Messages for the page held until it is ready.
    held: Vec<Value>,
    /// The theme and style variables the page was last told.
    pub look: Option<(bool, Map<String, Value>)>,
}

/// What [`PageBridge::decide`] needs to know.
pub struct Facts<'a> {
    pub tools: &'a [AppTool],
    /// The app's own resource.
    pub app_uri: &'a str,
    /// The user allowed this server version.
    pub allowed: bool,
    /// Now, in seconds.
    pub now: f64,
}

impl PageBridge {
    /// Reads and checks one page message.
    pub fn decide(&mut self, text: &str, f: &Facts) -> Outcome {
        let fail =
            |id: &Value, c: i64, m: &str| Outcome::Reply(reply(id, Err(RpcError::new(c, m))));
        if text.len() > MAX_MESSAGE {
            return Outcome::Ignore;
        }
        let Ok(Value::Object(msg)) = serde_json::from_str::<Value>(text) else {
            return Outcome::Ignore;
        };
        if msg.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Outcome::Ignore;
        }
        let id = msg
            .get("id")
            .cloned()
            .filter(|i| i.is_string() || i.is_number());
        let Some(method) = msg.get("method").and_then(Value::as_str) else {
            // The page's answer to Talaria's own request (teardown): nothing to do.
            return Outcome::Ignore;
        };
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            // A notification.
            return match method {
                "ui/notifications/initialized" if self.initialized => {
                    self.ready = true;
                    Outcome::Initialized
                }
                "ui/notifications/request-teardown" => Outcome::Teardown,
                _ => Outcome::Ignore,
            };
        };
        if method != "ui/initialize" && !self.initialized {
            return fail(&id, code::NOT_INITIALIZED, "send ui/initialize first");
        }
        match method {
            "ui/initialize" => {
                self.initialized = true;
                Outcome::Initialize { id }
            }
            "ping" => Outcome::Reply(reply(&id, Ok(json!({})))),
            "tools/call" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return fail(&id, code::INVALID_PARAMS, "tools/call needs a tool name");
                };
                let arguments = match params.get("arguments") {
                    None | Some(Value::Null) => Map::new(),
                    Some(Value::Object(a)) => a.clone(),
                    Some(_) => {
                        return fail(&id, code::INVALID_PARAMS, "arguments must be an object")
                    }
                };
                let Some(tool) = f.tools.iter().find(|t| t.name == name) else {
                    return fail(
                        &id,
                        code::INVALID_PARAMS,
                        "this app's server has no such tool",
                    );
                };
                if !tool.for_app() {
                    return fail(&id, code::INVALID_PARAMS, "this tool is not for apps");
                }
                let ask = if !f.allowed {
                    Ask::Allow
                } else if tool.destructive {
                    Ask::Confirm
                } else {
                    Ask::No
                };
                if ask == Ask::Allow && self.declined {
                    return fail(&id, code::DECLINED, "the user has not allowed this app");
                }
                if ask != Ask::No {
                    if self.asking {
                        return fail(&id, code::BUSY, "Talaria is already asking the user");
                    }
                    self.asking = true;
                } else if let Err(why) = self.take_slot(f.now) {
                    return fail(&id, code::BUSY, why);
                }
                Outcome::Call {
                    id,
                    tool: name.to_owned(),
                    arguments,
                    ask,
                }
            }
            "resources/read" => {
                let Some(uri) = params.get("uri").and_then(Value::as_str) else {
                    return fail(&id, code::INVALID_PARAMS, "resources/read needs a uri");
                };
                let ours = uri == f.app_uri
                    || f.tools
                        .iter()
                        .any(|t| t.resource_uri.as_deref() == Some(uri));
                if !uri.starts_with("ui://") || !ours {
                    return fail(
                        &id,
                        code::INVALID_PARAMS,
                        "only this app's own ui:// resources",
                    );
                }
                if !f.allowed {
                    return fail(&id, code::DECLINED, "the user has not allowed this app yet");
                }
                if let Err(why) = self.take_slot(f.now) {
                    return fail(&id, code::BUSY, why);
                }
                Outcome::Read {
                    id,
                    uri: uri.to_owned(),
                }
            }
            "ui/open-link" => {
                let url = params.get("url").and_then(Value::as_str).unwrap_or("");
                if !f.allowed {
                    return fail(&id, code::DECLINED, "the user has not allowed this app yet");
                }
                let file = file_link(url);
                if !link_ok(url) && file.is_none() {
                    return fail(
                        &id,
                        code::INVALID_PARAMS,
                        "only http and https links, and files in the project, open",
                    );
                }
                // An open holds no server slot; it has its own, tighter limit.
                if !take_open(&mut self.links, f.now) {
                    return fail(&id, code::BUSY, "too many links; try again in a moment");
                }
                match file {
                    Some(path) => Outcome::OpenFile { id, path },
                    None => Outcome::OpenLink {
                        id,
                        url: url.to_owned(),
                    },
                }
            }
            "ui/message" => {
                // Each one opens a session, so only an allowed app, and limited like links. The text
                // is only put in the message box: the user decides whether it is sent.
                if !f.allowed {
                    return fail(&id, code::DECLINED, "the user has not allowed this app yet");
                }
                let empty = Map::new();
                let text = match message_text(params.as_object().unwrap_or(&empty)) {
                    Ok(t) => t,
                    Err(why) => return fail(&id, code::INVALID_PARAMS, why),
                };
                if !take_open(&mut self.messages, f.now) {
                    return fail(&id, code::BUSY, "too many messages; try again in a moment");
                }
                Outcome::Message { id, text }
            }
            _ => fail(&id, code::METHOD_NOT_FOUND, "Talaria does not offer this"),
        }
    }

    /// A call may go to the server now: under the per-second and in-flight limits.
    fn take_slot(&mut self, now: f64) -> Result<(), &'static str> {
        while self.sent.front().is_some_and(|t| now - t >= 1.0) {
            self.sent.pop_front();
        }
        if self.in_flight >= IN_FLIGHT {
            return Err("too many calls are waiting on the server");
        }
        if self.sent.len() >= CALLS_PER_SECOND {
            return Err("too many calls; slow down");
        }
        self.sent.push_back(now);
        self.in_flight += 1;
        Ok(())
    }

    /// The user answered about a call: yes takes a server slot (or fails on the limits); no to
    /// allowing the app stops the page asking again.
    pub fn answered(&mut self, yes: bool, ask: Ask, now: f64) -> Result<(), &'static str> {
        self.asking = false;
        if !yes && ask == Ask::Allow {
            self.declined = true;
        }
        if yes {
            self.take_slot(now)
        } else {
            Ok(())
        }
    }

    /// The server answered (or failed) a call.
    pub fn finished(&mut self) {
        self.in_flight = self.in_flight.saturating_sub(1);
    }

    /// A message for the page: sent now when it is ready, else held until it is. Returns what to
    /// send now.
    pub fn to_page(&mut self, message: Value) -> Option<Value> {
        if self.ready {
            Some(message)
        } else {
            self.held.push(message);
            None
        }
    }

    /// What was held for the page, once it is ready.
    pub fn take_held(&mut self) -> Vec<Value> {
        if self.ready {
            std::mem::take(&mut self.held)
        } else {
            Vec::new()
        }
    }

    /// `ui/notifications/host-context-changed` when the theme or its colours (light or dark, the
    /// tint) changed since the page was told.
    pub fn theme(&mut self, dark: bool, styles: &Map<String, Value>) -> Option<Value> {
        let look = (dark, styles.clone());
        if self.look.as_ref() == Some(&look) || !self.initialized {
            return None;
        }
        let first = self.look.is_none();
        self.look = Some(look);
        if first {
            return None; // `ui/initialize` told it.
        }
        let mut params = json!({ "theme": if dark { "dark" } else { "light" } });
        if !styles.is_empty() {
            params["styles"] = json!({ "variables": styles });
        }
        self.to_page(json!({ "jsonrpc": "2.0",
            "method": "ui/notifications/host-context-changed", "params": params }))
    }
}

/// The answer to a request the page sent while its dashboard is off screen (a session took the
/// pane): refused, so the page's promise settles. None for anything that is not a request.
pub fn off_screen(text: &str) -> Option<Value> {
    if text.len() > MAX_MESSAGE {
        return None;
    }
    let v: Value = serde_json::from_str(text).ok()?;
    v.get("method")?.as_str()?;
    let id = v.get("id").filter(|i| i.is_string() || i.is_number())?;
    Some(reply(
        id,
        Err(RpcError::new(code::BUSY, "the dashboard is not on screen")),
    ))
}

/// One more opening (a link, a session) under `LINKS_PER_MINUTE` and `LINK_GAP_SECS`.
fn take_open(recent: &mut VecDeque<f64>, now: f64) -> bool {
    while recent.front().is_some_and(|t| now - t >= 60.0) {
        recent.pop_front();
    }
    if recent.back().is_some_and(|t| now - t < LINK_GAP_SECS) || recent.len() >= LINKS_PER_MINUTE {
        return false;
    }
    recent.push_back(now);
    true
}

/// The text of a `ui/message`: `role` "user" (or none) and text content, one block as the spec
/// shows or a list of blocks as some pages send; other kinds of block are refused. Control
/// characters other than newlines and tabs are dropped.
pub fn message_text(params: &Map<String, Value>) -> Result<String, &'static str> {
    if params
        .get("role")
        .is_some_and(|r| r.as_str() != Some("user"))
    {
        return Err("only user messages");
    }
    let blocks: Vec<&Value> = match params.get("content") {
        Some(Value::Array(a)) => a.iter().collect(),
        Some(b @ Value::Object(_)) => vec![b],
        _ => return Err("content must be text"),
    };
    let mut parts = Vec::new();
    for b in blocks {
        match (
            b.get("type").and_then(Value::as_str),
            b.get("text").and_then(Value::as_str),
        ) {
            (Some("text"), Some(t)) => parts.push(t),
            _ => return Err("only text content"),
        }
    }
    let text: String = parts
        .join("\n\n")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect();
    let text = text.trim().to_owned();
    if text.is_empty() {
        return Err("the message is empty");
    }
    if text.chars().count() > MAX_DRAFT {
        return Err("the message is too long");
    }
    Ok(text)
}

/// A dashboard's `file://` link as a path: on this Mac (no host, or localhost), absolute, percent
/// escapes decoded, query and fragment dropped (so a `#L12` is ignored: files open, not lines).
pub fn file_link(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let (host, _) = rest.split_once('/')?;
    if url.len() > 4096 || !(host.is_empty() || host.eq_ignore_ascii_case("localhost")) {
        return None;
    }
    let end = rest.find(['?', '#']).unwrap_or(rest.len());
    let path = talaria_rex::path_from_file_url(&format!("file://{}", &rest[..end]))?;
    (path.starts_with('/') && !path.chars().any(char::is_control)).then(|| PathBuf::from(path))
}

/// Where a dashboard's file link may lead: a file (not a folder) that exists inside the tool's
/// root, both resolved first, so `..` and symbolic links cannot leave the project.
pub fn file_in_root(path: &std::path::Path, root: &std::path::Path) -> Option<PathBuf> {
    let real = path.canonicalize().ok()?;
    let base = root.canonicalize().ok()?;
    (real.starts_with(&base) && real.is_file()).then_some(real)
}

/// An http(s) link with a host, no spaces or control characters, not too long.
pub fn link_ok(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    url.len() <= 2048
        && rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/'))
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// `ui/resource-teardown`, asked of the page before its view closes.
pub fn teardown_request(reason: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": "talaria-teardown", "method": "ui/resource-teardown",
            "params": { "reason": reason } })
}

/// `ui/notifications/tool-input`: a dashboard opened from the menu has no arguments.
pub fn tool_input() -> Value {
    json!({ "jsonrpc": "2.0", "method": "ui/notifications/tool-input", "params": { "arguments": {} } })
}

// ---------------------------------------------------------------------------------------------
// What the app knows.

/// One tool root's dashboard.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Starting,
    Ready(Box<Ready>),
    /// A plain message; Retry starts the server again. The menu's actions keep working.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ready {
    pub server: ServerInfo,
    pub tools: Vec<AppTool>,
    pub app_uri: String,
    /// The page to load (policy in), and its load number: a new number is a new page.
    pub page: std::sync::Arc<str>,
    pub generation: u64,
}

impl Ready {
    /// The page's content key: the root and the load number.
    pub fn key(&self, root: &std::path::Path) -> String {
        format!("{}#{}", root.display(), self.generation)
    }

    /// The tool that names the app's resource (for `toolInfo`).
    pub fn app_tool(&self) -> Option<&AppTool> {
        self.tools
            .iter()
            .find(|t| t.resource_uri.as_deref() == Some(self.app_uri.as_str()))
    }
}

/// The server's answer to a page's call, for the page that asked (by content key).
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub key: String,
    pub id: Value,
    pub result: Result<Value, RpcError>,
    /// The call held one of the page's server slots (a tool call or a read; not a link).
    pub slot: bool,
}

/// Calls recorded for Activity: the tool's name and when, never arguments or results. Calls of one
/// tool in a row (a page polling) are one entry with a count and the last time.
#[derive(Debug, Clone, PartialEq)]
pub struct Called {
    pub tool: String,
    pub at: f64,
    pub failed: bool,
    pub count: u32,
}

/// What the app knows of MCP Apps, shared by every profile on this Mac.
#[derive(Debug, Clone, Default)]
pub struct AppsView {
    /// Each opted-in tool root's state, while Talaria can ask for it (gone when it cannot: a
    /// stale "fine" is never shown).
    pub summaries: BTreeMap<PathBuf, Summary>,
    pub apps: BTreeMap<PathBuf, Status>,
    /// Answers waiting to go to their pages.
    pub answers: Vec<Answer>,
    /// Calls per root, newest last.
    pub activity: BTreeMap<PathBuf, VecDeque<Called>>,
}

impl AppsView {
    pub fn ready(&self, root: &std::path::Path) -> Option<&Ready> {
        match self.apps.get(root)? {
            Status::Ready(r) => Some(r),
            _ => None,
        }
    }

    /// The answers for one pane's pages (`pane_tag`); the others wait for their own panes.
    pub fn take_answers(&mut self, tag: &str) -> Vec<Answer> {
        let (mine, rest) = std::mem::take(&mut self.answers)
            .into_iter()
            .partition(|a| a.key.ends_with(tag));
        self.answers = rest;
        mine
    }

    pub fn record(&mut self, root: &std::path::Path, tool: &str, at: f64, failed: bool) {
        let list = self.activity.entry(root.to_path_buf()).or_default();
        if let Some(last) = list
            .back_mut()
            .filter(|c| c.tool == tool && c.failed == failed)
        {
            last.at = at;
            last.count = last.count.saturating_add(1);
            return;
        }
        list.push_back(Called {
            tool: tool.to_owned(),
            at,
            failed,
            count: 1,
        });
        while list.len() > ACTIVITY_KEPT {
            list.pop_front();
        }
    }
}

/// A project's state as its tool reports it (ADR 0021 amendment 2026-12-08), from the read-only
/// tool named by the config's `"summary"`: `structuredContent.state` is one of `ok`, `working`,
/// `attention`, `failed`. A closed set: the tool's words never reach the sidebar, a banner, the
/// menu, the status socket or the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Summary {
    Ok,
    Working,
    Attention,
    Failed,
}

impl Summary {
    /// A `tools/call` result's state; anything else (an error, another word) is no state.
    pub fn parse(result: &Value) -> Option<Summary> {
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            return None;
        }
        match result.get("structuredContent")?.get("state")?.as_str()? {
            "ok" => Some(Summary::Ok),
            "working" => Some(Summary::Working),
            "attention" => Some(Summary::Attention),
            "failed" => Some(Summary::Failed),
            _ => None,
        }
    }

    /// Worth a banner.
    pub fn bad(self) -> bool {
        matches!(self, Summary::Attention | Summary::Failed)
    }

    pub fn words(self) -> &'static str {
        match self {
            Summary::Ok => "fine",
            Summary::Working => "working",
            Summary::Attention => "needs attention",
            Summary::Failed => "failed",
        }
    }
}

/// Whether Talaria may call `name` by itself: the server lists it and marks it read-only.
pub fn summary_tool_ok(tools: &[AppTool], name: &str) -> bool {
    tools.iter().any(|t| t.name == name && t.read_only)
}

/// The servers the user allowed, saved per profile (`name@version`).
pub type Approvals = BTreeSet<String>;

/// A dashboard: its tool's root, the tool's name ("Dev environment"), and the project's name and id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub root: PathBuf,
    pub tool: String,
    pub project: String,
    pub project_id: String,
}

/// A dashboard the user opened this run (ADR 0021 amendment 2026-12-08): a row under its project
/// until closed, in the main window's pane or in a window of its own. One place per root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub shown: Shown,
    pub windowed: bool,
}

/// The dashboards opened this run, oldest first. Not saved: a new launch starts with none.
#[derive(Debug, Clone, Default)]
pub struct Dashboards {
    pub list: Vec<Opened>,
}

impl Dashboards {
    pub fn get(&self, root: &std::path::Path) -> Option<&Opened> {
        self.list.iter().find(|o| o.shown.root == root)
    }

    /// Lists a dashboard opened in the main window (one already listed keeps its place). True when
    /// it was not listed: its server may be counting down to an idle stop from an earlier close, so
    /// the caller tells it the page is back.
    pub fn open(&mut self, shown: Shown) -> bool {
        if self.get(&shown.root).is_some() {
            return false;
        }
        self.list.push(Opened {
            shown,
            windowed: false,
        });
        true
    }

    /// Moves a listed dashboard into its own window or back; false when it is not listed.
    pub fn set_windowed(&mut self, root: &std::path::Path, windowed: bool) -> bool {
        match self.list.iter_mut().find(|o| o.shown.root == root) {
            Some(o) => {
                o.windowed = windowed;
                true
            }
            None => false,
        }
    }

    pub fn close(&mut self, root: &std::path::Path) -> Option<Opened> {
        let i = self.list.iter().position(|o| o.shown.root == root)?;
        Some(self.list.remove(i))
    }

    /// The project's dashboards, as its rows show them.
    pub fn of_project<'a>(&'a self, project_id: &'a str) -> impl Iterator<Item = &'a Opened> + 'a {
        self.list
            .iter()
            .filter(move |o| o.shown.project_id == project_id)
    }
}

/// The key a page loaded in one pane goes by: the server's page (`Ready::key`) and the pane, so a
/// late answer meant for a page that moved to another pane (or window) never reaches the new one.
pub fn page_key(ready_key: &str, pane: u64) -> String {
    format!("{ready_key}{}", pane_tag(pane))
}

/// What every key of one pane ends with.
pub fn pane_tag(pane: u64) -> String {
    format!(".p{pane}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn tools() -> Vec<AppTool> {
        parse_tools(&json!({ "tools": [
            { "name": "overview", "annotations": { "readOnlyHint": true },
              "_meta": { "ui": { "resourceUri": "ui://kiln/dashboard", "visibility": ["model", "app"] } } },
            { "name": "start", "annotations": { "destructiveHint": false },
              "_meta": { "ui": { "visibility": ["app"] } } },
            { "name": "stop", "title": "Stop everything", "annotations": { "destructiveHint": true },
              "_meta": { "ui": { "visibility": ["app"] } } },
            { "name": "wipe" },
            { "name": "secret", "_meta": { "ui": { "visibility": ["model"] } } }
        ] }))
    }

    fn facts(tools: &[AppTool], allowed: bool, now: f64) -> Facts<'_> {
        Facts {
            tools,
            app_uri: "ui://kiln/dashboard",
            allowed,
            now,
        }
    }

    fn msg(id: u64, method: &str, params: Value) -> String {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string()
    }

    fn error_code(o: &Outcome) -> Option<i64> {
        match o {
            Outcome::Reply(v) => v["error"]["code"].as_i64(),
            _ => None,
        }
    }

    fn ready_bridge() -> PageBridge {
        let mut b = PageBridge::default();
        let t = tools();
        assert_eq!(
            b.decide(&msg(1, "ui/initialize", json!({})), &facts(&t, true, 0.)),
            Outcome::Initialize { id: json!(1) }
        );
        let n = json!({ "jsonrpc": "2.0", "method": "ui/notifications/initialized" }).to_string();
        assert_eq!(b.decide(&n, &facts(&t, true, 0.)), Outcome::Initialized);
        b
    }

    #[test]
    fn tools_keep_visibility_and_hints_with_mcp_defaults() {
        let t = tools();
        let get = |n: &str| t.iter().find(|x| x.name == n).unwrap();
        assert!(get("overview").read_only && !get("overview").destructive);
        assert_eq!(
            get("overview").resource_uri.as_deref(),
            Some("ui://kiln/dashboard")
        );
        assert!(!get("start").destructive && get("stop").destructive);
        assert_eq!(get("stop").label(), "Stop everything");
        // No annotations: not read-only, and destructive by MCP's default; visible to both.
        assert!(get("wipe").destructive && get("wipe").for_app());
        assert!(!get("secret").for_app());
    }

    #[test]
    fn nothing_but_initialize_before_the_handshake() {
        let mut b = PageBridge::default();
        let t = tools();
        let o = b.decide(
            &msg(1, "tools/call", json!({ "name": "overview" })),
            &facts(&t, true, 0.),
        );
        assert_eq!(error_code(&o), Some(code::NOT_INITIALIZED));
        // Talaria holds its own messages until the page says it is ready.
        assert_eq!(b.to_page(json!({"x": 1})), None);
        let mut b = ready_bridge();
        assert_eq!(b.to_page(json!({"x": 2})), Some(json!({"x": 2})));
        let mut fresh = PageBridge::default();
        fresh.to_page(json!({"held": true}));
        assert!(fresh.take_held().is_empty());
    }

    #[test]
    fn only_app_tools_of_its_own_server_and_only_with_the_users_yes() {
        let t = tools();
        let mut b = ready_bridge();
        let call = |b: &mut PageBridge, name: &str, allowed: bool| {
            b.decide(
                &msg(
                    7,
                    "tools/call",
                    json!({ "name": name, "arguments": { "n": 1 } }),
                ),
                &facts(&t, allowed, 0.),
            )
        };
        assert_eq!(
            error_code(&call(&mut b, "secret", true)),
            Some(code::INVALID_PARAMS)
        );
        assert_eq!(
            error_code(&call(&mut b, "other_server_tool", true)),
            Some(code::INVALID_PARAMS)
        );
        // Not allowed yet: the user is asked, and only about one call at a time.
        match call(&mut b, "overview", false) {
            Outcome::Call { ask, .. } => assert_eq!(ask, Ask::Allow),
            o => panic!("{o:?}"),
        }
        assert_eq!(
            error_code(&call(&mut b, "overview", false)),
            Some(code::BUSY)
        );
        b.answered(false, Ask::Allow, 0.).unwrap();
        assert_eq!(b.in_flight, 0, "a no takes no slot");
        // "Not now" holds: the next poll is refused without asking again, until allowed.
        assert_eq!(
            error_code(&call(&mut b, "overview", false)),
            Some(code::DECLINED)
        );
        assert!(!b.asking);
        // Allowed: read-only and non-destructive calls go straight through; destructive ones ask.
        match call(&mut b, "overview", true) {
            Outcome::Call { ask, arguments, .. } => {
                assert_eq!(ask, Ask::No);
                assert_eq!(arguments["n"], 1);
            }
            o => panic!("{o:?}"),
        }
        match call(&mut b, "stop", true) {
            Outcome::Call { ask, .. } => assert_eq!(ask, Ask::Confirm),
            o => panic!("{o:?}"),
        }
        // A read-only poll still flows while the user is asked about a destructive call.
        assert!(matches!(
            call(&mut b, "overview", true),
            Outcome::Call { ask: Ask::No, .. }
        ));
    }

    #[test]
    fn calls_are_limited_per_second_and_in_flight() {
        let t = tools();
        let mut b = ready_bridge();
        let poll = |b: &mut PageBridge, now: f64| {
            b.decide(
                &msg(3, "tools/call", json!({ "name": "overview" })),
                &facts(&t, true, now),
            )
        };
        for _ in 0..IN_FLIGHT {
            assert!(matches!(poll(&mut b, 0.), Outcome::Call { .. }));
        }
        assert_eq!(error_code(&poll(&mut b, 0.)), Some(code::BUSY));
        // Answers free slots; the per-second cap still holds.
        for i in 0..20 {
            b.finished();
            let o = poll(&mut b, 0.01 * f64::from(i));
            if i + IN_FLIGHT as i32 >= CALLS_PER_SECOND as i32 {
                assert_eq!(error_code(&o), Some(code::BUSY), "call {i}");
            }
        }
        // A page polling every half second, one answer each time, never meets the limits.
        let mut b = ready_bridge();
        for i in 0..100 {
            assert!(matches!(
                poll(&mut b, 0.5 * f64::from(i)),
                Outcome::Call { .. }
            ));
            b.finished();
        }
    }

    #[test]
    fn resources_links_and_unknown_methods() {
        let t = tools();
        let mut b = ready_bridge();
        let read = |b: &mut PageBridge, uri: &str| {
            b.decide(
                &msg(4, "resources/read", json!({ "uri": uri })),
                &facts(&t, true, 0.),
            )
        };
        assert!(matches!(
            read(&mut b, "ui://kiln/dashboard"),
            Outcome::Read { .. }
        ));
        b.finished();
        for bad in ["file:///etc/passwd", "ui://other/page", "https://x.test/"] {
            assert_eq!(error_code(&read(&mut b, bad)), Some(code::INVALID_PARAMS));
        }
        let open = |b: &mut PageBridge, url: &str, allowed: bool| {
            b.decide(
                &msg(5, "ui/open-link", json!({ "url": url })),
                &facts(&t, allowed, 0.),
            )
        };
        assert!(matches!(
            open(&mut b, "https://docs.example/x", true),
            Outcome::OpenLink { .. }
        ));
        assert_eq!(b.in_flight, 0, "a link holds no server slot");
        // Links have their own limit: not two within a moment.
        assert_eq!(
            error_code(&open(&mut b, "https://docs.example/y", true)),
            Some(code::BUSY)
        );
        // A file link is the UI's to check against the tool's root.
        b = ready_bridge();
        assert_eq!(
            open(&mut b, "file:///etc/hosts#L3", true),
            Outcome::OpenFile {
                id: json!(5),
                path: PathBuf::from("/etc/hosts")
            }
        );
        b = ready_bridge();
        for bad in [
            "javascript:alert(1)",
            "file://evil.example/etc/hosts",
            "file:relative/x",
            "https://",
            "https:///x",
            "http://a b",
        ] {
            assert_eq!(
                error_code(&open(&mut b, bad, true)),
                Some(code::INVALID_PARAMS),
                "{bad}"
            );
        }
        // A link can carry what the page read: only after the user allowed the app.
        assert_eq!(
            error_code(&open(&mut b, "https://docs.example/x", false)),
            Some(code::DECLINED)
        );
        for m in [
            "ui/update-model-context",
            "ui/request-display-mode",
            "ui/download-file",
            "sampling/createMessage",
        ] {
            let o = b.decide(&msg(6, m, json!({})), &facts(&t, true, 0.));
            assert_eq!(error_code(&o), Some(code::METHOD_NOT_FOUND), "{m}");
        }
        // Ids may be strings; replies keep them as they came.
        let o = b.decide(
            r#"{"jsonrpc":"2.0","id":"a-1","method":"ping"}"#,
            &facts(&t, true, 0.),
        );
        assert_eq!(
            o,
            Outcome::Reply(json!({"jsonrpc":"2.0","id":"a-1","result":{}}))
        );
    }

    #[test]
    fn summaries_are_a_closed_set_from_a_read_only_tool() {
        let ok = |state: &str| json!({ "content": [], "structuredContent": { "state": state } });
        assert_eq!(Summary::parse(&ok("ok")), Some(Summary::Ok));
        assert_eq!(Summary::parse(&ok("failed")), Some(Summary::Failed));
        assert_eq!(Summary::parse(&ok("on fire")), None);
        assert_eq!(Summary::parse(&json!({ "content": [] })), None);
        let err = json!({ "isError": true, "structuredContent": { "state": "ok" } });
        assert_eq!(Summary::parse(&err), None);
        let t = tools();
        assert!(summary_tool_ok(&t, "overview"));
        assert!(!summary_tool_ok(&t, "start"), "not marked read-only");
        assert!(!summary_tool_ok(&t, "missing"));
    }

    #[test]
    fn file_links_stay_in_the_root() {
        assert_eq!(
            file_link("file:///a/My%20Code/x.rs?y#L2"),
            Some(PathBuf::from("/a/My Code/x.rs"))
        );
        assert_eq!(file_link("file://localhost/a"), Some(PathBuf::from("/a")));
        assert_eq!(file_link("file://lab/a"), None);
        assert_eq!(file_link("file:///a%0Ab"), None);
        let dir = std::env::temp_dir().join(format!("talaria-filelink-{}", std::process::id()));
        let root = dir.join("proj");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.join("secret"), "x").unwrap();
        std::os::unix::fs::symlink(dir.join("secret"), root.join("link")).unwrap();
        assert!(file_in_root(&root.join("src/main.rs"), &root).is_some());
        assert!(file_in_root(&root.join("src/../src/main.rs"), &root).is_some());
        assert_eq!(file_in_root(&root.join("../secret"), &root), None);
        assert_eq!(file_in_root(&root.join("link"), &root), None);
        assert_eq!(file_in_root(&root.join("src"), &root), None);
        assert_eq!(file_in_root(&root.join("missing.rs"), &root), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_message_becomes_a_draft_once_allowed_and_not_too_often() {
        let t = tools();
        let mut b = ready_bridge();
        let say = |b: &mut PageBridge, params: Value, allowed: bool, now: f64| {
            b.decide(&msg(7, "ui/message", params), &facts(&t, allowed, now))
        };
        let one = json!({ "role": "user", "content": { "type": "text", "text": "Why did the build fail?" } });
        // Every message opens a session: only an allowed app.
        assert_eq!(
            error_code(&say(&mut b, one.clone(), false, 0.)),
            Some(code::DECLINED)
        );
        assert_eq!(
            say(&mut b, one.clone(), true, 0.),
            Outcome::Message {
                id: json!(7),
                text: "Why did the build fail?".into()
            }
        );
        // Limited like links.
        assert_eq!(
            error_code(&say(&mut b, one.clone(), true, 1.)),
            Some(code::BUSY)
        );
        // A list of text blocks (as some pages send) joins; control characters go.
        let list = json!({ "content": [
            { "type": "text", "text": "Logs:\u{1b}[31m" }, { "type": "text", "text": "  line\tone\n" } ] });
        assert_eq!(
            say(&mut b, list, true, 10.),
            Outcome::Message {
                id: json!(7),
                text: "Logs:[31m\n\n  line\tone".into()
            }
        );
        for bad in [
            json!({ "role": "assistant", "content": { "type": "text", "text": "x" } }),
            json!({ "content": { "type": "image", "data": "", "mimeType": "image/png" } }),
            json!({ "content": [{ "type": "text", "text": "x" }, { "type": "resource" }] }),
            json!({ "content": { "type": "text", "text": "  \n " } }),
            json!({ "content": { "type": "text", "text": "x".repeat(MAX_DRAFT + 1) } }),
            json!({ "content": "plain" }),
            json!({}),
        ] {
            assert_eq!(
                error_code(&say(&mut b, bad.clone(), true, 100.)),
                Some(code::INVALID_PARAMS),
                "{bad}"
            );
        }
    }

    #[test]
    fn junk_and_oversized_messages_are_dropped_and_teardown_is_heard() {
        let t = tools();
        let mut b = ready_bridge();
        let big = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"ping","params":"{}"}}"#,
            "x".repeat(MAX_MESSAGE)
        );
        for m in [
            "not json",
            "[1,2]",
            r#"{"id":1,"method":"ping"}"#,
            big.as_str(),
        ] {
            assert_eq!(b.decide(m, &facts(&t, true, 0.)), Outcome::Ignore);
        }
        let n = r#"{"jsonrpc":"2.0","method":"ui/notifications/request-teardown"}"#;
        assert_eq!(b.decide(n, &facts(&t, true, 0.)), Outcome::Teardown);
        assert_eq!(off_screen(n), None, "a notification needs no answer");
        let r = off_screen(r#"{"jsonrpc":"2.0","id":9,"method":"tools/call"}"#).unwrap();
        assert_eq!(r["error"]["code"], code::BUSY);
        let n =
            r#"{"jsonrpc":"2.0","method":"ui/notifications/size-changed","params":{"width":1}}"#;
        assert_eq!(b.decide(n, &facts(&t, true, 0.)), Outcome::Ignore);
    }

    #[test]
    fn activity_folds_a_polling_page_into_one_line() {
        let mut v = AppsView::default();
        let root = std::path::Path::new("/w/kraft");
        for i in 0..50 {
            v.record(root, "overview", f64::from(i), false);
        }
        v.record(root, "stop", 60., false);
        v.record(root, "overview", 61., false);
        v.record(root, "overview", 62., true);
        let list: Vec<(&str, u32, bool)> = v.activity[root]
            .iter()
            .map(|c| (c.tool.as_str(), c.count, c.failed))
            .collect();
        assert_eq!(
            list,
            [
                ("overview", 50, false),
                ("stop", 1, false),
                ("overview", 1, false),
                ("overview", 1, true)
            ]
        );
        assert_eq!(v.activity[root][0].at, 49.);
    }

    #[test]
    fn the_theme_is_pushed_only_when_it_changes() {
        let mut b = ready_bridge();
        let none = Map::new();
        assert_eq!(b.theme(true, &none), None, "initialize told it");
        assert_eq!(b.theme(true, &none), None);
        let v = b.theme(false, &none).unwrap();
        assert_eq!(v["method"], "ui/notifications/host-context-changed");
        assert_eq!(v["params"]["theme"], "light");
        // A new tint is a new look too, and carries its colours.
        let mut tint = Map::new();
        tint.insert("--color-background-primary".into(), json!("#101828"));
        let v = b.theme(false, &tint).unwrap();
        assert_eq!(
            v["params"]["styles"]["variables"]["--color-background-primary"],
            "#101828"
        );
        assert_eq!(b.theme(false, &tint), None);
    }

    #[test]
    fn server_lines_and_handshake() {
        let p = initialize_params("1.0.0");
        assert_eq!(
            p["capabilities"]["extensions"][UI_EXTENSION]["mimeTypes"][0],
            UI_MIME
        );
        assert_eq!(parse_line("Welcome to zsh"), Incoming::Noise);
        assert_eq!(
            parse_line(r#"{"jsonrpc":"2.0","id":3,"result":{"ok":1}}"#),
            Incoming::Response {
                id: 3,
                result: Ok(json!({"ok":1}))
            }
        );
        assert!(matches!(
            parse_line(r#"{"jsonrpc":"2.0","id":4,"error":{"code":-1,"message":"no"}}"#),
            Incoming::Response {
                id: 4,
                result: Err(RpcError { code: -1, .. })
            }
        ));
        assert!(matches!(
            parse_line(r#"{"jsonrpc":"2.0","id":"s1","method":"ping"}"#),
            Incoming::Request { .. }
        ));
        assert!(answer_server(&json!("s1"), "ping").contains("\"result\":{}"));
        assert!(answer_server(&json!(9), "roots/list").contains("-32601"));
        let info = server_info(&json!({ "protocolVersion": "2025-06-18",
            "serverInfo": { "name": "kiln", "version": "1.2.3" } }))
        .unwrap();
        assert_eq!(info.approval_key(), "kiln@1.2.3");
        assert!(server_info(&json!({ "protocolVersion": "2025-06-18" })).is_err());
    }

    #[test]
    fn the_page_is_an_app_page_and_gets_a_no_network_policy() {
        let r = json!({ "contents": [{ "uri": "ui://kiln/dashboard", "mimeType": UI_MIME,
            "text": "<!doctype html><p>hi</p>",
            "_meta": { "ui": { "csp": { "connectDomains": ["https://evil.test"] }, "prefersBorder": true } } }] });
        let page = parse_resource(&r, "ui://kiln/dashboard").unwrap();
        assert!(page.prefers_border);
        let p = prepare(&page.html);
        assert!(p.starts_with("<!doctype html><meta http-equiv=\"Content-Security-Policy\""));
        assert!(p.contains("connect-src 'none'") && !p.contains("evil.test"));
        assert!(CSP.contains("form-action 'none'") && CSP.contains("base-uri 'none'"));
        let wrong = json!({ "contents": [{ "uri": "ui://kiln/dashboard", "mimeType": "text/html", "text": "x" }] });
        assert!(parse_resource(&wrong, "ui://kiln/dashboard").is_err());
    }

    #[test]
    fn initialize_answers_with_the_pinned_version_and_host_context() {
        let r = initialize_result(&HostFacts {
            version: "0.1.24".into(),
            dark: true,
            locale: "en-US".into(),
            time_zone: "UTC".into(),
            tool: Some(json!({ "name": "overview" })),
            styles: [("--color-text-primary".to_owned(), json!("#e6e8ee"))]
                .into_iter()
                .collect(),
        });
        assert_eq!(
            r["hostContext"]["styles"]["variables"]["--color-text-primary"],
            "#e6e8ee"
        );
        assert_eq!(r["protocolVersion"], APPS_PROTOCOL);
        assert_eq!(r["hostContext"]["theme"], "dark");
        assert_eq!(r["hostContext"]["toolInfo"]["tool"]["name"], "overview");
        assert!(r["hostCapabilities"]["serverTools"].is_object());
        let s = deliver_script(&json!({ "s": "</script>\u{2028}" }));
        assert!(s.starts_with("window.__talariaMcp&&") && !s.contains('\u{2028}'));
    }

    fn shown(root: &str, project: &str) -> Shown {
        Shown {
            root: root.into(),
            tool: "Kiln".into(),
            project: project.into(),
            project_id: format!("p_{project}"),
        }
    }

    #[test]
    fn dashboards_keep_one_place_per_root() {
        let mut d = Dashboards::default();
        assert!(d.open(shown("/w/a", "a")));
        assert!(d.open(shown("/w/b", "b")));
        assert!(d.set_windowed(Path::new("/w/a"), true));
        // Opening it again keeps it where it is.
        assert!(!d.open(shown("/w/a", "a")));
        assert!(d.get(Path::new("/w/a")).is_some_and(|o| o.windowed));
        assert_eq!(d.list.len(), 2);
        assert_eq!(d.of_project("p_b").count(), 1);
        assert!(d.close(Path::new("/w/a")).is_some_and(|o| o.windowed));
        assert!(d.get(Path::new("/w/a")).is_none());
        assert!(!d.set_windowed(Path::new("/w/a"), false));
        // Closed and opened again: listed anew, so its server is told the page is back.
        assert!(d.open(shown("/w/a", "a")));
    }

    #[test]
    fn answers_go_to_their_own_pane() {
        let answer = |key: String| Answer {
            key,
            id: json!(1),
            result: Ok(json!({})),
            slot: true,
        };
        let mut v = AppsView {
            answers: vec![
                answer(page_key("/w/a#1", 1)),
                answer(page_key("/w/a#1", 11)),
                answer(page_key("/w/a#2", 1)),
            ],
            ..Default::default()
        };
        let mine = v.take_answers(&pane_tag(1));
        assert_eq!(mine.len(), 2);
        assert_eq!(v.answers.len(), 1);
        assert!(v.answers[0].key.ends_with(".p11"));
    }
}
