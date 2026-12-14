//! gpui views for Talaria. Views read [`Model`] and dispatch [`Action`]s; they never call the gateway.

mod actions;
mod composer;
mod icons;
mod quick;
mod root;
mod terminal_view;
mod theme;
#[cfg(target_os = "macos")]
pub mod web_view;

use std::collections::HashMap;

use gpui::{Context, EventEmitter};
use talaria_core::app::{AppState, ProfileInfo};
use talaria_gateway::prompt::PromptRef;
use tokio::sync::mpsc::UnboundedSender;

pub use actions::{init, CheckForUpdates, SetBetaUpdates};
pub use icons::Assets;
pub use quick::open_quick_entry;
pub use root::{open_main_window, Root};
pub use theme::{is_light, terminal_colors};

/// Something secret the user typed (an API key). Its Debug never shows it, so an `Action` printed
/// anywhere cannot leak it.
#[derive(Clone)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(redacted)")
    }
}

/// What the user asked for. The app layer performs it against the gateway and reports back through
/// [`Model::state`].
#[derive(Debug, Clone)]
pub enum Action {
    RefreshList,
    /// Saves this profile's state now (a reply was seen by bringing the window forward).
    SaveState,
    Select(String),
    /// A new session; `cwd` is a folder the user chose (or [`Model::new_session_cwd`]), else the
    /// gateway picks its default.
    NewSession {
        cwd: Option<String>,
    },
    Submit {
        session_id: String,
        text: String,
        queued: bool,
    },
    RetryInput {
        session_id: String,
        input_id: String,
    },
    /// Turn a message queued behind the running turn into a steer: the agent reads it mid-turn.
    Steer {
        session_id: String,
        admission_id: String,
    },
    DiscardInput {
        session_id: String,
        input_id: String,
    },
    /// Queue an image file for the next message in this session.
    AttachImage {
        session_id: String,
        path: String,
    },
    DetachImage {
        session_id: String,
        path: String,
    },
    /// Ask the gateway which providers and models the picker can offer for this session.
    LoadModelOptions {
        session_id: String,
    },
    /// Switch this session's model (fenced on its revision and generation; deferred mid-turn).
    SetModel {
        session_id: String,
        model: String,
        provider: String,
        /// The token of a warning the user confirmed (`ModelConfirm`); None for a first pick.
        confirm: Option<String>,
    },
    /// Drop a model pick Hermes asked to confirm.
    CancelModelConfirm {
        session_id: String,
    },
    /// Pin this session's reasoning effort; `None` returns it to the profile's.
    SetReasoning {
        session_id: String,
        effort: Option<String>,
    },
    /// Ask for completions of the `/` text in a session's composer. `seq` orders the requests.
    Complete {
        session_id: String,
        text: String,
        seq: u64,
    },
    /// Run a typed `/command` on the gateway. `queued`: the session is mid-turn, so anything the
    /// command sends to the agent waits its turn.
    Slash {
        session_id: String,
        text: String,
        queued: bool,
    },
    /// Show a management screen (`None`: the conversation) and load what it lists.
    ShowPanel(Option<talaria_core::manage::Panel>),
    /// Fetch the screen on show again.
    ReloadPanel,
    /// `pause`, `resume` or `remove` one scheduled task.
    CronJob {
        action: String,
        job_id: String,
    },
    /// A new scheduled task (`cron.manage add`), then its model and folder (`hermes cron edit`,
    /// this Mac's profiles only; ADR 0013).
    CronAdd {
        name: String,
        schedule: String,
        prompt: String,
        /// (provider, model); None runs on the profile's default model.
        model: Option<(String, String)>,
        workdir: Option<String>,
    },
    /// Change a task with `hermes cron edit` (this Mac's profiles only).
    CronEdit {
        job_id: String,
        edit: talaria_core::cron_tasks::JobEdit,
    },
    /// Run a task now with `hermes cron run` (this Mac's profiles only).
    CronRun {
        job_id: String,
    },
    /// The models a task can pin (`model.options`, configured providers only).
    LoadCronModels,
    /// Turn a toolset on or off for the profile.
    SetToolset {
        name: String,
        enabled: bool,
    },
    McpTest(String),
    McpRemove(String),
    /// Add an MCP server from Hermes's catalog, with the values typed for its settings.
    McpInstall {
        entry: talaria_core::mcp_catalog::Entry,
        env: Vec<(String, Secret)>,
    },
    /// Rescan skill folders. A real gateway refuses this without a session (it scopes the rescan).
    ReloadSkills {
        session_id: String,
    },
    /// Send `text` in a session from outside the window (`talaria send`): opened first if needed.
    SendExternal {
        session_id: Option<String>,
        text: String,
        /// Where the outcome goes (`talaria send` waits for it): a ticket the app looks up.
        ticket: u64,
    },
    /// Start a new session with `text` in its message box, unsent; in `cwd` when given (a
    /// dashboard's project folder).
    NewSessionWithDraft {
        text: String,
        cwd: Option<String>,
    },
    /// Start a new session and send `text` in it (the quick-entry panel).
    QuickEntry {
        text: String,
        cwd: Option<String>,
    },
    /// What is typed in the sidebar search ("" clears it).
    Search {
        query: String,
    },
    /// A new session copying this one through a message (all of it when None), then open it.
    Branch {
        session_id: String,
        through_message_id: Option<i64>,
    },
    /// Take the conversation back to before this user message, and put its text back to edit.
    Rewind {
        session_id: String,
        message_id: i64,
    },
    /// Write the transcript to `path` as md, json or html.
    Export {
        session_id: String,
        format: String,
        path: String,
    },
    /// Connect a profile's gateway if it is not connected, and remember it as the one on screen.
    ConnectProfile,
    /// Add an SSH remote, or change the one with the same alias. Saved in Talaria's own file.
    AddRemote(talaria_core::machines::SshHost),
    /// Forget an SSH remote: its connections close and its profiles leave the sidebar.
    RemoveRemote(String),
    /// Fold or unfold the sidebar's Manage group; remembered across launches.
    /// The window layout or the sidebar's grouping changed (remembered across launches).
    SetView(talaria_core::projects::ViewPrefs),
    /// The icons chosen for models changed (remembered across launches).
    SetModelIcons(talaria_core::model_icons::ModelIcons),
    /// Set the Claude subscription up (Get started), or stop doing so.
    SetUpClaudeSubscription,
    CancelClaudeSetup,
    /// Add `talaria mcp` to Hermes and Claude Code.
    AddHelper,
    /// The models sessions may pick changed (remembered per profile).
    SetModels(talaria_core::models::Selectable),
    /// Use this model for the profile's new sessions.
    SetDefaultModel {
        provider: String,
        model: String,
        /// The user said yes to what Hermes asked about it.
        confirmed: bool,
    },
    /// Open projects in this program from now on (a command's name or a path; None: no editor).
    SetEditor(Option<String>),
    /// The ESP Buddy (ADR 0017).
    Buddy(BuddyAction),
    /// Talaria on the phone (ADR 0019).
    Phone(PhoneAction),
    /// Talking with agents (ADR 0023).
    Voice(VoiceAction),
    /// Open a session for a phone, leaving the window where it is.
    Follow(String),
    /// Start a session from a phone and send `text` in it, leaving the window where it is. The answer
    /// goes to `ticket`, as for `SendExternal`; so do the next two.
    PhoneStart {
        cwd: Option<String>,
        /// Provider and model.
        model: Option<(String, String)>,
        text: String,
        ticket: u64,
    },
    /// An artifact's page, for a phone.
    PhoneArtifact {
        id: String,
        ticket: u64,
    },
    /// The profile's offered models, for a phone.
    PhoneModels {
        ticket: u64,
    },
    /// The profile's scheduled tasks, for a phone.
    PhoneTasks {
        ticket: u64,
    },
    /// Look for project tools (ADR 0015) in these folders, and for copies of the programs of the
    /// tools found that are not pinned yet.
    DetectTools {
        folders: Vec<String>,
    },
    /// Call a project tool by this program from now on (remembered across launches).
    PinToolProgram {
        tool: String,
        path: String,
    },
    /// Open a titled Talaria terminal in `cwd` and type `command` (built by
    /// `talaria_core::project_tools`); an open terminal with the same label and folder is shown
    /// instead.
    RunInTerminal {
        cwd: String,
        label: String,
        command: String,
    },
    /// Run one of the user's sign-in helpers (ADR 0022) in a titled Talaria terminal in the home
    /// folder; the user clicked it.
    RunSignin(String),
    /// Run a project tool's action without a terminal (ADR 0015): `line` goes to a login shell; its
    /// state shows under the project. A failure offers `command` in a terminal labelled
    /// `terminal_label` instead.
    RunInBackground {
        root: String,
        label: String,
        line: String,
        terminal_label: String,
        command: String,
    },
    /// Open a project tool's dashboard (ADR 0021): start its MCP server at `root` if it is not
    /// running (or again, with `restart`), and read its page into `Model.apps`.
    OpenApp {
        root: String,
        restart: bool,
    },
    /// The dashboard at `root` closed: its server stops once no page has been open for a while.
    CloseApp(String),
    /// The dashboard at `root` is on screen again: its server no longer counts as idle.
    KeepApp(String),
    /// A page's request for its server, already checked by `mcp_app::PageBridge` (`tools/call`,
    /// `resources/read` or `ui/open-link`). The answer goes to `Model.apps.answers` for the page
    /// loaded as `key`.
    AppCall {
        root: String,
        key: String,
        id: serde_json::Value,
        method: String,
        params: serde_json::Value,
    },
    /// Allow an MCP App (`name@version` of its server) for this profile, or stop allowing it.
    AllowApp {
        key: String,
        allowed: bool,
    },
    /// Show usage over this many days (one of `usage::PERIODS`).
    SetUsagePeriod(u32),
    /// Clear a background run's line under its project.
    DismissToolRun(String),
    /// Re-read this profile's artifacts (changes since the last read).
    RefreshArtifacts,
    /// Fetch an artifact for the main pane: its newest version, or `version`.
    OpenArtifact {
        id: String,
        version: Option<i64>,
    },
    PinArtifact {
        id: String,
        pinned: bool,
    },
    RenameArtifact {
        id: String,
        title: String,
    },
    DeleteArtifact(String),
    /// Save changes the artifact's page made to its data (the user's own, ADR 0016 amendment). The
    /// answer goes back to the page `key` showed, as request `req`.
    PatchArtifactData {
        id: String,
        key: String,
        req: u64,
        changes: serde_json::Value,
    },
    /// Start one of the artifact's declared actions in a background session (already allowed by the
    /// user for page `version`; values already checked). The answer goes to the page as for a patch.
    RunArtifactAction {
        id: String,
        version: i64,
        key: String,
        req: u64,
        action: String,
        values: std::collections::BTreeMap<String, serde_json::Value>,
    },
    /// The user allowed this version of the artifact's page to start sessions (saved per profile).
    AllowArtifactActions {
        id: String,
        version: i64,
    },
    /// The artifact may no longer start sessions.
    RevokeArtifactActions(String),
    /// Read what happened while this version of the page was live (its Activity screen).
    LoadArtifactActivity {
        id: String,
        version: i64,
    },
    /// Write the artifact to a temporary file and open it in the default browser (out of the sandbox).
    OpenArtifactInBrowser(String),
    /// Install and enable the talaria-artifacts plugin in a Talaria terminal (this Mac's profiles).
    /// Installs and enables the artifacts plugin through Hermes's dashboard API (any profile).
    InstallArtifactsPlugin,
    /// The same with Hermes's own command in a Talaria terminal (this Mac's profiles), if the API fails.
    InstallArtifactsPluginInTerminal,
    /// Copies the bundled Claude Code skill to `~/.claude/skills/talaria-artifacts/` (this Mac).
    InstallClaudeSkill,
    /// Re-read this profile's projects.
    LoadProjects,
    /// Navigate the sidebar into a project (None: back to all projects) and load its listing.
    EnterProject(Option<String>),
    /// Make a project of a folder (named after it).
    CreateProject {
        folder: String,
    },
    /// Rename a project or change its icon or colour (adopting a folder group as a project).
    EditProject {
        project: talaria_core::projects::ProjectSummary,
        edit: talaria_core::projects::ProjectEdit,
    },
    /// Set a project's icon from the whole catalog: `own` is a pick Hermes Desktop cannot draw
    /// (kept by Talaria), `codicon` what Hermes's record gets (Desktop's closest; None clears it).
    SetProjectIcon {
        project: talaria_core::projects::ProjectSummary,
        own: Option<String>,
        codicon: Option<String>,
    },
    /// Remove a project's record. Its folders and sessions are kept.
    DeleteProject {
        id: String,
    },
    /// Save an API key for a provider (`model.save_key`); the key goes to the gateway and nowhere else.
    SaveProviderKey {
        slug: String,
        key: Secret,
    },
    /// Remove every credential Hermes holds for a provider (`model.disconnect`).
    DisconnectProvider(String),
    /// Sign in to a provider inside Talaria (a device code, over Hermes's dashboard API).
    ProviderSignIn {
        slug: String,
        name: String,
    },
    /// Stop the sign-in in progress, or close its card once it ended.
    CancelSignIn,
    /// Add or change a custom endpoint (the key, when typed, goes to Hermes only).
    SaveEndpoint {
        draft: talaria_core::custom_endpoints::Draft,
    },
    /// Ask an endpoint for its models before saving it.
    CheckEndpoint {
        base_url: String,
        api_key: Option<Secret>,
    },
    /// Make a custom endpoint the profile's default model.
    UseEndpoint(String),
    /// Remove a custom endpoint (and the key Hermes kept for it).
    RemoveEndpoint(String),
    /// Open a Talaria terminal running Hermes's own setup for a provider (a sign-in, AWS, Vertex).
    ProviderSetup(talaria_core::manage::Provider),
    /// Install Hermes on this Mac with its official installer (the user confirmed the plan).
    InstallHermes,
    /// Stop an install that is running.
    CancelHermesInstall,
    /// Run Hermes's install one-liner in a Talaria terminal, where it can ask questions.
    InstallHermesInTerminal,
    /// Take an artifact off its project's card until its page changes (it stays in the project and
    /// in the Artifacts list).
    DismissArtifact(String),
    /// Put a dismissed artifact back on its project's card (also Undo).
    KeepArtifactOnCard(String),
    /// Take a session off its project's card in the Projects overview until it has new activity.
    DismissFromCard {
        session_id: String,
    },
    /// Put dismissed sessions back on their project's card (also Undo for a dismissal).
    KeepOnCard {
        session_ids: Vec<String>,
        artifact_ids: Vec<String>,
    },
    /// Take every session off one project's card.
    DismissAllFromCard {
        project_id: String,
    },
    /// Hide a folder group (one Hermes makes by itself, with no record to remove) from the Projects
    /// view. Talaria's own: nothing changes in Hermes.
    HideGroup {
        id: String,
    },
    /// Save the order of a lane's rows inside a project (`talaria_core::row_order`). Talaria's own.
    SetRowOrder {
        lane: String,
        order: Vec<String>,
    },
    /// Fold a project's card in the overview, or open it again (remembered across launches).
    ToggleFold {
        id: String,
    },
    /// Show a hidden folder group again (also Undo for hiding it).
    ShowGroup {
        id: String,
    },
    /// Hide a scheduled job's run card in its project until the job runs again.
    DismissRun {
        job: String,
        session_id: String,
    },
    /// Attach a folder to a project (a branch lane's worktree beside the repo).
    AddProjectFolder {
        id: String,
        path: String,
    },
    /// Detach a folder from a project (a removed worktree).
    RemoveProjectFolder {
        id: String,
        path: String,
    },
    /// Open a Rex terminal in a project's folder (running Claude Code when `claude`), in the project's
    /// Rex session, else `reuse` (a session already holding its terminals), else a new one.
    NewTerminal {
        project: talaria_core::projects::ProjectSummary,
        claude: bool,
        reuse: Option<String>,
        /// In Talaria's own terminal rather than Rex (ADR 0011).
        embedded: bool,
        /// The folder to open it in (a branch lane's); None is the project's own.
        cwd: Option<String>,
    },
    /// Bring Rex forward at a terminal.
    FocusTerminal(talaria_rex::Terminal),
    /// End one of Talaria's own terminals (every pane's program, and the terminal with it), by block id.
    CloseTerminal(String),
    /// A new pane beside one of a Talaria terminal's panes (its host id), at about `size`.
    SplitTerminal {
        pane: String,
        size: talaria_terminal::wire::Size,
    },
    /// Save the pane layouts of Talaria's terminals.
    SetPanes(std::collections::BTreeMap<String, talaria_core::panes::PaneTree>),
    /// Save the names the user gave terminals (`RexView::names`).
    SetTerminalNames(std::collections::BTreeMap<String, String>),
    Interrupt {
        session_id: String,
        execution_generation: i64,
    },
    Approve {
        prompt: PromptRef,
        choice: String,
    },
    Clarify {
        prompt: PromptRef,
        answer: String,
    },
    RetryConnection,
    /// The composer text for a session changed hands (switched away, or sent). Empty clears it.
    Draft {
        session_id: String,
        text: String,
    },
    Rename {
        session_id: String,
        title: String,
    },
    Unarchive {
        session_id: String,
    },
    Archive {
        session_id: String,
    },
    Delete {
        session_id: String,
    },
    /// Delete a session Talaria made, if Hermes confirms it still has no messages.
    DiscardEmpty {
        session_id: String,
    },
    Pin {
        session_id: String,
        pinned: bool,
    },
}

/// An action and the profile it was dispatched for. The backend routes by this stamp, so an action
/// cannot follow the user to another profile's gateway after a switch.
pub struct Dispatch {
    pub profile: String,
    pub action: Action,
}

pub struct Model {
    /// The profile on screen.
    pub state: AppState,
    /// Every other profile's state, kept (not cleared) while another is shown.
    parked: HashMap<String, AppState>,
    /// Every machine's profiles: this Mac's, then each remote's, as their gateways list them.
    pub profiles: Vec<ProfileInfo>,
    /// The SSH remotes the user added, and the hosts `~/.ssh/config` names (suggestions).
    pub machines: Vec<talaria_core::machines::SshHost>,
    pub ssh_suggestions: Vec<String>,
    /// The window layout and the sidebar's grouping.
    pub view: talaria_core::projects::ViewPrefs,
    /// Whether updates include betas; None when this Talaria does not update itself (not a release).
    pub beta_updates: Option<bool>,
    /// Icons the user chose for models (the app's, for every profile).
    pub model_icons: talaria_core::model_icons::ModelIcons,
    /// The code editor projects open in (the app's, for every profile).
    pub editor: talaria_core::code_editors::EditorView,
    /// Project tools: the user's config, pinned programs, copies found and roots (ADR 0015).
    pub tools: talaria_core::project_tools::ToolsView,
    /// The ESP Buddy, and what Claude Code's hooks said (ADR 0017).
    pub buddy: talaria_core::buddy::View,
    pub agents: talaria_core::buddy::Agents,
    /// Paired phones and the link they use (ADR 0019).
    pub phone: talaria_core::phone::View,
    /// Talking with agents (ADR 0023): its settings and the conversation on now. Never logged.
    pub voice: talaria_core::voice::settings::View,
    /// This Mac's terminals, Rex's and Talaria's own (shown in projects of local profiles).
    pub rex: talaria_core::terminals::RexView,
    /// Talaria on the SSH remotes, and their terminals (ADR 0020; shown in projects of remote profiles).
    pub peers: talaria_core::peers::Peers,
    /// The block id of the Talaria terminal in the main pane (shown while no session is selected).
    pub terminal: Option<String>,
    /// The artifact in the main pane (ADR 0016), shown while no session is selected.
    pub artifact: Option<String>,
    /// The project tool dashboard in the main pane (ADR 0021), shown while no session is selected.
    pub app: Option<talaria_core::mcp_app::Shown>,
    /// Project tools' dashboards: their servers' state, answers for pages, activity.
    pub apps: talaria_core::mcp_app::AppsView,
    /// The dashboards opened this run, each a row under its project until closed; their servers
    /// keep running meanwhile (ADR 0021 amendment 2026-12-08).
    pub dashboards: talaria_core::mcp_app::Dashboards,
    /// Sign-in helpers and the open requests for them (ADR 0022). Mac-wide, never saved.
    pub signins: talaria_core::signin_helpers::View,
    /// Who waits on each open sign-in request's outcome (agents' MCP calls), by helper id.
    signin_waiters: HashMap<String, Vec<tokio::sync::oneshot::Sender<serde_json::Value>>>,
    /// The session open before a terminal took the main pane: it comes back when the terminal ends.
    return_to: Option<String>,
    /// A docked layout's terminal ended, so its empty place is closed until the layout changes or
    /// a terminal is shown. (Switching to a docked layout shows the empty place.)
    pub dock_closed: bool,
    /// How each of Talaria's terminals lays out its panes, by block id (ADR 0012).
    pub panes: std::collections::BTreeMap<String, talaria_core::panes::PaneTree>,
    /// A split asked for and not yet listed by the host: terminal, pane beside, direction.
    pending_split: Option<(String, String, talaria_core::panes::Dir)>,
    /// The main window is in front: what it shows counts as seen.
    window_active: bool,
    actions: UnboundedSender<Dispatch>,
}

/// What the interface asks of the ESP Buddy. None of it needs the device to be there.
#[derive(Debug, Clone)]
pub enum BuddyAction {
    Save(std::sync::Arc<talaria_core::buddy::Config>),
    /// Check an address and register it.
    Connect(String),
    /// Read the characters again, and fetch missing pictures.
    Refresh,
    /// Install or remove Claude Code's hooks.
    Hooks(bool),
}

/// What Settings → Voice and the conversation's strip ask for.
#[derive(Debug, Clone)]
pub enum VoiceAction {
    Enable(bool),
    /// Speak with this voice (its id); None: the best one installed.
    Use(Option<String>),
    Details(talaria_core::voice::settings::Details),
    /// Say a sample line with this voice.
    Hear(String),
    /// The talk button went down (true) or came up.
    Hold(bool),
    /// The practice button went down (true) or came up: what is heard does nothing.
    Practice(bool),
    /// Send the message that was read back, or drop it.
    Send(bool),
    /// End the conversation.
    End,
}

/// What Settings → Phone asks for.
#[derive(Debug, Clone)]
pub enum PhoneAction {
    /// "Available on the go".
    Enable(bool),
    /// Show a fresh pairing code.
    NewCode,
    /// Unpair a phone, by device id. It is cut off at once.
    Remove(String),
    /// Open Tailscale's sign-in page.
    SignIn,
    SignOut,
}

pub struct Changed;
impl EventEmitter<Changed> for Model {}

impl Model {
    pub fn new(actions: UnboundedSender<Dispatch>) -> Self {
        Self {
            state: AppState::new(),
            parked: HashMap::new(),
            window_active: false,
            profiles: Vec::new(),
            machines: Vec::new(),
            ssh_suggestions: Vec::new(),
            view: Default::default(),
            beta_updates: None,
            model_icons: Default::default(),
            editor: Default::default(),
            tools: Default::default(),
            buddy: Default::default(),
            agents: Default::default(),
            phone: Default::default(),
            voice: Default::default(),
            peers: Default::default(),
            rex: Default::default(),
            terminal: None,
            artifact: None,
            app: None,
            apps: Default::default(),
            dashboards: Default::default(),
            signins: Default::default(),
            signin_waiters: HashMap::new(),
            return_to: None,
            dock_closed: false,
            panes: Default::default(),
            pending_split: None,
            actions,
        }
    }

    /// Fits the saved pane layouts to the host's panes, once its list is known, and saves any change.
    pub fn sync_panes(&mut self) {
        if !self.rex.embedded_known() {
            return;
        }
        if self.rex.pane_error.is_some() {
            self.pending_split = None;
        }
        let before = self.panes.clone();
        let live: Vec<(String, Vec<String>)> = self
            .rex
            .terminals
            .list
            .iter()
            .filter(|t| talaria_rex::is_embedded(&t.block_id))
            // Talaria's terminals on other Macs too (ADR 0020): laid out here, kept while their
            // Mac is out of reach (the last list stays), gone once that Mac's list drops them.
            .chain(self.peers.all())
            .map(|t| (t.block_id.clone(), t.panes.clone()))
            .collect();
        self.panes.retain(|b, _| live.iter().any(|(l, _)| l == b));
        // The shown terminal was listed and is gone: its program exited, or it was ended elsewhere.
        // (A terminal just opened is not listed yet, so it is left alone.)
        if let Some(b) = self.terminal.clone() {
            if before.contains_key(&b) && !self.panes.contains_key(&b) {
                self.terminal_gone(&b);
            }
        }
        for (block, panes) in live {
            let tree = self.panes.entry(block.clone()).or_default();
            let pending = self
                .pending_split
                .as_ref()
                .filter(|(b, _, _)| *b == block)
                .map(|(_, p, d)| (p.clone(), *d));
            let n = tree.panes().len();
            tree.reconcile(&panes, pending.as_ref().map(|(p, d)| (p.as_str(), *d)));
            if pending.is_some() && tree.panes().len() > n {
                self.pending_split = None;
            }
        }
        if self.panes != before {
            self.dispatch(Action::SetPanes(self.panes.clone()));
        }
    }

    /// The pane layout of terminal `block`: its saved one, or its panes side by side.
    pub fn pane_tree(&self, block: &str) -> talaria_core::panes::PaneTree {
        if let Some(t) = self.panes.get(block).filter(|t| t.root.is_some()) {
            return t.clone();
        }
        let mut t = talaria_core::panes::PaneTree::default();
        if let Some(term) = self.any_terminal(block) {
            t.reconcile(&term.panes, None);
        }
        t
    }

    /// A terminal by block id: this Mac's, or one of Talaria on another Mac (ADR 0020).
    pub fn any_terminal(&self, block: &str) -> Option<&talaria_rex::Terminal> {
        self.rex
            .get(block)
            .or_else(|| self.peers.find(block).map(|t| &t.terminal))
    }

    /// Changes terminal `block`'s pane layout; saved unless `save` is false (a divider mid-drag).
    pub fn update_panes(
        &mut self,
        block: &str,
        save: bool,
        f: impl FnOnce(&mut talaria_core::panes::PaneTree),
        cx: &mut Context<Self>,
    ) {
        let mut tree = self.pane_tree(block);
        f(&mut tree);
        self.panes.insert(block.to_owned(), tree);
        if save {
            self.save_panes();
        }
        cx.notify();
    }

    /// Saves the pane layouts as they are.
    pub fn save_panes(&self) {
        self.dispatch(Action::SetPanes(self.panes.clone()));
    }

    /// Opens a new pane beside the active one of terminal `block`, in direction `dir`, at about `size`.
    pub fn split_terminal(
        &mut self,
        block: &str,
        dir: talaria_core::panes::Dir,
        size: talaria_terminal::wire::Size,
    ) {
        if talaria_core::peers::machine_of(block).is_some() {
            self.rex.pane_error = Some("Split this terminal on the Mac it runs on.".into());
            return;
        }
        let Some(pane) = self
            .pane_tree(block)
            .active()
            .map(str::to_owned)
            .or_else(|| talaria_terminal::host_id(block).map(str::to_owned))
        else {
            return;
        };
        self.rex.pane_error = None;
        self.pending_split = Some((block.to_owned(), pane.clone(), dir));
        self.dispatch(Action::SplitTerminal { pane, size });
    }

    /// Shows one of Talaria's own terminals: in its own place when the layout docks one, otherwise in
    /// the main pane in place of a session.
    pub fn show_terminal(&mut self, block_id: &str, cx: &mut Context<Self>) {
        self.rex.mark_seen(block_id);
        self.terminal = Some(block_id.to_owned());
        self.dock_closed = false;
        if !self.view.panes.docks() {
            self.artifact = None;
            // Still listed under its project, and running: only off the main pane.
            self.app = None;
            if let Some(s) = self.state.selected.clone() {
                self.return_to = Some(s);
            }
            self.state.selected = None;
            self.state.manage.panel = None;
            self.discard_abandoned();
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// Ends one of Talaria's own terminals (every pane) and closes its place at once, without
    /// waiting for the host's next list.
    pub fn end_terminal(&mut self, block: &str, cx: &mut Context<Self>) {
        self.dispatch(Action::CloseTerminal(block.to_owned()));
        self.terminal_gone(block);
        if self.rex.set_name(block, None) {
            self.dispatch(Action::SetTerminalNames(self.rex.names.clone()));
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// Names a terminal (any kind: Talaria's, Rex's or another Mac's); None gives it back its own
    /// name. Saved by Talaria only.
    pub fn rename_terminal(&mut self, block: &str, name: Option<String>, cx: &mut Context<Self>) {
        if self.rex.set_name(block, name) {
            self.dispatch(Action::SetTerminalNames(self.rex.names.clone()));
            cx.emit(Changed);
            cx.notify();
        }
    }

    /// A terminal ended (ended here, or its program exited): if it was on screen, its place closes.
    /// In the main pane the session open before it comes back; a docked layout loses its dock.
    fn terminal_gone(&mut self, block: &str) {
        if self.terminal.as_deref() != Some(block) {
            return;
        }
        self.terminal = None;
        self.dock_closed = self.view.panes.docks();
        let back = self.return_to.take();
        if !self.view.panes.docks()
            && self.state.selected.is_none()
            && self.state.manage.panel.is_none()
        {
            if let Some(id) = back {
                self.dispatch(Action::Select(id));
            }
        }
    }

    /// The terminal on screen, if one is: the docked one, or the one in the main pane.
    pub fn shown_terminal(&self) -> Option<&str> {
        let shown = self.view.panes.docks()
            || (self.state.selected.is_none()
                && self.state.manage.panel.is_none()
                && self.artifact.is_none()
                && self.app.is_none());
        self.terminal.as_deref().filter(|_| shown)
    }

    /// Shows an artifact in the main pane (the docked terminal stays) and fetches it.
    pub fn show_artifact(&mut self, id: &str, version: Option<i64>, cx: &mut Context<Self>) {
        if self.artifact.as_deref() != Some(id) || self.state.selected.is_some() {
            if let Some(s) = self.state.selected.clone() {
                self.return_to = Some(s);
            }
        }
        // Still listed under its project, and running: only off the main pane.
        self.app = None;
        self.artifact = Some(id.to_owned());
        self.state.selected = None;
        self.state.manage.panel = None;
        self.discard_abandoned();
        self.state.artifacts.open(id, version);
        self.dispatch(Action::OpenArtifact {
            id: id.to_owned(),
            version,
        });
        cx.emit(Changed);
        cx.notify();
    }

    /// Closes the artifact pane, bringing back the session open before it.
    pub fn close_artifact(&mut self, cx: &mut Context<Self>) {
        self.artifact = None;
        self.state.artifacts.open = None;
        if let Some(id) = self.return_to.take() {
            self.dispatch(Action::Select(id));
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// The artifact on screen: none while a session or management screen is.
    pub fn shown_artifact(&self) -> Option<&str> {
        let shown = self.state.selected.is_none() && self.state.manage.panel.is_none();
        self.artifact.as_deref().filter(|_| shown)
    }

    /// Shows a project tool's dashboard in the main pane (the docked terminal stays), lists it under
    /// its project and starts its server if it is not running (ADR 0021). One in a window of its own
    /// stays there (the sidebar brings that window forward).
    pub fn show_app(&mut self, shown: talaria_core::mcp_app::Shown, cx: &mut Context<Self>) {
        if self.dashboards.get(&shown.root).is_some_and(|o| o.windowed) {
            return;
        }
        if let Some(s) = self.state.selected.clone() {
            self.return_to = Some(s);
        }
        let fresh = self.dashboards.open(shown.clone());
        self.artifact = None;
        self.state.artifacts.open = None;
        self.state.selected = None;
        self.state.manage.panel = None;
        self.discard_abandoned();
        let root = shown.root.to_string_lossy().into_owned();
        // Running and not failed: it stays as it is (opening it again from the menu retries).
        let running = matches!(
            self.apps.apps.get(&shown.root),
            Some(talaria_core::mcp_app::Status::Ready(_) | talaria_core::mcp_app::Status::Starting)
        );
        self.app = Some(shown);
        if !running {
            self.dispatch(Action::OpenApp {
                root,
                restart: false,
            });
        } else if fresh {
            // Closed a moment ago and opened again: its idle stop is called off.
            self.dispatch(Action::KeepApp(root));
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// Starts a dashboard's server again (after it failed).
    pub fn retry_app(&mut self, root: &std::path::Path, cx: &mut Context<Self>) {
        self.dispatch(Action::OpenApp {
            root: root.to_string_lossy().into_owned(),
            restart: true,
        });
        cx.notify();
    }

    /// Closes the dashboard in the main pane, bringing back the session open before it.
    pub fn close_app(&mut self, cx: &mut Context<Self>) {
        if let Some(a) = self.app.clone() {
            self.close_dashboard(&a.root, cx);
        }
    }

    /// Closes a dashboard wherever it is: its row goes and its server idles out. The session open
    /// before it comes back if it was on screen.
    /// Where the sign-in helpers file lives (beside the state file), and the home folder.
    pub fn signin_place() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from)?;
        let dir = talaria_status::default_socket_path()
            .parent()
            .map(std::path::Path::to_path_buf)?;
        Some((dir, home))
    }

    /// Reads the user's sign-in helpers again (cheap; they may have edited the file).
    pub fn reload_signin_helpers(&mut self) {
        if let Some((dir, home)) = Self::signin_place() {
            self.signins.config = talaria_core::signin_helpers::load(&dir, &home);
        }
    }

    /// Settings → Sign-in helpers saves one: in place of `previous` (keeping its id) or as a new
    /// helper with an id made from its label. Checked as the file is when read, so a saved helper
    /// always loads. Returns its id.
    pub fn save_signin_helper(
        &mut self,
        previous: Option<&str>,
        label: &str,
        program: &str,
        args: &str,
    ) -> Result<String, String> {
        use talaria_core::signin_helpers as sh;
        let (dir, home) = Self::signin_place().ok_or("The home folder is not known.")?;
        let path = dir.join(sh::FILE_NAME);
        let text = std::fs::read_to_string(&path).ok();
        let label = label.trim();
        if label.is_empty() {
            return Err("Give it a label.".into());
        }
        let program = program.trim();
        if program.is_empty() {
            return Err("Choose its program.".into());
        }
        let id = match previous {
            Some(p) => p.to_owned(),
            None => sh::new_id(label, &sh::ids_in(text.as_deref())),
        };
        let entry = sh::Entry {
            id: id.clone(),
            label: label.to_owned(),
            program: sh::home_relative(program, &home),
            argv: sh::split_args(args)?,
        };
        sh::check_entry(&entry, &home).map_err(|e| {
            let mut c = e.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or(e)
        })?;
        let out = sh::upsert(text.as_deref(), previous, &entry)?;
        sh::write(&dir, &out).map_err(|e| format!("Could not save {}: {e}", sh::FILE_NAME))?;
        self.reload_signin_helpers();
        Ok(id)
    }

    /// Removes a helper from the file (an open request for it is dismissed).
    pub fn remove_signin_helper(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), String> {
        use talaria_core::signin_helpers as sh;
        let (dir, _) = Self::signin_place().ok_or("The home folder is not known.")?;
        let text = std::fs::read_to_string(dir.join(sh::FILE_NAME)).ok();
        let out = sh::remove(text.as_deref(), id)?;
        sh::write(&dir, &out).map_err(|e| format!("Could not save {}: {e}", sh::FILE_NAME))?;
        self.reload_signin_helpers();
        self.dismiss_signin(id, cx);
        Ok(())
    }

    /// An agent (or a helper's failure path) asks the user to run `helper`. Joins an open request
    /// for it. Returns whether it is new, and with `wait` where its outcome will be told.
    pub fn ask_signin(
        &mut self,
        helper: &talaria_core::signin_helpers::Helper,
        reason: Option<String>,
        terminal: Option<String>,
        wait: bool,
        cx: &mut Context<Self>,
    ) -> (
        bool,
        Option<tokio::sync::oneshot::Receiver<serde_json::Value>>,
    ) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        // Another Mac's pane id means nothing here.
        let terminal = terminal.filter(|t| !t.contains('@'));
        let fresh = self.signins.requests.ask(helper, reason, terminal, now);
        let rx = wait.then(|| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let list = self.signin_waiters.entry(helper.id.clone()).or_default();
            list.retain(|w| !w.is_closed());
            list.push(tx);
            rx
        });
        cx.notify();
        (fresh, rx)
    }

    /// A run of `helper` ended: everyone waiting is told; success closes the request.
    pub fn signin_finished(&mut self, helper: &str, exit: i32, cx: &mut Context<Self>) {
        self.signins.requests.finished(helper, exit);
        let answer = if exit == 0 {
            serde_json::json!({ "ok": true, "exit": 0 })
        } else {
            serde_json::json!({ "ok": false, "exit": exit, "error": "the sign-in failed" })
        };
        self.tell_signin_waiters(helper, &answer);
        cx.notify();
    }

    /// The user turned a request down.
    pub fn dismiss_signin(&mut self, helper: &str, cx: &mut Context<Self>) {
        self.signins.requests.dismiss(helper);
        self.tell_signin_waiters(
            helper,
            &serde_json::json!({ "ok": false, "error": "The user dismissed the sign-in request." }),
        );
        cx.notify();
    }

    fn tell_signin_waiters(&mut self, helper: &str, v: &serde_json::Value) {
        for w in self.signin_waiters.remove(helper).unwrap_or_default() {
            let _ = w.send(v.clone());
        }
    }

    /// The name of the pane a request came from, when it is one of this Mac's terminals.
    pub fn signin_pane_name(&self, pane: &str) -> Option<String> {
        self.rex
            .terminals
            .list
            .iter()
            .find(|t| {
                t.block_id.strip_prefix(talaria_rex::EMBEDDED_PREFIX) == Some(pane)
                    || t.panes.iter().any(|p| p.as_str() == pane)
            })
            .map(|t| self.rex.name_of(t))
    }

    pub fn close_dashboard(&mut self, root: &std::path::Path, cx: &mut Context<Self>) {
        let was_shown = self.shown_app().is_some_and(|a| a.root == root);
        if self.dashboards.close(root).is_some() {
            self.dispatch(Action::CloseApp(root.to_string_lossy().into_owned()));
        }
        if self.app.as_ref().is_some_and(|a| a.root == root) {
            self.app = None;
            if was_shown {
                if let Some(id) = self.return_to.take() {
                    self.dispatch(Action::Select(id));
                }
            }
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// Moves a listed dashboard into a window of its own (the caller opens it); the main pane goes
    /// back to the session open before it. Its server keeps running.
    pub fn pop_out_app(
        &mut self,
        root: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Option<talaria_core::mcp_app::Shown> {
        let was_shown = self.shown_app().is_some_and(|a| a.root == root);
        if !self.dashboards.set_windowed(root, true) {
            return None;
        }
        if self.app.as_ref().is_some_and(|a| a.root == root) {
            self.app = None;
            if was_shown {
                if let Some(id) = self.return_to.take() {
                    self.dispatch(Action::Select(id));
                }
            }
        }
        cx.emit(Changed);
        cx.notify();
        self.dashboards.get(root).map(|o| o.shown.clone())
    }

    /// Brings a dashboard from its window back to the main pane (the caller closes the window).
    pub fn back_to_main_app(&mut self, root: &std::path::Path, cx: &mut Context<Self>) {
        let Some(shown) = self.dashboards.get(root).map(|o| o.shown.clone()) else {
            return;
        };
        self.dashboards.set_windowed(root, false);
        self.show_app(shown, cx);
    }

    /// The dashboard on screen: none while a session or management screen is.
    pub fn shown_app(&self) -> Option<&talaria_core::mcp_app::Shown> {
        let shown = self.state.selected.is_none() && self.state.manage.panel.is_none();
        self.app.as_ref().filter(|_| shown)
    }

    /// Opens a terminal in a project's folder: in Rex when `rex` and Rex is on this Mac, otherwise
    /// in Talaria. `reuse` is the Rex session to open it in.
    pub fn open_terminal(
        &self,
        project: talaria_core::projects::ProjectSummary,
        claude: bool,
        reuse: Option<String>,
        rex: bool,
        cwd: Option<String>,
    ) {
        // A remote profile's terminal opens in Talaria on that Mac (ADR 0020), never in Rex here.
        let machine = talaria_core::machines::split(&self.state.profile).1;
        let remote = machine.is_some();
        // Home has no folder: its terminals start in the user's home folder, on the Mac the
        // profile is on, for quick commands that belong to no project.
        let cwd = cwd.or_else(|| {
            if !project.is_home {
                return None;
            }
            match machine {
                Some(alias) => self.peers.by_alias.get(alias)?.home.clone(),
                None => std::env::var("HOME").ok().filter(|h| h.starts_with('/')),
            }
        });
        let rex = rex && !remote && !project.is_home && self.rex.available != Some(false);
        self.dispatch(Action::NewTerminal {
            project,
            claude,
            reuse: reuse.filter(|_| rex),
            embedded: !rex,
            cwd,
        });
    }

    /// Whether the setting sends new terminals to Rex (the default is Talaria).
    pub fn terminals_in_rex(&self) -> bool {
        self.view.terminals == talaria_core::terminals::TerminalBackend::Rex
    }

    /// Whether Rex is on this Mac, so a terminal can be opened in it.
    pub fn rex_installed(&self) -> bool {
        self.rex.available == Some(true)
    }

    /// Sends an action for the profile on screen.
    /// The folder for a new session the user did not pick one for: the project the sidebar is in, or
    /// the selected session's when that is a project's (`AppState::new_session_folder`).
    pub fn new_session_cwd(&self) -> Option<String> {
        self.state
            .new_session_folder(self.view.focus == talaria_core::projects::Focus::Projects)
    }

    pub fn dispatch(&self, a: Action) {
        self.dispatch_to(&self.state.profile, a);
    }

    pub fn dispatch_to(&self, profile: &str, a: Action) {
        // The receiver lives as long as the app; a closed channel means we are shutting down.
        let _ = self.actions.send(Dispatch {
            profile: profile.to_owned(),
            action: a,
        });
    }

    /// Mutates the on-screen profile's state and redraws.
    /// Changes the layout or the sidebar's grouping, and remembers it.
    /// Changes the model icons, redraws and saves them.
    pub fn set_model_icons(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut talaria_core::model_icons::ModelIcons),
    ) {
        f(&mut self.model_icons);
        cx.notify();
        self.dispatch(Action::SetModelIcons(self.model_icons.clone()));
    }

    /// Changes the buddy's settings, redraws and saves them.
    pub fn set_buddy(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut talaria_core::buddy::Config),
    ) {
        f(std::sync::Arc::make_mut(&mut self.buddy.config));
        cx.notify();
        self.dispatch(Action::Buddy(BuddyAction::Save(self.buddy.config.clone())));
    }

    /// Gives an agent (`buddy::session_key`, `terminal_key`) a character, or takes it away.
    pub fn assign_character(&mut self, key: &str, character: Option<&str>, cx: &mut Context<Self>) {
        use talaria_core::buddy::terminal_key;
        let known = self.rex.embedded_known();
        let live: Vec<String> = self
            .rex
            .terminals
            .list
            .iter()
            .map(|t| terminal_key(&t.block_id))
            .collect();
        if character.is_some() {
            let n = self.buddy.introduce.as_ref().map_or(0, |(_, n)| n + 1);
            self.buddy.introduce = Some((key.to_owned(), n));
        }
        self.set_buddy(cx, |c| {
            // Talaria's own terminals that ended never come back.
            c.assigned.retain(|k, _| {
                !known
                    || k.strip_prefix("t:")
                        .is_none_or(|b| !talaria_rex::is_embedded(b))
                    || live.contains(k)
            });
            match character {
                Some(id) => drop(c.assigned.insert(key.to_owned(), id.to_owned())),
                None => drop(c.assigned.remove(key)),
            }
        });
    }

    /// Shows a row of the expressions table on the buddy.
    pub fn try_face(
        &mut self,
        mood: talaria_core::buddy::Mood,
        look: &talaria_core::buddy::Look,
        cx: &mut Context<Self>,
    ) {
        let character = self.buddy.config.assigned.values().next().cloned();
        let (body, time) = talaria_core::buddy::trial(character.as_deref(), mood, look);
        let n = self.buddy.trial.as_ref().map_or(0, |t| t.2 + 1);
        self.buddy.trial = Some((body, time, n));
        cx.notify();
    }

    /// What every agent with a character is doing. Empty (and no work) without a buddy.
    pub fn buddy_signals(&self) -> Vec<talaria_core::buddy::Signal> {
        use talaria_core::buddy::{session_signal, terminal_signal};
        if !self.buddy.registered() || self.buddy.config.paused {
            return Vec::new();
        }
        let now = std::time::Instant::now();
        let assigned = &self.buddy.config.assigned;
        assigned
            .iter()
            .filter_map(|(key, character)| {
                if let Some((profile, id)) = key.strip_prefix("s:").and_then(|k| k.split_once('/'))
                {
                    return session_signal(self.profile_state(profile)?, profile, id, character);
                }
                let t = self.rex.get(key.strip_prefix("t:")?)?;
                let on_screen =
                    self.window_active && self.shown_terminal() == Some(t.block_id.as_str());
                Some(terminal_signal(
                    &self.rex,
                    &self.agents,
                    t,
                    character,
                    on_screen,
                    now,
                ))
            })
            .collect()
    }

    pub fn set_view(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut talaria_core::projects::ViewPrefs),
    ) {
        let layout = self.view.panes;
        f(&mut self.view);
        if self.view.panes != layout {
            self.dock_closed = false;
        }
        cx.notify();
        let (view, profile) = (self.view, self.state.profile.clone());
        self.dispatch_to(&profile, Action::SetView(view));
        if view.focus == talaria_core::projects::Focus::Projects && self.state.projects.is_none() {
            self.dispatch_to(&profile, Action::LoadProjects);
        }
    }

    pub fn update_state(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut AppState)) {
        f(&mut self.state);
        cx.emit(Changed);
        cx.notify();
    }

    /// Applies a change to one profile's state: the one on screen, or a parked one.
    pub fn update_profile(
        &mut self,
        profile: &str,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut AppState),
    ) {
        if profile == self.state.profile {
            f(&mut self.state);
        } else {
            f(self
                .parked
                .entry(profile.to_owned())
                .or_insert_with(|| AppState::for_profile(profile)));
        }
        self.discard_abandoned();
        cx.emit(Changed);
        cx.notify();
    }

    /// Deletes the sessions Talaria made that the user left without a message, in every profile.
    pub fn discard_abandoned(&mut self) {
        let mut gone: Vec<(String, String)> = self
            .state
            .take_abandoned()
            .into_iter()
            .map(|id| (self.state.profile.clone(), id))
            .collect();
        for (p, s) in self.parked.iter_mut() {
            gone.extend(s.take_abandoned().into_iter().map(|id| (p.clone(), id)));
        }
        for (profile, session_id) in gone {
            self.dispatch_to(&profile, Action::DiscardEmpty { session_id });
        }
    }

    /// One machine's profiles (None: this Mac), replacing what that machine listed before.
    pub fn set_profiles(
        &mut self,
        machine: Option<String>,
        list: Vec<ProfileInfo>,
        cx: &mut Context<Self>,
    ) {
        self.profiles.retain(|p| p.machine != machine);
        self.profiles.extend(list.into_iter().map(|mut p| {
            p.machine = machine.clone();
            p
        }));
        // This Mac first, then remotes in the order they were added.
        let order = |m: &Option<String>| match m {
            None => 0,
            Some(a) => {
                1 + self
                    .machines
                    .iter()
                    .position(|h| &h.alias == a)
                    .unwrap_or(usize::MAX - 1)
            }
        };
        let ranks: Vec<usize> = self.profiles.iter().map(|p| order(&p.machine)).collect();
        let mut idx: Vec<usize> = (0..self.profiles.len()).collect();
        idx.sort_by_key(|&i| ranks[i]);
        self.profiles = idx.into_iter().map(|i| self.profiles[i].clone()).collect();
        cx.emit(Changed);
        cx.notify();
    }

    /// The remotes list changed (added, edited, removed). A removed machine's profiles go, and if
    /// one of them was on screen, this Mac's default profile is shown instead.
    pub fn set_machines(
        &mut self,
        hosts: Vec<talaria_core::machines::SshHost>,
        suggestions: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let aliases: Vec<String> = hosts.iter().map(|h| h.alias.clone()).collect();
        let known = |m: &Option<String>| m.as_ref().is_none_or(|a| aliases.contains(a));
        self.profiles.retain(|p| known(&p.machine));
        let gone: Vec<String> = self
            .parked
            .keys()
            .filter(|k| !known(&talaria_core::machines::split(k).1.map(str::to_owned)))
            .cloned()
            .collect();
        for k in gone {
            self.parked.remove(&k);
        }
        self.machines = hosts;
        self.ssh_suggestions = suggestions;
        let on_screen = talaria_core::machines::split(&self.state.profile)
            .1
            .map(str::to_owned);
        if !known(&on_screen) {
            self.switch_profile(talaria_core::app::DEFAULT_PROFILE, cx);
            let removed = std::mem::take(&mut self.parked);
            self.parked = removed
                .into_iter()
                .filter(|(k, _)| known(&talaria_core::machines::split(k).1.map(str::to_owned)))
                .collect();
        }
        cx.emit(Changed);
        cx.notify();
    }

    /// How one machine's connections are doing (None: this Mac).
    pub fn machine_health(&self, machine: Option<&str>) -> talaria_core::machines::Health {
        use talaria_core::machines::{split, Health};
        Health::best(
            self.all_states()
                .filter(|s| split(&s.profile).1 == machine)
                .map(|s| Health::from_conn(s.conn.as_ref())),
        )
    }

    /// Shows another profile. Its state is parked, not cleared, and its gateway is connected if it is
    /// not already.
    pub fn switch_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        if name == self.state.profile {
            return;
        }
        let next = self
            .parked
            .remove(name)
            .unwrap_or_else(|| AppState::for_profile(name));
        let mut old = std::mem::replace(&mut self.state, next);
        old.set_watching(false);
        self.state.set_watching(self.window_active);
        self.parked.insert(old.profile.clone(), old);
        self.dispatch_to(name, Action::ConnectProfile);
        cx.emit(Changed);
        cx.notify();
    }

    /// The main window came to the front or went behind. In front, the conversation and the
    /// terminal it shows count as seen.
    pub fn set_window_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.window_active == active {
            return;
        }
        self.window_active = active;
        if self.state.set_watching(active) {
            self.dispatch(Action::SaveState);
        }
        self.see_shown_terminal();
        cx.emit(Changed);
        cx.notify();
    }

    /// A terminal on screen while the window is in front has nothing unseen.
    pub fn see_shown_terminal(&mut self) {
        if !self.window_active {
            return;
        }
        if let Some(b) = self.shown_terminal().map(str::to_owned) {
            self.rex.mark_seen(&b);
        }
    }

    /// The state of one profile, on screen or parked.
    pub fn profile_state(&self, profile: &str) -> Option<&AppState> {
        if profile == self.state.profile {
            Some(&self.state)
        } else {
            self.parked.get(profile)
        }
    }

    /// Whether a profile other than the one on screen has something waiting on the user.
    pub fn parked_needs_you(&self, profile: &str) -> bool {
        self.parked.get(profile).is_some_and(|s| s.needs_you())
    }

    /// Every profile's state: the one on screen, then the parked ones.
    pub fn all_states(&self) -> impl Iterator<Item = &AppState> {
        std::iter::once(&self.state).chain(self.parked.values())
    }

    pub fn needs_you_elsewhere(&self) -> bool {
        self.parked.values().any(AppState::needs_you)
    }
}

#[cfg(test)]
mod pane_tests {
    use super::*;
    use talaria_core::panes::{Dir, Node};

    fn listed(m: &mut Model, panes: &[&str]) {
        let mut t = talaria_rex::Terminal::new("talaria:a", "talaria");
        t.panes = panes.iter().map(|p| p.to_string()).collect();
        m.rex.set_embedded(talaria_rex::Terminals { list: vec![t] });
        m.sync_panes();
    }

    fn saves(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Dispatch>) -> usize {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter(|d| matches!(d.action, Action::SetPanes(_)))
            .count()
    }

    #[test]
    fn a_split_lands_where_asked_and_an_unchanged_list_saves_nothing() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut m = Model::new(tx);
        listed(&mut m, &["a"]);
        assert_eq!(saves(&mut rx), 1, "the new terminal's layout");
        listed(&mut m, &["a"]);
        assert_eq!(saves(&mut rx), 0, "nothing changed");

        let size = talaria_terminal::wire::Size {
            cols: 40,
            rows: 24,
            cell_w: 8,
            cell_h: 16,
        };
        m.split_terminal("talaria:a", Dir::Down, size);
        assert!(std::iter::from_fn(|| rx.try_recv().ok())
            .any(|d| matches!(d.action, Action::SplitTerminal { ref pane, .. } if pane == "a")));
        listed(&mut m, &["a", "b"]);
        let tree = m.pane_tree("talaria:a");
        assert!(matches!(
            tree.root,
            Some(Node::Split { dir: Dir::Down, .. })
        ));
        assert_eq!(tree.active(), Some("b"));
        assert_eq!(saves(&mut rx), 1);

        // A refused split leaves no pending placement for a later, unrelated pane.
        m.split_terminal("talaria:a", Dir::Down, size);
        m.rex.pane_error = Some("refused".into());
        m.sync_panes();
        listed(&mut m, &["a", "b", "c"]);
        let rects = m.pane_tree("talaria:a").rects();
        let c = rects.iter().find(|(id, _)| id == "c").unwrap().1;
        assert!(
            c.x > 0.4,
            "placed right of the active pane, not below it: {c:?}"
        );

        // The terminal ends: its layout goes.
        m.rex.set_embedded(Default::default());
        m.sync_panes();
        assert!(m.panes.is_empty());
    }

    #[test]
    fn a_shown_terminal_that_ends_gives_the_pane_back() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut m = Model::new(tx);
        m.state.selected = Some("s1".into());
        // Shown before the host lists it: nothing closes.
        m.terminal = Some("talaria:a".into());
        m.return_to = m.state.selected.take();
        m.sync_panes();
        listed(&mut m, &["a"]);
        assert_eq!(m.terminal.as_deref(), Some("talaria:a"));
        while rx.try_recv().is_ok() {}
        // Its program exits: the session comes back.
        m.rex.set_embedded(Default::default());
        m.sync_panes();
        assert_eq!(m.terminal, None);
        assert!(std::iter::from_fn(|| rx.try_recv().ok())
            .any(|d| matches!(d.action, Action::Select(ref id) if id == "s1")));
    }

    #[test]
    fn a_docked_terminal_that_ends_closes_the_dock_until_the_layout_changes() {
        use talaria_core::projects::PaneLayout;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut m = Model::new(tx);
        m.view.panes = PaneLayout::Split;
        assert!(
            !m.dock_closed,
            "a docked layout starts with its empty place"
        );
        m.terminal = Some("talaria:a".into());
        m.sync_panes();
        listed(&mut m, &["a"]);
        m.rex.set_embedded(Default::default());
        m.sync_panes();
        assert!(m.dock_closed);
    }

    /// Talaria's terminals on another Mac (ADR 0020): laid out here by their remote pane ids, never
    /// split from here, opened in Talaria there, and closed here when that Mac's list drops them.
    #[test]
    fn another_macs_terminals() {
        use talaria_core::peers::{Link, Peer, PeerTerminal};
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut m = Model::new(tx);
        m.rex.set_embedded(Default::default());
        let mut t = talaria_rex::Terminal::new("talaria:x@lab", talaria_core::peers::SESSION);
        t.panes = vec!["x@lab".into(), "y@lab".into()];
        let peer = Peer {
            link: Link::Ready,
            terminals: vec![PeerTerminal {
                terminal: t,
                activity: talaria_core::terminals::TerminalActivity::Idle,
                project: None,
                profile: "default".into(),
            }],
            home: Some("/Users/me".into()),
        };
        m.peers.by_alias.insert("lab".into(), peer);
        m.sync_panes();
        assert_eq!(
            m.pane_tree("talaria:x@lab").panes(),
            ["x@lab", "y@lab"],
            "remote panes keep their machine"
        );
        assert!(m.any_terminal("talaria:x@lab").is_some());

        while rx.try_recv().is_ok() {}
        let size = talaria_terminal::wire::Size {
            cols: 40,
            rows: 24,
            cell_w: 8,
            cell_h: 16,
        };
        m.split_terminal("talaria:x@lab", Dir::Right, size);
        assert!(m.rex.pane_error.is_some());
        assert!(
            rx.try_recv().is_err(),
            "nothing goes to this Mac's terminal host"
        );

        m.state.profile = "default@lab".into();
        m.open_terminal(
            talaria_core::projects::empty_home(),
            false,
            Some("rex-session".into()),
            true,
            Some("/Users/me/kraft".into()),
        );
        assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|d| matches!(
            d.action,
            Action::NewTerminal {
                embedded: true,
                reuse: None,
                ..
            }
        )));

        // On screen, then that Mac's list drops it (ended there): the session before comes back.
        m.state.selected = Some("s1".into());
        m.terminal = Some("talaria:x@lab".into());
        m.return_to = m.state.selected.take();
        m.peers.by_alias.get_mut("lab").unwrap().terminals.clear();
        m.sync_panes();
        assert_eq!(m.terminal, None);
        assert!(std::iter::from_fn(|| rx.try_recv().ok())
            .any(|d| matches!(d.action, Action::Select(ref id) if id == "s1")));

        // From Home, with no folder chosen: that Mac's home folder.
        m.open_terminal(
            talaria_core::projects::empty_home(),
            false,
            None,
            false,
            None,
        );
        assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|d| matches!(
            d.action,
            Action::NewTerminal { embedded: true, cwd: Some(ref c), .. } if c == "/Users/me"
        )));
    }

    /// Home's terminals start in the user's home folder, always in Talaria (a Rex terminal would
    /// not come back to Home's card); a project's own folder is left to the backend.
    #[test]
    fn home_terminals_start_at_home() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut m = Model::new(tx);
        m.rex.set_embedded(Default::default());
        m.state.profile = "default".into();
        let home = std::env::var("HOME").unwrap();
        m.open_terminal(
            talaria_core::projects::empty_home(),
            true,
            Some("rex-session".into()),
            true,
            None,
        );
        assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|d| matches!(
            d.action,
            Action::NewTerminal { embedded: true, reuse: None, claude: true, cwd: Some(ref c), .. }
                if *c == home
        )));

        let project = talaria_core::projects::ProjectSummary {
            id: "p_kraft".into(),
            name: "Kraft".into(),
            path: Some("/Users/me/kraft".into()),
            ..talaria_core::projects::empty_home()
        };
        let project = talaria_core::projects::ProjectSummary {
            is_home: false,
            ..project
        };
        m.open_terminal(project, false, None, false, None);
        assert!(std::iter::from_fn(|| rx.try_recv().ok())
            .any(|d| matches!(d.action, Action::NewTerminal { cwd: None, .. })));
    }
}
