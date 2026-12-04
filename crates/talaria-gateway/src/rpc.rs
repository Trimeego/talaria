//! JSON-RPC over a [`Transport`]: request correlation, server-request dispatch and the event stream.
//!
//! One `Rpc` is one connection generation. A reconnect builds a new `Rpc`; nothing here survives it.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use serde_json::{json, Value};
use talaria_protocol::methods::Method;
use tokio::sync::{mpsc, oneshot, watch};

use crate::{
    error::{code, GatewayError, RpcError},
    transport::Transport,
};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_TRACKED_REQUESTS: usize = 4096;

/// One `event` notification.
#[derive(Debug, Clone, PartialEq)]
pub struct EventFrame {
    pub kind: String,
    pub payload: Value,
    pub session_id: Option<String>,
    /// Per-session monotonic counter; the cursor for `session.events.since`.
    pub seq: Option<i64>,
    pub replay_epoch: Option<String>,
    pub authority_epoch: Option<i64>,
    pub execution_generation: Option<i64>,
    pub admission_id: Option<String>,
}

impl EventFrame {
    pub fn from_params(params: &Value) -> Option<Self> {
        let o = params.as_object()?;
        let s = |k: &str| o.get(k).and_then(Value::as_str).map(str::to_owned);
        let n = |k: &str| o.get(k).and_then(Value::as_i64);
        Some(Self {
            kind: s("type")?,
            payload: o.get("payload").cloned().unwrap_or(Value::Null),
            // A notice about no session (`sessions.changed`) carries an empty one.
            session_id: s("session_id").filter(|id| !id.is_empty()),
            seq: n("seq"),
            replay_epoch: s("replay_epoch"),
            authority_epoch: n("authority_epoch"),
            execution_generation: n("execution_generation"),
            admission_id: s("admission_id"),
        })
    }
}

#[derive(Debug)]
pub enum Incoming {
    Event(EventFrame),
    ServerRequest(ServerRequest),
    /// The connection ended. Always the last item.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReqState {
    Open,
    Answered,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AnswerError {
    #[error("request was already answered")]
    AlreadyAnswered,
    #[error("the gateway cancelled the request")]
    Cancelled,
    #[error("connection closed before the answer was sent")]
    Closed,
}

struct Shared {
    out: Mutex<Option<mpsc::UnboundedSender<String>>>,
    next_id: AtomicU64,
    pending: Mutex<HashMap<String, oneshot::Sender<Result<Value, RpcError>>>>,
    open: Mutex<HashMap<String, ReqState>>,
    declines_not_shown: AtomicBool,
    closed: watch::Sender<bool>,
    /// The profile this connection serves; stamped on every call whose params take one.
    profile: Option<String>,
}

impl Shared {
    fn send(&self, frame: &Value) -> bool {
        match self.out.lock().unwrap().as_ref() {
            Some(tx) => tx.send(frame.to_string()).is_ok(),
            None => false,
        }
    }

    fn is_closed(&self) -> bool {
        *self.closed.borrow()
    }

    fn shutdown(&self) {
        self.closed.send_replace(true);
        self.out.lock().unwrap().take();
        // Dropping the senders wakes every waiting call with `Closed`.
        self.pending.lock().unwrap().clear();
    }
}

/// A server-to-client request. Answering consumes it, and the registry refuses a second answer for the
/// same id, so each request reaches the wire at most once. Dropping it unanswered replies with an error,
/// which the gateway treats as unanswered rather than as a decision.
#[derive(Debug)]
pub struct ServerRequest {
    pub id: String,
    pub method: String,
    pub params: Value,
    /// Redelivered from `open_requests` after a reconnect rather than arriving live.
    pub replayed: bool,
    shared: Arc<Shared>,
    done: bool,
}

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Shared")
    }
}

impl ServerRequest {
    pub fn respond(mut self, result: Value) -> Result<(), AnswerError> {
        self.finish(json!({ "jsonrpc": "2.0", "id": self.id, "result": result }))
    }

    pub fn fail(mut self, error_code: i64, message: &str) -> Result<(), AnswerError> {
        self.finish(json!({ "jsonrpc": "2.0", "id": self.id,
            "error": { "code": error_code, "message": message } }))
    }

    /// "This client shows no such session". Sent only when the gateway counts it as one client declining.
    pub fn decline(mut self, message: &str) -> Result<(), AnswerError> {
        if self.shared.declines_not_shown.load(Ordering::Relaxed) {
            return self.finish(json!({ "jsonrpc": "2.0", "id": self.id,
                "error": { "code": code::SESSION_NOT_SHOWN, "message": message } }));
        }
        self.done = true;
        Ok(())
    }

    fn finish(&mut self, frame: Value) -> Result<(), AnswerError> {
        self.done = true;
        let mut open = self.shared.open.lock().unwrap();
        match open.get(&self.id).copied() {
            Some(ReqState::Open) => {
                if !self.shared.send(&frame) {
                    // Stays open: the replay after a reconnect will bring it back.
                    return Err(AnswerError::Closed);
                }
                open.insert(self.id.clone(), ReqState::Answered);
                Ok(())
            }
            Some(ReqState::Cancelled) => Err(AnswerError::Cancelled),
            Some(ReqState::Answered) | None => Err(AnswerError::AlreadyAnswered),
        }
    }
}

impl Drop for ServerRequest {
    fn drop(&mut self) {
        if !self.done {
            let frame = json!({ "jsonrpc": "2.0", "id": self.id,
                "error": { "code": code::INTERNAL, "message": "client dropped the request" } });
            let _ = self.finish(frame);
        }
    }
}

/// Handle to one live connection.
#[derive(Clone)]
pub struct Rpc {
    shared: Arc<Shared>,
}

impl Rpc {
    /// Starts the reader on `transport`. The returned receiver yields events and server requests, then `Closed`.
    pub fn start(transport: Transport) -> (Rpc, mpsc::UnboundedReceiver<Incoming>) {
        Self::start_for(transport, None)
    }

    /// Like [`Rpc::start`], for a connection that serves `profile`: every call whose params take a
    /// profile carries it, so a call routed to the wrong connection is refused (`profile_mismatch`).
    pub fn start_for(
        transport: Transport,
        profile: Option<String>,
    ) -> (Rpc, mpsc::UnboundedReceiver<Incoming>) {
        let (closed, closed_rx) = watch::channel(false);
        let shared = Arc::new(Shared {
            out: Mutex::new(Some(transport.tx)),
            next_id: AtomicU64::new(0),
            pending: Mutex::new(HashMap::new()),
            open: Mutex::new(HashMap::new()),
            declines_not_shown: AtomicBool::new(false),
            closed,
            profile,
        });
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel();
        tokio::spawn(read_loop(
            shared.clone(),
            transport.rx,
            closed_rx,
            incoming_tx,
        ));
        (Rpc { shared }, incoming_rx)
    }

    /// Whether the gateway counts a decline as one client abstaining (`client.capabilities`).
    pub fn set_declines_not_shown(&self, on: bool) {
        self.shared.declines_not_shown.store(on, Ordering::Relaxed);
    }

    pub fn is_closed(&self) -> bool {
        self.shared.is_closed()
    }

    /// Drops the connection; pending calls fail with `Closed`.
    pub fn close(&self) {
        self.shared.shutdown();
    }

    pub async fn call_raw(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, GatewayError> {
        let id = format!(
            "r{}",
            self.shared.next_id.fetch_add(1, Ordering::Relaxed) + 1
        );
        let (tx, rx) = oneshot::channel();
        {
            let mut pending = self.shared.pending.lock().unwrap();
            if self.shared.is_closed() {
                return Err(GatewayError::Closed);
            }
            pending.insert(id.clone(), tx);
        }
        let frame = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if !self.shared.send(&frame) {
            self.shared.pending.lock().unwrap().remove(&id);
            return Err(GatewayError::Closed);
        }
        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(GatewayError::Rpc(e)),
            Ok(Err(_)) => Err(GatewayError::Closed),
            Err(_) => {
                // A late response finds no pending entry and is dropped.
                self.shared.pending.lock().unwrap().remove(&id);
                Err(GatewayError::Timeout(method.to_owned()))
            }
        }
    }

    /// Typed call using the generated method table.
    pub async fn call<M: Method>(&self, params: &M::Params) -> Result<M::Result, GatewayError> {
        self.call_with_timeout::<M>(params, DEFAULT_TIMEOUT).await
    }

    pub async fn call_with_timeout<M: Method>(
        &self,
        params: &M::Params,
        timeout: Duration,
    ) -> Result<M::Result, GatewayError> {
        let mut p = serde_json::to_value(params).map_err(|e| GatewayError::Malformed {
            method: M::NAME.into(),
            detail: e.to_string(),
        })?;
        if p.is_null() {
            p = json!({});
        }
        // A generated default of `null` means "not given". Some handlers test for the key's presence
        // (session.create refuses `max_turns: null` as an unreadable cap), so send only what is set.
        if let Some(o) = p.as_object_mut() {
            o.retain(|_, v| !v.is_null());
            if M::TAKES_PROFILE {
                if let Some(profile) = &self.shared.profile {
                    o.entry("profile").or_insert_with(|| json!(profile));
                }
            }
        }
        let v = self.call_raw(M::NAME, p, timeout).await?;
        serde_json::from_value(v).map_err(|e| GatewayError::Malformed {
            method: M::NAME.into(),
            detail: e.to_string(),
        })
    }

    /// Starts the `gateway.ping` keepalive. A ping that goes unanswered for `deadline` drops the connection.
    pub fn spawn_heartbeat(&self, interval: Duration, deadline: Duration) {
        let rpc = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(interval).await;
                if rpc.is_closed() {
                    break;
                }
                if rpc
                    .call_raw("gateway.ping", json!({}), deadline)
                    .await
                    .is_err()
                {
                    rpc.close();
                    break;
                }
            }
        });
    }
}

async fn read_loop(
    shared: Arc<Shared>,
    mut rx: mpsc::UnboundedReceiver<String>,
    mut closed: watch::Receiver<bool>,
    incoming: mpsc::UnboundedSender<Incoming>,
) {
    loop {
        tokio::select! {
            biased;
            _ = closed.changed() => break,
            msg = rx.recv() => match msg {
                Some(text) => handle_frame(&shared, &incoming, &text),
                None => break,
            },
        }
    }
    shared.shutdown();
    let _ = incoming.send(Incoming::Closed);
}

fn handle_frame(shared: &Arc<Shared>, incoming: &mpsc::UnboundedSender<Incoming>, text: &str) {
    let Ok(Value::Object(frame)) = serde_json::from_str::<Value>(text) else {
        tracing::warn!("ignoring a frame that is not a JSON object");
        return;
    };
    let id = frame.get("id").and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    });
    let method = frame.get("method").and_then(Value::as_str);

    match (method, id) {
        // Server request: has a string id and a method other than `event`.
        (Some(m), Some(id)) if m != "event" && frame["id"].is_string() => {
            let params = frame
                .get("params")
                .filter(|p| p.is_object())
                .cloned()
                .unwrap_or_else(|| json!({}));
            deliver_request(shared, incoming, id, m.to_owned(), params, false);
        }
        (Some("event"), _) => {
            let Some(event) = frame.get("params").and_then(EventFrame::from_params) else {
                return;
            };
            if event.kind == "request.cancel" {
                if let Some(id) = event.payload.get("id").and_then(Value::as_str) {
                    let mut open = shared.open.lock().unwrap();
                    if open.get(id) == Some(&ReqState::Open) {
                        open.insert(id.to_owned(), ReqState::Cancelled);
                    }
                }
            }
            let _ = incoming.send(Incoming::Event(event));
        }
        (None, Some(id)) => {
            let outcome = match frame.get("error") {
                Some(err) => Err(RpcError {
                    code: err.get("code").and_then(Value::as_i64).unwrap_or(0),
                    message: err
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("Hermes RPC failed")
                        .to_owned(),
                    data: err.get("data").cloned(),
                }),
                None => Ok(frame.get("result").cloned().unwrap_or(Value::Null)),
            };
            // Re-deliver still-open server requests before the caller sees the result, so a reconnect
            // cannot lose an unanswered question.
            if let Ok(result) = &outcome {
                deliver_open_requests(shared, incoming, result);
            }
            if let Some(waiter) = shared.pending.lock().unwrap().remove(&id) {
                let _ = waiter.send(outcome);
            }
        }
        (None, None) if frame.contains_key("error") => {
            tracing::warn!("gateway sent an error frame with no id");
        }
        _ => {}
    }
}

fn deliver_open_requests(
    shared: &Arc<Shared>,
    incoming: &mpsc::UnboundedSender<Incoming>,
    result: &Value,
) {
    let Some(open) = result.get("open_requests").and_then(Value::as_array) else {
        return;
    };
    for entry in open {
        if let (Some(id), Some(method)) = (
            entry.get("id").and_then(Value::as_str),
            entry.get("method").and_then(Value::as_str),
        ) {
            let params = entry
                .get("params")
                .filter(|p| p.is_object())
                .cloned()
                .unwrap_or_else(|| json!({}));
            deliver_request(
                shared,
                incoming,
                id.to_owned(),
                method.to_owned(),
                params,
                true,
            );
        }
    }
}

fn deliver_request(
    shared: &Arc<Shared>,
    incoming: &mpsc::UnboundedSender<Incoming>,
    id: String,
    method: String,
    params: Value,
    replayed: bool,
) {
    {
        let mut open = shared.open.lock().unwrap();
        // Answered or cancelled ids are never handed out again on this connection.
        if matches!(
            open.get(&id),
            Some(ReqState::Answered | ReqState::Cancelled)
        ) {
            return;
        }
        if open.len() >= MAX_TRACKED_REQUESTS {
            open.retain(|_, s| *s == ReqState::Open);
        }
        open.insert(id.clone(), ReqState::Open);
    }
    let req = ServerRequest {
        id,
        method,
        params,
        replayed,
        shared: shared.clone(),
        done: false,
    };
    if let Err(mpsc::error::SendError(Incoming::ServerRequest(req))) =
        incoming.send(Incoming::ServerRequest(req))
    {
        // Nobody is listening: tell the gateway now rather than let it wait out its deadline.
        let _ = req.fail(code::METHOD_NOT_FOUND, "no handler for server request");
    }
}
