//! Owns the connection's life: connect, handshake, restore tracked sessions, pump messages, and on a
//! drop reconnect with `attach --recover`, `session.resume` and `session.events.since`.
//!
//! The UI never sees a transport. It sees [`Msg`]s, and it calls methods through [`Supervisor::call`],
//! which fails fast with `Closed` while the connection is down.

use std::time::Duration;

use talaria_protocol::{
    methods::{Method, SessionEventsSince, SessionResume},
    types::{
        CanonicalEventsParams, CanonicalResumeParams, CanonicalSnapshot, RuntimeDescribeResult,
    },
};
use tokio::sync::{mpsc, oneshot, watch};

use crate::{
    attach::{AttachError, AttachMode},
    connection::{establish_for, Connected},
    connector::Connector,
    cursor::{Cursors, Observed},
    error::GatewayError,
    rpc::{EventFrame, Incoming, Rpc, ServerRequest},
};

#[derive(Debug, Clone)]
pub struct SupervisorConfig {
    pub backoff_initial: Duration,
    pub backoff_max: Duration,
    pub step_timeout: Duration,
    /// The profile this supervisor's gateway serves; `None` is the default profile.
    pub profile: Option<String>,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            backoff_initial: Duration::from_millis(500),
            backoff_max: Duration::from_secs(30),
            step_timeout: Duration::from_secs(20),
            profile: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ConnState {
    Connecting {
        attempt: u32,
    },
    Connected {
        runtime: Box<RuntimeDescribeResult>,
    },
    Reconnecting {
        attempt: u32,
        delay: Duration,
        /// Why, in plain words, when the last attempt said (an SSH remote that cannot be reached).
        reason: Option<String>,
    },
    /// A refusal that retrying will not fix; `message` is shown verbatim. Waits for [`Supervisor::retry`].
    Failed {
        message: String,
        /// This Mac has no Hermes (the local attacher could not find it): the app offers to install it.
        hermes_missing: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotReason {
    /// Reattached after a reconnect and the replay covered the gap. Messages are omitted; use it to
    /// reconcile pending prompts, `running` and revision.
    Reattached,
    /// The replay could not cover the gap (epoch changed, ring truncated). Messages are present and
    /// replace the local transcript.
    Gap,
}

#[derive(Debug)]
pub enum Msg {
    State(ConnState),
    Event {
        frame: EventFrame,
        replayed: bool,
    },
    ServerRequest(ServerRequest),
    Snapshot {
        session_id: String,
        snapshot: Box<CanonicalSnapshot>,
        reason: SnapshotReason,
    },
    /// The gateway no longer has this session (deleted or pruned). It is no longer tracked.
    SessionGone {
        session_id: String,
    },
}

enum Cmd {
    Open {
        session_id: String,
        reply: oneshot::Sender<Result<CanonicalSnapshot, GatewayError>>,
    },
    Close {
        session_id: String,
    },
    Retry,
    Shutdown,
}

pub struct Supervisor {
    cmd: mpsc::UnboundedSender<Cmd>,
    rpc: watch::Receiver<Option<Rpc>>,
    /// The capabilities the connected gateway's `runtime.describe` lists (empty while disconnected).
    caps: watch::Receiver<Vec<String>>,
    /// The connected gateway's WebSocket URL (None while disconnected), for REST (ADR 0014).
    url: watch::Receiver<Option<String>>,
}

impl Supervisor {
    pub fn spawn<C: Connector>(
        connector: C,
        config: SupervisorConfig,
    ) -> (Supervisor, mpsc::UnboundedReceiver<Msg>) {
        let (cmd, cmd_rx) = mpsc::unbounded_channel();
        let (msg_tx, msg_rx) = mpsc::unbounded_channel();
        let (rpc_tx, rpc) = watch::channel(None);
        let (caps_tx, caps) = watch::channel(Vec::new());
        let (url_tx, url) = watch::channel(None);
        tokio::spawn(run(
            connector, config, cmd_rx, msg_tx, rpc_tx, caps_tx, url_tx,
        ));
        (
            Supervisor {
                cmd,
                rpc,
                caps,
                url,
            },
            msg_rx,
        )
    }

    /// The connected gateway's WebSocket URL, while connected.
    pub fn gateway_url(&self) -> Option<String> {
        self.url.borrow().clone()
    }

    /// Whether the connected gateway advertises `cap` in `runtime.describe`.
    pub fn has_capability(&self, cap: &str) -> bool {
        self.caps.borrow().iter().any(|c| c == cap)
    }

    /// Resumes a session with its messages, tracks it for replay, and returns its snapshot.
    pub async fn open_session(&self, session_id: &str) -> Result<CanonicalSnapshot, GatewayError> {
        let (reply, rx) = oneshot::channel();
        self.cmd
            .send(Cmd::Open {
                session_id: session_id.to_owned(),
                reply,
            })
            .map_err(|_| GatewayError::Closed)?;
        rx.await.map_err(|_| GatewayError::Closed)?
    }

    /// A session's state (revision, generation, prompts) without its rows, leaving the event cursor
    /// alone: for a session already followed live, whose queued frames must still be delivered.
    pub async fn session_state(&self, session_id: &str) -> Result<CanonicalSnapshot, GatewayError> {
        self.call::<SessionResume>(&resume_params(session_id, true))
            .await
    }

    pub fn close_session(&self, session_id: &str) {
        let _ = self.cmd.send(Cmd::Close {
            session_id: session_id.to_owned(),
        });
    }

    /// After a `Failed` state: try again now.
    pub fn retry(&self) {
        let _ = self.cmd.send(Cmd::Retry);
    }

    pub fn shutdown(&self) {
        let _ = self.cmd.send(Cmd::Shutdown);
    }

    /// The live connection, if any.
    pub fn rpc(&self) -> Option<Rpc> {
        self.rpc.borrow().clone()
    }

    pub async fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, GatewayError> {
        match self.rpc() {
            Some(rpc) => rpc.call::<M>(params).await,
            None => Err(GatewayError::Closed),
        }
    }
}

enum Served {
    Lost,
    Shutdown,
}

fn is_permanent(e: &GatewayError) -> bool {
    matches!(
        e,
        GatewayError::Attach(
            AttachError::Refused { .. }
                | AttachError::NotInstalled
                | AttachError::Unreadable(_)
                | AttachError::Spawn(_)
        ) | GatewayError::MissingCapabilities { .. }
    )
}

/// What the user is shown: a gateway refusal verbatim, anything else as our own error text.
fn user_message(e: &GatewayError) -> String {
    match e {
        GatewayError::Attach(AttachError::Refused { message, .. }) => message.clone(),
        GatewayError::Attach(AttachError::Unreachable(message)) => message.clone(),
        other => other.to_string(),
    }
}

fn backoff(cfg: &SupervisorConfig, attempt: u32) -> Duration {
    let factor = 1u32
        .checked_shl(attempt.saturating_sub(1).min(16))
        .unwrap_or(u32::MAX);
    cfg.backoff_initial
        .saturating_mul(factor)
        .min(cfg.backoff_max)
}

struct State {
    tracked: Vec<String>,
    cursors: Cursors,
}

async fn run<C: Connector>(
    connector: C,
    cfg: SupervisorConfig,
    mut cmd_rx: mpsc::UnboundedReceiver<Cmd>,
    msg_tx: mpsc::UnboundedSender<Msg>,
    rpc_tx: watch::Sender<Option<Rpc>>,
    caps_tx: watch::Sender<Vec<String>>,
    url_tx: watch::Sender<Option<String>>,
) {
    let mut st = State {
        tracked: Vec::new(),
        cursors: Cursors::default(),
    };
    let mut mode = AttachMode::Start;
    let mut attempt = 0u32;

    let mut reason: Option<String> = None;
    loop {
        attempt += 1;
        let _ = msg_tx.send(Msg::State(ConnState::Connecting { attempt }));
        let mut dialed = None;
        let connected = match connector.connect(mode).await {
            Ok(t) => {
                dialed = t.url.clone();
                establish_for(t, cfg.step_timeout, cfg.profile.clone()).await
            }
            Err(e) => Err(e),
        };
        match connected {
            Ok(conn) => {
                attempt = 0;
                mode = AttachMode::Recover;
                caps_tx.send_replace(conn.runtime.capabilities.clone());
                rpc_tx.send_replace(Some(conn.rpc.clone()));
                url_tx.send_replace(dialed);
                let _ = msg_tx.send(Msg::State(ConnState::Connected {
                    runtime: Box::new(conn.runtime.clone()),
                }));
                let ended = serve(conn, &mut st, &mut cmd_rx, &msg_tx).await;
                rpc_tx.send_replace(None);
                caps_tx.send_replace(Vec::new());
                url_tx.send_replace(None);
                if matches!(ended, Served::Shutdown) {
                    return;
                }
            }
            Err(e) if is_permanent(&e) => {
                let _ = msg_tx.send(Msg::State(ConnState::Failed {
                    message: user_message(&e),
                    hermes_missing: matches!(e, GatewayError::Attach(AttachError::NotInstalled)),
                }));
                loop {
                    match cmd_rx.recv().await {
                        Some(Cmd::Retry) => break,
                        Some(Cmd::Shutdown) | None => return,
                        Some(Cmd::Open { reply, .. }) => {
                            let _ = reply.send(Err(GatewayError::Closed));
                        }
                        Some(Cmd::Close { session_id }) => st.untrack(&session_id),
                    }
                }
                // An explicit retry may start a gateway; a silent reconnect may not.
                mode = AttachMode::Start;
                attempt = 0;
                continue;
            }
            Err(e) => {
                tracing::warn!("connect attempt {attempt} failed: {e}");
                if let GatewayError::Attach(AttachError::Unreachable(m)) = &e {
                    reason = Some(m.clone());
                }
            }
        }

        let delay = backoff(&cfg, attempt.max(1));
        let _ = msg_tx.send(Msg::State(ConnState::Reconnecting {
            attempt: attempt.max(1),
            delay,
            reason: reason.take(),
        }));
        let sleep = tokio::time::sleep(delay);
        tokio::pin!(sleep);
        loop {
            tokio::select! {
                _ = &mut sleep => break,
                cmd = cmd_rx.recv() => match cmd {
                    Some(Cmd::Retry) => break,
                    Some(Cmd::Shutdown) | None => return,
                    Some(Cmd::Open { reply, .. }) => { let _ = reply.send(Err(GatewayError::Closed)); }
                    Some(Cmd::Close { session_id }) => st.untrack(&session_id),
                },
            }
        }
    }
}

impl State {
    fn track(&mut self, sid: &str) {
        if !self.tracked.iter().any(|s| s == sid) {
            self.tracked.push(sid.to_owned());
        }
    }

    fn untrack(&mut self, sid: &str) {
        self.tracked.retain(|s| s != sid);
        self.cursors.forget(sid);
    }
}

async fn serve(
    mut conn: Connected,
    st: &mut State,
    cmd_rx: &mut mpsc::UnboundedReceiver<Cmd>,
    msg_tx: &mpsc::UnboundedSender<Msg>,
) -> Served {
    // Frames that arrive while sessions are restored wait in the incoming queue, then pass the cursor
    // check below: that is the hold that keeps a live frame racing the replay from landing twice.
    for sid in st.tracked.clone() {
        restore(&conn.rpc, st, &sid, msg_tx).await;
    }

    loop {
        tokio::select! {
            cmd = cmd_rx.recv() => match cmd {
                Some(Cmd::Open { session_id, reply }) => {
                    let r = open(&conn.rpc, st, &session_id).await;
                    let _ = reply.send(r);
                }
                Some(Cmd::Close { session_id }) => st.untrack(&session_id),
                Some(Cmd::Retry) => {}
                Some(Cmd::Shutdown) | None => { conn.rpc.close(); return Served::Shutdown; }
            },
            incoming = conn.next() => match incoming {
                Some(Incoming::Event(frame)) => match st.cursors.observe(&frame) {
                    Observed::Duplicate => {}
                    Observed::Deliver => { let _ = msg_tx.send(Msg::Event { frame, replayed: false }); }
                    Observed::EpochChanged => {
                        let sid = frame.session_id.clone();
                        let _ = msg_tx.send(Msg::Event { frame, replayed: false });
                        if let Some(sid) = sid {
                            resync(&conn.rpc, st, &sid, msg_tx).await;
                        }
                    }
                },
                Some(Incoming::ServerRequest(req)) => { let _ = msg_tx.send(Msg::ServerRequest(req)); }
                Some(Incoming::Closed) | None => return Served::Lost,
            },
        }
    }
}

fn resume_params(session_id: &str, omit_messages: bool) -> CanonicalResumeParams {
    CanonicalResumeParams {
        session_id: session_id.to_owned(),
        omit_messages,
        // The shared gateway's `messages` are the model's raw rows (a tool row is its raw output, with
        // no name); `display_messages` are the rows as Hermes's own renderers draw them.
        display_projection: !omit_messages,
        ..Default::default()
    }
}

fn is_gone(e: &GatewayError) -> bool {
    matches!(e, GatewayError::Rpc(r) if r.reason() == Some("not_found"))
}

async fn open(rpc: &Rpc, st: &mut State, sid: &str) -> Result<CanonicalSnapshot, GatewayError> {
    let snap = rpc
        .call::<SessionResume>(&resume_params(sid, false))
        .await?;
    st.cursors
        .set(sid, snap.last_sequence, Some(snap.replay_epoch.clone()));
    st.track(sid);
    Ok(snap)
}

/// Full snapshot to replace the transcript: used when a replay cannot cover the gap.
async fn resync(rpc: &Rpc, st: &mut State, sid: &str, msg_tx: &mpsc::UnboundedSender<Msg>) {
    match rpc.call::<SessionResume>(&resume_params(sid, false)).await {
        Ok(snap) => {
            st.cursors
                .set(sid, snap.last_sequence, Some(snap.replay_epoch.clone()));
            let _ = msg_tx.send(Msg::Snapshot {
                session_id: sid.to_owned(),
                snapshot: Box::new(snap),
                reason: SnapshotReason::Gap,
            });
        }
        Err(e) if is_gone(&e) => gone(st, sid, msg_tx),
        Err(e) => tracing::warn!("resync of {sid} failed: {e}"),
    }
}

fn gone(st: &mut State, sid: &str, msg_tx: &mpsc::UnboundedSender<Msg>) {
    st.untrack(sid);
    let _ = msg_tx.send(Msg::SessionGone {
        session_id: sid.to_owned(),
    });
}

/// After a reconnect: re-attach the session (a connection that is not subscribed may not submit or
/// answer), then fill the gap from the cursor.
async fn restore(rpc: &Rpc, st: &mut State, sid: &str, msg_tx: &mpsc::UnboundedSender<Msg>) {
    let Some(before) = st.cursors.get(sid).cloned() else {
        resync(rpc, st, sid, msg_tx).await;
        return;
    };
    let snap = match rpc.call::<SessionResume>(&resume_params(sid, true)).await {
        Ok(s) => s,
        Err(e) if is_gone(&e) => return gone(st, sid, msg_tx),
        Err(e) => return tracing::warn!("resume of {sid} failed: {e}"),
    };
    let params = CanonicalEventsParams {
        session_id: sid.to_owned(),
        last_seen: before.seq,
        last_sequence: before.seq,
        replay_epoch: before.epoch.clone(),
        profile: None,
    };
    let replay = match rpc.call::<SessionEventsSince>(&params).await {
        Ok(r) => r,
        Err(e) if is_gone(&e) => return gone(st, sid, msg_tx),
        Err(e) => {
            tracing::warn!("replay of {sid} failed: {e}");
            return resync(rpc, st, sid, msg_tx).await;
        }
    };
    let epoch_moved = before
        .epoch
        .as_deref()
        .is_some_and(|e| e != replay.replay_epoch);
    if replay.snapshot_required || replay.truncated || epoch_moved {
        return resync(rpc, st, sid, msg_tx).await;
    }
    let head = replay.latest_seq.max(snap.last_sequence);
    let _ = msg_tx.send(Msg::Snapshot {
        session_id: sid.to_owned(),
        snapshot: Box::new(snap),
        reason: SnapshotReason::Reattached,
    });
    for ev in &replay.events {
        let Some(frame) = serde_json::to_value(ev)
            .ok()
            .as_ref()
            .and_then(EventFrame::from_params)
        else {
            continue;
        };
        match st.cursors.observe(&frame) {
            Observed::Deliver => {
                let _ = msg_tx.send(Msg::Event {
                    frame,
                    replayed: true,
                });
            }
            Observed::Duplicate => {}
            Observed::EpochChanged => return resync(rpc, st, sid, msg_tx).await,
        }
    }
    st.cursors.advance_to(sid, head);
}
