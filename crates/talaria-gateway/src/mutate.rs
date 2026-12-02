//! Session metadata edits through `session.mutate`: rename, archive, pin, delete.
//!
//! Every edit carries the revision the caller last saw. A stale one is refused with the fresh revision
//! attached; the caller re-snapshots and decides, nothing here retries a conflict on its own. An ambiguous
//! failure is retried with the same `request_id`, which the gateway answers as a replay.

use std::time::Duration;

use serde_json::{json, Value};
use talaria_protocol::{
    methods::{Method, SessionMutate},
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
    /// Switch the session's model. `provider` and `reasoning` ride along when picked with it.
    Model {
        model: String,
        provider: Option<String>,
        reasoning: Option<String>,
    },
    /// The session's reasoning effort; `None` returns it to the profile's.
    Reasoning(Option<String>),
}

/// Reasoning levels the gateway accepts (`none` turns it off).
pub const REASONING_LEVELS: &[&str] = &[
    "none", "minimal", "low", "medium", "high", "xhigh", "max", "ultra",
];

impl Mutation {
    /// Whether the gateway fences this edit on the execution generation as well as the revision.
    pub fn needs_generation(&self) -> bool {
        matches!(
            self,
            Mutation::Delete | Mutation::Model { .. } | Mutation::Reasoning(_)
        )
    }

    fn wire(&self) -> (&'static str, Value) {
        match self {
            Mutation::Rename(t) => ("rename", json!({ "title": t })),
            Mutation::Archive(a) => ("archive", json!({ "archived": a })),
            Mutation::Pin(p) => ("sidebar", json!({ "pinned": p })),
            Mutation::MarkUnread(u) => ("sidebar", json!({ "unread": u })),
            Mutation::Delete => ("delete", json!({})),
            Mutation::Model {
                model,
                provider,
                reasoning,
            } => {
                let mut p = json!({ "model": model });
                if let Some(x) = provider {
                    p["provider"] = json!(x);
                }
                if let Some(x) = reasoning {
                    p["reasoning"] = json!(x);
                }
                ("model", p)
            }
            Mutation::Reasoning(e) => ("reasoning", json!({ "effort": e })),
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
    /// The session is mid-turn: the pick is kept and takes effect at the next turn boundary.
    Deferred(SessionMutateResult),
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
    expected_generation: Option<i64>,
) -> MutateOutcome {
    let (operation, payload) = intent.mutation.wire();
    let params = SessionMutateParams {
        session_id: intent.session_id.clone(),
        request_id: intent.request_id.clone(),
        expected_revision,
        operation: operation.to_owned(),
        payload: payload.as_object().cloned().unwrap_or_default(),
        expected_generation: expected_generation.filter(|_| intent.mutation.needs_generation()),
    };
    let Some(rpc) = sup.rpc() else {
        return MutateOutcome::Uncertain(GatewayError::Closed);
    };
    // Raw, because the receipt's `status` ("deferred") is not in the generated result type.
    let raw = match serde_json::to_value(&params) {
        Ok(v) => v,
        Err(e) => {
            return MutateOutcome::Uncertain(GatewayError::Malformed {
                method: "session.mutate".into(),
                detail: e.to_string(),
            })
        }
    };
    let result = rpc.call_raw(SessionMutate::NAME, raw, MUTATE_TIMEOUT).await;
    match result.and_then(|v| {
        let deferred = v.get("status").and_then(Value::as_str) == Some("deferred");
        serde_json::from_value::<SessionMutateResult>(v)
            .map(|r| (r, deferred))
            .map_err(|e| GatewayError::Malformed {
                method: "session.mutate".into(),
                detail: e.to_string(),
            })
    }) {
        Ok((r, true)) => MutateOutcome::Deferred(r),
        Ok((r, false)) => MutateOutcome::Applied(r),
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
