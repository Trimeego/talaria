//! Project tools' dashboards (ADR 0021): one MCP client per tool root, over the stdio of the tool's
//! own server, started when its dashboard first opens and stopped once no page has been open for
//! `IDLE_SECS`. The server runs as a background action does: the login shell (`$SHELL -lc`), in the
//! marker's root, through `direnv exec` when the root has an `.envrc`, the pinned program by its
//! absolute path, in its own process group (the whole group is ended), stderr discarded.
//!
//! The page's requests arrive already checked (`talaria_core::mcp_app::PageBridge`, on the UI
//! thread); this only passes them on and brings back the answers. Nothing here logs what goes to or
//! comes from the server or the page.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use talaria_core::mcp_app::{self as ma, code, Incoming, RpcError, Status};
use talaria_ui::Action;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::sync::{mpsc::UnboundedSender, oneshot};

use crate::backend::UiUpdate;

type Waiting = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, RpcError>>>>>;

/// A running MCP server and the calls waiting on it.
pub struct Client {
    stdin: Arc<tokio::sync::Mutex<tokio::process::ChildStdin>>,
    waiting: Waiting,
    next: AtomicU64,
    pgid: Option<u32>,
    alive: Arc<AtomicBool>,
    /// The process has exited and been reaped: its group id may belong to another process now.
    reaped: Arc<AtomicBool>,
    /// Who the server said it is, once initialized (one `initialize` per connection).
    server: Mutex<Option<ma::ServerInfo>>,
}

impl Client {
    /// Starts `line` in a login shell at `root`. The receiver fires when the server's output ends.
    pub fn spawn(line: &str, root: &Path) -> std::io::Result<(Arc<Client>, oneshot::Receiver<()>)> {
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|s| s.starts_with('/'))
            .unwrap_or_else(|| "/bin/zsh".into());
        Self::spawn_with(&shell, &["-lc", line], root)
    }

    /// Starts `program args` at `root` (tests use it without a shell).
    pub fn spawn_with(
        program: &str,
        args: &[&str],
        root: &Path,
    ) -> std::io::Result<(Arc<Client>, oneshot::Receiver<()>)> {
        let mut cmd = tokio::process::Command::new(program);
        cmd.args(args)
            .current_dir(root)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .kill_on_drop(true);
        let mut child = cmd.spawn()?;
        let pgid = child.id();
        let stdin = Arc::new(tokio::sync::Mutex::new(
            child.stdin.take().ok_or(std::io::ErrorKind::BrokenPipe)?,
        ));
        let stdout = child.stdout.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
        let waiting: Waiting = Default::default();
        let alive = Arc::new(AtomicBool::new(true));
        let reaped = Arc::new(AtomicBool::new(false));
        let (died_tx, died_rx) = oneshot::channel();
        let client = Arc::new(Client {
            stdin: stdin.clone(),
            waiting: waiting.clone(),
            next: AtomicU64::new(1),
            pgid,
            alive: alive.clone(),
            reaped: reaped.clone(),
            server: Mutex::new(None),
        });
        tokio::spawn(async move {
            let mut lines = tokio::io::BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                match ma::parse_line(&line) {
                    Incoming::Response { id, result } => {
                        let tx = waiting.lock().ok().and_then(|mut w| w.remove(&id));
                        if let Some(tx) = tx {
                            let _ = tx.send(result);
                        }
                    }
                    Incoming::Request { id, method } => {
                        let answer = ma::answer_server(&id, &method);
                        let mut w = stdin.lock().await;
                        let _ = w.write_all(format!("{answer}\n").as_bytes()).await;
                        let _ = w.flush().await;
                    }
                    Incoming::Notification { .. } | Incoming::Noise => {}
                }
            }
            alive.store(false, Ordering::SeqCst);
            // Every call still waiting fails now, rather than holding the page's slots.
            let stuck: Vec<_> = waiting
                .lock()
                .map(|mut w| w.drain().map(|(_, tx)| tx).collect())
                .unwrap_or_default();
            for tx in stuck {
                let _ = tx.send(Err(RpcError::new(code::SERVER, "the server stopped")));
            }
            let _ = child.wait().await;
            reaped.store(true, Ordering::SeqCst);
            let _ = died_tx.send(());
        });
        Ok((client, died_rx))
    }

    pub fn alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    /// One request, answered or failed within `timeout`.
    pub async fn call(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, RpcError> {
        if !self.alive() {
            return Err(RpcError::new(code::SERVER, "the server is not running"));
        }
        let id = self.next.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        if let Ok(mut w) = self.waiting.lock() {
            w.insert(id, tx);
        }
        let line = ma::request(id, method, params);
        let sent = {
            let mut w = self.stdin.lock().await;
            let ok = w.write_all(format!("{line}\n").as_bytes()).await.is_ok();
            ok && w.flush().await.is_ok()
        };
        drop(line);
        if !sent {
            self.forget(id);
            return Err(RpcError::new(code::SERVER, "the server is not running"));
        }
        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err(RpcError::new(code::SERVER, "the server stopped")),
            Err(_) => {
                self.forget(id);
                Err(RpcError::new(
                    code::SERVER,
                    "the server did not answer in time",
                ))
            }
        }
    }

    fn forget(&self, id: u64) {
        if let Ok(mut w) = self.waiting.lock() {
            w.remove(&id);
        }
    }

    pub async fn notify(&self, method: &str, params: Option<Value>) {
        let line = ma::notification(method, params);
        let mut w = self.stdin.lock().await;
        let _ = w.write_all(format!("{line}\n").as_bytes()).await;
        let _ = w.flush().await;
    }

    /// Ends the server's whole process group.
    pub fn stop(&self) {
        if self.reaped.load(Ordering::SeqCst) {
            return;
        }
        if let Some(pid) = self.pgid {
            // SAFETY: a plain signal to our own child's group.
            unsafe {
                libc::kill(-(pid as i32), libc::SIGTERM);
            }
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The handshake: initialize with the UI extension (once per connection: a reused server is not
/// initialized again), list the tools, read the app's page.
pub async fn handshake(client: &Client, uri: &str) -> Result<ma::Ready, String> {
    let (server, tools) = init_and_list(client).await?;
    let read = client
        .call(
            "resources/read",
            json!({ "uri": uri }),
            Duration::from_secs(10),
        )
        .await
        .map_err(plain)?;
    let page = ma::parse_resource(&read, uri)?;
    Ok(ma::Ready {
        server,
        tools,
        app_uri: uri.to_owned(),
        page: Arc::from(ma::prepare(&page.html)),
        generation: GENERATION.fetch_add(1, Ordering::SeqCst),
    })
}

/// A failed call as the dashboard says it.
fn plain(e: RpcError) -> String {
    match e.code {
        // "the server stopped" reads "The tool's server stopped."
        code::SERVER => format!(
            "The tool's server {}.",
            e.message.strip_prefix("the server ").unwrap_or(&e.message)
        ),
        _ => "The tool's server refused to start its dashboard.".to_owned(),
    }
}

/// Initializes the server unless this connection already did, and lists its tools.
async fn init_and_list(client: &Client) -> Result<(ma::ServerInfo, Vec<ma::AppTool>), String> {
    let version = env!("CARGO_PKG_VERSION");
    let known = client.server.lock().ok().and_then(|s| s.clone());
    let server = match known {
        Some(s) => s,
        None => {
            // A login shell and direnv can take a while before the server reads anything.
            let init = client
                .call(
                    "initialize",
                    ma::initialize_params(version),
                    Duration::from_secs(30),
                )
                .await
                .map_err(plain)?;
            let server = ma::server_info(&init)?;
            client.notify("notifications/initialized", None).await;
            if let Ok(mut s) = client.server.lock() {
                *s = Some(server.clone());
            }
            server
        }
    };
    let mut tools = Vec::new();
    let mut cursor: Option<Value> = None;
    for _ in 0..20 {
        let params = match &cursor {
            Some(c) => json!({ "cursor": c }),
            None => json!({}),
        };
        let page = client
            .call("tools/list", params, Duration::from_secs(10))
            .await
            .map_err(plain)?;
        tools.extend(ma::parse_tools(&page));
        cursor = page.get("nextCursor").filter(|c| !c.is_null()).cloned();
        if cursor.is_none() {
            break;
        }
    }
    Ok((server, tools))
}

/// A new number for every page loaded.
static GENERATION: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct Entry {
    client: Option<Arc<Client>>,
    /// When its page last closed (None while one is open).
    closed: Option<Instant>,
    /// Talaria asks it for the project's state (ADR 0021 amendment): no idle stop meanwhile.
    polled: bool,
}

static APPS: LazyLock<Mutex<HashMap<PathBuf, Entry>>> = LazyLock::new(Default::default);

fn set(ui: &UnboundedSender<UiUpdate>, root: &Path, status: Status) {
    let root = root.to_path_buf();
    let _ = ui.send(UiUpdate::Apps(Box::new(move |a| {
        a.apps.insert(root, status);
    })));
}

/// Takes the dashboard actions; any other comes back.
pub fn handle(a: Action, ui: &UnboundedSender<UiUpdate>) -> Option<Action> {
    match a {
        Action::OpenApp { root, restart } => {
            tokio::spawn(open(ui.clone(), PathBuf::from(root), restart));
        }
        Action::CloseApp(root) => closed(ui.clone(), PathBuf::from(root)),
        Action::KeepApp(root) => {
            if let Some(e) = APPS.lock().unwrap().get_mut(Path::new(&root)) {
                e.closed = None;
            }
        }
        Action::AppCall {
            root,
            key,
            id,
            method,
            params,
        } => {
            tokio::spawn(call(
                ui.clone(),
                PathBuf::from(root),
                key,
                id,
                method,
                params,
            ));
        }
        other => return Some(other),
    }
    None
}

/// Starts (or reuses) the root's server and reads its page.
async fn open(ui: UnboundedSender<UiUpdate>, root: PathBuf, restart: bool) {
    use talaria_core::project_tools as pt;
    let reuse = {
        let mut apps = APPS.lock().unwrap();
        let e = apps.entry(root.clone()).or_default();
        e.closed = None;
        if restart {
            e.client = None;
        }
        e.client.clone().filter(|c| c.alive())
    };
    set(&ui, &root, Status::Starting);
    let Some(view) = crate::backend::tools_view(&ui).await else {
        return;
    };
    let fail = |m: &str| set(&ui, &root, Status::Failed(m.to_owned()));
    let Some(tool) = view.tool_at(&root) else {
        return fail("This project no longer uses the tool.");
    };
    let Some(uri) = tool.dashboard().map(str::to_owned) else {
        return fail("The tool has no dashboard in project-tools.json.");
    };
    let client = match reuse {
        Some(c) => c,
        None => {
            let Some(program) = view.pinned(&tool.id) else {
                return fail("Choose the tool's program first (in the project's menu).");
            };
            let Some(line) =
                pt::server_line(program, &tool.mcp, &root, pt::find_direnv().as_deref())
            else {
                return fail("The tool's server command cannot be run safely.");
            };
            let (client, died) = match Client::spawn(&line, &root) {
                Ok(c) => c,
                Err(_) => return fail("The tool's server could not be started."),
            };
            drop(line);
            watch(ui.clone(), root.clone(), &client, died);
            APPS.lock().unwrap().entry(root.clone()).or_default().client = Some(client.clone());
            client
        }
    };
    match handshake(&client, &uri).await {
        Ok(ready) => set(&ui, &root, Status::Ready(Box::new(ready))),
        Err(m) => {
            if let Some(e) = APPS.lock().unwrap().get_mut(&root) {
                if e.client.as_ref().is_some_and(|c| Arc::ptr_eq(c, &client)) {
                    e.client = None;
                }
            }
            fail(&m)
        }
    }
}

/// When the server's output ends: the dashboard says so (with Retry), unless it was stopped here.
fn watch(
    ui: UnboundedSender<UiUpdate>,
    root: PathBuf,
    client: &Arc<Client>,
    died: oneshot::Receiver<()>,
) {
    let weak = Arc::downgrade(client);
    tokio::spawn(async move {
        let _ = died.await;
        let ours = {
            let mut apps = APPS.lock().unwrap();
            match (apps.get_mut(&root), weak.upgrade()) {
                (Some(e), Some(c)) if e.client.as_ref().is_some_and(|x| Arc::ptr_eq(x, &c)) => {
                    e.client = None;
                    true
                }
                _ => false,
            }
        };
        if ours {
            set(
                &ui,
                &root,
                Status::Failed("The dashboard's server stopped.".into()),
            );
        }
        // Whoever started it, a stopped server's state is no longer known.
        TOLD.lock().unwrap().remove(&root);
        let r = root.clone();
        let _ = ui.send(UiUpdate::Apps(Box::new(move |a| {
            a.summaries.remove(&r);
        })));
    });
}

/// The page closed: the server stops after `IDLE_SECS` unless a page opens again.
fn closed(ui: UnboundedSender<UiUpdate>, root: PathBuf) {
    let at = Instant::now();
    if let Some(e) = APPS.lock().unwrap().get_mut(&root) {
        e.closed = Some(at);
    }
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(ma::IDLE_SECS)).await;
        let stopped = {
            let mut apps = APPS.lock().unwrap();
            match apps.get(&root) {
                Some(e) if e.closed == Some(at) && !e.polled => apps.remove(&root).is_some(),
                _ => false,
            }
        };
        if stopped {
            let _ = ui.send(UiUpdate::Apps(Box::new(move |a| {
                a.apps.remove(&root);
            })));
        }
    });
}

/// One page request for the server (or a link to open), answered into the view.
async fn call(
    ui: UnboundedSender<UiUpdate>,
    root: PathBuf,
    key: String,
    id: Value,
    method: String,
    params: Value,
) {
    let slot = method != "ui/open-link";
    let tool = (method == "tools/call")
        .then(|| {
            params
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .flatten();
    let result = match method.as_str() {
        "ui/open-link" => {
            let url = params.get("url").and_then(Value::as_str).unwrap_or("");
            if ma::link_ok(url) {
                let ok = tokio::process::Command::new("/usr/bin/open")
                    .arg("--")
                    .arg(url)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                    .await
                    .is_ok_and(|s| s.success());
                if ok {
                    Ok(json!({}))
                } else {
                    Err(RpcError::new(code::SERVER, "the link could not be opened"))
                }
            } else {
                Err(RpcError::new(
                    code::INVALID_PARAMS,
                    "only http and https links open",
                ))
            }
        }
        "tools/call" | "resources/read" => {
            let client = APPS
                .lock()
                .unwrap()
                .get(&root)
                .and_then(|e| e.client.clone())
                .filter(|c| c.alive());
            match client {
                Some(c) => {
                    c.call(&method, params, Duration::from_secs(ma::CALL_TIMEOUT_SECS))
                        .await
                }
                None => Err(RpcError::new(
                    code::SERVER,
                    "the dashboard's server is not running",
                )),
            }
        }
        _ => Err(RpcError::new(
            code::METHOD_NOT_FOUND,
            "Talaria does not offer this",
        )),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let _ = ui.send(UiUpdate::Apps(Box::new(move |a| {
        if let Some(t) = &tool {
            let failed = match &result {
                Ok(v) => v.get("isError").and_then(Value::as_bool) == Some(true),
                Err(_) => true,
            };
            a.record(&root, t, now, failed);
        }
        a.answers.push(ma::Answer {
            key,
            id,
            result,
            slot,
        });
    })));
}

/// The states the view was last told: it hears only changes (every update redraws the window).
static TOLD: LazyLock<Mutex<std::collections::BTreeMap<PathBuf, ma::Summary>>> =
    LazyLock::new(Default::default);

/// Talaria asks each opted-in tool (`"summary"` in project-tools.json) for its project's state
/// every `SUMMARY_SECS` (ADR 0021 amendment 2026-12-08), sharing the dashboard's server. Only a
/// tool the server marks read-only, and only once the user allowed that server version (in any of
/// this Mac's profiles). A root that cannot be asked (not allowed, no such read-only tool, a
/// server that would not start) is left alone, its server stopped unless its dashboard is open,
/// until the tool's config, its pinned program or the allowed list changes. Anything that fails
/// leaves no state, never a stale one.
pub async fn poll_summaries(ui: UnboundedSender<UiUpdate>) {
    use std::collections::BTreeMap;
    let mut skipped: HashMap<PathBuf, Skip> = HashMap::new();
    // The first ask a few seconds in, once the projects' tools are found.
    let mut tick = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_secs(5),
        Duration::from_secs(ma::SUMMARY_SECS),
    );
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        let Some(view) = crate::backend::tools_view(&ui).await else {
            return;
        };
        let (tx, rx) = oneshot::channel();
        let _ = ui.send(UiUpdate::Approvals(tx));
        let Ok(allowed) = rx.await else {
            return;
        };
        let wanted: BTreeMap<PathBuf, (talaria_core::project_tools::Tool, PathBuf)> = view
            .roots
            .values()
            .flatten()
            .filter_map(|(id, root)| {
                let t = view.config()?.tool(id)?;
                let program = view.pinned(id)?;
                t.summary
                    .is_some()
                    .then(|| (root.clone(), (t.clone(), program.to_path_buf())))
            })
            .collect();
        // Roots no longer asked: their state goes, and so does a server only the asking kept.
        {
            let mut apps = APPS.lock().unwrap();
            let gone: Vec<PathBuf> = apps
                .iter()
                .filter(|(r, e)| e.polled && !wanted.contains_key(*r))
                .map(|(r, _)| r.clone())
                .collect();
            for r in &gone {
                release(&mut apps, r);
            }
        }
        skipped.retain(|r, _| wanted.contains_key(r));
        let mut now = BTreeMap::new();
        for (root, (tool, program)) in wanted {
            let skip = Skip {
                fingerprint: serde_json::to_string(&(&tool, &program)).unwrap_or_default(),
                allowed: allowed.clone(),
            };
            if skipped.get(&root) == Some(&skip) {
                continue;
            }
            match ask_summary(&ui, &root, &tool, &program, &allowed).await {
                Asked::State(s) => {
                    skipped.remove(&root);
                    if let Some(s) = s {
                        now.insert(root, s);
                    }
                }
                Asked::GiveUp => {
                    release(&mut APPS.lock().unwrap(), &root);
                    skipped.insert(root, skip);
                }
            }
        }
        let changed = {
            let mut told = TOLD.lock().unwrap();
            let changed = *told != now;
            told.clone_from(&now);
            changed
        };
        if changed {
            // A server that stopped meanwhile cleared its own state; this is the whole set.
            let _ = ui.send(UiUpdate::Apps(Box::new(move |a| a.summaries = now)));
        }
    }
}

/// Why a root is not asked again yet: what it was asked with.
#[derive(PartialEq)]
struct Skip {
    /// The tool's config and pinned program.
    fingerprint: String,
    allowed: ma::Approvals,
}

enum Asked {
    /// Asked: its state, or none this time (no answer, an error, a word outside the set).
    State(Option<ma::Summary>),
    /// Not to be asked until something changes.
    GiveUp,
}

/// The asking no longer keeps `root`'s server: stopped unless its dashboard is open.
fn release(apps: &mut HashMap<PathBuf, Entry>, root: &Path) {
    let idle = match apps.get_mut(root) {
        Some(e) => {
            e.polled = false;
            e.closed.is_some()
        }
        None => false,
    };
    if idle {
        apps.remove(root);
    }
}

/// One tool's state now: its server (the dashboard's, or one started for this), checked against
/// the allowed list, then its summary tool called.
async fn ask_summary(
    ui: &UnboundedSender<UiUpdate>,
    root: &Path,
    tool: &talaria_core::project_tools::Tool,
    program: &Path,
    allowed: &ma::Approvals,
) -> Asked {
    use talaria_core::project_tools as pt;
    let Some(name) = tool.summary.as_deref() else {
        return Asked::GiveUp;
    };
    let reuse = {
        let mut apps = APPS.lock().unwrap();
        let e = apps.entry(root.to_path_buf()).or_insert_with(|| Entry {
            // Started for asking: no page is open.
            closed: Some(Instant::now()),
            ..Default::default()
        });
        e.polled = true;
        e.client.clone().filter(|c| c.alive())
    };
    let client = match reuse {
        Some(c) => c,
        None => {
            let Some(line) =
                pt::server_line(program, &tool.mcp, root, pt::find_direnv().as_deref())
            else {
                return Asked::GiveUp;
            };
            let Ok((client, died)) = Client::spawn(&line, root) else {
                return Asked::GiveUp;
            };
            drop(line);
            watch(ui.clone(), root.to_path_buf(), &client, died);
            let mut apps = APPS.lock().unwrap();
            let e = apps.entry(root.to_path_buf()).or_default();
            match &e.client {
                // A dashboard opening meanwhile started its own: use that one.
                Some(c) if c.alive() => c.clone(),
                _ => {
                    e.client = Some(client.clone());
                    client
                }
            }
        }
    };
    let Ok((server, tools)) = init_and_list(&client).await else {
        return Asked::GiveUp;
    };
    if !allowed.contains(&server.approval_key()) || !ma::summary_tool_ok(&tools, name) {
        return Asked::GiveUp;
    }
    let result = client
        .call(
            "tools/call",
            json!({ "name": name, "arguments": {} }),
            Duration::from_secs(ma::SUMMARY_TIMEOUT_SECS),
        )
        .await;
    Asked::State(result.ok().and_then(|r| ma::Summary::parse(&r)))
}

/// Ends every dashboard's server (Talaria is quitting: tasks are not dropped).
pub fn stop_all() {
    if let Ok(mut apps) = APPS.lock() {
        for (_, e) in apps.drain() {
            if let Some(c) = e.client {
                c.stop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stub() -> Option<PathBuf> {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_mcp_app.py");
        (Path::new("/usr/bin/python3").exists() && p.exists()).then_some(p)
    }

    /// Asking a tool for its state with no dashboard open: a server not allowed is given up and
    /// stopped; an allowed one answers and is kept for the next ask.
    #[tokio::test]
    async fn summaries_ask_only_an_allowed_server_and_release_it() {
        let Some(script) = stub() else {
            eprintln!("skipped: no python3");
            return;
        };
        let root = std::env::temp_dir().join(format!("talaria-summary-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let config = talaria_core::project_tools::Config::parse(
            &json!({ "tools": [ {
                "id": "kiln", "name": "Kiln", "marker": "kiln.toml",
                "program": { "name": "python3" },
                "mcp": [script.to_string_lossy()],
                "app": "ui://kiln/dashboard",
                "summary": "status"
            } ] })
            .to_string(),
        )
        .unwrap();
        let tool = config.tool("kiln").unwrap();
        let program = Path::new("/usr/bin/python3");
        let (ui, _rx) = tokio::sync::mpsc::unbounded_channel();
        let none = ma::Approvals::new();
        assert!(matches!(
            ask_summary(&ui, &root, tool, program, &none).await,
            Asked::GiveUp
        ));
        release(&mut APPS.lock().unwrap(), &root);
        assert!(!APPS.lock().unwrap().contains_key(&root), "stopped");
        let yes = ma::Approvals::from(["kiln@0.0.0-stub".to_owned()]);
        match ask_summary(&ui, &root, tool, program, &yes).await {
            // The stub reports attention while its environment is stopped.
            Asked::State(s) => assert_eq!(s, Some(ma::Summary::Attention)),
            Asked::GiveUp => panic!("an allowed server was given up"),
        }
        {
            let apps = APPS.lock().unwrap();
            let e = apps.get(&root).unwrap();
            assert!(e.polled && e.client.as_ref().is_some_and(|c| c.alive()));
        }
        release(&mut APPS.lock().unwrap(), &root);
        assert!(!APPS.lock().unwrap().contains_key(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The stub server, spoken to as the dashboard does: handshake, a call, a refused tool, death.
    #[tokio::test]
    async fn the_stub_server_answers_the_handshake_and_calls() {
        let Some(script) = stub() else {
            eprintln!("skipped: no python3");
            return;
        };
        let dir = std::env::temp_dir();
        let s = script.to_string_lossy().into_owned();
        // A chatty shell's greeting before the server speaks is skipped.
        let (client, died) = Client::spawn_with(
            "/usr/bin/env",
            &["KILN_NOISE=1", "/usr/bin/python3", &s],
            &dir,
        )
        .unwrap();
        let ready = handshake(&client, "ui://kiln/dashboard").await.unwrap();
        assert_eq!(ready.server.name, "kiln");
        assert!(ready.page.contains("Content-Security-Policy"));
        assert!(ready.page.contains("kiln dashboard"));
        let stop = ready.tools.iter().find(|t| t.name == "stop").unwrap();
        assert!(stop.destructive && !stop.read_only);
        assert_eq!(ready.app_tool().map(|t| t.name.as_str()), Some("overview"));
        // Opened again on the same server: not initialized a second time (the stub refuses that).
        let again = handshake(&client, "ui://kiln/dashboard").await.unwrap();
        assert_eq!(again.server, ready.server);
        assert!(again.generation > ready.generation);
        let r = client
            .call(
                "tools/call",
                json!({ "name": "start", "arguments": {} }),
                Duration::from_secs(5),
            )
            .await
            .unwrap();
        assert_eq!(r["content"][0]["text"], "Started.");
        let r = client
            .call(
                "tools/call",
                json!({ "name": "overview", "arguments": {} }),
                Duration::from_secs(5),
            )
            .await
            .unwrap();
        assert_eq!(r["structuredContent"]["state"], "running");
        // The summary tool Talaria asks by itself: read-only, and a state of the closed set.
        assert!(ma::summary_tool_ok(&ready.tools, "status"));
        let r = client
            .call(
                "tools/call",
                json!({ "name": "status", "arguments": {} }),
                Duration::from_secs(5),
            )
            .await
            .unwrap();
        assert_eq!(ma::Summary::parse(&r), Some(ma::Summary::Ok));
        let e = client
            .call(
                "tools/call",
                json!({ "name": "nope" }),
                Duration::from_secs(5),
            )
            .await
            .unwrap_err();
        assert_eq!(e.code, -32602);
        // Stopped: the reader notices, and calls fail at once rather than waiting.
        client.stop();
        tokio::time::timeout(Duration::from_secs(5), died)
            .await
            .unwrap()
            .unwrap();
        assert!(!client.alive());
        let e = client
            .call(
                "tools/call",
                json!({ "name": "overview" }),
                Duration::from_secs(5),
            )
            .await
            .unwrap_err();
        assert_eq!(e.code, code::SERVER);
    }

    /// A server that exits mid-call fails the calls waiting on it.
    #[tokio::test]
    async fn a_server_that_dies_fails_its_waiting_calls() {
        let dir = std::env::temp_dir();
        // Reads one line and exits without answering.
        let (client, died) =
            Client::spawn_with("/bin/sh", &["-c", "read line; exit 0"], &dir).unwrap();
        let e = client
            .call("tools/call", json!({}), Duration::from_secs(10))
            .await
            .unwrap_err();
        assert_eq!(e.code, code::SERVER);
        tokio::time::timeout(Duration::from_secs(5), died)
            .await
            .unwrap()
            .unwrap();
    }
}
