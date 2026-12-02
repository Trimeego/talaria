//! Handshake: dial, wait for `gateway.ready`, announce server-request support, describe the runtime,
//! and gate on required capabilities.

use std::{collections::VecDeque, time::Duration};

use talaria_protocol::{
    methods::{ClientCapabilities, RuntimeDescribe},
    types::{
        ClientCapabilitiesParams, ClientCapabilitiesResult, GatewayReadyPayload,
        RuntimeDescribeParams, RuntimeDescribeResult,
    },
};
use tokio::sync::mpsc;

use crate::{
    error::GatewayError,
    rpc::{EventFrame, Incoming, Rpc},
    transport::Transport,
};

/// Capabilities M1 cannot work without: receipts for uncertain submits, and replay after a drop.
pub const REQUIRED_CAPABILITIES: &[&str] = &["durable-admission-v1", "event-replay-v1"];

pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);
pub const HEARTBEAT_DEADLINE: Duration = Duration::from_secs(45);

/// A handshaken connection.
pub struct Connected {
    pub rpc: Rpc,
    pub ready: GatewayReadyPayload,
    pub client_capabilities: ClientCapabilitiesResult,
    pub runtime: RuntimeDescribeResult,
    incoming: mpsc::UnboundedReceiver<Incoming>,
    early: VecDeque<Incoming>,
}

impl Connected {
    /// The next event or server request. Frames that arrived before `gateway.ready` come first.
    pub async fn next(&mut self) -> Option<Incoming> {
        if let Some(i) = self.early.pop_front() {
            return Some(i);
        }
        self.incoming.recv().await
    }

    pub fn has_capability(&self, cap: &str) -> bool {
        self.runtime.capabilities.iter().any(|c| c == cap)
    }
}

pub async fn establish(
    transport: Transport,
    step_timeout: Duration,
) -> Result<Connected, GatewayError> {
    establish_for(transport, step_timeout, None).await
}

/// [`establish`] for a connection that serves one named profile.
pub async fn establish_for(
    transport: Transport,
    step_timeout: Duration,
    profile: Option<String>,
) -> Result<Connected, GatewayError> {
    let (rpc, mut incoming) = Rpc::start_for(transport, profile);
    let mut early = VecDeque::new();

    let ready = loop {
        match tokio::time::timeout(step_timeout, incoming.recv()).await {
            Err(_) => {
                return Err(GatewayError::Handshake(
                    "timed out waiting for gateway.ready".into(),
                ))
            }
            Ok(None) | Ok(Some(Incoming::Closed)) => {
                return Err(GatewayError::Handshake(
                    "connection closed before gateway.ready".into(),
                ))
            }
            Ok(Some(Incoming::Event(EventFrame { kind, payload, .. })))
                if kind == "gateway.ready" =>
            {
                break serde_json::from_value::<GatewayReadyPayload>(payload).map_err(|e| {
                    GatewayError::Handshake(format!("unreadable gateway.ready: {e}"))
                })?;
            }
            Ok(Some(other)) => early.push_back(other),
        }
    };

    // Without this the gateway fails server requests fast and approvals never reach us.
    let client_capabilities = rpc
        .call_with_timeout::<ClientCapabilities>(
            &ClientCapabilitiesParams {
                server_requests: true,
                ..Default::default()
            },
            step_timeout,
        )
        .await?;
    rpc.set_declines_not_shown(client_capabilities.declines_not_shown);

    let runtime = rpc
        .call_with_timeout::<RuntimeDescribe>(
            &RuntimeDescribeParams(Default::default()),
            step_timeout,
        )
        .await?;
    let missing: Vec<String> = REQUIRED_CAPABILITIES
        .iter()
        .filter(|c| !runtime.capabilities.iter().any(|have| have == *c))
        .map(|c| (*c).to_owned())
        .collect();
    if !missing.is_empty() {
        rpc.close();
        return Err(GatewayError::MissingCapabilities { missing });
    }

    if ready.heartbeat == Some(true) {
        rpc.spawn_heartbeat(HEARTBEAT_INTERVAL, HEARTBEAT_DEADLINE);
    }

    Ok(Connected {
        rpc,
        ready,
        client_capabilities,
        runtime,
        incoming,
        early,
    })
}
