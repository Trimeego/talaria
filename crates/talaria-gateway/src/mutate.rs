//! Session metadata edits through `session.mutate`: rename, archive, pin, delete.
//!
//! Every edit carries the revision the caller last saw. A stale one is refused with the fresh revision
//! attached; the caller re-snapshots and decides, nothing here retries a conflict on its own. An ambiguous
//! failure is retried with the same `request_id`, which the gateway answers as a replay.

use std::time::Duration;

use serde_json::{json, Value};
use talaria_protocol::{
    methods::SessionMutate,
    types::{SessionMutateParams, SessionMutateResult},
};

use crate::{
    error::{GatewayError, RpcError},
    supervisor::Supervisor,
};

const MUTATE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq)]
pub enum Mutation {
    Rename(String),
    Archive(bool),
    Pin(bool),
    MarkUnread(bool),
    Delete,
}

impl Mutation {
    fn wire(&self) -> (&'static str, Value) {
        match self {
            Mutation::Rename(t) => ("rename", json!({ "title": t })),
            Mutation::Archive(a) => ("archive", json!({ "archived": a })),
            Mutation::Pin(p) => ("sidebar", json!({ "pinned": p })),
            Mutation::MarkUnread(u) => ("sidebar", json!({ "unread": u })),
            Mutation::Delete => ("delete", json!({})),
        }
    }
}

/// One edit the user made. Keep it until it settles; a retry reuses `request_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct MutationIntent {
    pub session_id: String,
    pub request_id: String,
    pub mutation: Mutation,
}

impl MutationIntent {
    pub fn new(session_id: impl Into<String>, mutation: Mutation) -> Self {
        Self {
            session_id: session_id.into(),
            request_id: uuid::Uuid::new_v4().to_string(),
            mutation,
        }
    }
}

#[derive(Debug)]
pub enum MutateOutcome {
    Applied(SessionMutateResult),
    /// The revision was stale. Re-snapshot, then build a new intent from what you see.
    Conflict {
        fresh_revision: Option<i64>,
        fresh_generation: Option<i64>,
    },
    /// The gateway refused for another reason (busy, invalid, permission).
    Refused(RpcError),
    /// Connection lost or timed out. Retry the same intent.
    Uncertain(GatewayError),
}

pub async fn mutate(
    sup: &Supervisor,
    intent: &MutationIntent,
    expected_revision: i64,
) -> MutateOutcome {
    let (operation, payload) = intent.mutation.wire();
    let params = SessionMutateParams {
        session_id: intent.session_id.clone(),
        request_id: intent.request_id.clone(),
        expected_revision,
        operation: operation.to_owned(),
        payload: payload.as_object().cloned().unwrap_or_default(),
        expected_generation: None,
    };
    let Some(rpc) = sup.rpc() else {
        return MutateOutcome::Uncertain(GatewayError::Closed);
    };
    match rpc
        .call_with_timeout::<SessionMutate>(&params, MUTATE_TIMEOUT)
        .await
    {
        Ok(r) => MutateOutcome::Applied(r),
        Err(GatewayError::Rpc(e))
            if matches!(e.reason(), Some("revision_conflict" | "stale_generation")) =>
        {
            let n = |k: &str| {
                e.data
                    .as_ref()
                    .and_then(|d| d.get(k))
                    .and_then(Value::as_i64)
            };
            MutateOutcome::Conflict {
                fresh_revision: n("revision"),
                fresh_generation: n("execution_generation"),
            }
        }
        Err(GatewayError::Rpc(e)) => MutateOutcome::Refused(e),
        Err(other) => MutateOutcome::Uncertain(other),
    }
}
