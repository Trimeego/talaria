//! Talaria on the phone (ADR 0019): the link to the user's tailnet, pairing, and each phone's
//! connection. A phone asks the running app and is told what it shows; it never reaches Hermes itself.
//! Never log what passes here: prompts, transcripts, terminal bytes, codes, sign-in links.

use std::{
    collections::{HashMap, VecDeque},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use gpui::Context;
use serde_json::{json, Value};
use talaria_core::phone::{self, Ask, At, Code, Config, Hello, Link, Sent, View};
use talaria_gateway::prompt::PromptKind;
use talaria_ui::{Action, Model, PhoneAction};
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    process::{Child, ChildStdin, Command},
    sync::{broadcast, mpsc, oneshot, watch, OnceCell},
};

use crate::backend::{state_dir, UiUpdate};

/// Work for the window's thread, where the model lives.
pub type Call = Box<dyn FnOnce(&mut Model, &mut Context<Model>) + Send>;

/// The device id another Mac's connections go by (never a paired phone's: those are hex).
const PEER: &str = "peer";
/// How often a phone hears of changes, at most.
const TELL: Duration = Duration::from_millis(200);
/// How long a phone may take to say who it is, or to take what it is sent.
const PATIENCE: Duration = Duration::from_secs(15);

#[derive(Default)]
struct State {
    config: Config,
    code: Option<Code>,
    link: Link,
    connected: HashMap<String, usize>,
    /// Requests already acted on, by the phone and its number for them: sent again after a lost
    /// connection, a request gets the same answer and is not done twice.
    done: HashMap<String, Arc<OnceCell<Value>>>,
    order: VecDeque<String>,
    helper: Option<Child>,
    /// Counts helpers started, so the end of one is not taken for the end of the next.
    run: u64,
    input: Option<ChildStdin>,
    awake: Option<Child>,
    /// Serves the phone socket; nothing listens while this is off.
    server: Option<Stop>,
}

struct Hub {
    ui: mpsc::UnboundedSender<UiUpdate>,
    calls: mpsc::UnboundedSender<Call>,
    changed: watch::Sender<u64>,
    /// Phones to cut off, by device id ("" is all of them).
    cut: broadcast::Sender<String>,
    state: Mutex<State>,
}

static HUB: OnceLock<Arc<Hub>> = OnceLock::new();

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn config_path() -> PathBuf {
    state_dir().join("phone.json")
}

fn files_dir() -> PathBuf {
    state_dir().join("from-phone")
}

/// Writes an owner-only file.
pub(crate) fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(bytes)
}

/// The window's model changed: phones hear of it soon.
pub fn changed() {
    if let Some(h) = HUB.get() {
        h.changed.send_modify(|n| *n += 1);
    }
}

/// Reads the settings and, when the phone is allowed in, starts the link.
pub fn start(ui: mpsc::UnboundedSender<UiUpdate>, calls: mpsc::UnboundedSender<Call>) {
    let hub = Arc::new(Hub {
        ui,
        calls,
        changed: watch::channel(0).0,
        cut: broadcast::channel(16).0,
        state: Mutex::default(),
    });
    if HUB.set(hub.clone()).is_err() {
        return;
    }
    let config = Config::parse(&std::fs::read_to_string(config_path()).unwrap_or_default());
    let on = config.enabled;
    hub.state.lock().unwrap().config = config;
    hub.show();
    // Files a phone sent are needed while their message is written, not for good.
    let week = Duration::from_secs(7 * 24 * 3600);
    for f in std::fs::read_dir(files_dir())
        .into_iter()
        .flatten()
        .flatten()
    {
        let old = f
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().is_ok_and(|e| e > week));
        if old {
            let _ = std::fs::remove_file(f.path());
        }
    }
    if on {
        hub.start_link();
    }
    // Another Mac reaches this one over SSH as the same user (ADR 0020): no pairing, no switch.
    if std::env::var_os("TALARIA_NO_PEER").is_none() {
        let h = hub.clone();
        tokio::spawn(async move {
            if let Err(e) = h.serve_peers().await {
                tracing::warn!("peer socket: {e}");
            }
        });
    }
}

pub fn handle(a: PhoneAction) {
    let Some(h) = HUB.get() else { return };
    match a {
        PhoneAction::Enable(on) => {
            h.state.lock().unwrap().config.enabled = on;
            h.save();
            if on {
                h.start_link();
            } else {
                h.stop_link(false);
            }
        }
        PhoneAction::NewCode => h.new_code(),
        PhoneAction::Remove(id) => {
            h.state
                .lock()
                .unwrap()
                .config
                .devices
                .retain(|d| d.id != id);
            h.save();
            let _ = h.cut.send(id);
        }
        PhoneAction::SignIn => {
            let link = h.state.lock().unwrap().link.clone();
            // Only Tailscale's own page: the address comes from the link, which got it from its server.
            if let Link::SignIn(url) = link {
                if url.starts_with("https://") {
                    let _ = std::process::Command::new("/usr/bin/open")
                        .arg(url)
                        .status();
                }
            }
        }
        PhoneAction::SignOut => {
            h.state.lock().unwrap().config.enabled = false;
            h.save();
            h.stop_link(true);
        }
    }
    h.show();
}

impl Hub {
    /// Tells the window what Settings → Phone shows.
    fn show(&self) {
        let s = self.state.lock().unwrap();
        let v = View {
            config: s.config.clone(),
            link: s.link.clone(),
            code: s.code.clone(),
            connected: s.connected.keys().cloned().collect(),
        };
        let _ = self.ui.send(UiUpdate::Phone(Box::new(move |p| *p = v)));
    }

    fn save(&self) {
        let text = serde_json::to_string_pretty(&self.state.lock().unwrap().config);
        let path = config_path();
        let tmp = path.with_extension("tmp");
        let saved = write_private(&tmp, text.unwrap_or_default().as_bytes())
            .and_then(|()| std::fs::rename(&tmp, &path));
        if let Err(e) = saved {
            tracing::warn!("could not save the paired phones: {e}");
        }
    }

    /// A fresh pairing code, taken off the screen when it stops working.
    fn new_code(self: &Arc<Self>) {
        self.state.lock().unwrap().code = Some(Code::new(now()));
        let hub = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(phone::CODE_SECONDS + 1)).await;
            {
                let mut s = hub.state.lock().unwrap();
                s.code.take_if(|c| !c.live(now()));
            }
            hub.show();
        });
    }

    fn set_link(&self, l: Link) {
        self.state.lock().unwrap().link = l;
        self.show();
    }

    fn start_link(self: &Arc<Self>) {
        let mut s = self.state.lock().unwrap();
        if s.helper.is_some() {
            return;
        }
        let program = std::env::var_os("TALARIA_LINK")
            .map(PathBuf::from)
            .or_else(|| Some(std::env::current_exe().ok()?.with_file_name("talaria-link")));
        let child = program.and_then(|p| {
            Command::new(p)
                .arg(socket_path())
                .arg(state_dir().join("link"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .ok()
        });
        let Some(mut child) = child else {
            drop(s);
            return self.set_link(Link::Failed(
                "This copy of Talaria was built without the part that reaches phones.".into(),
            ));
        };
        s.link = Link::Starting;
        if s.server.is_none() {
            let h = self.clone();
            let task = tokio::spawn(async move {
                if let Err(e) = h.serve().await {
                    tracing::warn!("phone socket: {e}");
                }
            });
            s.server = Some(Stop(task.abort_handle()));
        }
        s.input = child.stdin.take();
        let out = child.stdout.take();
        s.helper = Some(child);
        s.run += 1;
        let run = s.run;
        // Awake while plugged in, for as long as Talaria runs.
        s.awake = Command::new("/usr/bin/caffeinate")
            .args(["-s", "-w", &std::process::id().to_string()])
            .kill_on_drop(true)
            .spawn()
            .ok();
        drop(s);
        let hub = self.clone();
        tokio::spawn(async move {
            let Some(out) = out else { return };
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let v: Value = serde_json::from_str(&l).unwrap_or_default();
                let value = v["value"].as_str().unwrap_or_default().to_owned();
                hub.set_link(match v["state"].as_str() {
                    Some("sign_in") => Link::SignIn(value),
                    Some("ready") => {
                        test_code(&hub, &value);
                        Link::Ready(value)
                    }
                    Some("failed") => Link::Failed(value),
                    _ => Link::Starting,
                });
            }
            // It ended: by itself (then say so and try again in a while), or because it was stopped.
            let stopped = {
                let mut s = hub.state.lock().unwrap();
                s.run != run || s.helper.take().is_none()
            };
            if !stopped {
                if !matches!(hub.state.lock().unwrap().link, Link::Failed(_)) {
                    hub.set_link(Link::Failed(
                        "The connection stopped. Starting it again…".into(),
                    ));
                }
                tokio::time::sleep(Duration::from_secs(10)).await;
                if hub.state.lock().unwrap().config.enabled {
                    hub.start_link();
                }
            }
        });
    }

    fn stop_link(&self, sign_out: bool) {
        let (child, input) = {
            let mut s = self.state.lock().unwrap();
            s.awake = None;
            if s.server.take().is_some() {
                let _ = std::fs::remove_file(socket_path());
            }
            s.code = None;
            s.link = Link::Off;
            (s.helper.take(), s.input.take())
        };
        let _ = self.cut.send(String::new());
        tokio::spawn(async move {
            if let (Some(mut c), Some(mut i)) = (child, input) {
                if sign_out {
                    let _ = i.write_all(b"signout\n").await;
                }
                drop(i); // it ends with its input
                let _ = tokio::time::timeout(Duration::from_secs(10), c.wait()).await;
            }
        });
    }

    async fn serve(self: Arc<Self>) -> std::io::Result<()> {
        let (listener, me) = talaria_status::bind_owner_only(&socket_path(), "phone").await?;
        loop {
            let (stream, _) = listener.accept().await?;
            if stream.peer_cred().map(|c| c.uid()).ok() != Some(me) {
                continue;
            }
            let hub = self.clone();
            tokio::spawn(async move {
                let _ = hub.phone(stream, false).await;
            });
        }
    }

    /// `peer.sock`, for Talaria on another Mac (ADR 0020). It is reached only through an SSH forward,
    /// which connects as this user: the socket is owner-only and the peer's uid is checked, so being
    /// able to log in here as the user is the whole of the admission.
    async fn serve_peers(self: Arc<Self>) -> std::io::Result<()> {
        let path = state_dir().join(talaria_core::peers::SOCKET);
        let (listener, me) = talaria_status::bind_owner_only(&path, "peer").await?;
        loop {
            let (stream, _) = listener.accept().await?;
            if stream.peer_cred().map(|c| c.uid()).ok() != Some(me) {
                continue;
            }
            let hub = self.clone();
            tokio::spawn(async move {
                let _ = hub.phone(stream, true).await;
            });
        }
    }

    /// Asks the window's thread for something of the model's.
    async fn ask<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Model, &mut Context<Model>) -> T + Send + 'static,
    ) -> Option<T> {
        let (tx, rx) = oneshot::channel();
        self.calls
            .send(Box::new(move |m, cx| {
                let _ = tx.send(f(m, cx));
            }))
            .ok()?;
        rx.await.ok()
    }

    /// One connection. `peer`: from another Mac over SSH, admitted by the socket and limited to its
    /// terminals ([`Ask::for_peer`]).
    async fn phone(self: Arc<Self>, stream: UnixStream, peer: bool) -> std::io::Result<()> {
        let mut cut = self.cut.subscribe();
        let (r, mut w) = stream.into_split();
        let mut r = BufReader::new(r);
        let first = tokio::time::timeout(PATIENCE, line(&mut r, 4096)).await;
        let Ok(Ok(Some(first))) = first else {
            return Ok(());
        };
        let hello: Hello = serde_json::from_slice(&first).unwrap_or_default();
        let who = if peer {
            if hello.v > phone::VERSION {
                Err("Update Talaria on this Mac to reach it from that one.")
            } else {
                Ok(phone::Admitted {
                    device: PEER.into(),
                    token: None,
                })
            }
        } else {
            let mut s = self.state.lock().unwrap();
            let State { config, code, .. } = &mut *s;
            if config.enabled {
                config.admit(&hello, code, now())
            } else {
                Err("Available on the go is off on your Mac.")
            }
        };
        let who = match who {
            Ok(w) => w,
            Err(e) => {
                tokio::time::sleep(Duration::from_millis(500)).await; // no quick guessing
                let mut no = json!({ "ok": false, "error": e, "v": phone::VERSION });
                // Removed here: the phone forgets its pairing and asks for a new code.
                if e == phone::NOT_PAIRED {
                    no["unpaired"] = json!(true);
                }
                return send(&mut w, &no).await;
            }
        };
        if who.token.is_some() {
            self.save();
            self.show();
        }
        if let Some(pane) = hello.terminal.clone() {
            return tokio::select! {
                r = self.terminal(&pane, &hello, r, w) => r,
                () = gone(&mut cut, &who.device) => Ok(()),
            };
        }
        let mut welcome = json!({ "ok": true, "v": phone::VERSION });
        if peer {
            // Another Mac's connections are not phones: Settings → Phone does not list them.
            send(&mut w, &welcome).await?;
            return tokio::select! {
                r = self.clone().talk(PEER.into(), true, r, w) => r,
                () = gone(&mut cut, PEER) => Ok(()),
            };
        }
        if let Some(t) = &who.token {
            welcome["token"] = json!(t);
        }
        send(&mut w, &welcome).await?;
        *self
            .state
            .lock()
            .unwrap()
            .connected
            .entry(who.device.clone())
            .or_default() += 1;
        self.show();
        let r = tokio::select! {
            r = self.clone().talk(who.device.clone(), false, r, w) => r,
            () = gone(&mut cut, &who.device) => Ok(()),
        };
        {
            let mut s = self.state.lock().unwrap();
            if let Some(n) = s.connected.get_mut(&who.device) {
                *n -= 1;
                if *n == 0 {
                    s.connected.remove(&who.device);
                }
            }
        }
        self.show();
        r
    }

    /// A phone's main connection: its requests in, answers and changes out.
    async fn talk(
        self: Arc<Self>,
        device: String,
        peer: bool,
        mut r: impl AsyncBufRead + Unpin + Send + 'static,
        mut w: impl AsyncWriteExt + Unpin,
    ) -> std::io::Result<()> {
        let (asks_tx, mut asks) = mpsc::channel::<Vec<u8>>(8);
        // Reading on its own task: a half-read line is never lost to a change that is sent meanwhile.
        let reader = tokio::spawn(async move {
            while let Ok(Some(l)) = line(&mut r, phone::MAX_LINE).await {
                if asks_tx.send(l).await.is_err() {
                    break;
                }
            }
        });
        let _stop = Stop(reader.abort_handle());
        let (answers_tx, mut answers) = mpsc::unbounded_channel::<Value>();
        let mut changes = self.changed.subscribe();
        changes.mark_changed();
        let mut watching: Option<At> = None;
        let mut sent = Sent::default();
        let mut home = Value::Null;
        let mut last = Value::Null;
        let mut opened = tokio::time::Instant::now() - PATIENCE;
        loop {
            tokio::select! {
                l = asks.recv() => {
                    let Some(l) = l else { return Ok(()) };
                    let v: Value = serde_json::from_slice(&l).unwrap_or_default();
                    let n = v["n"].as_str().unwrap_or_default().to_owned();
                    let ask = serde_json::from_value::<Ask>(v)
                        .map_err(|_| "Update Talaria on your Mac to do that.")
                        .and_then(|a| a.check().map(|()| a))
                        .and_then(|a| {
                            let allowed = if peer { a.for_peer() } else { a.for_phone() };
                            allowed.then_some(a).ok_or("Talaria cannot do that from there.")
                        });
                    match ask {
                        Ok(Ask::Watch { at }) => {
                            (watching, sent, last) = (at, Sent::default(), Value::Null);
                            opened = tokio::time::Instant::now() - PATIENCE;
                            changes.mark_changed();
                        }
                        Ok(a) => {
                            let (hub, out, device) = (self.clone(), answers_tx.clone(), device.clone());
                            // It goes on if the phone drops off: the answer is kept for when it asks again.
                            tokio::spawn(async move {
                                // Only what changes something is remembered; reading again is harmless.
                                let reads = matches!(a, Ask::Peek { .. } | Ask::Tasks { .. }
                                    | Ask::Models { .. } | Ask::Artifact { .. } | Ask::Face { .. });
                                let mut v = if reads { hub.act(a).await } else { hub.once(&device, &n, a).await };
                                v["re"] = json!(n);
                                let _ = out.send(v);
                            });
                        }
                        Err(e) => send(&mut w, &json!({ "re": n, "ok": false, "error": e })).await?,
                    }
                }
                v = answers.recv() => if let Some(v) = v { send(&mut w, &v).await? },
                c = changes.changed() => {
                    if c.is_err() { return Ok(()) }
                    tokio::time::sleep(TELL).await;
                    changes.mark_unchanged();
                    let at = watching.clone();
                    let mut held = std::mem::take(&mut sent);
                    // Opened when it is not (or no longer) followed here; asked again only after a while.
                    let may_open = opened.elapsed() >= PATIENCE;
                    let got = self.ask(move |m, _| {
                        let lists = phone::home(m.all_states(), &m.rex, &m.state.profile, &m.buddy);
                        let mut asked = false;
                        let session = at.and_then(|at| {
                            let st = m.profile_state(&at.p)?;
                            let v = st.open.get(&at.id);
                            let up = matches!(st.conn, Some(talaria_gateway::supervisor::ConnState::Connected { .. }));
                            let stale = v.is_none_or(|v| !v.resumed) && up;
                            if may_open && (stale || st.unseen_reply(&at.id)) {
                                asked = true;
                                m.dispatch_to(&at.p, Action::Follow(at.id.clone()));
                            }
                            v.map(|v| phone::session(&at.p, v, &mut held))
                        });
                        (lists, session, held, asked)
                    }).await;
                    let Some((lists, session, held, asked)) = got else { return Ok(()) };
                    sent = held;
                    if asked { opened = tokio::time::Instant::now() }
                    if lists != home {
                        send(&mut w, &json!({ "push": "home", "home": lists })).await?;
                        home = lists;
                    }
                    if let Some(s) = session {
                        // Its changed rows are part of it, so anything new makes it differ.
                        let mut plain = s.clone();
                        plain["rows"] = Value::Null;
                        let news = s["rows"].as_array().is_some_and(|r| !r.is_empty());
                        if news || plain != last {
                            send(&mut w, &json!({ "push": "session", "session": s })).await?;
                            last = plain;
                        }
                    }
                }
                // So a connection that died quietly is noticed at both ends.
                () = tokio::time::sleep(Duration::from_secs(25)) => send(&mut w, &json!({ "push": "here" })).await?,
            }
        }
    }

    /// Does a request once, however often it is sent.
    async fn once(self: &Arc<Self>, device: &str, n: &str, ask: Ask) -> Value {
        if n.is_empty() {
            return self.act(ask).await;
        }
        let cell = {
            let mut s = self.state.lock().unwrap();
            let key = format!("{device}:{n}");
            if !s.done.contains_key(&key) {
                s.order.push_back(key.clone());
                if s.order.len() > 300 {
                    if let Some(old) = s.order.pop_front() {
                        s.done.remove(&old);
                    }
                }
            }
            s.done.entry(key).or_default().clone()
        };
        cell.get_or_init(|| self.act(ask)).await.clone()
    }

    async fn act(self: &Arc<Self>, ask: Ask) -> Value {
        let no = |e: &str| json!({ "ok": false, "error": e });
        let yes = || json!({ "ok": true });
        let wait = |rx: oneshot::Receiver<Value>| async move {
            match tokio::time::timeout(Duration::from_secs(60), rx).await {
                Ok(Ok(v)) => v,
                _ => json!({ "ok": false, "error": "Your Mac did not answer in time." }),
            }
        };
        match ask {
            Ask::Watch { .. } => yes(),
            Ask::Send { at, text } => {
                let (ticket, rx) = crate::control::ticket();
                let command = text.starts_with('/')
                    && !text[1..]
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .contains('/');
                let got = self
                    .ask(move |m, _| {
                        let queued = m
                            .profile_state(&at.p)
                            .and_then(|s| s.open.get(&at.id))
                            .is_some_and(|v| v.running);
                        if command {
                            m.dispatch_to(
                                &at.p,
                                Action::Slash {
                                    session_id: at.id,
                                    text,
                                    queued,
                                },
                            );
                            crate::control::finish(ticket, json!({ "ok": true }));
                        } else {
                            m.dispatch_to(
                                &at.p,
                                Action::SendExternal {
                                    session_id: Some(at.id),
                                    text,
                                    ticket,
                                },
                            );
                        }
                    })
                    .await;
                match got {
                    Some(()) => wait(rx).await,
                    None => no("Talaria is closing."),
                }
            }
            Ask::New {
                p,
                cwd,
                branch,
                model,
                text,
            } => {
                let cwd = match (cwd, branch) {
                    (Some(c), Some(b)) => match self.lane(Some(p.clone()), c, b).await {
                        Ok(path) => Some(path),
                        Err(e) => return no(&e),
                    },
                    (c, _) => c,
                };
                let (ticket, rx) = crate::control::ticket();
                let a = Action::PhoneStart {
                    cwd,
                    model,
                    text,
                    ticket,
                };
                self.ask(move |m, _| m.dispatch_to(&p, a)).await;
                wait(rx).await
            }
            Ask::Artifact { at } => {
                let (ticket, rx) = crate::control::ticket();
                let a = Action::PhoneArtifact { id: at.id, ticket };
                self.ask(move |m, _| m.dispatch_to(&at.p, a)).await;
                wait(rx).await
            }
            Ask::Models { p } => {
                let (ticket, rx) = crate::control::ticket();
                self.ask(move |m, _| m.dispatch_to(&p, Action::PhoneModels { ticket }))
                    .await;
                wait(rx).await
            }
            Ask::Tasks { p } => {
                let (ticket, rx) = crate::control::ticket();
                let a = Action::PhoneTasks { ticket };
                self.ask(move |m, _| m.dispatch_to(&p, a)).await;
                wait(rx).await
            }
            Ask::Task { p, id, action } => {
                let a = match action.as_str() {
                    "run" => Action::CronRun { job_id: id },
                    _ => Action::CronJob { action, job_id: id },
                };
                self.ask(move |m, _| m.dispatch_to(&p, a)).await;
                yes()
            }
            Ask::Stop { at } => {
                self.ask(move |m, _| {
                    let generation = m
                        .profile_state(&at.p)
                        .and_then(|s| s.open.get(&at.id))
                        .map(|v| v.execution_generation);
                    if let Some(execution_generation) = generation {
                        m.dispatch_to(
                            &at.p,
                            Action::Interrupt {
                                session_id: at.id,
                                execution_generation,
                            },
                        );
                    }
                })
                .await;
                yes()
            }
            Ask::Answer {
                at,
                prompt,
                generation,
                answer,
            } => {
                let ok = self
                    .ask(move |m, _| {
                        let found = m
                            .profile_state(&at.p)
                            .and_then(|s| s.open.get(&at.id))
                            .and_then(|v| {
                                let (kind, r) = phone::prompt_for(v, &prompt, generation)?;
                                let offered = v
                                    .prompts
                                    .iter()
                                    .any(|p| p.prompt == r && p.choices.contains(&answer));
                                (kind == PromptKind::Clarify || offered).then_some((kind, r))
                            });
                        let Some((kind, prompt)) = found else {
                            return false;
                        };
                        let a = match kind {
                            PromptKind::Approval => Action::Approve {
                                prompt,
                                choice: answer,
                            },
                            PromptKind::Clarify => Action::Clarify { prompt, answer },
                        };
                        m.dispatch_to(&at.p, a);
                        true
                    })
                    .await;
                if ok == Some(true) {
                    yes()
                } else {
                    no("That question has already been answered.")
                }
            }
            Ask::File { at, name, data } => self.file(at, &name, &data).await,
            // Only a face Talaria made itself (found by name among them), read off the UI thread.
            Ask::Face { name } => {
                let path = self
                    .ask(move |m, _| phone::face_file(&m.buddy, &name))
                    .await
                    .flatten();
                let Some(path) = path else {
                    return no("No such face.");
                };
                match tokio::fs::read(&path).await {
                    Ok(b) if b.len() <= 256 * 1024 => {
                        use base64::Engine;
                        json!({ "ok": true, "png": base64::engine::general_purpose::STANDARD.encode(b) })
                    }
                    _ => no("No such face."),
                }
            }
            Ask::Peek { panes } => tokio::task::spawn_blocking(move || {
                let text: serde_json::Map<String, Value> = panes
                    .into_iter()
                    .filter_map(|p| {
                        let path = talaria_terminal::hosts::socket_for(&p);
                        let t = talaria_terminal::client::peek(&path, &p).ok()?;
                        Some((p, t.into()))
                    })
                    .collect();
                json!({ "ok": true, "text": text })
            })
            .await
            .unwrap_or_else(|_| no("Could not read the terminals.")),
            Ask::End { pane } => {
                let id = pane.clone();
                let listed = self
                    .ask(move |m, _| {
                        m.rex
                            .terminals
                            .list
                            .iter()
                            .any(|t| talaria_rex::is_embedded(&t.block_id) && t.panes.contains(&id))
                    })
                    .await;
                if listed != Some(true) {
                    return no("That terminal has ended.");
                }
                tokio::task::spawn_blocking(move || {
                    let path = talaria_terminal::hosts::socket_for(&pane);
                    talaria_terminal::client::close(&path, &pane)
                })
                .await
                .map_or_else(
                    |_| no("Could not end that terminal."),
                    |r| r.map_or_else(|e| no(&e), |()| yes()),
                )
            }
            Ask::Terminal {
                cwd,
                claude,
                branch,
            } => {
                let cwd = match branch {
                    Some(b) => match self.lane(None, cwd, b).await {
                        Ok(path) => path,
                        Err(e) => return no(&e),
                    },
                    None => cwd,
                };
                tokio::task::spawn_blocking(move || {
                    use talaria_terminal::{client, wire::Size};
                    let opened = std::env::current_exe()
                        .map_err(|e| e.to_string())
                        .and_then(|exe| talaria_terminal::hosts::ensure_current(&exe))
                        .and_then(|path| {
                            let (label, run) = if claude {
                                ("Claude Code", Some("claude"))
                            } else {
                                ("Terminal", None)
                            };
                            let size = Size {
                                cols: 49,
                                rows: 36,
                                cell_w: 8,
                                cell_h: 16,
                            };
                            client::open(&path, &cwd, label, run, size)
                        });
                    match opened {
                        Ok(id) => json!({ "ok": true, "pane": id }),
                        Err(e) => json!({ "ok": false, "error": e }),
                    }
                })
                .await
                .unwrap_or_else(|_| no("Could not open a terminal."))
            }
        }
    }

    /// A worktree for `branch` beside `repo`, made as the window makes one; its project takes the folder.
    async fn lane(
        &self,
        p: Option<String>,
        repo: String,
        branch: String,
    ) -> Result<String, String> {
        let from = repo.clone();
        let path = tokio::task::spawn_blocking(move || {
            talaria_core::worktree::add(std::path::Path::new(&from), &branch)
        })
        .await
        .map_err(|_| "Could not make the branch.".to_owned())??
        .to_string_lossy()
        .into_owned();
        let made = path.clone();
        self.ask(move |m, _| {
            let st = match &p {
                Some(p) => m.profile_state(p),
                None => m
                    .all_states()
                    .find(|s| talaria_core::machines::split(&s.profile).1.is_none()),
            };
            let Some(st) = st else { return };
            let owner = st.projects.iter().flatten().find(|x| {
                !x.is_auto && (x.path.as_ref() == Some(&repo) || x.folders.contains(&repo))
            });
            if let Some(x) = owner {
                if !x.folders.iter().any(|f| talaria_rex::is_under(&made, f)) {
                    let a = Action::AddProjectFolder {
                        id: x.id.clone(),
                        path: made,
                    };
                    m.dispatch_to(&st.profile, a);
                }
            }
        })
        .await;
        Ok(path)
    }

    /// Keeps a file a phone sent. A photo is handed to its session; another file's path comes back, to
    /// be named in a message or a terminal on this Mac.
    async fn file(&self, at: Option<At>, name: &str, data: &str) -> Value {
        use base64::Engine;
        let no = |e: &str| json!({ "ok": false, "error": e });
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else {
            return no("That file did not arrive whole.");
        };
        let name: String = name
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || "._-".contains(c) {
                    c
                } else {
                    '-'
                }
            })
            .take(80)
            .collect();
        let name = match name.trim_start_matches('.') {
            "" => "file",
            n => n,
        };
        let dir = files_dir();
        let made = std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let path = dir.join(format!("{stamp}-{name}"));
        if made.and_then(|()| write_private(&path, &bytes)).is_err() {
            return no("Your Mac could not save that file.");
        }
        let path = path.to_string_lossy().into_owned();
        let photo = [".png", ".jpg", ".jpeg", ".gif", ".webp"]
            .iter()
            .any(|e| name.to_lowercase().ends_with(e));
        match at {
            Some(at) if photo => {
                self.ask(move |m, _| {
                    m.dispatch_to(
                        &at.p,
                        Action::AttachImage {
                            session_id: at.id,
                            path,
                        },
                    )
                })
                .await;
                json!({ "ok": true, "photo": true })
            }
            _ => json!({ "ok": true, "path": path }),
        }
    }

    /// One terminal, at the phone's size: from here the host's own frames, both ways.
    async fn terminal(
        &self,
        pane: &str,
        h: &Hello,
        mut r: impl AsyncBufRead + Unpin,
        mut w: impl AsyncWriteExt + Unpin,
    ) -> std::io::Result<()> {
        use talaria_terminal::wire;
        let id = pane.to_owned();
        let listed = self
            .ask(move |m, _| m.rex.terminals.list.iter().any(|t| t.panes.contains(&id)))
            .await;
        let size = wire::Size {
            cols: h.cols,
            rows: h.rows,
            cell_w: 8,
            cell_h: 16,
        };
        let gone = json!({ "ok": false, "error": "That terminal has ended." });
        // One the phone has just opened may not be listed yet.
        if listed != Some(true) {
            let id = pane.to_owned();
            let there = tokio::task::spawn_blocking(move || {
                talaria_terminal::hosts::list_all()
                    .iter()
                    .any(|t| t.id == id)
            });
            if !there.await.unwrap_or(false) {
                return send(&mut w, &gone).await;
            }
        }
        let at = {
            let p = pane.to_owned();
            tokio::task::spawn_blocking(move || talaria_terminal::hosts::socket_for(&p))
                .await
                .unwrap_or_else(|_| talaria_terminal::hosts::current())
        };
        let host = UnixStream::connect(at).await?;
        let (hr, mut hw) = host.into_split();
        let mut hr = BufReader::new(hr);
        let req = wire::Envelope {
            v: wire::VERSION,
            request: wire::Request::Attach {
                id: pane.to_owned(),
                size,
            },
        };
        send(&mut hw, &json!(req)).await?;
        let reply = line(&mut hr, wire::MAX_LINE).await?.unwrap_or_default();
        let reply: Value = serde_json::from_slice(&reply).unwrap_or_default();
        if reply["ok"] != true {
            return send(&mut w, &gone).await;
        }
        send(&mut w, &json!({ "ok": true })).await?;
        tokio::select! {
            r = tokio::io::copy_buf(&mut hr, &mut w) => r.map(|_| ()),
            r = tokio::io::copy_buf(&mut r, &mut hw) => r.map(|_| ()),
        }
    }
}

struct Stop(tokio::task::AbortHandle);
impl Drop for Stop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Returns once this phone (or every phone) is cut off.
async fn gone(cut: &mut broadcast::Receiver<String>, device: &str) {
    // Another Mac's connections are not phones: turning phones off or removing one leaves them.
    if device == PEER {
        return std::future::pending().await;
    }
    loop {
        match cut.recv().await {
            Ok(id) if id.is_empty() || id == device => return,
            // Too many at once to be sure: cut it off, and it connects again if it still may.
            Err(_) => return,
            Ok(_) => {}
        }
    }
}

/// One line of at most `max` bytes. None at the end, and for a line that is too long.
async fn line(r: &mut (impl AsyncBufRead + Unpin), max: usize) -> std::io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    (&mut *r)
        .take(max as u64)
        .read_until(b'\n', &mut buf)
        .await?;
    Ok((buf.pop() == Some(b'\n')).then_some(buf))
}

async fn send(w: &mut (impl AsyncWriteExt + Unpin), v: &Value) -> std::io::Result<()> {
    let mut b = v.to_string().into_bytes();
    b.push(b'\n');
    // A large page may take long over a slow line: only a line that stands still is given up on.
    for part in b.chunks(32 * 1024) {
        tokio::time::timeout(PATIENCE, w.write_all(part))
            .await
            .unwrap_or_else(|_| Err(std::io::ErrorKind::TimedOut.into()))?;
    }
    Ok(())
}

fn socket_path() -> PathBuf {
    state_dir().join("phone.sock")
}

/// For trying the phone app in a simulator, which cannot scan: a debug build writes the code to a file
/// named by `TALARIA_PHONE_CODE`. A release build has no such thing.
#[cfg(debug_assertions)]
fn test_code(hub: &Arc<Hub>, address: &str) {
    if let Some(f) = std::env::var_os("TALARIA_PHONE_CODE") {
        hub.new_code();
        let text = hub
            .state
            .lock()
            .unwrap()
            .code
            .as_ref()
            .map(|c| c.text(address));
        let _ = write_private(
            std::path::Path::new(&f),
            text.unwrap_or_default().as_bytes(),
        );
    }
}
#[cfg(not(debug_assertions))]
fn test_code(_: &Arc<Hub>, _: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A removed phone loses its list connection and its terminal at once; another phone keeps its own.
    #[tokio::test]
    async fn a_removed_phone_is_cut_off() {
        let (ui, _ui) = mpsc::unbounded_channel();
        let (calls, _calls) = mpsc::unbounded_channel(); // the window never answers here
        let hub = Arc::new(Hub {
            ui,
            calls,
            changed: watch::channel(0).0,
            cut: broadcast::channel(16).0,
            state: Mutex::default(),
        });
        let pair = |name: &str| {
            let mut code = Some(Code::new(now()));
            let text: Value = serde_json::from_str(&code.as_ref().unwrap().text("")).unwrap();
            let hello = Hello {
                pair: text["s"].as_str().map(str::to_owned),
                name: name.into(),
                ..Hello::default()
            };
            let mut s = hub.state.lock().unwrap();
            s.config.enabled = true;
            s.config.admit(&hello, &mut code, now()).unwrap()
        };
        let (lost, kept) = (pair("lost"), pair("kept"));
        let mut lines = Vec::new();
        for (who, terminal) in [(&lost, None), (&lost, Some("x")), (&kept, None)] {
            let (mut a, b) = UnixStream::pair().unwrap();
            tokio::spawn(hub.clone().phone(b, false));
            let hello = json!({ "token": who.token, "terminal": terminal });
            send(&mut a, &hello).await.unwrap();
            lines.push(BufReader::new(a));
        }
        for i in [0, 2] {
            let hi = line(&mut lines[i], 4096).await.unwrap().unwrap();
            assert!(String::from_utf8(hi).unwrap().contains("\"ok\":true"));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        hub.cut.send(lost.device.clone()).unwrap();
        for i in [0, 1] {
            let got = tokio::time::timeout(Duration::from_secs(2), line(&mut lines[i], 4096)).await;
            assert_eq!(got.expect("cut off").unwrap_or(None), None);
        }
        let still = tokio::time::timeout(Duration::from_millis(300), line(&mut lines[2], 4096));
        assert!(still.await.is_err(), "the other phone stays");
    }

    async fn reply(r: &mut BufReader<UnixStream>) -> Value {
        let l = tokio::time::timeout(Duration::from_secs(2), line(r, 1 << 20))
            .await
            .expect("an answer")
            .unwrap()
            .unwrap();
        serde_json::from_slice(&l).unwrap()
    }

    /// Another Mac needs no pairing: `peer.sock` admits it, whether or not phones are allowed in. A
    /// phone with no token is still turned away. (What each may ask is `Ask::for_peer`/`for_phone`,
    /// tested in talaria-core; a connection's requests need the window, which a test has not.)
    #[tokio::test]
    async fn another_mac_needs_no_pairing() {
        let (ui, _ui) = mpsc::unbounded_channel();
        let (calls, _calls) = mpsc::unbounded_channel();
        let hub = Arc::new(Hub {
            ui,
            calls,
            changed: watch::channel(0).0,
            cut: broadcast::channel(16).0,
            state: Mutex::default(),
        });
        for enabled in [false, true] {
            hub.state.lock().unwrap().config.enabled = enabled;
            let (mut a, b) = UnixStream::pair().unwrap();
            tokio::spawn(hub.clone().phone(b, true));
            send(&mut a, &json!({ "v": 1 })).await.unwrap();
            let v = reply(&mut BufReader::new(a)).await;
            assert_eq!(v["ok"], true, "another Mac, phones allowed: {enabled}");

            let (mut a, b) = UnixStream::pair().unwrap();
            tokio::spawn(hub.clone().phone(b, false));
            send(&mut a, &json!({ "v": 1 })).await.unwrap();
            let v = reply(&mut BufReader::new(a)).await;
            assert_eq!(v["ok"], false, "a phone needs its token");
        }
        assert!(
            hub.state.lock().unwrap().connected.is_empty(),
            "not listed as a phone"
        );
    }
}
