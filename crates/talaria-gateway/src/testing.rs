//! A scripted fake gateway that speaks the wire format. Handshake answers are the real frames captured
//! from Hermes v0.23.5 (redacted), so the fake drifts only when the fixture is recaptured.

use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::mpsc;

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use crate::{
    attach::AttachMode,
    connector::Connector,
    error::GatewayError,
    transport::{duplex, Transport},
};

const HANDSHAKE_FIXTURE: &str = include_str!("../tests/fixtures/handshake.v0.23.5.json");
const STEP: Duration = Duration::from_secs(5);

pub struct FakeGateway {
    tx: mpsc::UnboundedSender<String>,
    rx: mpsc::UnboundedReceiver<String>,
}

/// A client-side transport wired to a fresh fake gateway.
pub fn connect() -> (Transport, FakeGateway) {
    let (client, server) = duplex();
    (
        client,
        FakeGateway {
            tx: server.tx,
            rx: server.rx,
        },
    )
}

fn fixture_frame(i: usize) -> Value {
    let all: Vec<Value> = serde_json::from_str(HANDSHAKE_FIXTURE).unwrap();
    all[i]["frame"].clone()
}

impl FakeGateway {
    pub fn send(&self, frame: Value) {
        let _ = self.tx.send(frame.to_string());
    }

    /// The next frame the client sent. Panics if none arrives, so a missing send fails the test.
    pub async fn recv(&mut self) -> Value {
        let text = tokio::time::timeout(STEP, self.rx.recv())
            .await
            .expect("timed out waiting for a client frame")
            .expect("client closed the connection");
        serde_json::from_str(&text).unwrap()
    }

    /// `None` when the client closed its end.
    pub async fn recv_or_closed(&mut self) -> Option<Value> {
        let text = tokio::time::timeout(STEP, self.rx.recv())
            .await
            .expect("timed out")?;
        Some(serde_json::from_str(&text).unwrap())
    }

    /// Waits for a call to `method` and returns its `(id, params)`.
    pub async fn expect_call(&mut self, method: &str) -> (Value, Value) {
        let f = self.recv().await;
        assert_eq!(f["method"], method, "unexpected frame: {f}");
        (f["id"].clone(), f["params"].clone())
    }

    pub fn reply(&self, id: &Value, result: Value) {
        self.send(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }

    pub fn reply_error(&self, id: &Value, code: i64, message: &str) {
        self.send(
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
        );
    }

    pub fn event(&self, kind: &str, session_id: Option<&str>, seq: Option<i64>, payload: Value) {
        let mut params = json!({ "type": kind, "payload": payload });
        if let Some(s) = session_id {
            params["session_id"] = json!(s);
        }
        if let Some(n) = seq {
            params["seq"] = json!(n);
        }
        self.send(json!({ "jsonrpc": "2.0", "method": "event", "params": params }));
    }

    pub fn server_request(&self, id: &str, method: &str, params: Value) {
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
    }

    /// Plays `gateway.ready`, then answers `client.capabilities` and `runtime.describe` with the real
    /// v0.23.5 frames. `capabilities` replaces the runtime capability list when given.
    pub async fn serve_handshake(&mut self, capabilities: Option<&[&str]>) {
        self.send(fixture_frame(0));
        let (id, params) = self.expect_call("client.capabilities").await;
        assert_eq!(params["server_requests"], true);
        self.reply(&id, fixture_frame(2)["result"].clone());
        let (id, _) = self.expect_call("runtime.describe").await;
        let mut result = fixture_frame(4)["result"].clone();
        if let Some(caps) = capabilities {
            result["capabilities"] = json!(caps);
        }
        self.reply(&id, result);
    }
}

/// Hands out scripted gateways in order, one per connect, and records the attach mode each time.
#[derive(Clone, Default)]
pub struct ScriptedConnector {
    inner: Arc<Mutex<Script>>,
}

#[derive(Default)]
struct Script {
    queue: VecDeque<Result<Transport, GatewayError>>,
    modes: Vec<AttachMode>,
}

impl ScriptedConnector {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues the next connection and returns its server side.
    pub fn push_gateway(&self) -> FakeGateway {
        let (client, gw) = connect();
        self.inner.lock().unwrap().queue.push_back(Ok(client));
        gw
    }

    pub fn push_error(&self, e: GatewayError) {
        self.inner.lock().unwrap().queue.push_back(Err(e));
    }

    /// The attach modes requested so far, oldest first.
    pub fn modes(&self) -> Vec<AttachMode> {
        self.inner.lock().unwrap().modes.clone()
    }
}

impl Connector for ScriptedConnector {
    async fn connect(&self, mode: AttachMode) -> Result<Transport, GatewayError> {
        let mut s = self.inner.lock().unwrap();
        s.modes.push(mode);
        s.queue
            .pop_front()
            .unwrap_or_else(|| Err(GatewayError::Transport("no scripted gateway queued".into())))
    }
}

/// A `CanonicalSnapshot` result the typed client accepts.
pub fn snapshot(
    session_id: &str,
    last_sequence: i64,
    replay_epoch: &str,
    with_messages: bool,
) -> Value {
    let messages = if with_messages {
        json!([{ "role": "user", "text": "hello" }])
    } else {
        json!([])
    };
    json!({
        "session_id": session_id, "stored_session_id": session_id, "messages": messages,
        "messages_omitted": !with_messages, "message_count": if with_messages { 1 } else { 0 },
        "running": false, "authority_epoch": 1, "replay_epoch": replay_epoch,
        "last_sequence": last_sequence, "subscription_id": "sub-1", "revision": 1,
        "execution_generation": 1, "pending": [], "prompts": [],
        "info": { "desktop_protocol": "hermes-gateway-v1" },
    })
}

/// A `session.events.since` result.
pub fn replay(
    events: Vec<Value>,
    latest_seq: i64,
    replay_epoch: &str,
    truncated: bool,
    snapshot_required: bool,
) -> Value {
    json!({
        "events": events, "count": 0, "epoch": "proc", "latest_seq": latest_seq,
        "last_sequence": latest_seq, "replay_epoch": replay_epoch,
        "truncated": truncated, "snapshot_required": snapshot_required,
    })
}

/// One replayed event as `CanonicalReplayEvent` sends it.
pub fn replay_event(kind: &str, session_id: &str, seq: i64, epoch: &str, payload: Value) -> Value {
    json!({ "type": kind, "session_id": session_id, "payload": payload, "replay_epoch": epoch, "seq": seq })
}

/// An `AdmissionStatus` as `prompt.submit` answers it.
pub fn admission(session_id: &str, admission_id: &str, status: &str) -> Value {
    json!({
        "admission_id": admission_id,
        "ref": { "profile_id": "p", "session_id": session_id },
        "sequence": 1, "status": status, "outcome": null,
        "authority_epoch": 1, "execution_generation": 1,
    })
}
