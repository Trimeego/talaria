//! Prompt submission and answers to approval and clarify prompts.
//!
//! See docs/decisions/0003: a submit is retried with the same `input_id`, and answers always name the
//! exact prompt and execution generation.

use std::time::{Duration, Instant};

use serde_json::{json, Value};
use talaria_protocol::{
    methods::{ApprovalRespond, ClarifyRespond, PromptReceipt, PromptSubmit},
    types::{
        AdmissionStatus, CanonicalApprovalParams, CanonicalPendingPrompt,
        CanonicalPendingPromptKind, CanonicalSubmitParams, CanonicalSubmitResult,
        ClarifyRespondParams, PromptReceiptParams, PromptReceiptResult, PromptResponseResult,
    },
};

use crate::{
    error::{GatewayError, RpcError},
    rpc::EventFrame,
    supervisor::Supervisor,
};

const SUBMIT_TIMEOUT: Duration = Duration::from_secs(30);
const RETRY_PAUSE: Duration = Duration::from_millis(100);

/// An image staged by `image.attach_bytes`: the gateway's own path for it and its type. The canonical
/// gateway stages bytes only; a picture goes with a turn only when `prompt.submit` names it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PromptImage {
    pub path: String,
    pub mime: String,
}

/// One thing the user asked to send. Create it once; every retry reuses it unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptIntent {
    pub session_id: String,
    pub input_id: String,
    pub text: String,
    /// Queue behind the running turn instead of interrupting it.
    pub queued: bool,
    /// What to show in the transcript when `text` is model-facing scaffolding (a skill's body).
    pub display: Option<String>,
    /// Images that go with the message (`prompt.submit`'s `attachments`).
    pub images: Vec<PromptImage>,
}

impl PromptIntent {
    pub fn new(session_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            input_id: uuid::Uuid::new_v4().to_string(),
            text: text.into(),
            queued: false,
            display: None,
            images: Vec::new(),
        }
    }

    fn params(&self) -> Result<CanonicalSubmitParams, GatewayError> {
        let mut v =
            json!({ "session_id": self.session_id, "text": self.text, "input_id": self.input_id });
        if self.queued {
            v["queued"] = json!(true);
        }
        if !self.images.is_empty() {
            v["attachments"] = json!(self.images);
        }
        serde_json::from_value(v).map_err(|e| GatewayError::Malformed {
            method: "prompt.submit".into(),
            detail: e.to_string(),
        })
    }
}

#[derive(Debug)]
pub enum SubmitOutcome {
    /// The gateway admitted the turn. `status` may be `queued`, `started`, `unknown` or `terminal`.
    Admitted(Box<AdmissionStatus>),
    /// The text was a voice-chat stop phrase and ended the voice chat instead of starting a turn.
    VoiceStopped,
    /// The gateway answered with an error: definitely not admitted.
    Refused(RpcError),
    /// The connection dropped or timed out: the turn may or may not have been admitted. Retry the same intent.
    Uncertain(GatewayError),
}

/// One attempt.
pub async fn submit(sup: &Supervisor, intent: &PromptIntent) -> SubmitOutcome {
    let params = match intent.params() {
        Ok(p) => p,
        Err(e) => return SubmitOutcome::Uncertain(e),
    };
    let Some(rpc) = sup.rpc() else {
        return SubmitOutcome::Uncertain(GatewayError::Closed);
    };
    match rpc
        .call_with_timeout::<PromptSubmit>(&params, SUBMIT_TIMEOUT)
        .await
    {
        Ok(CanonicalSubmitResult::AdmissionStatus(s)) => SubmitOutcome::Admitted(Box::new(s)),
        Ok(CanonicalSubmitResult::CanonicalVoiceStopped(_)) => SubmitOutcome::VoiceStopped,
        Err(GatewayError::Rpc(e)) => SubmitOutcome::Refused(e),
        Err(other) => SubmitOutcome::Uncertain(other),
    }
}

/// Retries an uncertain submit, with the same `input_id`, until it settles or `max_wait` passes.
pub async fn submit_until_settled(
    sup: &Supervisor,
    intent: &PromptIntent,
    max_wait: Duration,
) -> SubmitOutcome {
    let deadline = Instant::now() + max_wait;
    loop {
        let outcome = submit(sup, intent).await;
        let retryable = match &outcome {
            SubmitOutcome::Uncertain(_) => true,
            // Not yet re-resumed on a fresh connection.
            SubmitOutcome::Refused(e) => e.reason() == Some("permission_denied"),
            _ => false,
        };
        if !retryable || Instant::now() >= deadline {
            return outcome;
        }
        tokio::time::sleep(RETRY_PAUSE).await;
    }
}

pub async fn receipt(
    sup: &Supervisor,
    session_id: &str,
    admission_id: &str,
) -> Result<PromptReceiptResult, GatewayError> {
    sup.call::<PromptReceipt>(&PromptReceiptParams {
        session_id: session_id.to_owned(),
        admission_id: admission_id.to_owned(),
        include_result: None,
    })
    .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Approval,
    Clarify,
}

/// Names exactly one prompt at one execution generation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PromptRef {
    pub session_id: String,
    pub prompt_id: String,
    pub execution_generation: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingPrompt {
    pub prompt: PromptRef,
    pub kind: PromptKind,
    pub choices: Vec<String>,
    pub command: Option<String>,
    pub description: Option<String>,
    pub question: Option<String>,
    pub multi_select: bool,
}

fn str_of(p: &Value, k: &str) -> Option<String> {
    p.get(k).and_then(Value::as_str).map(str::to_owned)
}

impl PendingPrompt {
    /// From an `approval.request` or `clarify.request` event.
    pub fn from_event(e: &EventFrame) -> Option<Self> {
        let kind = match e.kind.as_str() {
            "approval.request" => PromptKind::Approval,
            "clarify.request" => PromptKind::Clarify,
            _ => return None,
        };
        let p = &e.payload;
        Some(Self {
            prompt: PromptRef {
                session_id: e.session_id.clone()?,
                prompt_id: str_of(p, "prompt_id")?,
                execution_generation: p
                    .get("execution_generation")
                    .and_then(Value::as_i64)
                    .or(e.execution_generation)?,
            },
            kind,
            choices: p
                .get("choices")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|c| c.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            command: str_of(p, "command"),
            description: str_of(p, "description"),
            question: str_of(p, "question"),
            multi_select: p
                .get("multi_select")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
    }

    /// From a pending prompt in a `session.resume` snapshot.
    pub fn from_snapshot(session_id: &str, p: &CanonicalPendingPrompt) -> Self {
        Self {
            prompt: PromptRef {
                session_id: session_id.to_owned(),
                prompt_id: p.prompt_id.clone(),
                execution_generation: p.execution_generation,
            },
            kind: match p.kind {
                CanonicalPendingPromptKind::Approval => PromptKind::Approval,
                CanonicalPendingPromptKind::Clarify => PromptKind::Clarify,
            },
            choices: p.choices.clone(),
            command: p.command.clone(),
            description: p.description.clone(),
            question: p.question.clone(),
            multi_select: p.multi_select.unwrap_or(false),
        }
    }
}

/// The prompt an `approval.settled` or `clarify.settled` event retires: another viewer answered it,
/// or it timed out. The UI drops its card.
pub fn settled_prompt_id(e: &EventFrame) -> Option<&str> {
    matches!(e.kind.as_str(), "approval.settled" | "clarify.settled")
        .then(|| e.payload.get("prompt_id").and_then(Value::as_str))
        .flatten()
}

pub async fn respond_approval(
    sup: &Supervisor,
    prompt: &PromptRef,
    choice: &str,
) -> Result<PromptResponseResult, GatewayError> {
    sup.call::<ApprovalRespond>(&CanonicalApprovalParams {
        session_id: prompt.session_id.clone(),
        prompt_id: prompt.prompt_id.clone(),
        execution_generation: prompt.execution_generation,
        choice: choice.to_owned(),
        profile: None,
    })
    .await
}

pub async fn respond_clarify(
    sup: &Supervisor,
    prompt: &PromptRef,
    answer: &str,
) -> Result<PromptResponseResult, GatewayError> {
    sup.call::<ClarifyRespond>(&ClarifyRespondParams {
        session_id: prompt.session_id.clone(),
        prompt_id: prompt.prompt_id.clone(),
        execution_generation: prompt.execution_generation,
        answer: answer.to_owned(),
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_images_are_named_in_the_submit() {
        let mut i = PromptIntent::new("s1", "look");
        let bare = serde_json::to_value(i.params().unwrap()).unwrap();
        assert!(bare.get("attachments").is_none());
        i.images.push(PromptImage {
            path: "/h/cache/images/upload.png".into(),
            mime: "image/png".into(),
        });
        let v = serde_json::to_value(i.params().unwrap()).unwrap();
        assert_eq!(
            v["attachments"],
            json!([{ "path": "/h/cache/images/upload.png", "mime": "image/png" }])
        );
    }
}
