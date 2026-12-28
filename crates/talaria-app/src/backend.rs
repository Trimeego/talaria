//! Runs [`Action`]s against the gateway and reports results as [`UiUpdate`]s. The only place the
//! app touches the supervisor.

use std::{sync::Arc, time::Duration};

use talaria_core::machines::{Remotes, SshHost};
use talaria_core::manage::Panel;
use talaria_core::{
    app::{parse_profiles, AppState, ProfileInfo, DEFAULT_PROFILE},
    session::Settled,
    store::{Persisted, ProfileSaved, Store},
};
use talaria_gateway::ssh::SshAttacher;
use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    mutate::{mutate, MutateOutcome, Mutation, MutationIntent},
    prompt::{
        respond_approval, respond_clarify, submit_until_settled, PromptIntent, SubmitOutcome,
    },
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{
    methods::{ImageAttachBytes, PromptSteerQueued, SessionCreate, SessionInterrupt, SessionList},
    types::{
        CanonicalControlParams, CanonicalCreateParams, CanonicalListParams, CanonicalSnapshot,
        CanonicalSteerQueuedParams, ImageAttachBytesParams,
    },
};
use talaria_ui::{Action, Dispatch};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

type Apply = Box<dyn FnOnce(&mut AppState) + Send>;

/// A change to app state, produced off the UI thread.
pub mod artifacts;
mod setup;

pub enum UiUpdate {
    /// A change to one profile's state. Applied to that profile's state whether or not it is on screen.
    State { profile: String, apply: Apply },
    /// The profiles one machine's `profiles.list` reported (None: this Mac).
    Profiles(Option<String>, Vec<ProfileInfo>),
    /// The window layout and sidebar grouping saved by the last run.
    View(talaria_core::projects::ViewPrefs),
    /// The saved model icons, at launch.
    ModelIcons(talaria_core::model_icons::ModelIcons),
    /// The chosen code editor: at launch, and when it changes.
    Editor(talaria_core::code_editors::EditorView),
    /// Why the editor just typed was not taken (the one before stays).
    EditorNote(String),
    /// The saved pane layouts of Talaria's terminals, at launch.
    Panes(std::collections::BTreeMap<String, talaria_core::panes::PaneTree>),
    /// The names the user gave terminals, at launch.
    TerminalNames(std::collections::BTreeMap<String, String>),
    /// The SSH remotes, and the hosts `~/.ssh/config` names (suggestions for adding one).
    Machines(Vec<SshHost>, Vec<String>),
    /// Show this profile (restored from the last run).
    Show(String),
    /// A change to what Talaria knows of this Mac's terminals (Rex's and its own).
    Rex(RexApply),
    /// Show one of Talaria's own terminals in the main pane, by block id.
    ShowTerminal(String),
    /// A change to what Talaria knows of project tools (ADR 0015).
    Tools(ToolsApply),
    /// A change to what Talaria knows of the ESP Buddy (ADR 0017). Changed settings are saved.
    Buddy(BuddyApply),
    /// A change to what Talaria knows of paired phones (ADR 0019).
    Phone(Box<dyn FnOnce(&mut talaria_core::phone::View) + Send>),
    /// A made-up voice state, for a demo (the real one is kept where the window is, `voice`).
    Voice(Box<dyn FnOnce(&mut talaria_core::voice::settings::View) + Send>),
    /// A change to what Talaria knows of Talaria on the SSH remotes (ADR 0020).
    Peers(Box<dyn FnOnce(&mut talaria_core::peers::Peers) + Send>),
    /// A change to what Talaria knows of project tools' dashboards (ADR 0021).
    Apps(Box<dyn FnOnce(&mut talaria_core::mcp_app::AppsView) + Send>),
    /// The dashboards allowed in any of this Mac's profiles.
    Approvals(tokio::sync::oneshot::Sender<talaria_core::mcp_app::Approvals>),
    /// Show a project tool's dashboard in the main pane (a demo opens one on launch).
    ShowApp(talaria_core::mcp_app::Shown),
}

pub type BuddyApply = Box<dyn FnOnce(&mut talaria_core::buddy::View) + Send>;

pub type ToolsApply = Box<dyn FnOnce(&mut talaria_core::project_tools::ToolsView) + Send>;

pub type RexApply = Box<dyn FnOnce(&mut talaria_core::terminals::RexView) + Send>;

impl UiUpdate {
    /// A state change; [`Ui::send`] stamps it with its profile.
    fn new(f: impl FnOnce(&mut AppState) + Send + 'static) -> Self {
        Self::State {
            profile: String::new(),
            apply: Box::new(f),
        }
    }
    pub fn from_box(f: Apply) -> Self {
        Self::State {
            profile: DEFAULT_PROFILE.to_owned(),
            apply: f,
        }
    }
}

/// The channel to the UI for one profile's connection: whatever it sends lands on that profile's state.
#[derive(Clone)]
pub struct Ui {
    tx: UnboundedSender<UiUpdate>,
    profile: String,
}

impl Ui {
    fn new(tx: UnboundedSender<UiUpdate>, profile: &str) -> Self {
        Self {
            tx,
            profile: profile.to_owned(),
        }
    }

    fn send(&self, mut u: UiUpdate) -> Result<(), ()> {
        if let UiUpdate::State { profile, .. } = &mut u {
            if profile.is_empty() {
                *profile = self.profile.clone();
            }
        }
        self.tx.send(u).map_err(|_| ())
    }
}

/// What the writer is told: one profile's unsent messages and drafts, or which profile is on screen.
enum PersistMsg {
    State(String, Box<Persisted>),
    Active(String),
    View(talaria_core::projects::ViewPrefs),
    RexSession(String, String),
    ModelIcons(talaria_core::model_icons::ModelIcons),
    ToolPins(std::collections::BTreeMap<String, String>),
    Editor(Option<std::path::PathBuf>),
    Panes(std::collections::BTreeMap<String, talaria_core::panes::PaneTree>),
    TerminalNames(std::collections::BTreeMap<String, String>),
}

static PERSIST: std::sync::OnceLock<UnboundedSender<PersistMsg>> = std::sync::OnceLock::new();

/// SSH control sockets: in the per-user temporary folder (private, and a fixed short length on
/// macOS), not under Application Support, whose path has a space and grows with the user name.
fn ssh_control_dir() -> std::path::PathBuf {
    talaria_core::peers::control_dir()
}

/// Where Talaria keeps the SSH remotes the user added.
fn remotes_path() -> std::path::PathBuf {
    state_dir().join("remotes.json")
}

/// The concrete hosts in `~/.ssh/config`, read fresh (suggestions only; ssh reads its config itself).
fn ssh_suggestions() -> Vec<String> {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    std::fs::read_to_string(home.join(".ssh/config"))
        .map(|t| talaria_core::machines::ssh_config_hosts(&t))
        .unwrap_or_default()
}

pub fn state_dir() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    home.join("Library/Application Support/Talaria")
}

/// Asks the writer to save this profile's unsent messages and drafts.
fn persist(ui: &Ui) {
    let _ = ui.send(UiUpdate::new(|s| {
        if let Some(tx) = PERSIST.get() {
            let _ = tx.send(PersistMsg::State(
                s.profile.clone(),
                Box::new(s.persisted()),
            ));
        }
    }));
}

/// Each connection's ticket source for the REST API, by profile key, with Hermes's profile name.
type TicketMap = std::collections::HashMap<String, (String, Arc<talaria_gateway::rest::Tickets>)>;
static TICKETS: std::sync::LazyLock<std::sync::Mutex<TicketMap>> =
    std::sync::LazyLock::new(Default::default);

/// A REST client for this connection, built from the URL it is connected on now (an SSH forward's
/// port changes with each reconnect).
fn rest(ui: &Ui, sup: &Supervisor) -> Result<talaria_gateway::rest::Rest, String> {
    let (name, tickets) = TICKETS
        .lock()
        .unwrap()
        .get(&ui.profile)
        .cloned()
        .ok_or_else(|| "Not available for this profile.".to_owned())?;
    let url = sup
        .gateway_url()
        .ok_or_else(|| "Not connected to Hermes.".to_owned())?;
    talaria_gateway::rest::Rest::new(&url, &name, tickets).map_err(|e| e.to_string())
}

const SUBMIT_PATIENCE: Duration = Duration::from_secs(120);

/// One gateway connection per profile, created the first time the profile is used.
struct Hub {
    ui: UnboundedSender<UiUpdate>,
    sups: std::sync::Mutex<std::collections::HashMap<String, Arc<Supervisor>>>,
    /// Unsent messages from the last run, by profile, resent once that profile connects.
    restored: Arc<std::sync::Mutex<std::collections::HashMap<String, Vec<PromptIntent>>>>,
    /// Drafts and Inbox state from the last run, by profile, given back when the profile is first used.
    saved: std::sync::Mutex<std::collections::BTreeMap<String, ProfileSaved>>,
    /// The SSH remotes the user added.
    remotes: std::sync::Mutex<Remotes>,
    /// Each remote's attacher by alias, kept to close its tunnel and control connection.
    tunnels: std::sync::Mutex<std::collections::HashMap<String, SshAttacher>>,
}

impl Hub {
    /// Closes every connection to a remote, and its tunnel and control connection.
    async fn forget_machine(&self, alias: &str) {
        let gone: Vec<Arc<Supervisor>> = {
            let mut sups = self.sups.lock().unwrap();
            let keys: Vec<String> = sups
                .keys()
                .filter(|k| talaria_core::machines::split(k).1 == Some(alias))
                .cloned()
                .collect();
            let mut tickets = TICKETS.lock().unwrap();
            for k in &keys {
                // Dropping the ticket source ends its ssh process.
                tickets.remove(k);
            }
            keys.into_iter().filter_map(|k| sups.remove(&k)).collect()
        };
        for s in gone {
            s.shutdown();
        }
        crate::peers::forget(alias);
        let tunnel = self.tunnels.lock().unwrap().remove(alias);
        if let Some(t) = tunnel {
            t.disconnect().await;
        }
    }

    /// The supervisor for `profile`, started if this is its first use.
    fn ensure(&self, profile: &str) -> Arc<Supervisor> {
        let mut sups = self.sups.lock().unwrap();
        if let Some(s) = sups.get(profile) {
            return s.clone();
        }
        let (name, machine) = talaria_core::machines::split(profile);
        let named = (name != DEFAULT_PROFILE).then(|| name.to_owned());
        let cfg = SupervisorConfig {
            profile: named.clone(),
            ..SupervisorConfig::default()
        };
        let tickets = match machine {
            None => talaria_gateway::rest::Tickets::local(named.clone()),
            Some(_) => None,
        };
        let mut tickets = tickets.map(Arc::new);
        let (sup, msgs) = match machine {
            None => Supervisor::spawn(
                WsConnector {
                    attacher: LocalAttacher {
                        profile: named,
                        ..LocalAttacher::default()
                    },
                },
                cfg,
            ),
            Some(alias) => {
                // A remote not (or no longer) in the list still gets a working attacher under its alias.
                let host = self
                    .remotes
                    .lock()
                    .unwrap()
                    .find(alias)
                    .cloned()
                    .unwrap_or(SshHost {
                        name: alias.to_owned(),
                        alias: alias.to_owned(),
                        hermes: None,
                        hermes_home: None,
                        auto_connect: false,
                    });
                let mut attacher = SshAttacher::new(host, ssh_control_dir());
                attacher.profile = named;
                // For tests: another ssh (scripts/fake_ssh.py stands in for a remote).
                if let Some(ssh) = std::env::var_os("TALARIA_SSH") {
                    attacher.ssh = ssh.into();
                }
                // Tickets for the REST API come from the same remote profile, over the same
                // control connection; requests go through the forwarded port (ADR 0014).
                let (program, args) = attacher.tickets_command();
                tickets = Some(Arc::new(talaria_gateway::rest::Tickets::command(
                    program, args,
                )));
                self.tunnels
                    .lock()
                    .unwrap()
                    .entry(alias.to_owned())
                    .or_insert_with(|| attacher.clone());
                // Talaria there too, if it runs (ADR 0020): its terminals, over the same connection.
                crate::peers::follow(&attacher);
                // TRD: a dropped tunnel retries with backoff, capped at 60 s.
                let cfg = SupervisorConfig {
                    backoff_max: Duration::from_secs(60),
                    ..cfg
                };
                Supervisor::spawn(WsConnector { attacher }, cfg)
            }
        };
        let sup = Arc::new(sup);
        sups.insert(profile.to_owned(), sup.clone());
        if let Some(t) = tickets {
            TICKETS
                .lock()
                .unwrap()
                .insert(profile.to_owned(), (name.to_owned(), t));
        }
        // Before any gateway message, so the first save of this profile already includes them.
        if let Some(ps) = self.saved.lock().unwrap().remove(profile) {
            let _ = Ui::new(self.ui.clone(), profile).send(UiUpdate::new(move |s| {
                s.drafts = ps.drafts.into_iter().collect();
                s.inbox_seen = ps.inbox_seen;
                s.dismissed_runs = ps.dismissed_runs;
                s.dismissed_sessions = ps.dismissed_sessions;
                s.dismissed_artifacts = ps.dismissed_artifacts;
                s.artifacts_seeded = ps.artifacts_seeded;
                s.cards_seeded = ps.cards_seeded;
                s.hidden_groups = ps.hidden_groups;
                s.folded_projects = ps.folded_projects;
                s.row_orders = ps.row_orders;
                s.project_icons = ps.project_icons;
                s.models = ps.models;
                s.unseen = ps.unseen;
                s.reply_counts = ps.reply_counts;
                if s.artifacts.list.is_empty() {
                    s.artifacts.list = ps.pinned_artifacts;
                }
                s.artifacts.approvals = ps.artifact_approvals;
                s.app_approvals = ps.app_approvals;
            }));
        }
        self.forward(profile, sup.clone(), msgs);
        sup
    }

    /// Gateway messages -> that profile's state. A server request is answered here, never shown.
    fn forward(
        &self,
        profile: &str,
        sup: Arc<Supervisor>,
        mut msgs: tokio::sync::mpsc::UnboundedReceiver<Msg>,
    ) {
        let ui = Ui::new(self.ui.clone(), profile);
        let raw_ui = self.ui.clone();
        let restored = self.restored.clone();
        let profile = profile.to_owned();
        // A burst of change signals becomes one list refresh shortly after the first.
        let refresh_pending = Arc::new(std::sync::atomic::AtomicBool::new(false));
        artifacts::poll(artifacts::weak(&sup), ui.clone());
        tokio::spawn(async move {
            while let Some(msg) = msgs.recv().await {
                let connected = matches!(&msg, Msg::State(ConnState::Connected { .. }));
                match msg {
                    Msg::ServerRequest(req) => {
                        // Canonical approvals and clarifies are events; a legacy request carries nothing
                        // this client can show, so it is declined once, explicitly.
                        let _ = req.decline("Talaria does not handle this request");
                    }
                    Msg::Event { frame, .. }
                        if frame.kind == "cron.changed" || frame.kind == "sessions.changed" =>
                    {
                        // Another client started, renamed or ended a session, or the cron store moved
                        // (a job added elsewhere, or a run started or finished).
                        let cron = frame.kind == "cron.changed";
                        let (sup, ui) = (sup.clone(), ui.clone());
                        let pending = refresh_pending.clone();
                        tokio::spawn(async move {
                            if cron {
                                load_panel(&sup, &ui, Panel::Scheduled).await;
                                // A scheduled run may have refreshed a dashboard.
                                artifacts::refresh(&sup, &ui).await;
                            }
                            if pending.swap(true, std::sync::atomic::Ordering::AcqRel) {
                                return; // a refresh is already on its way
                            }
                            tokio::time::sleep(Duration::from_millis(300)).await;
                            pending.store(false, std::sync::atomic::Ordering::Release);
                            refresh_list(&sup, &ui).await;
                        });
                    }
                    other => {
                        let started = match &other {
                            Msg::Event { frame, .. } if frame.kind == "message.start" => {
                                frame.session_id.clone()
                            }
                            _ => None,
                        };
                        // Usage: the live figures ride `session.usage` and `message.complete`; a
                        // finished reply also moved the stored counters and cost.
                        if let Msg::Event { frame, .. } = &other {
                            let live =
                                matches!(frame.kind.as_str(), "session.usage" | "message.complete");
                            if let (true, Some(sid)) = (live, frame.session_id.clone()) {
                                if let Some(u) =
                                    frame.payload.get("usage").filter(|u| u.is_object())
                                {
                                    let (u, sid) = (u.clone(), sid.clone());
                                    let _ = ui.send(UiUpdate::new(move |s| {
                                        s.session_usage.entry(sid).or_default().apply_live(&u);
                                    }));
                                }
                                if frame.kind == "message.complete" {
                                    let (sup, ui) = (sup.clone(), ui.clone());
                                    tokio::spawn(async move {
                                        refresh_session_usage(&sup, &ui, &sid).await
                                    });
                                }
                            }
                        }
                        let completed = matches!(&other,
                            Msg::Event { frame, .. } if frame.kind == "message.complete");
                        let _ = ui.send(UiUpdate::new(move |s| {
                            let _ = s.apply(other);
                        }));
                        if completed {
                            persist(&ui); // an unseen reply survives a restart
                                          // The turn may have made or changed an artifact.
                            let (sup, ui) = (sup.clone(), ui.clone());
                            tokio::spawn(async move { artifacts::refresh(&sup, &ui).await });
                        }
                        if let Some(sid) =
                            started.filter(|s| QUEUED.lock().unwrap().contains_key(s))
                        {
                            let (sup, ui) = (sup.clone(), ui.clone());
                            tokio::spawn(async move { check_queued(&sup, &ui, &sid).await });
                        }
                    }
                }
                if connected {
                    refresh_list(&sup, &ui).await;
                    {
                        let (sup, ui) = (sup.clone(), ui.clone());
                        tokio::spawn(async move { artifacts::refresh(&sup, &ui).await });
                    }
                    {
                        let (sup, ui) = (sup.clone(), ui.clone());
                        tokio::spawn(async move { setup::default_helper(&sup, &ui).await });
                    }
                    let machine = talaria_core::machines::split(&profile).1.map(str::to_owned);
                    refresh_profiles(&sup, &raw_ui, machine).await;
                    // Resend what a previous run left unconfirmed, once; the gateway dedupes by input_id.
                    let pending = restored
                        .lock()
                        .unwrap()
                        .remove(&profile)
                        .unwrap_or_default();
                    for intent in pending {
                        let (sup, ui) = (sup.clone(), ui.clone());
                        tokio::spawn(async move {
                            // The gateway only accepts input for a session this connection has resumed.
                            open(&sup, &ui, &intent.session_id).await;
                            send_intent(&sup, &ui, intent).await
                        });
                    }
                }
            }
        });
    }
}

/// What `profiles.list` says; any connected gateway lists them all.
async fn refresh_profiles(
    sup: &Supervisor,
    ui: &UnboundedSender<UiUpdate>,
    machine: Option<String>,
) {
    let Some(rpc) = sup.rpc() else { return };
    match rpc
        .call_raw(
            "profiles.list",
            serde_json::json!({}),
            Duration::from_secs(20),
        )
        .await
    {
        Ok(v) => {
            let _ = ui.send(UiUpdate::Profiles(machine, parse_profiles(&v)));
        }
        Err(e) => tracing::warn!("profiles.list failed: {e}"),
    }
}

pub async fn run(mut actions: UnboundedReceiver<Dispatch>, ui: UnboundedSender<UiUpdate>) {
    // Durable state: unsent messages (resent with their original input_id) and drafts.
    let store = Store::new(&state_dir());
    let mut saved = store.load();
    let start = saved
        .active_profile
        .clone()
        .filter(|p| talaria_core::machines::is_valid_key(p))
        .unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
    saved.migrate_drafts(&start);
    let (persist_tx, mut persist_rx) = tokio::sync::mpsc::unbounded_channel::<PersistMsg>();
    // The writer starts from what was loaded, so a profile not used this run keeps what it had.
    let mut per_profile: std::collections::BTreeMap<String, ProfileSaved> = saved.profiles.clone();
    let mut unsent_by: std::collections::BTreeMap<String, Vec<talaria_core::store::IntentRecord>> =
        Default::default();
    for r in &saved.unsent {
        unsent_by
            .entry(r.profile.clone())
            .or_default()
            .push(r.clone());
    }
    let first_active = saved.active_profile.clone();
    let mut view = saved.view;
    view.migrate();
    let mut rex_sessions = saved.rex_sessions.clone();
    let mut model_icons = saved.model_icons.clone();
    let _ = ui.send(UiUpdate::ModelIcons(model_icons.clone()));
    let mut editor = saved.editor.clone();
    let _ = ui.send(UiUpdate::Editor(talaria_core::code_editors::EditorView {
        program: editor.clone(),
        ..Default::default()
    }));
    let mut tool_pins = saved.tool_pins.clone();
    load_tools(&ui, &tool_pins);
    let mut terminal_panes = saved.terminal_panes.clone();
    let _ = ui.send(UiUpdate::Panes(terminal_panes.clone()));
    let mut terminal_names = saved.terminal_names.clone();
    let _ = ui.send(UiUpdate::TerminalNames(terminal_names.clone()));
    start_rex(ui.clone(), saved.rex_sessions.clone());
    start_embedded(ui.clone());
    crate::buddy::start(&ui);
    let _ = ui.send(UiUpdate::View(view));
    tokio::spawn(async move {
        let mut active: Option<String> = first_active;
        let mut last: Option<Persisted> = None;
        while let Some(first) = persist_rx.recv().await {
            let mut batch = vec![first];
            while let Ok(newer) = persist_rx.try_recv() {
                batch.push(newer); // only the latest per profile matters
            }
            for m in batch {
                match m {
                    PersistMsg::State(p, mut st) => {
                        per_profile.insert(p.clone(), st.profiles.remove(&p).unwrap_or_default());
                        unsent_by.insert(p, st.unsent);
                    }
                    PersistMsg::Active(p) => active = Some(p),
                    PersistMsg::View(v) => view = v,
                    PersistMsg::RexSession(k, s) => {
                        rex_sessions.insert(k, s);
                    }
                    PersistMsg::ModelIcons(icons) => model_icons = icons,
                    PersistMsg::ToolPins(p) => tool_pins = p,
                    PersistMsg::Editor(p) => editor = p,
                    PersistMsg::Panes(p) => terminal_panes = p,
                    PersistMsg::TerminalNames(n) => terminal_names = n,
                }
            }
            let mut merged = Persisted {
                active_profile: active.clone(),
                view,
                rex_sessions: rex_sessions.clone(),
                model_icons: model_icons.clone(),
                terminal_panes: terminal_panes.clone(),
                terminal_names: terminal_names.clone(),
                tool_pins: tool_pins.clone(),
                editor: editor.clone(),
                ..Persisted::default()
            };
            merged.unsent = unsent_by.values().flatten().cloned().collect();
            merged.profiles = per_profile
                .iter()
                .filter(|(_, ps)| **ps != ProfileSaved::default())
                .map(|(p, ps)| (p.clone(), ps.clone()))
                .collect();
            if last.as_ref() != Some(&merged) {
                match store.save(&merged) {
                    Ok(()) => last = Some(merged),
                    Err(e) => tracing::warn!("could not save state: {e}"),
                }
            }
        }
    });
    PERSIST.get_or_init(|| persist_tx);

    // Unsent messages by profile. A profile with some is connected at launch so they are resent.
    let mut by_profile: std::collections::HashMap<String, Vec<PromptIntent>> = Default::default();
    for r in saved.unsent.iter().cloned() {
        by_profile
            .entry(r.profile.clone())
            .or_default()
            .push(r.into());
    }
    let hub = Arc::new(Hub {
        ui: ui.clone(),
        sups: Default::default(),
        restored: Arc::new(std::sync::Mutex::new(by_profile.clone())),
        saved: std::sync::Mutex::new(saved.profiles.clone()),
        remotes: std::sync::Mutex::new(Remotes::load(&remotes_path())),
        tunnels: Default::default(),
    });
    let send_machines = {
        let (hub, ui) = (hub.clone(), ui.clone());
        move || {
            let hosts = hub.remotes.lock().unwrap().hosts.clone();
            let _ = ui.send(UiUpdate::Machines(hosts, ssh_suggestions()));
        }
    };
    send_machines();
    for (profile, intents) in &by_profile {
        let intents = intents.clone();
        let _ = Ui::new(ui.clone(), profile).send(UiUpdate::new(move |s| {
            for i in &intents {
                s.session_mut(&i.session_id).restore_intent(i);
            }
        }));
    }
    if start != DEFAULT_PROFILE {
        let _ = ui.send(UiUpdate::Show(start.clone()));
    }
    hub.ensure(&start);
    for profile in by_profile.keys() {
        hub.ensure(profile);
    }
    let auto: Vec<String> = hub
        .remotes
        .lock()
        .unwrap()
        .hosts
        .iter()
        .filter(|h| h.auto_connect)
        .map(|h| talaria_core::machines::key(DEFAULT_PROFILE, Some(&h.alias)))
        .collect();
    for k in auto {
        hub.ensure(&k);
    }

    // An untouched Claude Code skill from an older Talaria is brought up to date (an edited one waits
    // for the user's click on Settings → Artifacts; nothing is installed unasked).
    tokio::task::spawn_blocking(|| {
        if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
            if talaria_core::claude_skill::keep_current(&home) {
                tracing::info!("updated the Claude Code skill for artifacts");
            }
        }
    });
    while let Some(Dispatch { profile, action }) = actions.recv().await {
        if !talaria_core::machines::is_valid_key(&profile) {
            tracing::warn!("dropping an action for an invalid profile name");
            continue;
        }
        // Project tools' dashboards belong to this Mac, not to a connection (ADR 0021).
        let Some(action) = crate::mcp_app::handle(action, &ui) else {
            continue;
        };
        // The remotes list belongs to no one connection.
        match action {
            Action::AllowApp { key, allowed } => {
                let pui = Ui::new(ui.clone(), &profile);
                let _ = pui.send(UiUpdate::new(move |s| {
                    if allowed {
                        s.app_approvals.insert(key);
                    } else {
                        s.app_approvals.remove(&key);
                    }
                }));
                persist(&pui);
                continue;
            }
            Action::AddRemote(host) => {
                let r = {
                    let mut remotes = hub.remotes.lock().unwrap();
                    remotes
                        .upsert(host.clone())
                        .map(|()| remotes.save(&remotes_path()))
                };
                match r {
                    Ok(Ok(())) => {
                        // An edited host reconnects with its new settings next time it is used.
                        hub.forget_machine(&host.alias).await;
                        if host.auto_connect {
                            hub.ensure(&talaria_core::machines::key(
                                DEFAULT_PROFILE,
                                Some(&host.alias),
                            ));
                        }
                    }
                    Ok(Err(e)) => tracing::warn!("could not save remotes: {e}"),
                    Err(p) => tracing::warn!("refused a remote: {p}"),
                }
                send_machines();
                continue;
            }
            Action::RemoveRemote(alias) => {
                {
                    let mut remotes = hub.remotes.lock().unwrap();
                    remotes.hosts.retain(|h| h.alias != alias);
                    if let Err(e) = remotes.save(&remotes_path()) {
                        tracing::warn!("could not save remotes: {e}");
                    }
                }
                hub.forget_machine(&alias).await;
                send_machines();
                continue;
            }
            Action::ShowPanel(Some(Panel::Machines)) => send_machines(),
            Action::SetView(v) => {
                if let Some(tx) = PERSIST.get() {
                    let _ = tx.send(PersistMsg::View(v));
                }
                continue;
            }
            Action::SetModelIcons(icons) => {
                if let Some(tx) = PERSIST.get() {
                    let _ = tx.send(PersistMsg::ModelIcons(icons));
                }
                continue;
            }
            Action::SetEditor(choice) => {
                // In order, off the dispatch loop: a login shell can take seconds to start.
                static CHOICES: std::sync::Mutex<()> = std::sync::Mutex::new(());
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || {
                    let _one = CHOICES.lock();
                    set_editor(&ui, choice)
                });
                continue;
            }
            Action::Buddy(a) => {
                crate::buddy::handle(a, &ui);
                continue;
            }
            Action::Phone(a) => {
                crate::phone::handle(a);
                continue;
            }
            Action::Voice(a) => {
                crate::voice::ask(a);
                continue;
            }
            Action::DetectTools { folders } => {
                let ui = ui.clone();
                tokio::spawn(detect_tools(ui, folders));
                continue;
            }
            Action::PinToolProgram { tool, path } => {
                let ui = ui.clone();
                tokio::spawn(pin_tool(ui, tool, path));
                continue;
            }
            Action::RunInBackground {
                root,
                label,
                line,
                terminal_label,
                command,
            } => {
                let ui = ui.clone();
                tokio::spawn(run_in_background(
                    ui,
                    root,
                    label,
                    line,
                    terminal_label,
                    command,
                ));
                continue;
            }
            Action::DismissToolRun(root) => {
                stop_tool_run(&root);
                let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
                    t.runs.remove(std::path::Path::new(&root));
                })));
                continue;
            }
            Action::RunInTerminal {
                cwd,
                label,
                command,
            } => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || run_in_terminal(&ui, &cwd, &label, &command));
                continue;
            }
            Action::RunSignin(id) => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || run_signin(&ui, &id));
                continue;
            }
            Action::InstallClaudeSkill => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || {
                    let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else {
                        return;
                    };
                    let failed = talaria_core::claude_skill::install(&home)
                        .err()
                        .map(|e| e.kind());
                    let st = talaria_core::claude_skill::state(&home);
                    let _ = ui.send(UiUpdate::new(move |s| {
                        s.artifacts.claude_skill = Some(st);
                        if let Some(kind) = failed {
                            s.artifacts.skill_note = Some(format!(
                                "Could not install the Claude Code skill ({kind:?})."
                            ));
                        }
                    }));
                });
                continue;
            }
            Action::InstallArtifactsPluginInTerminal => {
                let ui = ui.clone();
                // Hermes's own install runs on the Mac the profile lives on: this one only.
                let command = (!profile.contains('@'))
                    .then(|| talaria_core::artifacts::install_command(&profile));
                tokio::task::spawn_blocking(move || match (command, std::env::var("HOME")) {
                    (Some(c), Ok(home)) => {
                        open_embedded(&ui, &home, "Install the artifacts plugin", Some(&c))
                    }
                    _ => {
                        let _ = ui.send(UiUpdate::Rex(Box::new(|v| {
                            v.error = Some(
                                "Install the artifacts plugin on the Mac its profile is on.".into(),
                            )
                        })));
                    }
                });
                continue;
            }
            Action::InstallHermesInTerminal => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || {
                    if let Ok(home) = std::env::var("HOME") {
                        open_embedded(
                            &ui,
                            &home,
                            "Install Hermes",
                            Some(talaria_core::hermes_install::ONE_LINER),
                        );
                    }
                });
                continue;
            }
            Action::ProviderSetup(p) => {
                let ui = ui.clone();
                // `hermes model` saves what it sets up as the default: remember what was in use.
                let _ = ui.send(UiUpdate::new(|s| {
                    if let talaria_core::manage::Load::Ready(ps) = &s.manage.providers {
                        s.manage.default_before_setup = Some(
                            ps.iter()
                                .find(|p| p.current)
                                .map(|p| p.name.clone())
                                .unwrap_or_default(),
                        );
                    }
                }));
                // Hermes's setup runs on the Mac the profile lives on: this one only.
                let command = (!profile.contains('@'))
                    .then(|| talaria_core::manage::setup_command(&profile, &p))
                    .flatten();
                tokio::task::spawn_blocking(move || match (command, std::env::var("HOME")) {
                    (Some(c), Ok(home)) => {
                        open_embedded(&ui, &home, &format!("Set up {}", p.name), Some(&c))
                    }
                    _ => {
                        let _ = ui.send(UiUpdate::Rex(Box::new(|v| {
                            v.error =
                                Some("Set this provider up on the Mac its profile is on.".into())
                        })));
                    }
                });
                continue;
            }
            Action::NewTerminal {
                project,
                claude,
                cwd,
                ..
            } if talaria_core::machines::split(&profile).1.is_some() => {
                // A remote profile's project: a terminal of Talaria on that Mac (ADR 0020).
                let alias = talaria_core::machines::split(&profile)
                    .1
                    .unwrap_or_default()
                    .to_owned();
                let ui = ui.clone();
                tokio::spawn(async move {
                    new_remote_terminal(&ui, &alias, &project, claude, cwd).await
                });
                continue;
            }
            Action::CloseTerminal(block) if talaria_core::peers::machine_of(&block).is_some() => {
                let ui = ui.clone();
                tokio::spawn(async move { end_remote_terminal(&ui, &block).await });
                continue;
            }
            Action::NewTerminal {
                project,
                claude,
                embedded: true,
                cwd,
                ..
            } => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || new_embedded(&ui, &project, claude, cwd));
                continue;
            }
            Action::SetPanes(p) => {
                if let Some(tx) = PERSIST.get() {
                    let _ = tx.send(PersistMsg::Panes(p));
                }
                continue;
            }
            Action::SetTerminalNames(n) => {
                if let Some(tx) = PERSIST.get() {
                    let _ = tx.send(PersistMsg::TerminalNames(n));
                }
                continue;
            }
            Action::SplitTerminal { pane, size } => {
                let ui = ui.clone();
                tokio::task::spawn_blocking(move || {
                    let path = talaria_terminal::hosts::socket_for(&pane);
                    if let Err(e) = talaria_terminal::client::split(&path, &pane, size) {
                        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.pane_error = Some(e))));
                    }
                });
                continue;
            }
            Action::CloseTerminal(block) => {
                if let Some(id) = talaria_terminal::host_id(&block).map(str::to_owned) {
                    let ui = ui.clone();
                    tokio::task::spawn_blocking(move || {
                        if let Err(e) = talaria_terminal::client::close(
                            &talaria_terminal::hosts::socket_for(&id),
                            &id,
                        ) {
                            let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
                        }
                    });
                }
                continue;
            }
            Action::NewTerminal {
                project,
                claude,
                reuse,
                embedded: false,
                cwd,
            } => {
                let (ui, profile) = (ui.clone(), profile.clone());
                tokio::spawn(async move {
                    new_terminal(ui, &profile, project, claude, reuse, cwd).await
                });
                continue;
            }
            Action::FocusTerminal(t) => {
                let ui = ui.clone();
                tokio::spawn(async move {
                    let Some(hub) = REX.get() else { return };
                    if let Err(e) = hub.rex.focus(&t).await {
                        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
                    }
                });
                continue;
            }
            _ => {}
        }
        if matches!(action, Action::ConnectProfile) {
            if let Some(tx) = PERSIST.get() {
                let _ = tx.send(PersistMsg::Active(profile.clone()));
            }
            hub.ensure(&profile);
            continue;
        }
        let sup = hub.ensure(&profile);
        let ui = Ui::new(ui.clone(), &profile);
        // Counted here, in the order actions arrive, so a message sent right after a drop waits for it;
        // the count drops with the task, however it ends.
        let staging = match &action {
            Action::AttachImage { session_id, .. } => Some(Attaching::begin(session_id)),
            _ => None,
        };
        // Each action runs on its own task so a slow call never blocks the next click.
        tokio::spawn(async move {
            let _staging = staging;
            handle(action, sup, ui).await
        });
    }
}

/// Talaria's link to Rex: the binary, the project sessions it opened, and a nudge to list again.
struct RexHub {
    rex: talaria_rex::cli::Rex,
    sessions: std::sync::Mutex<std::collections::BTreeMap<String, String>>,
    relist: UnboundedSender<()>,
}

static REX: std::sync::OnceLock<RexHub> = std::sync::OnceLock::new();

/// Finds Rex and follows its terminals. The UI keeps its own copy, fed the same events (each applied
/// once here and once there), and a fresh list after anything structural.
fn start_rex(ui: UnboundedSender<UiUpdate>, sessions: std::collections::BTreeMap<String, String>) {
    let rex = talaria_rex::cli::Rex::find();
    let found = rex.is_some();
    let known = sessions.clone();
    let _ = ui.send(UiUpdate::Rex(Box::new(move |v| {
        v.sessions = known;
        if !found {
            v.available = Some(false);
        }
    })));
    let Some(rex) = rex else { return };
    let (relist, mut relist_rx) = tokio::sync::mpsc::unbounded_channel();
    let _ = REX.set(RexHub {
        rex: rex.clone(),
        sessions: std::sync::Mutex::new(sessions),
        relist,
    });
    let send = move |f: RexApply| {
        let _ = ui.send(UiUpdate::Rex(f));
    };
    tokio::spawn(async move {
        use talaria_rex::Event;
        let mut events = rex.follow();
        let mut ts = talaria_rex::Terminals::default();
        loop {
            // None: nothing to list; Some(true): read every terminal afresh.
            let mut need: Option<bool> = None;
            tokio::select! {
                ev = events.recv() => match ev {
                    None => return,
                    Some(Event::Resync) => need = Some(true),
                    Some(Event::Structure) => need = Some(false),
                    Some(ev) => {
                        if ts.apply(&ev) {
                            send(Box::new(move |v| {
                                v.terminals.apply(&ev);
                            }));
                        }
                    }
                },
                Some(()) = relist_rx.recv() => need = Some(false),
            }
            let Some(mut full) = need else { continue };
            // Let a burst (a tab opening fires several events) settle into one list.
            tokio::time::sleep(Duration::from_millis(250)).await;
            while let Ok(ev) = events.try_recv() {
                match ev {
                    Event::Resync => full = true,
                    Event::Structure => {}
                    ev => {
                        ts.apply(&ev);
                    }
                }
            }
            while relist_rx.try_recv().is_ok() {}
            let base = if full {
                talaria_rex::Terminals::default()
            } else {
                ts.clone()
            };
            // Events arriving during the list wait in the channel and are applied to it after.
            match rex.list_since(&base).await {
                Ok(fresh) => {
                    ts = fresh.clone();
                    send(Box::new(move |v| v.set(fresh)));
                }
                // Rex not running: no Rex terminals, and nothing wrong (it is optional).
                Err(e) if talaria_rex::cli::Rex::not_running(&e) => {
                    ts = talaria_rex::Terminals::default();
                    send(Box::new(move |v| {
                        v.available = Some(true);
                        v.set(talaria_rex::Terminals::default());
                    }));
                }
                Err(e) => {
                    send(Box::new(move |v| {
                        v.available = Some(true);
                        v.error = Some(e);
                    }));
                }
            }
        }
    });
}

/// Follows Talaria's own terminals (ADR 0011): every running host's, as one list, after each change and as
/// hosts come and go (the app starts this build's host when a terminal is opened).
pub fn start_embedded(ui: UnboundedSender<UiUpdate>) {
    std::thread::spawn(move || {
        let mut rx = talaria_terminal::hosts::watch_all();
        while let Some(list) = rx.blocking_recv() {
            let ts = talaria_rex::Terminals {
                list: talaria_terminal::fold(&list),
            };
            if ui
                .send(UiUpdate::Rex(Box::new(move |v| v.set_embedded(ts))))
                .is_err()
            {
                return;
            }
        }
    });
}

/// Stops the install that is running, if one is.
static INSTALL_CANCEL: std::sync::Mutex<Option<tokio::sync::watch::Sender<bool>>> =
    std::sync::Mutex::new(None);

/// An install's progress, onto the profile's state that asked for it.
struct InstallProgress(Ui);

impl crate::install::Progress for InstallProgress {
    fn update(&self, f: Box<dyn FnOnce(&mut talaria_core::hermes_install::Install) + Send>) {
        let _ = self.0.send(UiUpdate::new(move |s| f(&mut s.install)));
    }
}

/// Opens one of Talaria's own terminals in a project's folder (starting the host if it is not
/// running), then shows it. Claude Code is typed into the login shell, so the user's PATH applies.
/// Opens a terminal of Talaria on `alias`'s Mac in a project's folder there, and shows it (ADR 0020).
async fn new_remote_terminal(
    ui: &UnboundedSender<UiUpdate>,
    alias: &str,
    project: &talaria_core::projects::ProjectSummary,
    claude: bool,
    cwd: Option<String>,
) {
    let fail = |e: String| {
        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
    };
    let Some(dir) = cwd
        .or_else(|| project.path.clone())
        .or_else(|| project.folders.first().cloned())
    else {
        return fail("This project has no folder to open a terminal in.".into());
    };
    let ask = serde_json::json!({ "op": "terminal", "cwd": dir, "claude": claude });
    let v = crate::peers::ask(alias, ask).await;
    match v["pane"].as_str() {
        Some(pane) if v["ok"] == true && !pane.contains('@') => {
            let block = format!(
                "{}{}",
                talaria_terminal::PREFIX,
                talaria_core::peers::remote_id(pane, alias)
            );
            let _ = ui.send(UiUpdate::ShowTerminal(block));
        }
        _ => fail(
            v["error"]
                .as_str()
                .unwrap_or("Talaria on that Mac did not open a terminal.")
                .chars()
                .take(200)
                .collect(),
        ),
    }
}

/// Ends a terminal of Talaria on another Mac (every pane), by its remote block id.
async fn end_remote_terminal(ui: &UnboundedSender<UiUpdate>, block: &str) {
    let Some((pane, alias)) =
        talaria_terminal::host_id(block).and_then(talaria_core::peers::split_remote)
    else {
        return;
    };
    let v = crate::peers::ask(alias, serde_json::json!({ "op": "end", "pane": pane })).await;
    if v["ok"] != true {
        let e: String = v["error"]
            .as_str()
            .unwrap_or("Talaria on that Mac did not end the terminal.")
            .chars()
            .take(200)
            .collect();
        let _ = ui.send(UiUpdate::Rex(Box::new(move |r| r.error = Some(e))));
    }
}

fn new_embedded(
    ui: &UnboundedSender<UiUpdate>,
    project: &talaria_core::projects::ProjectSummary,
    claude: bool,
    cwd: Option<String>,
) {
    let fail = |e: String| {
        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
    };
    let Some(dir) = cwd
        .or_else(|| project.path.clone())
        .or_else(|| project.folders.first().cloned())
    else {
        return fail("This project has no folder to open a terminal in.".into());
    };
    let (label, run) = if claude {
        ("Claude Code", Some("claude"))
    } else {
        ("Terminal", None)
    };
    open_embedded(ui, &dir, label, run);
}

/// Opens one of Talaria's own terminals in `dir`, typing `run` into its login shell, and shows it.
/// Reads the user's `project-tools.json` (none: no tools) and the saved pins. Its text is never
/// logged or shown.
fn load_tools(ui: &UnboundedSender<UiUpdate>, pins: &std::collections::BTreeMap<String, String>) {
    use talaria_core::project_tools::{Config, FILE_NAME};
    let path = state_dir().join(FILE_NAME);
    let config = match std::fs::read_to_string(&path) {
        Ok(text) => Config::parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(_) => Err(format!("{FILE_NAME} could not be opened.")),
    };
    if let Err(e) = &config {
        tracing::warn!("project tools: {e}");
    }
    let pins = pins
        .iter()
        .map(|(k, v)| (k.clone(), std::path::PathBuf::from(v)))
        .collect();
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        t.config = Some(config);
        t.pins = pins;
    })));
}

/// The config as last loaded, read back from the UI thread.
pub(crate) async fn tools_view(
    ui: &UnboundedSender<UiUpdate>,
) -> Option<talaria_core::project_tools::ToolsView> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        let _ = tx.send(t.clone());
    })));
    rx.await.ok()
}

/// Finds which tool each folder uses (marker existence only, below HOME), then asks each found
/// tool's unpinned program for its version.
async fn detect_tools(ui: UnboundedSender<UiUpdate>, folders: Vec<String>) {
    use talaria_core::project_tools::{self as pt, Candidate};
    let Some(view) = tools_view(&ui).await else {
        return;
    };
    let Some(config) = view.config().cloned() else {
        return;
    };
    let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let roots: Vec<(String, Option<(String, std::path::PathBuf)>)> = folders
        .iter()
        .filter(|f| f.starts_with('/'))
        .map(|f| {
            let found = config.tools.iter().find_map(|t| {
                pt::find_root(&t.marker, std::path::Path::new(f), &home).map(|r| (t.id.clone(), r))
            });
            (f.clone(), found)
        })
        .collect();
    let mut wanted: Vec<&pt::Tool> = Vec::new();
    for (_, found) in &roots {
        if let Some((id, _)) = found {
            if view.pinned(id).is_none() && !wanted.iter().any(|t| &t.id == id) {
                if let Some(t) = config.tool(id) {
                    wanted.push(t);
                }
            }
        }
    }
    let mut candidates = std::collections::BTreeMap::new();
    for t in wanted {
        let mut found = Vec::new();
        for path in pt::candidate_paths(&t.program, &home) {
            if pt::is_executable(&path) {
                let version = program_version(&path, &t.program.version).await;
                found.push(Candidate { path, version });
            }
        }
        candidates.insert(t.id.clone(), found);
    }
    let found: Vec<std::path::PathBuf> = roots
        .iter()
        .filter_map(|(_, f)| f.as_ref().map(|(_, r)| r.clone()))
        .collect();
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        t.roots.extend(roots);
        t.candidates.extend(candidates);
    })));
    // Whether each tool is running there, for the actions that need it (the menu is opening).
    let mut seen = std::collections::BTreeSet::new();
    for root in found {
        if seen.insert(root.clone()) {
            tokio::spawn(check_running(ui.clone(), root));
        }
    }
}

/// Asks the tool at `root` whether it is running there: its `running` command (exit status 0 means
/// yes), typed like a background action (login shell, in the root, through direnv), nothing read
/// from it, at most ten seconds. No check, or no pinned program: nothing to say.
async fn check_running(ui: UnboundedSender<UiUpdate>, root: std::path::PathBuf) {
    use talaria_core::project_tools as pt;
    let Some(view) = tools_view(&ui).await else {
        return;
    };
    let Some(line) = view.tool_at(&root).and_then(|tool| {
        let program = view.pinned(&tool.id)?;
        if tool.running.is_empty() {
            return None;
        }
        pt::background_line(program, &tool.running, &root, pt::find_direnv().as_deref())
    }) else {
        return;
    };
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|s| s.starts_with('/'))
        .unwrap_or_else(|| "/bin/zsh".into());
    let mut cmd = tokio::process::Command::new(shell);
    cmd.arg("-lc")
        .arg(&line)
        .current_dir(&root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .kill_on_drop(true);
    let up = match tokio::time::timeout(Duration::from_secs(10), cmd.status()).await {
        Ok(Ok(s)) => Some(s.success()),
        _ => None,
    };
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| match up {
        Some(u) => {
            t.up.insert(root, u);
        }
        None => {
            t.up.remove(&root);
        }
    })));
}

/// The first line of a program's version answer: no shell, a fixed PATH, a cleared environment
/// but HOME, its own process group, five seconds. Never logged.
async fn program_version(path: &std::path::Path, args: &[String]) -> Option<String> {
    if args.is_empty() {
        return None;
    }
    let mut cmd = tokio::process::Command::new(path);
    cmd.args(args)
        .env_clear()
        .env(
            "PATH",
            "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin",
        )
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .kill_on_drop(true);
    if let Some(h) = std::env::var_os("HOME") {
        cmd.env("HOME", h);
    }
    let out = tokio::time::timeout(Duration::from_secs(5), cmd.output())
        .await
        .ok()?
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(80).collect())
}

/// Finds the program the user named and remembers it. One that cannot be found changes nothing.
fn set_editor(ui: &UnboundedSender<UiUpdate>, choice: Option<String>) {
    use talaria_core::code_editors::{resolve, EditorView};
    let program = match choice {
        None => None,
        Some(text) => {
            let home = std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_default();
            let shell = std::env::var("SHELL")
                .ok()
                .filter(|s| s.starts_with('/'))
                .unwrap_or_else(|| "/bin/zsh".into());
            match resolve(&text, &home, &shell) {
                Ok(p) => Some(p),
                Err(note) => {
                    let _ = ui.send(UiUpdate::EditorNote(note));
                    return;
                }
            }
        }
    };
    if let Some(tx) = PERSIST.get() {
        let _ = tx.send(PersistMsg::Editor(program.clone()));
    }
    let _ = ui.send(UiUpdate::Editor(EditorView {
        program,
        ..Default::default()
    }));
}

/// Pins a tool's program, after checking it is an executable file at an absolute path.
async fn pin_tool(ui: UnboundedSender<UiUpdate>, tool: String, path: String) {
    let p = std::path::PathBuf::from(&path);
    if !p.is_absolute() || !talaria_core::project_tools::is_executable(&p) {
        let _ = ui.send(UiUpdate::Rex(Box::new(|v| {
            v.error = Some("That program is not there any more.".into())
        })));
        return;
    }
    let (tx, rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        t.pins.insert(tool, p);
        let _ = tx.send(
            t.pins
                .iter()
                .map(|(k, v)| (k.clone(), v.to_string_lossy().into_owned()))
                .collect(),
        );
    })));
    if let (Ok(pins), Some(tx)) = (rx.await, PERSIST.get()) {
        let _ = tx.send(PersistMsg::ToolPins(pins));
    }
}

/// The process group of each background run, by its root (for Stop).
static TOOL_RUNS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, u32>>> =
    std::sync::LazyLock::new(Default::default);

/// Ends a background run's whole process group.
fn stop_tool_run(root: &str) {
    let pid = TOOL_RUNS.lock().ok().and_then(|mut m| m.remove(root));
    if let Some(pid) = pid {
        let _ = std::process::Command::new("/bin/kill")
            .args(["-TERM", &format!("-{pid}")])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// The last non-empty line a stream printed, reading it to its end without keeping the rest.
/// A stream's last non-empty line and the lines that read as warnings (at most a few, no
/// repeats), each cut to 200 characters. Nothing else is kept.
async fn last_line_of(
    stream: Option<impl tokio::io::AsyncRead + Unpin>,
) -> (Option<String>, Vec<String>) {
    use talaria_core::project_tools::{is_warning, MAX_WARNINGS};
    use tokio::io::AsyncBufReadExt;
    let Some(stream) = stream else {
        return (None, Vec::new());
    };
    let mut lines = tokio::io::BufReader::new(stream).lines();
    let (mut last, mut warnings) = (None, Vec::<String>::new());
    while let Ok(Some(l)) = lines.next_line().await {
        let t = l.trim();
        if !t.is_empty() {
            let cut = t.chars().take(200).collect::<String>();
            if is_warning(t) && warnings.len() < MAX_WARNINGS && !warnings.contains(&cut) {
                warnings.push(cut.clone());
            }
            last = Some(cut);
        }
    }
    (last, warnings)
}

/// Runs a project tool's action in a login shell with no terminal, its state under the project.
/// One run per root at a time; Stop ends its process group. Only the last line of its output
/// (shown on failure) and a few lines that read as warnings (shown on success) are kept, never
/// logged.
async fn run_in_background(
    ui: UnboundedSender<UiUpdate>,
    root: String,
    label: String,
    line: String,
    terminal_label: String,
    command: String,
) {
    use talaria_core::project_tools::Run;
    if TOOL_RUNS.lock().is_ok_and(|m| m.contains_key(&root)) {
        return;
    }
    let key = std::path::PathBuf::from(&root);
    let set = |run: Run| {
        let key = key.clone();
        let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
            t.runs.insert(key, run);
        })));
    };
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|s| s.starts_with('/'))
        .unwrap_or_else(|| "/bin/zsh".into());
    let mut cmd = tokio::process::Command::new(shell);
    cmd.arg("-lc")
        .arg(&line)
        .current_dir(&root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .process_group(0);
    let failed = |last_line: String| Run::Failed {
        label: label.clone(),
        last_line,
        terminal_label: terminal_label.clone(),
        command: command.clone(),
    };
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => return set(failed("It could not be started.".into())),
    };
    drop(line);
    if let (Some(pid), Ok(mut m)) = (child.id(), TOOL_RUNS.lock()) {
        m.insert(root.clone(), pid);
    }
    set(Run::Running {
        label: label.clone(),
    });
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let ((out_last, out_warn), (err_last, err_warn), status) =
        tokio::join!(last_line_of(out), last_line_of(err), child.wait());
    let mut warnings = err_warn;
    for w in out_warn {
        if warnings.len() < talaria_core::project_tools::MAX_WARNINGS && !warnings.contains(&w) {
            warnings.push(w);
        }
    }
    // Stopped by the user: Stop already took it off the list.
    let stopped = TOOL_RUNS
        .lock()
        .is_ok_and(|mut m| m.remove(&root).is_none());
    match status {
        _ if stopped => {
            let key = key.clone();
            let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
                t.runs.remove(&key);
            })));
        }
        Ok(s) if s.success() => set(Run::Done {
            label: label.clone(),
            warnings,
        }),
        _ => set(failed(err_last.or(out_last).unwrap_or_default())),
    }
    // A start or stop changes whether it is running (its own task: it asks the UI for the tools).
    tokio::spawn(check_running(ui, key));
}

/// Shows the open terminal with this label in this folder, or opens one typing `command`.
fn run_in_terminal(ui: &UnboundedSender<UiUpdate>, cwd: &str, label: &str, command: &str) {
    {
        let list = talaria_terminal::hosts::list_all();
        if let Some(t) = list.iter().find(|t| t.label == label && t.cwd == cwd) {
            let block = t.group.clone().unwrap_or_else(|| t.id.clone());
            let _ = ui.send(UiUpdate::ShowTerminal(format!(
                "{}{block}",
                talaria_rex::EMBEDDED_PREFIX
            )));
            return;
        }
    }
    open_embedded(ui, cwd, label, Some(command));
}

/// Opens a sign-in helper's terminal (ADR 0022): Talaria's runner, typed in the home folder, reads the
/// helper from the user's file. One open with the same label is shown instead.
fn run_signin(ui: &UnboundedSender<UiUpdate>, id: &str) {
    let fail = |e: String| {
        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
    };
    let (Ok(home), Ok(exe)) = (std::env::var("HOME"), std::env::current_exe()) else {
        return fail("Could not find the home folder or Talaria's own executable.".into());
    };
    let dir = talaria_status::default_socket_path()
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let config = talaria_core::signin_helpers::load(&dir, std::path::Path::new(&home));
    let Some(h) = config.helper(id) else {
        return fail(format!(
            "No usable sign-in helper “{id}” in signin-helpers.json."
        ));
    };
    let Some(line) = talaria_core::signin_helpers::run_line(&exe, id) else {
        return fail("Talaria's own path cannot be typed into a terminal.".into());
    };
    run_in_terminal(ui, &home, &h.label, &line);
}

fn open_embedded(ui: &UnboundedSender<UiUpdate>, dir: &str, label: &str, run: Option<&str>) {
    let fail = |e: String| {
        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
    };
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return fail(format!("Could not find Talaria's own executable: {e}")),
    };
    // New terminals go to this build's host (ADR 0011 amendment); older hosts keep theirs.
    let path = match talaria_terminal::hosts::ensure_current(&exe) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    // A host just started answers "dark" until told; tell it before the program can ask.
    let _ = talaria_terminal::client::set_appearance(
        &path,
        talaria_ui::is_light(),
        Some(talaria_ui::terminal_colors()),
    );
    // The pane resizes it as it attaches.
    let size = talaria_terminal::wire::Size {
        cols: 100,
        rows: 30,
        cell_w: 8,
        cell_h: 17,
    };
    match talaria_terminal::client::open(&path, dir, label, run, size) {
        Ok(id) => {
            let _ = ui.send(UiUpdate::Rex(Box::new(|v| v.error = None)));
            let _ = ui.send(UiUpdate::ShowTerminal(format!(
                "{}{id}",
                talaria_rex::EMBEDDED_PREFIX
            )));
        }
        Err(e) => fail(e),
    }
}

/// Opens a terminal for a project in its Rex session (made on first use, named after the project),
/// then brings Rex forward at it.
async fn new_terminal(
    ui: UnboundedSender<UiUpdate>,
    profile: &str,
    project: talaria_core::projects::ProjectSummary,
    claude: bool,
    reuse: Option<String>,
    cwd: Option<String>,
) {
    let fail = |e: String| {
        let _ = ui.send(UiUpdate::Rex(Box::new(move |v| v.error = Some(e))));
    };
    let Some(hub) = REX.get() else {
        return fail("Terminals need Rex, which is not installed on this Mac.".into());
    };
    let (Some(key), Some(dir)) = (
        talaria_core::terminals::session_key(profile, &project),
        cwd.or_else(|| project.path.clone())
            .or_else(|| project.folders.first().cloned()),
    ) else {
        return fail("This project has no folder to open a terminal in.".into());
    };
    let stored = hub.sessions.lock().unwrap().get(&key).cloned();
    let mut session = None;
    for candidate in [stored, reuse].into_iter().flatten() {
        if hub.rex.has_session(&candidate).await {
            session = Some(candidate);
            break;
        }
    }
    let tab = if claude { "Claude Code" } else { "Terminal" };
    let run = claude.then_some("claude");
    match hub
        .rex
        .new_terminal(session.as_deref(), &project.name, tab, &dir, run)
        .await
    {
        Ok((sid, bid)) => {
            hub.sessions
                .lock()
                .unwrap()
                .insert(key.clone(), sid.clone());
            if let Some(tx) = PERSIST.get() {
                let _ = tx.send(PersistMsg::RexSession(key.clone(), sid.clone()));
            }
            let s2 = sid.clone();
            let _ = ui.send(UiUpdate::Rex(Box::new(move |v| {
                v.sessions.insert(key, s2);
                v.error = None;
            })));
            let _ = hub.relist.send(());
            let _ = hub.rex.focus(&talaria_rex::Terminal::new(&bid, &sid)).await;
        }
        Err(e) => fail(e),
    }
}

async fn refresh_list(sup: &Supervisor, ui: &Ui) {
    // The generation is taken on the UI thread so only the newest refresh applies.
    let (gen_tx, gen_rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::new(move |s| {
        let _ = gen_tx.send(s.begin_list_refresh());
    }));
    let Ok(generation) = gen_rx.await else { return };
    // The gateway keeps live sessions and stored history apart, and hides archived ones unless asked.
    let list = |scope: &'static str, hidden: bool| async move {
        let params: CanonicalListParams = serde_json::from_value(
            serde_json::json!({ "limit": 200, "scope": scope, "include_hidden": hidden }),
        )
        .map_err(|e| e.to_string())?;
        sup.call::<SessionList>(&params)
            .await
            .map(|l| l.sessions)
            .map_err(|e| e.to_string())
    };
    let (live, stored, hidden) = tokio::join!(
        list("live", false),
        list("stored", false),
        list("stored", true)
    );
    // The live list is what makes the app useful; the others only add history, so their failure is
    // logged and shown as an empty list rather than as a blank sidebar.
    let live = match live {
        Ok(v) => v,
        Err(e) => return tracing::warn!("session.list (live) failed: {e}"),
    };
    let stored = stored.unwrap_or_else(|e| {
        tracing::warn!("session.list (stored) failed: {e}");
        Vec::new()
    });
    let hidden = hidden.unwrap_or_else(|e| {
        tracing::warn!("session.list (stored, hidden) failed: {e}");
        Vec::new()
    });
    let _ = ui.send(UiUpdate::new(move |s| {
        let before = (s.unseen.clone(), s.reply_counts.clone());
        s.apply_lists(generation, &live, &stored, &hidden);
        // Unseen replies survive a restart.
        if (&s.unseen, &s.reply_counts) != (&before.0, &before.1) {
            if let Some(p) = PERSIST.get() {
                let _ = p.send(PersistMsg::State(
                    s.profile.clone(),
                    Box::new(s.persisted()),
                ));
            }
        }
    }));
    name_runs(sup, ui).await;
    // Projects group the same sessions, so they follow every list refresh.
    refresh_projects(sup, ui).await;
}

/// A task's latest runs, newest first; None when Hermes did not say.
async fn cron_run_ids(sup: &Supervisor, ui: &Ui, job_id: &str) -> Option<Vec<String>> {
    let path = talaria_core::cron_tasks::job_path(job_id, "/runs?limit=20").ok()?;
    let answer = rest(ui, sup).ok()?.get(&path).await.ok()?;
    Some(talaria_core::cron_tasks::run_ids(&answer))
}

/// Names the runs Hermes has not titled yet, from the tasks they belong to.
async fn name_runs(sup: &Supervisor, ui: &Ui) {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::new(move |s| drop(tx.send(s.untitled_runs()))));
    let untitled = rx.await.unwrap_or_default();
    let Ok(rest) = rest(ui, sup) else { return };
    if untitled.is_empty() {
        return;
    }
    let Ok(jobs) = rest.get("/api/cron/jobs").await else {
        return;
    };
    let mut titles = std::collections::HashMap::new();
    for j in jobs.as_array().into_iter().flatten() {
        let id = j["id"].as_str().unwrap_or_default();
        let Ok(path) = talaria_core::cron_tasks::job_path(id, "/runs?limit=20") else {
            continue;
        };
        let Ok(v) = rest.get(&path).await else {
            continue;
        };
        for r in v["runs"].as_array().into_iter().flatten() {
            let sid = r["id"].as_str().unwrap_or_default();
            if let (true, Some(at)) = (
                untitled.iter().any(|u| u == sid),
                r["started_at"].as_f64().and_then(local_time),
            ) {
                let name = j["name"].as_str().unwrap_or_default();
                titles.insert(sid.to_owned(), talaria_core::job_cards::run_title(name, at));
            }
        }
        if titles.len() == untitled.len() {
            break;
        }
    }
    let _ = ui.send(UiUpdate::new(move |s| {
        s.run_titles.extend(titles);
        // A finished run whose task is gone gets no better name: do not ask again each refresh.
        for r in s
            .scheduled
            .iter()
            .filter(|r| !r.running && r.title.is_empty())
        {
            if untitled.contains(&r.session_id) {
                s.run_titles
                    .entry(r.session_id.clone())
                    .or_insert_with(|| "Scheduled task".into());
            }
        }
        s.title_runs();
    }));
}

/// Month, day, hour and minute of a Unix time, in this Mac's time zone.
fn local_time(at: f64) -> Option<(u32, u32, u32, u32)> {
    let t = at as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers are to live values of the right types.
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    let n = |v: libc::c_int| u32::try_from(v).ok();
    Some((
        n(tm.tm_mon)? + 1,
        n(tm.tm_mday)?,
        n(tm.tm_hour)?,
        n(tm.tm_min)?,
    ))
}

const PROJECTS_TIMEOUT: Duration = Duration::from_secs(30);

/// Re-reads the profile's projects, and the project the sidebar is in.
async fn refresh_projects(sup: &Supervisor, ui: &Ui) {
    let Some(rpc) = sup.rpc() else { return };
    match rpc
        .call_raw(
            "projects.tree",
            serde_json::json!({ "preview_limit": talaria_core::projects::CARD_LIMIT }),
            PROJECTS_TIMEOUT,
        )
        .await
    {
        Ok(tree) => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                if s.set_projects(&tree) {
                    if let Some(p) = PERSIST.get() {
                        let _ = p.send(PersistMsg::State(
                            s.profile.clone(),
                            Box::new(s.persisted()),
                        ));
                    }
                }
                let _ = tx.send(s.entered_project.clone());
            }));
            if let Ok(Some(id)) = rx.await {
                load_project(sup, ui, &id).await;
            }
        }
        // An older gateway without projects: the Projects view says so rather than spinning.
        Err(e) => {
            tracing::warn!("projects.tree failed: {e}");
            let _ = ui.send(UiUpdate::new(|s| {
                s.projects.get_or_insert_with(Vec::new);
            }));
        }
    }
}

/// Runs one project change, then re-reads the projects. A refusal (a folder that already belongs to
/// another project, say) is shown in the Projects view in Hermes's words.
async fn project_call(sup: &Supervisor, ui: &Ui, method: &'static str, params: serde_json::Value) {
    project_call_adopting(sup, ui, method, params, None).await
}

/// As [`project_call`]; when the call adopts the folder group `adopted` as a project, the sidebar
/// follows it to its new id before the projects are read again.
async fn project_call_adopting(
    sup: &Supervisor,
    ui: &Ui,
    method: &'static str,
    params: serde_json::Value,
    adopted: Option<String>,
) {
    let Some(rpc) = sup.rpc() else {
        let _ = ui.send(UiUpdate::new(|s| {
            s.project_error = Some("Not connected to Hermes.".into())
        }));
        return;
    };
    let result = rpc.call_raw(method, params, PROJECTS_TIMEOUT).await;
    if let (Ok(v), Some(old)) = (&result, adopted) {
        let new_id = v
            .pointer("/project/id")
            .or_else(|| v.get("id"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        if let Some(new_id) = new_id {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.rekey_project(&old, &new_id);
                if s.entered_project.as_deref() == Some(old.as_str()) {
                    s.enter_project(Some(new_id));
                }
            }));
        }
    }
    let error = result.err().map(|e| {
        let text = e.to_string();
        // "rpc error 5063: folder already belongs to …" → Hermes's own sentence.
        match text.strip_prefix("rpc error ") {
            Some(rest) => rest
                .split_once(": ")
                .map_or(rest, |(_, why)| why)
                .to_owned(),
            None => text,
        }
    });
    let _ = ui.send(UiUpdate::new(move |s| s.project_error = error));
    refresh_projects(sup, ui).await;
}

/// Loads one project's repos, lanes and sessions.
async fn load_project(sup: &Supervisor, ui: &Ui, id: &str) {
    let Some(rpc) = sup.rpc() else { return };
    match rpc
        .call_raw(
            "projects.project_sessions",
            serde_json::json!({ "project_id": id }),
            PROJECTS_TIMEOUT,
        )
        .await
    {
        Ok(v) => {
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| s.set_project_detail(&id, &v)));
        }
        Err(e) => tracing::warn!("projects.project_sessions failed: {e}"),
    }
}

/// Largest image sent in one message; the gateway carries it base64-encoded in one frame.
const MAX_IMAGE_BYTES: u64 = 15 * 1024 * 1024;

/// Images still being staged, by session. Each action runs on its own task, so a message sent right
/// after a drop (or a phone's photo then its text) could otherwise go before the image is staged
/// and leave without it.
static ATTACHING: std::sync::LazyLock<(
    std::sync::Mutex<std::collections::HashMap<String, usize>>,
    tokio::sync::Notify,
)> = std::sync::LazyLock::new(Default::default);

/// One image being staged; dropping it marks it done.
struct Attaching(String);

impl Attaching {
    #[must_use]
    fn begin(session_id: &str) -> Self {
        let mut m = ATTACHING.0.lock().unwrap_or_else(|e| e.into_inner());
        *m.entry(session_id.to_owned()).or_default() += 1;
        Self(session_id.to_owned())
    }

    fn busy(session_id: &str) -> bool {
        let m = ATTACHING.0.lock().unwrap_or_else(|e| e.into_inner());
        m.get(session_id).is_some_and(|n| *n > 0)
    }

    /// Waits until no image is being staged for the session, at most `limit`.
    async fn settle(session_id: &str, limit: Duration) {
        let _ = tokio::time::timeout(limit, async {
            loop {
                let notified = ATTACHING.1.notified();
                tokio::pin!(notified);
                notified.as_mut().enable();
                if !Self::busy(session_id) {
                    return;
                }
                notified.await;
            }
        })
        .await;
    }
}

impl Drop for Attaching {
    fn drop(&mut self) {
        {
            let mut m = ATTACHING.0.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(n) = m.get_mut(&self.0) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    m.remove(&self.0);
                }
            }
        }
        ATTACHING.1.notify_waiters();
    }
}

async fn attach_image(sup: &Supervisor, ui: &Ui, session_id: String, path: String) {
    use base64::Engine;
    let fail = |msg: String| {
        let sid = session_id.clone();
        let _ = ui.send(UiUpdate::new(move |s| {
            s.session_mut(&sid).attach_error = Some(msg)
        }));
    };
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    match tokio::fs::metadata(&path).await {
        Ok(m) if m.len() > MAX_IMAGE_BYTES => {
            return fail(format!("{name} is larger than 15 MB"));
        }
        Ok(_) => {}
        Err(e) => return fail(format!("Could not read {name}: {e}")),
    }
    let bytes = match tokio::fs::read(&path).await {
        Ok(b) => b,
        Err(e) => return fail(format!("Could not read {name}: {e}")),
    };
    // The gateway stages images only for a session this connection resumed (a phone's photo may come
    // for one the Mac has not opened).
    if !session_resumed(ui, &session_id).await {
        open(sup, ui, &session_id).await;
    }
    let params = ImageAttachBytesParams {
        content_base64: Some(base64::engine::general_purpose::STANDARD.encode(bytes)),
        data: None,
        ext: std::path::Path::new(&path)
            .extension()
            .map(|e| e.to_string_lossy().into_owned()),
        filename: Some(name.clone()),
        profile: None,
        session_id: session_id.clone(),
    };
    match sup.call::<ImageAttachBytes>(&params).await {
        Ok(r) if r.attached => {
            // The staged path is what `prompt.submit` names; without one the image cannot be sent.
            let Some(staged) = r.path else {
                return fail(format!("{name} was not attached"));
            };
            let a = talaria_core::session::Attachment {
                name,
                path: staged,
                mime: r.mime,
                source: Some(std::path::PathBuf::from(&path)),
            };
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&session_id).attached(a)
            }));
        }
        Ok(r) => fail(
            r.message
                .unwrap_or_else(|| format!("{name} was not attached")),
        ),
        Err(e) => fail(format!("Could not attach {name}: {e}")),
    }
}

/// Whether this connection has resumed the session (the gateway takes its input only then).
async fn session_resumed(ui: &Ui, session_id: &str) -> bool {
    let sid = session_id.to_owned();
    ui_changed(ui, move |s| s.open.get(&sid).is_some_and(|v| v.resumed)).await
}

/// Reads a session's stored counters and cost (`GET /api/sessions/{id}`) for its header. Failures
/// leave the last known; the record's text fields are never kept or logged.
async fn refresh_session_usage(sup: &Supervisor, ui: &Ui, id: &str) {
    if !talaria_core::cron_tasks::plain_job_id(id) {
        return;
    }
    if let Ok(v) = rest_call(ui, sup, "GET", &format!("/api/sessions/{id}"), None).await {
        let id = id.to_owned();
        let _ = ui.send(UiUpdate::new(move |s| {
            s.session_usage.entry(id).or_default().apply_stored(&v);
        }));
    }
}

async fn open(sup: &Supervisor, ui: &Ui, id: &str) {
    match sup.open_session(id).await {
        Ok(snap) => {
            apply_snapshot(ui, id, snap);
            refresh_session_usage(sup, ui, id).await;
        }
        Err(e) => {
            let msg = e.to_string();
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&id)
                    .transcript
                    .push_notice(&format!("Could not open this session: {msg}"))
            }));
        }
    }
}

fn apply_snapshot(ui: &Ui, id: &str, snap: CanonicalSnapshot) {
    let id = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        s.session_mut(&id).apply_snapshot(&snap, None)
    }));
}

/// A snapshot read only for its state (revision, generation, prompts): an open session keeps the
/// transcript it is following live, which a rebuild from stored rows would lose mid-turn.
fn apply_snapshot_keeping_rows(ui: &Ui, id: &str, snap: CanonicalSnapshot) {
    let id = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        let v = s.session_mut(&id);
        let keep = v
            .resumed
            .then_some(talaria_gateway::supervisor::SnapshotReason::Reattached);
        v.apply_snapshot(&snap, keep)
    }));
}

fn settled(outcome: SubmitOutcome) -> Settled {
    match outcome {
        SubmitOutcome::Admitted(a) => Settled::Admitted {
            admission_id: a.admission_id.clone(),
            status: a.status.to_string(),
        },
        SubmitOutcome::VoiceStopped => Settled::VoiceStopped,
        SubmitOutcome::Refused(e) => Settled::Refused(e.message),
        SubmitOutcome::Uncertain(_) => Settled::Uncertain,
    }
}

/// Our inputs the gateway admitted as `queued`, by session: (input_id, admission_id). The gateway
/// admits even an idle session's first message as queued, and `message.start` does not say whose turn
/// began (another client may share the session), so each new turn asks `prompt.receipt` about these.
type QueuedBySession = std::collections::HashMap<String, Vec<(String, String)>>;
static QUEUED: std::sync::LazyLock<std::sync::Mutex<QueuedBySession>> =
    std::sync::LazyLock::new(Default::default);

/// A turn started in `session`: settles whichever of our queued inputs the gateway says have begun.
async fn check_queued(sup: &Supervisor, ui: &Ui, session: &str) {
    let waiting = QUEUED
        .lock()
        .unwrap()
        .get(session)
        .cloned()
        .unwrap_or_default();
    for (input_id, admission_id) in waiting {
        let Ok(r) = talaria_gateway::prompt::receipt(sup, session, &admission_id).await else {
            continue; // asked again on the next turn
        };
        let status = r.status.to_string();
        if !matches!(status.as_str(), "started" | "terminal") {
            continue; // still queued, or the gateway cannot tell yet ("unknown"): ask on the next turn
        }
        if let Some(v) = QUEUED.lock().unwrap().get_mut(session) {
            v.retain(|(i, _)| *i != input_id);
        }
        let (sid, outcome) = (
            session.to_owned(),
            Settled::Admitted {
                admission_id,
                status,
            },
        );
        let _ = ui.send(UiUpdate::new(move |s| {
            s.session_mut(&sid).input_settled(&input_id, outcome)
        }));
    }
    QUEUED.lock().unwrap().retain(|_, v| !v.is_empty());
}

async fn send_intent(sup: &Supervisor, ui: &Ui, intent: talaria_gateway::prompt::PromptIntent) {
    let id = intent.input_id.clone();
    let session = intent.session_id.clone();
    let outcome = settled(submit_until_settled(sup, &intent, SUBMIT_PATIENCE).await);
    if let Settled::Admitted {
        admission_id,
        status,
    } = &outcome
    {
        if status == "queued" {
            QUEUED
                .lock()
                .unwrap()
                .entry(session.clone())
                .or_default()
                .push((id.clone(), admission_id.clone()));
        }
    }
    let _ = ui.send(UiUpdate::new(move |s| {
        s.session_mut(&session).input_settled(&id, outcome)
    }));
}

/// Runs a session edit with the revision the gateway reports now; a conflict refreshes the view.
/// Applies one edit. Returns the gateway's raw receipt when it was applied.
async fn edit(sup: &Supervisor, ui: &Ui, id: &str, m: Mutation) -> Option<serde_json::Value> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let sid = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        let _ = tx.send(s.open.get(&sid).is_some_and(|v| v.resumed));
    }));
    // A session followed live is only read for its state: a resume with rows would rebuild its
    // transcript mid-turn and move the event cursor past frames not yet delivered.
    let read = if rx.await.unwrap_or(false) {
        sup.session_state(id).await
    } else {
        sup.open_session(id).await
    };
    let (revision, generation) = match read {
        Ok(snap) => {
            let r = (snap.revision, Some(snap.execution_generation));
            apply_snapshot_keeping_rows(ui, id, snap);
            r
        }
        Err(e) => {
            tracing::warn!("edit: could not read the session: {e}");
            // Said where it shows whatever is on screen: the session may not be (a row's menu), or may
            // be gone (deleted elsewhere, so its row was stale; the fresh list drops it).
            toast(
                ui,
                if is_gone(&e) {
                    "That session is no longer in Hermes, so nothing was changed."
                } else {
                    "Hermes did not answer, so nothing was changed. Try again in a moment."
                },
            );
            refresh_list(sup, ui).await;
            return None;
        }
    };
    let picked = match &m {
        Mutation::Model {
            model, provider, ..
        } => Some((model.clone(), provider.clone().unwrap_or_default())),
        _ => None,
    };
    let intent = MutationIntent::new(id, m);
    match mutate(sup, &intent, revision, generation).await {
        MutateOutcome::ConfirmRequired(c) => {
            // Only model picks are guarded; anything else asking is shown as a refusal.
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| {
                let v = s.session_mut(&id);
                match picked {
                    Some((model, provider)) => {
                        v.model_confirm = Some(talaria_core::session::ModelConfirm {
                            title: c.title,
                            message: c.message,
                            token: c.token,
                            model,
                            provider,
                        })
                    }
                    None => v
                        .transcript
                        .push_notice(&format!("Not changed: {}", c.message)),
                }
            }));
        }
        MutateOutcome::Applied(_, raw) => {
            // The receipt carries no model or reasoning; the fresh snapshot does.
            open(sup, ui, id).await;
            refresh_list(sup, ui).await;
            return Some(raw);
        }
        MutateOutcome::Deferred(_) => {
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&id)
                    .transcript
                    .push_notice("The change takes effect after the current turn.")
            }));
        }
        MutateOutcome::Conflict { .. } => {
            // Someone else changed it first. The fresh snapshot is already in view; the user can retry.
            open(sup, ui, id).await;
            refresh_list(sup, ui).await;
        }
        MutateOutcome::Refused(e) => {
            let (id, m) = (id.to_owned(), e.message);
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&id)
                    .transcript
                    .push_notice(&format!("Not changed: {m}"))
            }));
        }
        MutateOutcome::Uncertain(e) => {
            tracing::warn!("edit uncertain: {e}");
            toast(
                ui,
                "Talaria could not tell whether that change was made. The list shows what Hermes holds now.",
            );
            // Its state only: a resume with rows would rebuild a live transcript mid-turn.
            if let Ok(snap) = sup.session_state(id).await {
                apply_snapshot_keeping_rows(ui, id, snap);
            }
            refresh_list(sup, ui).await;
        }
    }
    None
}

/// Whether Hermes answered that the session does not exist.
fn is_gone(e: &talaria_gateway::error::GatewayError) -> bool {
    matches!(e, talaria_gateway::error::GatewayError::Rpc(r) if r.reason() == Some("not_found"))
}

/// Tells the user, in a toast, that something they did did not happen.
fn toast(ui: &Ui, text: &str) {
    let text = text.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| s.note = Some(text)));
}

/// Creates a session (in `cwd` when chosen), opens and selects it. Returns its id.
/// `show`: the window moves to it. A session started on a phone leaves the window alone.
/// Starts one of an artifact's declared actions in a background session (ADR 0016 amendment). Checked
/// again here against what Hermes holds now: the user allowed this page version, the action is still
/// declared there, the values fit, and the artifact is under its cap with no run of it still working.
async fn run_artifact_action(
    sup: &Supervisor,
    ui: &Ui,
    id: &str,
    version: i64,
    action: &str,
    values: std::collections::BTreeMap<String, serde_json::Value>,
) -> Result<String, String> {
    use talaria_core::artifact_bridge as bridge;
    let last = artifacts::run_gate(&ui.profile, id)?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    let (aid, last2) = (id.to_owned(), last.clone());
    let _ = ui.send(UiUpdate::new(move |s| {
        let busy = last2.is_some_and(|sid| {
            matches!(
                s.activity_by_id(&sid),
                talaria_core::session::Activity::Working
            )
        });
        let _ = tx.send((s.artifacts.allowed(&aid, version), busy));
    }));
    let (allowed, busy) = rx.await.unwrap_or((false, false));
    if !allowed {
        return Err("The user has not allowed this artifact to start sessions.".into());
    }
    if busy {
        return Err("This artifact's last session is still working.".into());
    }
    let f = artifacts_fetch_current(sup, id).await?;
    if f.version != version {
        return Err("The page changed since the user allowed it; open it again.".into());
    }
    let act = f
        .actions
        .iter()
        .find(|a| a.name == action)
        .ok_or("This artifact has no such action.")?;
    let as_map: serde_json::Map<String, serde_json::Value> = values.into_iter().collect();
    let values = bridge::check_values(act, &as_map)?;
    let prompt = bridge::run_prompt(&f.artifact.title, id, act, &values);
    // Counted before the session starts, so a page cannot slip runs in while one is starting.
    artifacts::note_run(&ui.profile, id, None);
    let cwd = Some(f.artifact.cwd.clone()).filter(|c| !c.is_empty());
    let Some(session) = create_session(sup, ui, cwd, false).await else {
        return Err("Hermes did not start a session.".into());
    };
    artifacts::note_run(&ui.profile, id, Some(session.clone()));
    let display = format!("{} (from the artifact “{}”)", act.title, f.artifact.title);
    submit(sup, ui, &session, prompt, Some(display), false).await;
    if gateway_record_run(sup, id, version, action, &session)
        .await
        .is_err()
    {
        tracing::warn!("could not record an artifact's run");
    }
    Ok(session)
}

async fn artifacts_fetch_current(
    sup: &Supervisor,
    id: &str,
) -> Result<talaria_core::artifacts::Fetched, String> {
    talaria_gateway::artifacts::get(sup, id, None)
        .await
        .map_err(|e| e.to_string())
}

async fn gateway_record_run(
    sup: &Supervisor,
    id: &str,
    version: i64,
    action: &str,
    session: &str,
) -> Result<(), talaria_gateway::artifacts::ArtifactError> {
    talaria_gateway::artifacts::record_run(sup, id, version, action, session).await
}

async fn create_session(
    sup: &Supervisor,
    ui: &Ui,
    cwd: Option<String>,
    show: bool,
) -> Option<String> {
    let body = match cwd {
        Some(c) => serde_json::json!({ "cwd": c, "cwd_explicit": true }),
        None => serde_json::json!({}),
    };
    let params = match serde_json::from_value::<CanonicalCreateParams>(body) {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!("session.create params: {e}");
            return None;
        }
    };
    match sup.call::<SessionCreate>(&params).await {
        Ok(snap) => {
            let id = snap.session_id.clone();
            let sel = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                if show {
                    s.created_here.insert(sel.clone());
                    s.select(&sel)
                } else {
                    s.follow(&sel)
                }
            }));
            // Track it so events keep flowing, then show it.
            open(sup, ui, &id).await;
            refresh_list(sup, ui).await;
            Some(id)
        }
        Err(e) => {
            tracing::warn!("session.create failed: {e}");
            toast(
                ui,
                "Hermes did not start a new session. Try again in a moment.",
            );
            None
        }
    }
}

/// Deletes a session Talaria made and the user left without writing in, if Hermes still holds no
/// message, run or pending input for it (another client could have used it meanwhile).
async fn discard_empty(sup: &Supervisor, ui: &Ui, id: &str) {
    let snap = match sup.open_session(id).await {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("discard: could not read the session: {e}");
            return;
        }
    };
    if snap.message_count > 0
        || snap.running
        || !snap.pending.is_empty()
        || !snap.messages.is_empty()
    {
        refresh_list(sup, ui).await;
        return;
    }
    let intent = MutationIntent::new(id, Mutation::Delete);
    match mutate(sup, &intent, snap.revision, Some(snap.execution_generation)).await {
        MutateOutcome::Applied(..) => {}
        _ => tracing::warn!("discard: an empty session was not deleted"),
    }
    refresh_list(sup, ui).await;
}

/// `edit` for callers that do not need the receipt.
async fn edit_only(sup: &Supervisor, ui: &Ui, id: &str, m: Mutation) {
    edit(sup, ui, id, m).await;
}

/// Adds the user's message (shown as `display` when given) and sends it. The row and its `input_id`
/// exist, and are on disk, before any network call.
async fn submit(
    sup: &Supervisor,
    ui: &Ui,
    session_id: &str,
    text: String,
    display: Option<String>,
    queued: bool,
) {
    // An image dropped just before still being staged goes with this message, not the next.
    Attaching::settle(session_id, Duration::from_secs(60)).await;
    let (tx, rx) = tokio::sync::oneshot::channel();
    let sid = session_id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        let _ = tx.send(s.session_mut(&sid).submit_shown(&text, display, queued));
    }));
    if let Ok(intent) = rx.await {
        persist(ui);
        send_intent(sup, ui, intent).await;
    }
}

/// Runs `f` on the UI thread's state and returns what it answered.
async fn ui_changed(
    ui: &Ui,
    f: impl FnOnce(&mut talaria_core::app::AppState) -> bool + Send + 'static,
) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::new(move |s| {
        let _ = tx.send(f(s));
    }));
    rx.await.unwrap_or(false)
}

/// A management call: the result, or a plain-words reason (the tool's own `error` included).
async fn manage_call(
    sup: &Supervisor,
    method: &str,
    params: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some(rpc) = sup.rpc() else {
        return Err("Not connected to Hermes.".into());
    };
    match rpc.call_raw(method, params, Duration::from_secs(60)).await {
        Ok(v) => match v.get("error").and_then(|e| e.as_str()) {
            Some(e) if v.get("success").and_then(|s| s.as_bool()) != Some(true) => {
                Err(e.to_owned())
            }
            _ => Ok(v),
        },
        Err(e) => Err(e.to_string()),
    }
}

fn busy(ui: &Ui, key: &str, on: bool) {
    let key = key.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        if on {
            s.manage.notes.remove(&key);
            s.manage.info.remove(&key);
            s.manage.busy.insert(key);
        } else {
            s.manage.busy.remove(&key);
        }
    }));
}

fn note(ui: &Ui, key: &str, line: Option<String>) {
    let Some(line) = line else { return };
    let key = key.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        s.manage.notes.insert(key, line);
    }));
}

/// Sends a scheduled task's create or update. The schedule goes as
/// `schedule_text::normalize` makes it; when Hermes still refuses it, the profile's default model
/// is asked (`llm.oneshot`) to rewrite it in one of Hermes's forms, and the request is sent once
/// more. Returns the schedule as sent when it differs from what was typed. Never logs the text.
async fn send_job(
    ui: &Ui,
    sup: &Supervisor,
    method: &str,
    path: String,
    mut edit: talaria_core::cron_tasks::JobEdit,
    body: fn(
        &talaria_core::cron_tasks::JobEdit,
    ) -> Result<serde_json::Value, talaria_core::cron_tasks::EditError>,
) -> Result<Option<String>, String> {
    use talaria_core::schedule_text;
    let typed = edit.schedule.clone();
    if let Some(t) = &typed {
        edit.schedule = Some(schedule_text::normalize(t));
    }
    let changed = |edit: &talaria_core::cron_tasks::JobEdit| {
        let sent = edit.schedule.clone()?;
        (Some(sent.trim()) != typed.as_deref().map(str::trim)).then_some(sent)
    };
    let send = |edit: &talaria_core::cron_tasks::JobEdit| {
        let b = body(edit).map_err(|e| e.to_string());
        let path = path.clone();
        async move {
            rest_call(ui, sup, method, &path, Some(b?))
                .await
                .map(|_| ())
        }
    };
    let first = send(&edit).await;
    let Err(e) = first else {
        return Ok(changed(&edit));
    };
    let Some(t) = typed.as_deref().filter(|_| schedule_text::rejected(&e)) else {
        return Err(e);
    };
    let params = talaria_protocol::types::LlmOneshotParams {
        instructions: Some(schedule_text::INSTRUCTIONS.into()),
        input: Some(schedule_text::llm_input(t, &local_now())),
        max_tokens: Some(64),
        temperature: Some(0.0),
        ..Default::default()
    };
    let rewritten = match sup
        .call::<talaria_protocol::methods::LlmOneshot>(&params)
        .await
    {
        Ok(r) => schedule_text::from_llm(&r.text),
        Err(err) => {
            tracing::warn!("llm.oneshot for a schedule failed: {err}");
            None
        }
    };
    let Some(s) = rewritten else {
        return Err(format!(
            "{e}\nThe default model could not turn it into a schedule either."
        ));
    };
    edit.schedule = Some(s.clone());
    send(&edit)
        .await
        .map_err(|e2| format!("{e2}\n(The default model suggested {s}.)"))?;
    Ok(Some(s))
}

/// Local date and time with weekday and zone, for the model resolving "next Tuesday".
fn local_now() -> String {
    std::process::Command::new("/bin/date")
        .arg("+%Y-%m-%dT%H:%M:%S%z %A %Z")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// One REST call for this connection (ADR 0014); errors in Hermes's words.
async fn rest_call(
    ui: &Ui,
    sup: &Supervisor,
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    rest(ui, sup)?
        .send(method, path, body.as_ref())
        .await
        .map_err(|e| e.to_string())
}

/// The profile's models and its default (no session: what new ones start with).
async fn load_models(sup: &Supervisor, ui: &Ui) {
    let params = talaria_protocol::types::ModelOptionsParams::default();
    match sup
        .call::<talaria_protocol::methods::ModelOptions>(&params)
        .await
    {
        Ok(r) => {
            let o = talaria_core::app::ModelOptions::from_result(&r);
            let _ = ui.send(UiUpdate::new(move |s| {
                s.models.adopt(&o);
                s.manage.cron_models = Some(o)
            }));
        }
        Err(e) => tracing::warn!("model.options without a session: {e}"),
    }
}

/// Makes a model the profile's default for new sessions, offering it if it was hidden.
async fn set_default_model(
    sup: &Supervisor,
    ui: &Ui,
    provider: String,
    model: String,
    confirmed: bool,
) -> Result<(), String> {
    use talaria_core::models::{default_answer, default_body, SetDefault};
    const KEY: &str = "model:default";
    busy(ui, KEY, true);
    let body = default_body(&provider, &model, confirmed);
    let r = match rest_call(ui, sup, "POST", "/api/model/set", Some(body)).await {
        Ok(v) => default_answer(&v),
        Err(e) => SetDefault::Failed(e),
    };
    busy(ui, KEY, false);
    let (ask, out) = match r {
        SetDefault::Done => (None, Ok(())),
        SetDefault::Confirm(why) => (Some((provider, model, why.clone())), Err(why)),
        SetDefault::Failed(e) => (None, Err(e)),
    };
    note(
        ui,
        KEY,
        if ask.is_some() {
            None
        } else {
            out.clone().err()
        },
    );
    let _ = ui.send(UiUpdate::new(move |s| s.manage.confirm_default = ask));
    load_models(sup, ui).await;
    if out.is_ok() {
        // By the name Hermes stored it under: the default is always one sessions can pick.
        let _ = ui.send(UiUpdate::new(|s| {
            let Some(o) = &s.manage.cron_models else {
                return;
            };
            if let Some(p) = o.providers.iter().find(|p| p.slug == o.provider) {
                if !s.models.allows(&p.slug, &o.model) {
                    s.models.set(&p.slug, &p.models, &o.model, true);
                }
            }
        }));
        persist(ui);
    }
    out
}

/// Fetches what a management screen lists. The Inbox is the session list's scheduled runs.
async fn load_panel(sup: &Supervisor, ui: &Ui, panel: Panel) {
    use talaria_core::manage;
    let _ = ui.send(UiUpdate::new(move |s| match panel {
        Panel::Scheduled => s.manage.cron.reloading(),
        Panel::Skills => s.manage.skills.reloading(),
        Panel::Tools => s.manage.toolsets.reloading(),
        Panel::Mcp => s.manage.mcp.reloading(),
        Panel::Commands => s.manage.commands.reloading(),
        Panel::Providers => s.manage.providers.reloading(),
        Panel::Usage => s.manage.usage.reloading(),
        Panel::Inbox
        | Panel::Machines
        | Panel::ModelIcons
        | Panel::Artifacts
        | Panel::Buddy
        | Panel::Phone
        | Panel::Voice
        | Panel::Models
        | Panel::Setup
        | Panel::General
        | Panel::WhatsNew
        | Panel::Editor
        | Panel::Signin => {}
    }));
    match panel {
        Panel::Inbox => refresh_list(sup, ui).await,
        Panel::Machines => {} // the remotes list is the app's, sent from the dispatch loop
        Panel::ModelIcons
        | Panel::Buddy
        | Panel::Phone
        | Panel::Voice
        | Panel::Editor
        | Panel::Signin
        | Panel::WhatsNew => {} // already in the UI
        Panel::Artifacts => {
            if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
                let st = talaria_core::claude_skill::state(&home);
                let _ = ui.send(UiUpdate::new(move |s| s.artifacts.claude_skill = Some(st)));
            }
            artifacts::refresh(sup, ui).await;
        }
        Panel::Models => load_models(sup, ui).await,
        Panel::Setup => setup::check(sup, ui).await,
        Panel::General => setup::check_command(ui),
        Panel::Usage => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.manage.usage_days);
            }));
            let days = rx.await.ok().flatten().unwrap_or(30).clamp(1, 365);
            let (up, mp) = (
                format!("/api/analytics/usage?days={days}"),
                format!("/api/analytics/models?days={days}"),
            );
            let (usage, models) = tokio::join!(
                rest_call(ui, sup, "GET", &up, None),
                rest_call(ui, sup, "GET", &mp, None),
            );
            let r = match (usage, models) {
                (Ok(u), Ok(m)) => Ok(talaria_core::usage::usage_from(&u, &m, days)),
                (Err(e), _) | (_, Err(e)) => Err(e),
            };
            let _ = ui.send(UiUpdate::new(move |s| {
                // An answer for a period no longer chosen is dropped.
                if s.manage.usage_days.unwrap_or(30) == days {
                    s.manage.usage = r.map_or_else(manage::Load::Failed, manage::Load::Ready);
                }
            }));
        }
        Panel::Providers => {
            let r = manage_call(
                sup,
                "model.options",
                serde_json::json!({ "include_unconfigured": true }),
            )
            .await
            .and_then(|v| manage::providers_from(&v));
            // Which sign-ins Talaria can run itself; without the catalog they stay Hermes's own.
            let flows = rest_call(ui, sup, "GET", "/api/providers/oauth", None)
                .await
                .map(|v| manage::sign_in_flows(&v));
            let flows_note = flows
                .as_ref()
                .err()
                .map(|e| format!("Account sign-ins inside Talaria are unavailable: {e}"));
            let flows = flows.unwrap_or_default();
            let endpoints = rest_call(ui, sup, "GET", "/api/providers/custom-endpoints", None)
                .await
                .map(|v| talaria_core::custom_endpoints::endpoints_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.providers = r.map_or_else(manage::Load::Failed, manage::Load::Ready);
                s.manage.sign_in_flows = flows;
                match flows_note {
                    Some(n) => s.manage.notes.insert("prov:catalog".into(), n),
                    None => s.manage.notes.remove("prov:catalog"),
                };
                s.manage.endpoints =
                    endpoints.map_or_else(manage::Load::Failed, manage::Load::Ready);
            }));
        }
        Panel::Commands => {
            // Bound to the open session when there is one, so its project's skills and plugins count.
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.selected.clone());
            }));
            let session = rx.await.ok().flatten();
            let r = manage_call(
                sup,
                "commands.catalog",
                // Absent, not null, when no session is open: some handlers refuse explicit nulls.
                match session {
                    Some(id) => serde_json::json!({ "session_id": id }),
                    None => serde_json::json!({}),
                },
            )
            .await
            .map(|v| manage::commands_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.commands = r.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
        }
        Panel::Scheduled => {
            let r = rest_call(ui, sup, "GET", "/api/cron/jobs", None)
                .await
                .and_then(|v| talaria_core::cron_tasks::tasks_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.cron = r.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
        }
        Panel::Skills => {
            let r = manage_call(
                sup,
                "skills.manage",
                serde_json::json!({ "action": "list" }),
            )
            .await
            .map(|v| manage::skills_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.skills = r.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
        }
        Panel::Tools => {
            let r = manage_call(sup, "tools.list", serde_json::json!({}))
                .await
                .and_then(|v| manage::toolsets_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.toolsets = r.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
        }
        Panel::Mcp => {
            let list = manage_call(sup, "mcp.servers.list", serde_json::json!({})).await;
            let status = manage_call(sup, "mcp.servers.status", serde_json::json!({}))
                .await
                .ok();
            let r = list.and_then(|l| manage::mcp_from(&l, status.as_ref()));
            let catalog = rest_call(ui, sup, "GET", "/api/mcp/catalog", None)
                .await
                .map(|v| talaria_core::mcp_catalog::catalog_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.mcp_catalog =
                    catalog.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.mcp = r.map_or_else(manage::Load::Failed, manage::Load::Ready)
            }));
        }
    }
}

fn notice(ui: &Ui, id: &str, text: String) {
    let id = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        s.session_mut(&id).transcript.push_notice(&text)
    }));
}

/// Runs a typed `/command` the way the gateway defines it, and acts on what it answers.
async fn run_slash(sup: &Supervisor, ui: &Ui, id: &str, text: &str, queued: bool, depth: u8) {
    use talaria_gateway::slash::{self, Directive};
    let Some(parsed) = slash::parse(text) else {
        return notice(
            ui,
            id,
            "Type a command name after the slash, or / to list them.".into(),
        );
    };
    if let Some(why) = slash::not_in_talaria(&parsed.name) {
        return notice(ui, id, why);
    }
    // The gateway leaves /retry to its clients (Hermes's own TUI rewinds and resends too).
    if parsed.name == "retry" {
        return retry(sup, ui, id).await;
    }
    match slash::run(sup, id, &parsed).await {
        Ok(out) => {
            // A command can change the session (model, title, a branch). Read it again first: a fresh
            // snapshot rebuilds the transcript, which would drop a notice added before it.
            if !matches!(out.directive, Directive::Alias(_)) {
                open(sup, ui, id).await;
            }
            match out.directive {
                Directive::Output(t) => {
                    let body = if t.trim().is_empty() {
                        format!("/{}: no output", parsed.name)
                    } else {
                        t
                    };
                    notice(
                        ui,
                        id,
                        match out.warning {
                            Some(w) => format!("warning: {w}\n{body}"),
                            None => body,
                        },
                    );
                }
                Directive::Alias(target) if depth < 3 => {
                    let again = if parsed.arg.is_empty() {
                        format!("/{target}")
                    } else {
                        format!("/{target} {}", parsed.arg)
                    };
                    Box::pin(run_slash(sup, ui, id, &again, queued, depth + 1)).await;
                }
                Directive::Alias(_) => {
                    notice(ui, id, "That command points around in a circle.".into())
                }
                Directive::Prefill { message, notice: n } => {
                    if let Some(n) = n {
                        notice(ui, id, n);
                    }
                    let id = id.to_owned();
                    let _ = ui.send(UiUpdate::new(move |s| s.prefill = Some((id, message))));
                }
                Directive::Send {
                    message,
                    display,
                    notice: n,
                } => {
                    if let Some(n) = n {
                        notice(ui, id, n);
                    }
                    // `display` is what the user sees; `message` may be a skill's scaffolding.
                    let shown = display.or_else(|| Some(text.to_owned()));
                    submit(sup, ui, id, message, shown, queued).await;
                }
            }
        }
        Err(talaria_gateway::error::GatewayError::Rpc(e))
            if e.reason() == Some("unsupported_command") =>
        {
            notice(
                ui,
                id,
                format!(
                    "There is no command /{}. Type / to see the list.",
                    parsed.name
                ),
            );
        }
        Err(e) => notice(ui, id, format!("/{} failed: {e}", parsed.name)),
    }
}

/// `/retry`: take back the session's last stored message and send its words again. A message with
/// pictures goes back in the box instead, since the pictures must be added again.
async fn retry(sup: &Supervisor, ui: &Ui, id: &str) {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let sid = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        let found = s.open.get(&sid).map(|v| {
            let last = v.transcript.rows.iter().rev().find_map(|r| match r {
                talaria_core::transcript::Row::User { message_id, .. } => Some(*message_id),
                _ => None,
            });
            (v.running, last.flatten())
        });
        let _ = tx.send(found);
    }));
    let target = match rx.await.ok().flatten() {
        Some((true, _)) => {
            return notice(
                ui,
                id,
                "The agent is still working. Stop it first, then /retry.".into(),
            )
        }
        Some((false, Some(m))) => m,
        _ => return notice(ui, id, "There is no stored message to try again.".into()),
    };
    let Some(raw) = edit(
        sup,
        ui,
        id,
        Mutation::Rewind {
            target_message_id: target,
        },
    )
    .await
    else {
        return;
    };
    let text = talaria_gateway::mutate::rewound_text(&raw).unwrap_or_default();
    let (text, pictures) = talaria_core::pictures::split(&text);
    if !pictures.is_empty() {
        let n = if pictures.len() == 1 {
            "its picture"
        } else {
            "its pictures"
        };
        let sid = id.to_owned();
        let _ = ui.send(UiUpdate::new(move |s| s.prefill = Some((sid, text))));
        return notice(
            ui,
            id,
            format!("Went back to before your last message. Add {n} again and send it."),
        );
    }
    if text.trim().is_empty() {
        return notice(
            ui,
            id,
            "Went back to before your last message, which had no words to send again.".into(),
        );
    }
    submit(sup, ui, id, text, None, false).await;
}

/// A device-code sign-in: start it, show the code, then long-poll until it ends or the user cancels
/// (which clears `manage.sign_in`). The code is never logged.
async fn provider_sign_in(sup: &Supervisor, ui: &Ui, slug: String, name: String) {
    use talaria_core::manage::{self, SignInPoll};
    let k = format!("prov:{slug}");
    if !talaria_core::cron_tasks::plain_job_id(&slug) {
        return note(
            ui,
            &k,
            Some("Talaria cannot sign in to that provider.".into()),
        );
    }
    busy(ui, &k, true);
    let started = rest_call(
        ui,
        sup,
        "POST",
        &format!("/api/providers/oauth/{slug}/start"),
        None,
    )
    .await
    .and_then(|v| manage::sign_in_from(&v, &slug, &name));
    busy(ui, &k, false);
    let sign_in = match started {
        Ok(s) => s,
        Err(e) => return note(ui, &k, Some(e)),
    };
    let session = sign_in.session_id.clone();
    let _ = ui.send(UiUpdate::new(move |s| s.manage.sign_in = Some(sign_in)));
    let still_open = |session: String| {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let _ = ui.send(UiUpdate::new(move |s| {
            let _ = tx.send(
                s.manage
                    .sign_in
                    .as_ref()
                    .is_some_and(|si| si.session_id == session && si.error.is_none()),
            );
        }));
        rx
    };
    let path = format!("/api/providers/oauth/{slug}/poll/{session}?wait=20");
    let mut failures = 0;
    let outcome = loop {
        if !still_open(session.clone()).await.unwrap_or(false) {
            return; // cancelled
        }
        let r = match rest(ui, sup) {
            Ok(rest) => rest
                .send_within("GET", &path, None, Duration::from_secs(45))
                .await
                .map_err(|e| e.to_string()),
            Err(e) => Err(e),
        };
        match r.map(|v| manage::sign_in_poll(&v, &name)) {
            Ok(SignInPoll::Pending) => failures = 0,
            Ok(done) => break done,
            Err(e) => {
                failures += 1;
                if failures >= 3 {
                    break SignInPoll::Ended(e);
                }
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    };
    match outcome {
        SignInPoll::Approved => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.sign_in = None;
                s.manage.info.insert(k, "Signed in.".into());
            }));
            load_panel(sup, ui, Panel::Providers).await;
        }
        SignInPoll::Ended(e) => {
            let _ = ui.send(UiUpdate::new(move |s| {
                if let Some(si) = s
                    .manage
                    .sign_in
                    .as_mut()
                    .filter(|si| si.session_id == session)
                {
                    si.error = Some(e);
                }
            }));
        }
        SignInPoll::Pending => {}
    }
}

/// Makes a custom endpoint the default (`activate`) or removes it, then reloads the screen.
async fn endpoint_change(sup: &Supervisor, ui: &Ui, id: String, remove: bool) {
    let k = format!("endpoint:{id}");
    let suffix = if remove { "" } else { "/activate" };
    busy(ui, &k, true);
    let r = match talaria_core::custom_endpoints::endpoint_path(&id, suffix) {
        Ok(p) => rest_call(ui, sup, if remove { "DELETE" } else { "POST" }, &p, None)
            .await
            .map(|_| ()),
        Err(e) => Err(e),
    };
    busy(ui, &k, false);
    note(ui, &k, r.err());
    load_panel(sup, ui, Panel::Providers).await;
}

async fn handle(action: Action, sup: Arc<Supervisor>, ui: Ui) {
    let sup_arc = sup.clone();
    let sup = &*sup;
    match action {
        // Handled by the router before it reaches a connection.
        // Handled in the dispatch loop: they belong to no one connection.
        Action::ConnectProfile
        | Action::AddRemote(_)
        | Action::RemoveRemote(_)
        | Action::SetView(_)
        | Action::SetModelIcons(_)
        | Action::SetEditor(_)
        | Action::Buddy(_)
        | Action::Phone(_)
        | Action::Voice(_)
        | Action::DetectTools { .. }
        | Action::PinToolProgram { .. }
        | Action::RunInTerminal { .. }
        | Action::RunSignin(_)
        | Action::RunInBackground { .. }
        | Action::OpenApp { .. }
        | Action::CloseApp(_)
        | Action::KeepApp(_)
        | Action::AppCall { .. }
        | Action::AllowApp { .. }
        | Action::DismissToolRun(_)
        | Action::ProviderSetup(_)
        | Action::InstallHermesInTerminal
        | Action::NewTerminal { .. }
        | Action::CloseTerminal(_)
        | Action::SplitTerminal { .. }
        | Action::SetPanes(_)
        | Action::SetTerminalNames(_)
        | Action::FocusTerminal(_) => {}
        Action::RefreshList => refresh_list(sup, &ui).await,
        Action::SaveState => persist(&ui),
        Action::InstallArtifactsPluginInTerminal | Action::InstallClaudeSkill => {}
        Action::InstallArtifactsPlugin => artifacts::install_plugin(sup, &ui).await,
        Action::RefreshArtifacts => {
            artifacts::refresh(sup, &ui).await;
        }
        Action::OpenArtifact { id, version } => artifacts::fetch(sup, &ui, &id, version).await,
        Action::PinArtifact { id, pinned } => artifacts::set_pinned(sup, &ui, &id, pinned).await,
        Action::RenameArtifact { id, title } => artifacts::rename(sup, &ui, &id, &title).await,
        Action::DeleteArtifact(id) => artifacts::delete(sup, &ui, &id).await,
        Action::OpenArtifactInBrowser(id) => artifacts::open_in_browser(sup, &ui, &id).await,
        Action::PatchArtifactData {
            id,
            key,
            req,
            changes,
        } => artifacts::patch_data(sup, &ui, &id, key, req, changes).await,
        Action::RunArtifactAction {
            id,
            version,
            key,
            req,
            action,
            values,
        } => {
            let answer = run_artifact_action(sup, &ui, &id, version, &action, values).await;
            let answer = match answer {
                Ok(session) => serde_json::json!({ "ok": true, "session_id": session }),
                Err(why) => talaria_core::artifact_bridge::refused(&why),
            };
            let _ = ui.send(UiUpdate::new(move |s| s.artifacts.reply(key, req, answer)));
            artifacts::load_activity(sup, &ui, &id, version).await;
        }
        Action::AllowArtifactActions { id, version } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.artifacts.approvals.insert(id, version);
            }));
            persist(&ui);
        }
        Action::RevokeArtifactActions(id) => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.artifacts.approvals.remove(&id);
            }));
            persist(&ui);
        }
        Action::LoadArtifactActivity { id, version } => {
            artifacts::load_activity(sup, &ui, &id, version).await
        }
        Action::LoadProjects => refresh_projects(sup, &ui).await,
        Action::CreateProject { folder } => {
            let call = talaria_core::projects::create_call(&folder);
            project_call(sup, &ui, "projects.create", call).await
        }
        Action::EditProject { project, edit } => {
            if let Some((method, call)) = talaria_core::projects::edit_call(&project, &edit) {
                let adopted = project.is_auto.then(|| project.id.clone());
                project_call_adopting(sup, &ui, method, call, adopted).await
            }
        }
        Action::SetProjectIcon {
            project,
            own,
            codicon,
        } => {
            let (id, written) = (project.id.clone(), codicon.clone());
            let _ = ui.send(UiUpdate::new(move |s| {
                match own {
                    Some(icon) => {
                        let hermes = written.clone();
                        s.project_icons.insert(
                            id.clone(),
                            talaria_core::icon_catalog::ProjectIcon { icon, hermes },
                        );
                    }
                    None => {
                        s.project_icons.remove(&id);
                    }
                }
                // Shown at once; the refresh after the call confirms it.
                for p in s.projects.iter_mut().flatten().filter(|p| p.id == id) {
                    p.icon = written.clone();
                }
            }));
            let edit = talaria_core::projects::ProjectEdit {
                icon: Some(codicon),
                ..Default::default()
            };
            if let Some((method, call)) = talaria_core::projects::edit_call(&project, &edit) {
                let adopted = project.is_auto.then(|| project.id.clone());
                project_call_adopting(sup, &ui, method, call, adopted).await
            }
        }
        Action::AddProjectFolder { id, path } => {
            project_call(
                sup,
                &ui,
                "projects.add_folder",
                serde_json::json!({ "id": id, "path": path }),
            )
            .await
        }
        Action::RemoveProjectFolder { id, path } => {
            project_call(
                sup,
                &ui,
                "projects.remove_folder",
                serde_json::json!({ "id": id, "path": path }),
            )
            .await
        }
        Action::DeleteProject { id } => {
            let gone = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                if s.entered_project.as_deref() == Some(gone.as_str()) {
                    s.enter_project(None);
                }
            }));
            project_call(sup, &ui, "projects.delete", serde_json::json!({ "id": id })).await
        }
        Action::EnterProject(id) => {
            let entered = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| s.enter_project(entered)));
            if let Some(id) = id {
                load_project(sup, &ui, &id).await;
            }
        }
        Action::RetryConnection => sup.retry(),
        Action::InstallHermes => {
            // One install at a time, on this Mac: the action comes only from a local profile's
            // "not installed".
            let (tx, rx) = tokio::sync::watch::channel(false);
            {
                let mut slot = INSTALL_CANCEL.lock().unwrap_or_else(|e| e.into_inner());
                if slot.is_some() {
                    return;
                }
                *slot = Some(tx);
            }
            let ui = ui.clone();
            tokio::spawn(async move {
                let progress = InstallProgress(ui.clone());
                let r = crate::install::run(crate::install::Source::Official, &progress, rx).await;
                INSTALL_CANCEL
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take();
                match r {
                    Ok(()) => {
                        // Hermes is there now: connect (this may start its gateway).
                        tracing::info!("Hermes installed from Talaria");
                        sup_arc.retry();
                    }
                    Err(message) => {
                        tracing::warn!("installing Hermes did not finish");
                        let _ = ui.send(UiUpdate::new(move |s| s.install.fail(message)));
                    }
                }
            });
        }
        Action::CancelHermesInstall => {
            if let Some(tx) = INSTALL_CANCEL
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
            {
                let _ = tx.send(true);
            }
        }
        Action::Draft { session_id, text } => {
            let _ = ui.send(UiUpdate::new(move |s| s.set_draft(&session_id, &text)));
            persist(&ui);
        }
        Action::Select(id) => {
            // A session this connection already resumed keeps following its events while it is not
            // shown: resuming it again would rebuild its transcript from stored rows mid-turn.
            let (tx, rx) = tokio::sync::oneshot::channel();
            let sel = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.select(&sel);
                let released = s.release_idle();
                let resumed = s.open.get(&sel).is_some_and(|v| v.resumed);
                let _ = tx.send((resumed, released));
            }));
            persist(&ui); // its reply is seen now
            let (resumed, released) = rx.await.unwrap_or_default();
            for old in released {
                sup.close_session(&old);
            }
            if resumed {
                refresh_session_usage(sup, &ui, &id).await;
            } else {
                open(sup, &ui, &id).await;
            }
        }
        Action::Follow(id) => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let sel = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.follow(&sel);
                let released = s.release_idle();
                let resumed = s.open.get(&sel).is_some_and(|v| v.resumed);
                let _ = tx.send((resumed, released));
            }));
            persist(&ui);
            let (resumed, released) = rx.await.unwrap_or_default();
            for old in released {
                sup.close_session(&old);
            }
            if !resumed {
                open(sup, &ui, &id).await;
            }
        }
        Action::PhoneStart {
            cwd,
            model,
            text,
            ticket,
        } => {
            let Some(id) = create_session(sup, &ui, cwd, false).await else {
                return crate::control::finish(
                    ticket,
                    serde_json::json!({ "ok": false,
                        "error": "Hermes did not start a new session, so nothing was sent." }),
                );
            };
            // Never sent to another model than the one picked: the phone then keeps the words.
            let picked = match model {
                Some((provider, model)) => {
                    let m = Mutation::Model {
                        model,
                        provider: Some(provider).filter(|p| !p.is_empty()),
                        reasoning: None,
                        confirm: None,
                    };
                    edit(sup, &ui, &id, m).await.is_some()
                }
                None => true,
            };
            crate::control::finish(
                ticket,
                serde_json::json!({ "ok": true, "id": id, "sent": picked }),
            );
            if picked {
                submit(sup, &ui, &id, text, None, false).await;
            }
        }
        Action::PhoneModels { ticket } => {
            let r = sup
                .call::<talaria_protocol::methods::ModelOptions>(&Default::default())
                .await;
            let Ok(r) = r else {
                return crate::control::finish(
                    ticket,
                    serde_json::json!({ "ok": false, "error": "Hermes did not list its models." }),
                );
            };
            let o = talaria_core::app::ModelOptions::from_result(&r);
            let _ = ui.send(UiUpdate::new(move |s| {
                let o = s.models.filter(&o, (&o.provider, &o.model));
                let list: Vec<_> = o
                    .providers
                    .iter()
                    .flat_map(|p| {
                        p.models.iter().map(|m| {
                            serde_json::json!({ "provider": p.slug, "from": p.name, "model": m,
                                "default": p.slug == o.provider && *m == o.model })
                        })
                    })
                    .collect();
                crate::control::finish(ticket, serde_json::json!({ "ok": true, "models": list }));
            }));
        }
        Action::PhoneArtifact { id, ticket } => {
            let v = artifacts::for_phone(sup, &id).await;
            crate::control::finish(ticket, v);
        }
        Action::PhoneTasks { ticket } => {
            let r = rest_call(&ui, sup, "GET", "/api/cron/jobs", None)
                .await
                .and_then(|v| talaria_core::cron_tasks::tasks_from(&v));
            crate::control::finish(
                ticket,
                match r {
                    Ok(t) => {
                        serde_json::json!({ "ok": true, "tasks": talaria_core::phone::tasks(&t) })
                    }
                    Err(e) => serde_json::json!({ "ok": false, "error": e }),
                },
            );
        }
        Action::NewSession { cwd } => {
            create_session(sup, &ui, cwd, true).await;
        }
        Action::SendExternal {
            session_id,
            text,
            ticket,
        } => {
            let finish = |v: serde_json::Value| crate::control::finish(ticket, v);
            let Some(session_id) = session_id else {
                // A new session; the window moves to it, like Quick Entry.
                match create_session(sup, &ui, None, true).await {
                    Some(id) => {
                        finish(serde_json::json!({ "ok": true, "session_id": id,
                            "message": "Sent in a new session." }));
                        submit(sup, &ui, &id, text, None, false).await;
                    }
                    None => finish(serde_json::json!({ "ok": false,
                        "error": "Hermes did not start a new session; nothing was sent." })),
                }
                return;
            };
            let state_of = |ui: &Ui, sid: String| {
                let (tx, rx) = tokio::sync::oneshot::channel();
                let _ = ui.send(UiUpdate::new(move |s| {
                    let v = s.open.get(&sid);
                    let _ = tx.send((v.is_some_and(|v| v.resumed), v.is_some_and(|v| v.running)));
                }));
                rx
            };
            let (mut resumed, mut running) = state_of(&ui, session_id.clone())
                .await
                .unwrap_or((false, false));
            // The gateway takes input only for a session this connection resumed; resuming one that
            // is already open would rebuild its transcript mid-stream, so only when needed.
            if !resumed {
                open(sup, &ui, &session_id).await;
                (resumed, running) = state_of(&ui, session_id.clone())
                    .await
                    .unwrap_or((false, false));
            }
            if resumed {
                // Once submitted, the message is saved and resent until Hermes confirms it.
                finish(serde_json::json!({ "ok": true, "session_id": session_id }));
                submit(sup, &ui, &session_id, text, None, running).await;
            } else {
                let sid = session_id.clone();
                let _ = ui.send(UiUpdate::new(move |s| s.set_draft(&sid, &text)));
                persist(&ui);
                finish(serde_json::json!({ "ok": false,
                    "error": "Talaria could not open that session, so nothing was sent; the text is                               kept as the session's draft." }));
            }
        }
        Action::NewSessionWithDraft { text, cwd } => {
            if let Some(id) = create_session(sup, &ui, cwd, true).await {
                let _ = ui.send(UiUpdate::new(move |s| s.prefill = Some((id, text))));
            }
        }
        Action::QuickEntry { text, cwd } => {
            if let Some(id) = create_session(sup, &ui, cwd, true).await {
                submit(sup, &ui, &id, text, None, false).await;
            }
        }
        Action::Submit {
            session_id,
            text,
            queued,
        } => submit(sup, &ui, &session_id, text, None, queued).await,
        Action::Complete {
            session_id,
            text,
            seq,
        } => {
            if let Ok(completions) =
                talaria_gateway::slash::complete_any(sup, Some(&session_id), &text).await
            {
                let menu = talaria_core::app::SlashMenu {
                    session_id,
                    text,
                    seq,
                    completions,
                };
                let _ = ui.send(UiUpdate::new(move |s| s.set_slash_menu(menu)));
            }
        }
        Action::Slash {
            session_id,
            text,
            queued,
        } => run_slash(sup, &ui, &session_id, &text, queued, 0).await,
        Action::RetryInput {
            session_id,
            input_id,
        } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let sid = session_id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.session_mut(&sid).retry_failed(&input_id));
            }));
            if let Ok(Some(intent)) = rx.await {
                send_intent(sup, &ui, intent).await;
            }
        }
        Action::AttachImage { session_id, path } => attach_image(sup, &ui, session_id, path).await,
        // A staged image is not tied to the session (the canonical gateway has no `image.detach`):
        // it goes with a message only when `prompt.submit` names it, so removing the chip is enough.
        Action::DetachImage { session_id, path } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&session_id).detached(&path)
            }));
        }
        Action::Steer {
            session_id,
            admission_id,
        } => {
            let params = CanonicalSteerQueuedParams {
                admission_id,
                profile: None,
                session_id,
            };
            if let Err(e) = sup.call::<PromptSteerQueued>(&params).await {
                tracing::warn!("steer failed: {e}");
            }
        }
        Action::DiscardInput {
            session_id,
            input_id,
        } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&session_id).discard_input(&input_id)
            }));
        }
        Action::Interrupt {
            session_id,
            execution_generation,
        } => {
            let params = CanonicalControlParams {
                execution_generation,
                profile: None,
                session_id,
            };
            if let Err(e) = sup.call::<SessionInterrupt>(&params).await {
                tracing::warn!("interrupt failed: {e}");
            }
        }
        Action::Approve { prompt, choice } => {
            answer(sup, &ui, prompt, Reply::Approval(choice)).await
        }
        Action::Clarify {
            prompt,
            answer: text,
        } => answer(sup, &ui, prompt, Reply::Clarify(text)).await,
        Action::Rename { session_id, title } => {
            edit_only(sup, &ui, &session_id, Mutation::Rename(title)).await
        }
        Action::Unarchive { session_id } => {
            edit_only(sup, &ui, &session_id, Mutation::Archive(false)).await
        }
        Action::Archive { session_id } => {
            edit_only(sup, &ui, &session_id, Mutation::Archive(true)).await
        }
        Action::LoadModelOptions { session_id } => {
            let params = talaria_protocol::types::ModelOptionsParams {
                session_id: Some(session_id),
                ..Default::default()
            };
            match sup
                .call::<talaria_protocol::methods::ModelOptions>(&params)
                .await
            {
                Ok(r) => {
                    let o = talaria_core::app::ModelOptions::from_result(&r);
                    let _ = ui.send(UiUpdate::new(move |s| {
                        s.models.adopt(&o);
                        s.model_options = Some(o)
                    }));
                }
                Err(e) => tracing::warn!("model.options: {e}"),
            }
        }
        Action::SetModel {
            session_id,
            model,
            provider,
            confirm,
        } => {
            let sid = session_id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.session_mut(&sid).model_confirm = None
            }));
            let m = Mutation::Model {
                model,
                provider: Some(provider).filter(|p| !p.is_empty()),
                reasoning: None,
                confirm,
            };
            edit_only(sup, &ui, &session_id, m).await
        }
        Action::CancelModelConfirm { session_id } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                let v = s.session_mut(&session_id);
                v.model_confirm = None;
                v.transcript.push_notice("Model not switched.");
            }));
        }
        Action::SetReasoning { session_id, effort } => {
            edit_only(sup, &ui, &session_id, Mutation::Reasoning(effort)).await
        }
        Action::DismissArtifact(id) => {
            let _ = ui.send(UiUpdate::new(move |s| s.dismiss_artifact(&id)));
            persist(&ui);
        }
        Action::KeepArtifactOnCard(id) => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.dismissed_artifacts.remove(&id);
            }));
            persist(&ui);
        }
        Action::DismissFromCard { session_id } => {
            let _ = ui.send(UiUpdate::new(move |s| s.dismiss_from_card(&session_id)));
            persist(&ui);
        }
        Action::KeepOnCard {
            session_ids,
            artifact_ids,
        } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                for id in &session_ids {
                    s.keep_on_card(id);
                }
                for id in &artifact_ids {
                    s.dismissed_artifacts.remove(id);
                }
            }));
            persist(&ui);
        }
        Action::DismissAllFromCard { project_id } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.dismiss_all_from_card(&project_id);
                s.dismiss_artifacts_on_card(&project_id);
            }));
            persist(&ui);
        }
        Action::HideGroup { id } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.hide_group(&id);
            }));
            persist(&ui);
        }
        Action::SetRowOrder { lane, order } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.row_orders.insert(lane, order);
            }));
        }
        Action::ToggleFold { id } => {
            let _ = ui.send(UiUpdate::new(move |s| s.toggle_fold(&id)));
            persist(&ui);
        }
        Action::ShowGroup { id } => {
            let _ = ui.send(UiUpdate::new(move |s| s.show_group(&id)));
            persist(&ui);
        }
        Action::DismissRun { job, session_id } => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.dismissed_runs.insert(job, session_id);
            }));
            persist(&ui);
        }
        Action::ShowPanel(panel) => {
            let _ = ui.send(UiUpdate::new(move |s| s.show_panel(panel)));
            if panel.is_none() {
                persist(&ui); // back at the conversation: its reply is seen
            }
            if let Some(p) = panel {
                load_panel(sup, &ui, p).await;
            }
        }
        Action::ReloadPanel => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.manage.panel);
            }));
            if let Ok(Some(p)) = rx.await {
                load_panel(sup, &ui, p).await;
            }
        }
        Action::CronJob { action, job_id } => {
            use talaria_core::cron_tasks::job_path;
            let (method, suffix) = match action.as_str() {
                "pause" => ("POST", "/pause"),
                "resume" => ("POST", "/resume"),
                "cancel" => ("POST", "/cancel"),
                "remove" => ("DELETE", ""),
                _ => return,
            };
            let key = format!("cron:{job_id}");
            busy(&ui, &key, true);
            let r = match job_path(&job_id, suffix) {
                Ok(path) => rest_call(&ui, sup, method, &path, None).await.map(|_| ()),
                Err(e) => Err(e.to_string()),
            };
            note(&ui, &key, r.err());
            busy(&ui, &key, false);
            load_panel(sup, &ui, Panel::Scheduled).await;
        }
        Action::CronAdd {
            name,
            schedule,
            prompt,
            model,
            workdir,
        } => {
            busy(&ui, "cron:new", true);
            // Everything in one request: model and folder included.
            let edit = talaria_core::cron_tasks::JobEdit {
                name: Some(name),
                schedule: Some(schedule),
                prompt: Some(prompt),
                model,
                workdir,
            };
            let r = send_job(
                &ui,
                sup,
                "POST",
                "/api/cron/jobs".into(),
                edit,
                talaria_core::cron_tasks::create_body,
            )
            .await;
            match r {
                Err(e) => note(&ui, "cron:new", Some(e)),
                Ok(rewritten) => {
                    let line = match rewritten {
                        Some(s) => format!("Added, scheduled as {s}."),
                        None => "Added.".into(),
                    };
                    let _ = ui.send(UiUpdate::new(move |s| {
                        s.manage.info.insert("cron:new".into(), line);
                    }));
                }
            }
            busy(&ui, "cron:new", false);
            load_panel(sup, &ui, Panel::Scheduled).await;
        }
        Action::CronEdit { job_id, edit } => {
            use talaria_core::cron_tasks::{job_path, update_body};
            let key = format!("cron:{job_id}");
            busy(&ui, &key, true);
            let r = match job_path(&job_id, "") {
                Ok(path) => send_job(&ui, sup, "PUT", path, edit, update_body).await,
                Err(e) => Err(e.to_string()),
            };
            match r {
                Err(e) => note(&ui, &key, Some(e)),
                Ok(Some(s)) => {
                    let (key, line) = (key.clone(), format!("Scheduled as {s}."));
                    let _ = ui.send(UiUpdate::new(move |st| {
                        st.manage.info.insert(key, line);
                    }));
                }
                Ok(None) => {}
            }
            busy(&ui, &key, false);
            load_panel(sup, &ui, Panel::Scheduled).await;
        }
        Action::CronRun { job_id } => {
            // Hermes answers `trigger` when the run is over: the row shows it running (with Stop)
            // until then. A long run outlasting the wait carries on in Hermes.
            let key = format!("cron:{job_id}");
            let run_key = format!("{key}:run");
            let set_running = |on: bool| {
                let (key, run_key) = (key.clone(), run_key.clone());
                let _ = ui.send(UiUpdate::new(move |s| {
                    s.manage.notes.remove(&key);
                    s.manage.info.remove(&key);
                    s.manage.ran.remove(&key);
                    if on {
                        s.manage.busy.insert(run_key);
                    } else {
                        s.manage.busy.remove(&run_key);
                    }
                }));
            };
            set_running(true);
            // What ran before, so the run this makes can be told apart and linked to.
            let before = cron_run_ids(sup, &ui, &job_id).await;
            let r = match (
                talaria_core::cron_tasks::job_path(&job_id, "/trigger"),
                rest(&ui, sup),
            ) {
                (Ok(path), Ok(rest)) => rest
                    .send_within("POST", &path, None, Duration::from_secs(4 * 3600))
                    .await
                    .map(|_| ())
                    .map_err(|e| match e {
                        talaria_gateway::rest::RestError::Timeout => {
                            "Still running in Hermes; its result arrives in the Inbox.".to_owned()
                        }
                        e => e.to_string(),
                    }),
                (Err(e), _) => Err(e.to_string()),
                (_, Err(e)) => Err(e),
            };
            let after = match r {
                Ok(()) => cron_run_ids(sup, &ui, &job_id).await,
                Err(_) => None,
            };
            set_running(false);
            match r {
                Ok(()) => {
                    let looked = before.zip(after);
                    let _ = ui.send(UiUpdate::new(move |s| {
                        let line = match looked {
                            Some((before, after)) => {
                                match talaria_core::cron_tasks::new_run(&before, &after) {
                                    Some(run) => {
                                        s.manage.ran.insert(key, run);
                                        return;
                                    }
                                    // A script-only task leaves no conversation.
                                    None => "Ran just now.",
                                }
                            }
                            None => "Ran just now; the result is in the Inbox (gear menu).",
                        };
                        s.manage.info.insert(key, line.into());
                    }));
                }
                Err(e) => note(&ui, &key, Some(e)),
            }
            load_panel(sup, &ui, Panel::Scheduled).await;
            refresh_list(sup, &ui).await;
        }
        Action::LoadCronModels => load_models(sup, &ui).await,
        Action::SetUpClaudeSubscription => setup::claude_subscription(sup, &ui).await,
        Action::CancelClaudeSetup => setup::cancel(&ui),
        Action::AddHelper => setup::add_helper(sup, &ui).await,
        Action::SetModels(models) => {
            let _ = ui.send(UiUpdate::new(move |s| s.models = models));
            persist(&ui);
        }
        Action::SetDefaultModel {
            provider,
            model,
            confirmed,
        } => {
            let _ = set_default_model(sup, &ui, provider, model, confirmed).await;
        }
        Action::SetToolset { name, enabled } => {
            let key = format!("toolset:{name}");
            busy(&ui, &key, true);
            let r = manage_call(
                sup,
                "tools.configure",
                serde_json::json!({
                    "action": if enabled { "enable" } else { "disable" }, "names": [name]
                }),
            )
            .await
            .and_then(|v| {
                let unknown = v.get("unknown").and_then(|u| u.as_array());
                match unknown {
                    Some(u) if !u.is_empty() => Err("Hermes does not know this toolset.".into()),
                    _ => Ok(v),
                }
            });
            note(&ui, &key, r.err());
            busy(&ui, &key, false);
            load_panel(sup, &ui, Panel::Tools).await;
        }
        Action::McpTest(name) => {
            let key = format!("mcp:{name}");
            busy(&ui, &key, true);
            let line =
                match manage_call(sup, "mcp.servers.test", serde_json::json!({ "name": name }))
                    .await
                {
                    Ok(v) if v.get("ok").and_then(|o| o.as_bool()) == Some(true) => {
                        let n = v
                            .get("tools")
                            .and_then(|t| t.as_array())
                            .map_or(0, Vec::len);
                        format!("Connected: {n} tools.")
                    }
                    Ok(v) => format!(
                        "Could not connect: {}",
                        v.get("error")
                            .and_then(|e| e.as_str())
                            .unwrap_or("no reason given")
                    ),
                    Err(e) => e,
                };
            note(&ui, &key, Some(line));
            busy(&ui, &key, false);
            load_panel(sup, &ui, Panel::Mcp).await;
        }
        Action::SaveProviderKey { slug, key } => {
            let k = format!("prov:{slug}");
            busy(&ui, &k, true);
            let r = manage_call(
                sup,
                "model.save_key",
                serde_json::json!({ "slug": slug, "api_key": key.0 }),
            )
            .await;
            drop(key);
            note(
                &ui,
                &k,
                Some(match r {
                    Ok(_) => "Key saved.".to_owned(),
                    Err(e) => e,
                }),
            );
            busy(&ui, &k, false);
            load_panel(sup, &ui, Panel::Providers).await;
        }
        Action::DisconnectProvider(slug) => {
            let k = format!("prov:{slug}");
            busy(&ui, &k, true);
            let r = manage_call(sup, "model.disconnect", serde_json::json!({ "slug": slug })).await;
            note(
                &ui,
                &k,
                Some(match r {
                    Ok(_) => "Disconnected.".to_owned(),
                    Err(e) => e,
                }),
            );
            busy(&ui, &k, false);
            load_panel(sup, &ui, Panel::Providers).await;
        }
        Action::ProviderSignIn { slug, name } => provider_sign_in(sup, &ui, slug, name).await,
        Action::CancelSignIn => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                let open = s.manage.sign_in.take().filter(|si| si.error.is_none());
                let _ = tx.send(open.map(|si| si.session_id));
            }));
            if let Ok(Some(id)) = rx.await {
                if talaria_core::cron_tasks::plain_job_id(&id) {
                    let path = format!("/api/providers/oauth/sessions/{id}");
                    let _ = rest_call(&ui, sup, "DELETE", &path, None).await;
                }
            }
        }
        Action::SaveEndpoint { draft } => {
            use talaria_core::custom_endpoints as ce;
            let k = "endpoint:form".to_owned();
            let body = match ce::save_body(&draft) {
                Ok(b) => b,
                Err(e) => return note(&ui, &k, Some(e)),
            };
            busy(&ui, &k, true);
            let r = rest_call(
                &ui,
                sup,
                "POST",
                "/api/providers/custom-endpoints",
                Some(body),
            )
            .await;
            busy(&ui, &k, false);
            match r {
                Ok(_) => {
                    let _ = ui.send(UiUpdate::new(move |s| {
                        s.manage.notes.remove(&k);
                        s.manage.endpoint_saved = true;
                        s.manage.endpoint_check = None;
                    }));
                    load_panel(sup, &ui, Panel::Providers).await;
                }
                Err(e) => note(&ui, &k, Some(e)),
            }
        }
        Action::CheckEndpoint { base_url, api_key } => {
            use talaria_core::custom_endpoints as ce;
            let k = "endpoint:check".to_owned();
            let body = match ce::check_body(&base_url, api_key.as_ref().map(|s| s.0.as_str())) {
                Ok(b) => b,
                Err(e) => return note(&ui, &k, Some(e)),
            };
            busy(&ui, &k, true);
            let r = rest_call(
                &ui,
                sup,
                "POST",
                "/api/providers/custom-endpoints/validate",
                Some(body),
            )
            .await
            .map(|v| ce::check_from(&v));
            busy(&ui, &k, false);
            let _ = ui.send(UiUpdate::new(move |s| match r {
                Ok(c) => {
                    s.manage.notes.remove(&k);
                    s.manage.endpoint_check = Some(c);
                }
                Err(e) => {
                    s.manage.notes.insert(k, e);
                    s.manage.endpoint_check = None;
                }
            }));
        }
        Action::UseEndpoint(id) => endpoint_change(sup, &ui, id, false).await,
        Action::RemoveEndpoint(id) => endpoint_change(sup, &ui, id, true).await,
        Action::SetUsagePeriod(days) => {
            let _ = ui.send(UiUpdate::new(move |s| {
                s.manage.usage_days = Some(days);
                s.manage.usage = talaria_core::manage::Load::Loading;
            }));
            load_panel(sup, &ui, Panel::Usage).await;
        }
        Action::McpInstall { entry, env } => {
            use talaria_core::mcp_catalog as cat;
            let k = format!("mcpcat:{}", entry.name);
            let values: Vec<(String, String)> = env.into_iter().map(|(n, s)| (n, s.0)).collect();
            let body = match cat::install_body(&entry, &values) {
                Ok(b) => b,
                Err(e) => return note(&ui, &k, Some(e)),
            };
            drop(values);
            busy(&ui, &k, true);
            let r = rest_call(&ui, sup, "POST", "/api/mcp/catalog/install", Some(body)).await;
            busy(&ui, &k, false);
            match r {
                Ok(v) => {
                    let line = cat::install_outcome(&v, &entry);
                    // On the catalog row: a background install has no server row yet.
                    let _ = ui.send(UiUpdate::new(move |s| {
                        s.manage.notes.remove(&k);
                        s.manage.info.insert(k, line);
                    }));
                    load_panel(sup, &ui, Panel::Mcp).await;
                }
                Err(e) => note(&ui, &k, Some(e)),
            }
        }
        Action::McpRemove(name) => {
            let key = format!("mcp:{name}");
            busy(&ui, &key, true);
            let r = manage_call(
                sup,
                "mcp.servers.remove",
                serde_json::json!({ "name": name }),
            )
            .await;
            note(&ui, &key, r.err());
            busy(&ui, &key, false);
            load_panel(sup, &ui, Panel::Mcp).await;
        }
        Action::ReloadSkills { session_id } => {
            busy(&ui, "skills", true);
            let r = manage_call(
                sup,
                "skills.reload",
                serde_json::json!({ "session_id": session_id }),
            )
            .await;
            note(&ui, "skills", r.err());
            busy(&ui, "skills", false);
            load_panel(sup, &ui, Panel::Skills).await;
        }
        Action::Search { query } => {
            let q = query.trim().to_owned();
            let qq = q.clone();
            let changed = ui_changed(&ui, move |s| s.set_search(&qq)).await;
            if q.is_empty() || !changed {
                return;
            }
            // Ask only once typing pauses: a query per keystroke would race and cost a ticket each.
            tokio::time::sleep(Duration::from_millis(250)).await;
            let (tx, rx) = tokio::sync::oneshot::channel();
            let qq = q.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.search.as_ref().is_some_and(|x| x.query == qq));
            }));
            if !rx.await.unwrap_or(false) {
                return;
            }
            let titles = async {
                let params: CanonicalListParams = serde_json::from_value(serde_json::json!(
                    { "limit": 50, "scope": "stored", "query": q }))
                .ok()?;
                match sup.call::<SessionList>(&params).await {
                    Ok(l) => Some(l.sessions),
                    Err(e) => {
                        tracing::warn!("search: {e}");
                        None
                    }
                }
            };
            // Inside messages too (Hermes's full-text index); scheduled runs stay out, as in Recents.
            let path = format!(
                "/api/sessions/search?q={}&limit=30&exclude_sources=cron",
                talaria_gateway::rest::query_value(&q)
            );
            let messages = rest_call(&ui, sup, "GET", &path, None);
            let (titles, messages) = tokio::join!(titles, messages);
            let hits = messages.map(|v| talaria_core::app::hits_from(&v));
            let _ = ui.send(UiUpdate::new(move |s| {
                if let Some(rows) = titles {
                    s.set_search_results(&q, &rows);
                }
                match hits {
                    Ok(h) => s.set_search_hits(&q, h),
                    Err(e) => s.set_search_hits_failed(&q, e),
                }
            }));
        }
        Action::Branch {
            session_id,
            through_message_id,
        } => {
            let m = Mutation::Branch {
                title: None,
                through_message_id,
            };
            if let Some(raw) = edit(sup, &ui, &session_id, m).await {
                if let Some(new) = talaria_gateway::mutate::branched_session_id(&raw) {
                    let new = new.to_owned();
                    let sel = new.clone();
                    let _ = ui.send(UiUpdate::new(move |s| s.select(&sel)));
                    open(sup, &ui, &new).await;
                    refresh_list(sup, &ui).await;
                    notice(
                        &ui,
                        &new,
                        "Branched from the conversation you were in.".into(),
                    );
                }
            }
        }
        Action::Rewind {
            session_id,
            message_id,
        } => {
            let m = Mutation::Rewind {
                target_message_id: message_id,
            };
            if let Some(raw) = edit(sup, &ui, &session_id, m).await {
                // The words go back in the box; the lines naming its pictures do not.
                let mut pictures = 0;
                if let Some(text) = talaria_gateway::mutate::rewound_text(&raw) {
                    let (text, p) = talaria_core::pictures::split(&text);
                    pictures = p.len();
                    let id = session_id.clone();
                    let _ = ui.send(UiUpdate::new(move |s| s.prefill = Some((id, text))));
                }
                let mut note =
                    "Went back to before that message. Its text is in the box to edit and resend."
                        .to_owned();
                match pictures {
                    0 => {}
                    1 => note.push_str(" Add its picture again to send it with it."),
                    _ => note.push_str(" Add its pictures again to send them with it."),
                }
                notice(&ui, &session_id, note);
            }
        }
        Action::Export {
            session_id,
            format,
            path,
        } => {
            let params = talaria_protocol::types::SessionExportParams {
                session_id: session_id.clone(),
                format,
                redact: false,
                profile: None,
            };
            let result = match sup
                .call::<talaria_protocol::methods::SessionExport>(&params)
                .await
            {
                Ok(r) => tokio::fs::write(&path, r.content)
                    .await
                    .map(|_| format!("Saved the conversation to {path}."))
                    .map_err(|e| format!("Could not write {path}: {e}")),
                Err(e) => Err(format!("Could not export: {e}")),
            };
            notice(&ui, &session_id, result.unwrap_or_else(|e| e));
        }
        Action::Delete { session_id } => edit_only(sup, &ui, &session_id, Mutation::Delete).await,
        Action::DiscardEmpty { session_id } => discard_empty(sup, &ui, &session_id).await,
        Action::Pin { session_id, pinned } => {
            edit_only(sup, &ui, &session_id, Mutation::Pin(pinned)).await
        }
    }
}

enum Reply {
    Approval(String),
    Clarify(String),
}

/// Sends one answer. The card is marked in flight first, so a second click is refused; it is cleared
/// by the gateway's `.settled` event, or here if the answer never arrived.
async fn answer(
    sup: &Supervisor,
    ui: &Ui,
    prompt: talaria_gateway::prompt::PromptRef,
    reply: Reply,
) {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let p = prompt.clone();
    let _ = ui.send(UiUpdate::new(move |s| {
        let _ = tx.send(s.session_mut(&p.session_id).begin_answer(&p));
    }));
    if !rx.await.unwrap_or(false) {
        return;
    }
    let result = match &reply {
        Reply::Approval(c) => respond_approval(sup, &prompt, c).await.map(|_| ()),
        Reply::Clarify(a) => respond_clarify(sup, &prompt, a).await.map(|_| ()),
    };
    if let Err(e) = result {
        tracing::warn!("prompt answer failed: {e}");
        let _ = ui.send(UiUpdate::new(move |s| {
            s.session_mut(&prompt.session_id)
                .answer_failed(&prompt.prompt_id)
        }));
    }
}

#[cfg(test)]
mod tool_run_tests {
    use super::*;
    use talaria_core::project_tools::{Run, ToolsView};

    /// Applies every Tools update sent so far.
    fn drain(rx: &mut tokio::sync::mpsc::UnboundedReceiver<UiUpdate>, view: &mut ToolsView) {
        while let Ok(u) = rx.try_recv() {
            if let UiUpdate::Tools(apply) = u {
                apply(view);
            }
        }
    }

    #[tokio::test]
    async fn a_failed_run_keeps_its_last_error_line_and_a_stopped_one_disappears() {
        let root = std::env::temp_dir().to_string_lossy().into_owned();
        let key = std::path::PathBuf::from(&root);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut view = ToolsView::default();
        let line =
            "for i in $(seq 1 5000); do echo out $i; done; echo 'needs a confirmation' >&2; exit 3";
        run_in_background(
            tx.clone(),
            root.clone(),
            "Start".into(),
            line.into(),
            "t".into(),
            "c".into(),
        )
        .await;
        drain(&mut rx, &mut view);
        match view.runs.get(&key) {
            Some(Run::Failed { last_line, .. }) => assert_eq!(last_line, "needs a confirmation"),
            other => panic!("{other:?}"),
        }
        // A second run at the same root is refused while one runs; Stop ends it.
        let long = tokio::spawn(run_in_background(
            tx.clone(),
            root.clone(),
            "Start".into(),
            "echo started; sleep 30".into(),
            "t".into(),
            "c".into(),
        ));
        tokio::time::sleep(Duration::from_millis(500)).await;
        drain(&mut rx, &mut view);
        assert!(matches!(view.runs.get(&key), Some(Run::Running { .. })));
        run_in_background(
            tx.clone(),
            root.clone(),
            "Again".into(),
            "exit 0".into(),
            "t".into(),
            "c".into(),
        )
        .await;
        stop_tool_run(&root);
        tokio::time::timeout(Duration::from_secs(5), long)
            .await
            .expect("stopped")
            .unwrap();
        drain(&mut rx, &mut view);
        assert!(!view.runs.contains_key(&key), "{:?}", view.runs.get(&key));
    }
}

#[cfg(test)]
mod attaching_tests {
    use super::*;

    #[tokio::test]
    async fn a_send_waits_for_images_being_staged_and_only_those_of_its_session() {
        let staging = Attaching::begin("s-wait");
        let other = Attaching::begin("s-other");
        let waiting = tokio::spawn(Attaching::settle("s-wait", Duration::from_secs(5)));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!waiting.is_finished(), "waits while its image is staged");
        drop(staging);
        tokio::time::timeout(Duration::from_secs(1), waiting)
            .await
            .expect("goes once it is staged")
            .unwrap();
        // Another session's staging holds nothing up.
        tokio::time::timeout(
            Duration::from_secs(1),
            Attaching::settle("s-free", Duration::from_secs(5)),
        )
        .await
        .expect("nothing staged, no wait");
        drop(other);
        assert!(!Attaching::busy("s-other"));
    }
}

#[cfg(test)]
mod live_run_tests {
    use super::*;

    /// A task run by hand, opened while it runs: one run in the Inbox with its task's name, nothing
    /// in Recents. Needs a model that answers (see `scripts/stub_llm.py`).
    #[tokio::test]
    #[ignore = "needs hermes and a prepared temp HERMES_HOME"]
    async fn a_run_shows_once_by_its_tasks_name() {
        let home = std::env::var("TALARIA_TEST_HERMES_HOME").expect("a temp Hermes home");
        assert!(!home.starts_with(&(std::env::var("HOME").unwrap() + "/.hermes")));
        let (sup, mut msgs) = Supervisor::spawn(
            talaria_gateway::connector::WsConnector {
                attacher: talaria_gateway::attach::LocalAttacher::default(),
            },
            Default::default(),
        );
        while !matches!(
            msgs.recv().await.expect("a connection"),
            Msg::State(ConnState::Connected { .. })
        ) {}
        let tickets = Arc::new(talaria_gateway::rest::Tickets::local(None).unwrap());
        TICKETS
            .lock()
            .unwrap()
            .insert("default".into(), ("default".into(), tickets));
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let ui = Ui::new(tx, "default");
        let state = Arc::new(std::sync::Mutex::new(AppState::new()));
        let s2 = state.clone();
        tokio::spawn(async move {
            while let Some(u) = rx.recv().await {
                if let UiUpdate::State { apply, .. } = u {
                    apply(&mut s2.lock().unwrap());
                }
            }
        });
        refresh_list(&sup, &ui).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        let before: Vec<String> = {
            let s = state.lock().unwrap();
            s.scheduled.iter().map(|r| r.session_id.clone()).collect()
        };
        let api = rest(&ui, &sup).unwrap();
        let body =
            serde_json::json!({ "name": "Live check", "prompt": "hi", "schedule": "0 9 1 1 *" });
        let job = api
            .send("POST", "/api/cron/jobs", Some(&body))
            .await
            .unwrap();
        let path = format!("/api/cron/jobs/{}", job["id"].as_str().unwrap());
        let (trigger, at) = (rest(&ui, &sup).unwrap(), format!("{path}/trigger"));
        let run = tokio::spawn(async move {
            let wait = Duration::from_secs(120);
            trigger.send_within("POST", &at, None, wait).await.is_ok()
        });
        let (mut seen, mut opened) = (Vec::new(), false);
        while !run.is_finished() {
            while let Ok(m) = msgs.try_recv() {
                state.lock().unwrap().apply(m);
            }
            refresh_list(&sup, &ui).await;
            tokio::time::sleep(Duration::from_millis(300)).await;
            let mine = {
                let s = state.lock().unwrap();
                let twice = |r: &&talaria_core::app::SessionRow| {
                    s.sessions.iter().any(|x| x.session_id == r.session_id)
                };
                assert!(!s.scheduled.iter().any(|r| twice(&r)), "also in Recents");
                let new = |r: &&talaria_core::app::SessionRow| !before.contains(&r.session_id);
                let mine = s.scheduled.iter().filter(|r| r.running).find(new);
                mine.map(|r| (r.session_id.clone(), r.title.clone()))
            };
            let Some((id, title)) = mine else { continue };
            seen.push(title);
            if !opened {
                opened = true;
                open(&sup, &ui, &id).await;
            }
        }
        api.send("DELETE", &path, None).await.unwrap();
        assert!(run.await.unwrap() && opened);
        println!("{seen:?}");
        assert!(seen.iter().all(|t| t.starts_with("Live check · ")));
    }
}
