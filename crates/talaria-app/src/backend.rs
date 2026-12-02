//! Runs [`Action`]s against the gateway and reports results as [`UiUpdate`]s. The only place the
//! app touches the supervisor.

use std::{sync::Arc, time::Duration};

use talaria_core::{
    app::AppState,
    session::Settled,
    store::{Persisted, Store},
};
use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    mutate::{mutate, MutateOutcome, Mutation, MutationIntent},
    prompt::{respond_approval, respond_clarify, submit_until_settled, SubmitOutcome},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{
    methods::{PromptSteerQueued, SessionCreate, SessionInterrupt, SessionList},
    types::{
        CanonicalControlParams, CanonicalCreateParams, CanonicalListParams, CanonicalSnapshot,
        CanonicalSteerQueuedParams,
    },
};
use talaria_ui::Action;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

type Apply = Box<dyn FnOnce(&mut AppState) + Send>;

/// A change to app state, produced off the UI thread.
pub struct UiUpdate(Apply);

impl UiUpdate {
    fn new(f: impl FnOnce(&mut AppState) + Send + 'static) -> Self {
        Self(Box::new(f))
    }
    pub fn from_box(f: Apply) -> Self {
        Self(f)
    }

    pub fn apply(self, s: &mut AppState) {
        (self.0)(s)
    }
}

static PERSIST: std::sync::OnceLock<UnboundedSender<Persisted>> = std::sync::OnceLock::new();

fn state_dir() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    home.join("Library/Application Support/Talaria")
}

/// Asks the writer to save the current unsent messages and drafts.
fn persist(ui: &UnboundedSender<UiUpdate>) {
    let _ = ui.send(UiUpdate::new(|s| {
        if let Some(tx) = PERSIST.get() {
            let _ = tx.send(s.persisted());
        }
    }));
}

const SUBMIT_PATIENCE: Duration = Duration::from_secs(120);

pub async fn run(mut actions: UnboundedReceiver<Action>, ui: UnboundedSender<UiUpdate>) {
    let connector = WsConnector {
        attacher: LocalAttacher::default(),
    };
    let (sup, mut msgs) = Supervisor::spawn(connector, SupervisorConfig::default());
    let sup = Arc::new(sup);

    // Durable state: unsent messages (resent with their original input_id) and drafts.
    let store = Store::new(&state_dir());
    let saved = store.load();
    let (persist_tx, mut persist_rx) = tokio::sync::mpsc::unbounded_channel::<Persisted>();
    tokio::spawn(async move {
        let mut last: Option<Persisted> = None;
        while let Some(mut next) = persist_rx.recv().await {
            while let Ok(newer) = persist_rx.try_recv() {
                next = newer; // only the latest matters
            }
            if last.as_ref() != Some(&next) {
                match store.save(&next) {
                    Ok(()) => last = Some(next),
                    Err(e) => tracing::warn!("could not save state: {e}"),
                }
            }
        }
    });
    PERSIST.get_or_init(|| persist_tx);
    let restored: Vec<talaria_gateway::prompt::PromptIntent> =
        saved.unsent.iter().cloned().map(Into::into).collect();
    {
        let (drafts, intents) = (saved.drafts.clone(), restored.clone());
        let _ = ui.send(UiUpdate::new(move |s| {
            s.drafts = drafts.into_iter().collect();
            for i in &intents {
                s.session_mut(&i.session_id).restore_intent(i);
            }
        }));
    }
    let restored = Arc::new(tokio::sync::Mutex::new(restored));

    // Gateway messages -> state. A server request is answered here, never shown.
    {
        let ui = ui.clone();
        let sup = sup.clone();
        let restored = restored.clone();
        tokio::spawn(async move {
            while let Some(msg) = msgs.recv().await {
                let connected = matches!(&msg, Msg::State(ConnState::Connected { .. }));
                match msg {
                    Msg::ServerRequest(req) => {
                        // Canonical approvals and clarifies are events; a legacy request carries nothing
                        // this client can show, so it is declined once, explicitly.
                        let _ = req.decline("Talaria does not handle this request");
                    }
                    other => {
                        let _ = ui.send(UiUpdate::new(move |s| {
                            let _ = s.apply(other);
                        }));
                    }
                }
                if connected {
                    refresh_list(&sup, &ui).await;
                    // Resend what a previous run left unconfirmed, once; the gateway dedupes by input_id.
                    let pending = std::mem::take(&mut *restored.lock().await);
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

    while let Some(action) = actions.recv().await {
        let sup = sup.clone();
        let ui = ui.clone();
        // Each action runs on its own task so a slow call never blocks the next click.
        tokio::spawn(async move { handle(action, sup, ui).await });
    }
    sup.shutdown();
}

async fn refresh_list(sup: &Supervisor, ui: &UnboundedSender<UiUpdate>) {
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
        s.apply_lists(generation, &live, &stored, &hidden);
    }));
}

async fn open(sup: &Supervisor, ui: &UnboundedSender<UiUpdate>, id: &str) {
    match sup.open_session(id).await {
        Ok(snap) => apply_snapshot(ui, id, snap),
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

fn apply_snapshot(ui: &UnboundedSender<UiUpdate>, id: &str, snap: CanonicalSnapshot) {
    let id = id.to_owned();
    let _ = ui.send(UiUpdate::new(move |s| {
        s.session_mut(&id).apply_snapshot(&snap, None)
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

async fn send_intent(
    sup: &Supervisor,
    ui: &UnboundedSender<UiUpdate>,
    intent: talaria_gateway::prompt::PromptIntent,
) {
    let id = intent.input_id.clone();
    let session = intent.session_id.clone();
    let outcome = settled(submit_until_settled(sup, &intent, SUBMIT_PATIENCE).await);
    let _ = ui.send(UiUpdate::new(move |s| {
        s.session_mut(&session).input_settled(&id, outcome)
    }));
}

/// Runs a session edit with the revision the gateway reports now; a conflict refreshes the view.
async fn edit(sup: &Supervisor, ui: &UnboundedSender<UiUpdate>, id: &str, m: Mutation) {
    let revision = match sup.open_session(id).await {
        Ok(snap) => {
            let r = snap.revision;
            apply_snapshot(ui, id, snap);
            r
        }
        Err(e) => return tracing::warn!("edit: could not read the session: {e}"),
    };
    let intent = MutationIntent::new(id, m);
    match mutate(sup, &intent, revision).await {
        MutateOutcome::Applied(_) => refresh_list(sup, ui).await,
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
        MutateOutcome::Uncertain(e) => tracing::warn!("edit uncertain: {e}"),
    }
}

async fn handle(action: Action, sup: Arc<Supervisor>, ui: UnboundedSender<UiUpdate>) {
    let sup = &*sup;
    match action {
        Action::RefreshList => refresh_list(sup, &ui).await,
        Action::RetryConnection => sup.retry(),
        Action::Draft { session_id, text } => {
            let _ = ui.send(UiUpdate::new(move |s| s.set_draft(&session_id, &text)));
            persist(&ui);
        }
        Action::Select(id) => {
            let sel = id.clone();
            let _ = ui.send(UiUpdate::new(move |s| s.select(&sel)));
            open(sup, &ui, &id).await;
        }
        Action::NewSession { cwd } => {
            let body = match cwd {
                Some(c) => serde_json::json!({ "cwd": c, "cwd_explicit": true }),
                None => serde_json::json!({}),
            };
            let params = match serde_json::from_value::<CanonicalCreateParams>(body) {
                Ok(p) => p,
                Err(e) => return tracing::warn!("session.create params: {e}"),
            };
            match sup.call::<SessionCreate>(&params).await {
                Ok(snap) => {
                    let id = snap.session_id.clone();
                    let sel = id.clone();
                    let _ = ui.send(UiUpdate::new(move |s| s.select(&sel)));
                    // Track it so events keep flowing, then show it.
                    open(sup, &ui, &id).await;
                    refresh_list(sup, &ui).await;
                }
                Err(e) => {
                    let m = e.to_string();
                    tracing::warn!("session.create failed: {m}");
                }
            }
        }
        Action::Submit {
            session_id,
            text,
            queued,
        } => {
            // The row and its input_id exist before any network call.
            let (tx, rx) = tokio::sync::oneshot::channel();
            let sid = session_id.clone();
            let _ = ui.send(UiUpdate::new(move |s| {
                let _ = tx.send(s.session_mut(&sid).submit(&text, queued));
            }));
            if let Ok(intent) = rx.await {
                persist(&ui); // on disk before the first network attempt
                send_intent(sup, &ui, intent).await;
            }
        }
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
            edit(sup, &ui, &session_id, Mutation::Rename(title)).await
        }
        Action::Unarchive { session_id } => {
            edit(sup, &ui, &session_id, Mutation::Archive(false)).await
        }
        Action::Archive { session_id } => {
            edit(sup, &ui, &session_id, Mutation::Archive(true)).await
        }
        Action::Delete { session_id } => edit(sup, &ui, &session_id, Mutation::Delete).await,
        Action::Pin { session_id, pinned } => {
            edit(sup, &ui, &session_id, Mutation::Pin(pinned)).await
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
    ui: &UnboundedSender<UiUpdate>,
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
