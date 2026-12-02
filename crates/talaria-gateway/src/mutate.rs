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
        /// The token from a `confirmation_required` answer: the user saw the warning and said yes.
        confirm: Option<String>,
    },
    /// The session's reasoning effort; `None` returns it to the profile's.
    Reasoning(Option<String>),
    /// A new independent session copying this one's transcript through `through_message_id` (all of
    /// it when None).
    Branch {
        title: Option<String>,
        through_message_id: Option<i64>,
    },
    /// Take the transcript back from this user message (its row id) onward.
    Rewind {
        target_message_id: i64,
    },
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
            Mutation::Delete
                | Mutation::Model { .. }
                | Mutation::Reasoning(_)
                | Mutation::Branch { .. }
                | Mutation::Rewind { .. }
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
                confirm,
            } => {
                let mut p = json!({ "model": model });
                if let Some(x) = provider {
                    p["provider"] = json!(x);
                }
                if let Some(x) = reasoning {
                    p["reasoning"] = json!(x);
                }
                if let Some(x) = confirm {
                    p["confirm"] = json!(x);
                }
                ("model", p)
            }
            Mutation::Reasoning(e) => ("reasoning", json!({ "effort": e })),
            Mutation::Branch {
                title,
                through_message_id,
            } => {
                let mut p = json!({});
                if let Some(t) = title {
                    p["title"] = json!(t);
                }
                if let Some(id) = through_message_id {
                    p["through_message_id"] = json!(id);
                }
                ("branch", p)
            }
            Mutation::Rewind { target_message_id } => {
                ("rewind", json!({ "target_message_id": target_message_id }))
            }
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
    /// The receipt, and the raw result: some operations answer with more than the receipt
    /// (`branched_session_id`, a rewind's `target_message`).
    Applied(SessionMutateResult, Value),
    /// The session is mid-turn: the pick is kept and takes effect at the next turn boundary.
    Deferred(SessionMutateResult),
    /// Hermes's selection guard (cost, data policy, a large context to re-read) flagged the model.
    /// Nothing was written; re-send the same pick with `token` as its `confirm` to go ahead.
    ConfirmRequired(Confirmation),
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

/// A guarded model pick's warning, as `session.mutate` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    pub token: String,
    /// One warning's own title, else a general one.
    pub title: String,
    pub message: String,
    pub target_model: Option<String>,
}

/// The confirmation a `session.mutate` answer asks for, if it is one.
pub fn confirmation(raw: &Value) -> Option<Confirmation> {
    if raw.get("status")?.as_str()? != "confirmation_required" {
        return None;
    }
    let s = |k: &str| raw.get(k).and_then(Value::as_str).map(str::to_owned);
    let warnings = raw.get("warnings").and_then(Value::as_array);
    let title = match warnings.map(Vec::as_slice) {
        Some([one]) => one.get("title").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    }
    .unwrap_or_else(|| "Model selection warning".to_owned());
    Some(Confirmation {
        token: s("confirm")?,
        title,
        message: s("confirm_message").unwrap_or_default(),
        target_model: s("target_model"),
    })
}

/// The session a branch created, from the branch receipt.
pub fn branched_session_id(raw: &Value) -> Option<&str> {
    raw.get("branched_session_id")?.as_str()
}

/// The text of the message a rewind took back, so the user can edit and resend it.
pub fn rewound_text(raw: &Value) -> Option<String> {
    let c = raw.get("target_message")?.get("content")?;
    match c {
        Value::String(s) => Some(s.clone()),
        // Structured content: the text parts, in order.
        Value::Array(parts) => {
            let t: Vec<&str> = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect();
            (!t.is_empty()).then(|| t.join("\n"))
        }
        _ => None,
    }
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
    // Checked before the receipt is decoded: a refusal carries no receipt fields.
    if let Some(c) = result.as_ref().ok().and_then(confirmation) {
        return MutateOutcome::ConfirmRequired(c);
    }
    match result.and_then(|v| {
        let deferred = v.get("status").and_then(Value::as_str) == Some("deferred");
        serde_json::from_value::<SessionMutateResult>(v.clone())
            .map(|r| (r, deferred, v))
            .map_err(|e| GatewayError::Malformed {
                method: "session.mutate".into(),
                detail: e.to_string(),
            })
    }) {
        Ok((r, true, _)) => MutateOutcome::Deferred(r),
        Ok((r, false, raw)) => MutateOutcome::Applied(r, raw),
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn real_receipts_name_the_branch_and_the_rewound_text() {
        let b: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/live/mutate_branch_receipt.json"
        ))
        .unwrap();
        assert!(branched_session_id(&b).is_some_and(|id| id.starts_with("local-")));
        let r: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/live/mutate_rewind_receipt.json"
        ))
        .unwrap();
        assert_eq!(rewound_text(&r).as_deref(), Some("please clean up"));
    }

    #[test]
    fn a_guarded_model_pick_reads_as_a_confirmation() {
        // The shape Hermes's session_mutation_model._selection_guard_refusal answers with.
        let raw = json!({ "status": "confirmation_required", "confirm_required": true, "confirm": "tok-1",
            "target_model": "big/model", "target_provider": "openrouter",
            "confirm_message": "This session holds ~150,000 tokens of context.",
            "warnings": [{ "kind": "context_cache", "title": "Large Context Switch Warning", "message": "..." }] });
        let c = confirmation(&raw).unwrap();
        assert_eq!(c.token, "tok-1");
        assert_eq!(c.title, "Large Context Switch Warning");
        assert_eq!(c.target_model.as_deref(), Some("big/model"));
        let mut two = raw.clone();
        two["warnings"] = json!([{ "title": "a" }, { "title": "b" }]);
        assert_eq!(confirmation(&two).unwrap().title, "Model selection warning");
        assert_eq!(confirmation(&json!({ "status": "deferred" })), None);
        let (_, p) = Mutation::Model {
            model: "m".into(),
            provider: None,
            reasoning: None,
            confirm: Some("tok-1".into()),
        }
        .wire();
        assert_eq!(p, json!({ "model": "m", "confirm": "tok-1" }));
    }

    #[test]
    fn structured_rewound_content_joins_its_text_parts() {
        let raw = json!({ "target_message": { "content": [
            { "type": "text", "text": "look at" }, { "type": "image" }, { "type": "text", "text": "this" }
        ] } });
        assert_eq!(rewound_text(&raw).as_deref(), Some("look at\nthis"));
        assert_eq!(rewound_text(&json!({})), None);
    }

    #[test]
    fn branch_and_rewind_use_the_canonical_payloads_and_need_the_generation() {
        let (op, p) = Mutation::Branch {
            title: None,
            through_message_id: Some(21),
        }
        .wire();
        assert_eq!((op, p), ("branch", json!({ "through_message_id": 21 })));
        let (op, p) = Mutation::Rewind {
            target_message_id: 21,
        }
        .wire();
        assert_eq!((op, p), ("rewind", json!({ "target_message_id": 21 })));
        assert!(Mutation::Rewind {
            target_message_id: 1
        }
        .needs_generation());
        assert!(!Mutation::Rename("x".into()).needs_generation());
    }
}
