//! One open session: its transcript, pending prompts, in-flight inputs and live status.

use serde_json::Value;
use talaria_gateway::{
    prompt::{PendingPrompt, PromptImage, PromptIntent},
    rpc::EventFrame,
    supervisor::SnapshotReason,
};
use talaria_protocol::types::CanonicalSnapshot;

use crate::{
    pictures::Picture,
    transcript::{str_field, Delivery, Row, Transcript, TurnEnd},
};

/// An image staged on the gateway for the next message. `path` is the gateway's own name for it,
/// which `prompt.submit` names; `source` is the file on this Mac it came from, drawn on its chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub path: String,
    pub mime: String,
    pub source: Option<std::path::PathBuf>,
}

/// What an input is waiting on. Only these need tracking: an input the gateway has started is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputStatus {
    Sending,
    /// The connection dropped while sending; retried with the same `input_id`.
    Retrying,
    /// Admitted behind a running turn.
    Queued {
        admission_id: String,
    },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingInput {
    pub input_id: String,
    pub text: String,
    pub queued: bool,
    pub display: Option<String>,
    pub images: Vec<PromptImage>,
    pub status: InputStatus,
}

/// How a submit attempt ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    Admitted {
        admission_id: String,
        status: String,
    },
    VoiceStopped,
    Refused(String),
    Uncertain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Working,
    NeedsInput,
    Error,
}

#[derive(Debug, Clone)]
pub struct SessionView {
    pub session_id: String,
    pub title: Option<String>,
    pub model: Option<String>,
    /// The provider serving `model`, and the reasoning effort pinned for this session (None: the profile's).
    pub provider: Option<String>,
    pub reasoning: Option<String>,
    /// The session's working directory, as the gateway reports it.
    pub cwd: Option<String>,
    /// Images staged on the gateway for the next message.
    pub attachments: Vec<Attachment>,
    /// The file each sent image came from, by its staged file name (Hermes's copies keep it), so a
    /// rebuilt transcript still draws it (`link_pictures`). This run only; Hermes's files are never read.
    pub sent_pictures: std::collections::HashMap<String, std::path::PathBuf>,
    /// Why the last attach failed, shown beside the chips until the next attempt.
    pub attach_error: Option<String>,
    pub status_text: Option<String>,
    pub running: bool,
    /// Hermes is shortening the conversation to fit (until the turn goes on).
    pub compacting: bool,
    pub revision: i64,
    pub execution_generation: i64,
    pub transcript: Transcript,
    pub prompts: Vec<PendingPrompt>,
    pub inputs: Vec<PendingInput>,
    /// Prompts with an answer in flight; a second click on the same card does nothing.
    pub answering: Vec<String>,
    /// Rows the user opened (tool detail, reasoning). Survives streaming; cleared with the session.
    pub expanded: std::collections::HashSet<crate::transcript::RowKey>,
    pub last_error: Option<String>,
    /// A snapshot arrived: this connection resumed the session, so it accepts input.
    pub resumed: bool,
    /// A model pick Hermes wants confirmed before it applies (cost, data policy, large context).
    pub model_confirm: Option<ModelConfirm>,
}

/// A model pick waiting on the user's yes or no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelConfirm {
    pub title: String,
    pub message: String,
    pub token: String,
    pub model: String,
    pub provider: String,
}

/// How a tool call is shown: its text form, else its arguments as JSON, else the preview.
fn tool_args_text(p: &Value) -> Option<String> {
    if let Some(t) = str_field(p, "args_text").filter(|t| !t.is_empty()) {
        return Some(t.to_owned());
    }
    if let Some(a) = p
        .get("args")
        .filter(|a| a.as_object().is_some_and(|o| !o.is_empty()))
    {
        return serde_json::to_string_pretty(a).ok();
    }
    str_field(p, "preview")
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

fn tool_result(p: &Value) -> crate::transcript::ToolResult {
    let raw = p.get("result");
    let output = str_field(p, "result_text")
        .map(str::to_owned)
        .or_else(|| match raw {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Null) | None => None,
            // A result that is only an error message reads as that message, not as JSON.
            Some(Value::Object(o))
                if o.len() == 1 && o.get("error").is_some_and(Value::is_string) =>
            {
                o.get("error").and_then(Value::as_str).map(str::to_owned)
            }
            Some(v) => serde_json::to_string_pretty(v).ok(),
        })
        .or_else(|| str_field(p, "summary").map(str::to_owned));
    // The gateway says so itself (`is_error`, seen on real `tool.complete` frames); older frames
    // without it fall back to reading the result.
    let failed = match p.get("is_error").and_then(Value::as_bool) {
        Some(flag) => flag,
        None => {
            raw.is_some_and(|v| match v {
                Value::String(s) => crate::transcript::looks_failed(s),
                other => crate::transcript::json_failed(other),
            }) || output
                .as_deref()
                .is_some_and(crate::transcript::looks_failed)
        }
    };
    crate::transcript::ToolResult {
        output,
        duration_s: p.get("duration_s").and_then(Value::as_f64),
        failed,
    }
}

fn s(v: &Value, k: &str) -> Option<String> {
    str_field(v, k).map(str::to_owned)
}

impl SessionView {
    pub fn new(session_id: &str) -> Self {
        Self {
            resumed: false,
            model_confirm: None,
            session_id: session_id.to_owned(),
            title: None,
            model: None,
            provider: None,
            reasoning: None,
            cwd: None,
            attachments: Vec::new(),
            sent_pictures: Default::default(),
            attach_error: None,
            status_text: None,
            running: false,
            compacting: false,
            revision: 0,
            execution_generation: 0,
            transcript: Transcript::new(),
            prompts: Vec::new(),
            inputs: Vec::new(),
            answering: Vec::new(),
            expanded: Default::default(),
            last_error: None,
        }
    }

    pub fn toggle_expanded(&mut self, key: crate::transcript::RowKey) {
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
        }
    }

    pub fn activity(&self) -> Activity {
        if !self.prompts.is_empty() {
            Activity::NeedsInput
        } else if self.running {
            Activity::Working
        } else if self.transcript.last_end == Some(TurnEnd::Failed) {
            Activity::Error
        } else {
            Activity::Idle
        }
    }

    // ----- user input -------------------------------------------------------------------------------

    /// Records a message the user is sending and returns the intent to submit. The intent keeps its
    /// `input_id` through every retry.
    pub fn submit(&mut self, text: &str, queued: bool) -> PromptIntent {
        self.submit_shown(text, None, queued)
    }

    /// Like `submit`, but the transcript shows `display` instead of `text` (a skill's invocation, not
    /// its model-facing body).
    pub fn submit_shown(
        &mut self,
        text: &str,
        display: Option<String>,
        queued: bool,
    ) -> PromptIntent {
        let mut intent = PromptIntent::new(&self.session_id, text);
        intent.queued = queued;
        intent.display = display;
        // Staged images go with this message (`prompt.submit` names them), so the chips are spent.
        for a in self.attachments.drain(..) {
            if let Some(src) = a.source {
                self.sent_pictures
                    .insert(crate::pictures::staged_name(&a.path).to_owned(), src);
            }
            intent.images.push(PromptImage {
                path: a.path,
                mime: a.mime,
            });
        }
        self.adopt_intent(&intent, InputStatus::Sending, Delivery::Sending);
        self.attach_error = None;
        intent
    }

    pub fn attached(&mut self, a: Attachment) {
        self.attach_error = None;
        if !self.attachments.iter().any(|b| b.path == a.path) {
            self.attachments.push(a);
        }
    }

    /// What a sent message's images draw as: the dropped file when known, else the staged name.
    fn pictures_of(&self, images: &[PromptImage]) -> Vec<Picture> {
        images
            .iter()
            .map(|i| {
                match self
                    .sent_pictures
                    .get(crate::pictures::staged_name(&i.path))
                {
                    Some(src) => Picture::File(src.clone()),
                    None => Picture::Staged(i.path.clone()),
                }
            })
            .collect()
    }

    /// Stored messages name their images by staged path; draw the ones sent from here from their file.
    pub fn link_pictures(&mut self) {
        if self.sent_pictures.is_empty() {
            return;
        }
        for r in &mut self.transcript.rows {
            if let Row::User { pictures, .. } = r {
                for p in pictures.iter_mut() {
                    if let Picture::Staged(path) = p {
                        if let Some(src) =
                            self.sent_pictures.get(crate::pictures::staged_name(path))
                        {
                            *p = Picture::File(src.clone());
                        }
                    }
                }
            }
        }
    }

    pub fn detached(&mut self, path: &str) {
        self.attachments.retain(|a| a.path != path);
    }

    /// Adopts an intent restored after a restart. It is retried, not re-created.
    pub fn restore_intent(&mut self, intent: &PromptIntent) {
        if !self.inputs.iter().any(|i| i.input_id == intent.input_id) {
            self.adopt_intent(intent, InputStatus::Retrying, Delivery::Retrying);
        }
    }

    fn adopt_intent(&mut self, intent: &PromptIntent, status: InputStatus, delivery: Delivery) {
        let pictures = self.pictures_of(&intent.images);
        self.transcript.push_user_with(
            intent.display.as_deref().unwrap_or(&intent.text),
            pictures,
            delivery,
            Some(intent.input_id.clone()),
        );
        self.inputs.push(PendingInput {
            input_id: intent.input_id.clone(),
            text: intent.text.clone(),
            queued: intent.queued,
            display: intent.display.clone(),
            images: intent.images.clone(),
            status,
        });
    }

    pub fn intent_for(&self, input_id: &str) -> Option<PromptIntent> {
        self.inputs
            .iter()
            .find(|i| i.input_id == input_id)
            .map(|i| PromptIntent {
                session_id: self.session_id.clone(),
                input_id: i.input_id.clone(),
                text: i.text.clone(),
                queued: i.queued,
                display: i.display.clone(),
                images: i.images.clone(),
            })
    }

    /// The admission of an input waiting behind a running turn, which is what a steer names.
    pub fn queued_admission(&self, input_id: &str) -> Option<&str> {
        self.inputs
            .iter()
            .find(|i| i.input_id == input_id)
            .and_then(|i| match &i.status {
                InputStatus::Queued { admission_id } => Some(admission_id.as_str()),
                _ => None,
            })
    }

    pub fn input_settled(&mut self, input_id: &str, settled: Settled) {
        let Some(pos) = self.inputs.iter().position(|i| i.input_id == input_id) else {
            return;
        };
        match settled {
            Settled::Admitted {
                admission_id,
                status,
            } => match status.as_str() {
                "queued" => {
                    self.inputs[pos].status = InputStatus::Queued { admission_id };
                    self.transcript.set_delivery(input_id, Delivery::Queued);
                }
                // The user row is durable once a turn starts, so there is nothing left to track.
                "started" | "terminal" => {
                    self.inputs.remove(pos);
                    self.transcript.set_delivery(input_id, Delivery::Persisted);
                }
                // The gateway cannot say yet: keep the intent so it is asked again.
                _ => {
                    self.inputs[pos].status = InputStatus::Retrying;
                    self.transcript.set_delivery(input_id, Delivery::Retrying);
                }
            },
            Settled::VoiceStopped => {
                self.inputs.remove(pos);
                self.transcript.remove_user(input_id);
            }
            Settled::Refused(message) => {
                self.inputs[pos].status = InputStatus::Failed(message.clone());
                self.transcript
                    .set_delivery(input_id, Delivery::Failed(message));
            }
            Settled::Uncertain => {
                self.inputs[pos].status = InputStatus::Retrying;
                self.transcript.set_delivery(input_id, Delivery::Retrying);
            }
        }
    }

    /// Drops a failed or abandoned input and its row.
    pub fn discard_input(&mut self, input_id: &str) {
        self.inputs.retain(|i| i.input_id != input_id);
        self.transcript.remove_user(input_id);
    }

    /// Failed inputs go back to sending; the same `input_id` is reused.
    pub fn retry_failed(&mut self, input_id: &str) -> Option<PromptIntent> {
        let i = self.inputs.iter_mut().find(|i| i.input_id == input_id)?;
        if !matches!(i.status, InputStatus::Failed(_)) {
            return None;
        }
        i.status = InputStatus::Sending;
        self.transcript.set_delivery(input_id, Delivery::Sending);
        self.intent_for(input_id)
    }

    /// Intents still to be (re)sent: sending, retrying. Persisted so a force-quit cannot lose or duplicate one.
    pub fn unsettled_intents(&self) -> Vec<PromptIntent> {
        self.inputs
            .iter()
            .filter(|i| matches!(i.status, InputStatus::Sending | InputStatus::Retrying))
            .filter_map(|i| self.intent_for(&i.input_id))
            .collect()
    }

    // ----- prompts ----------------------------------------------------------------------------------

    pub fn prompt_answered(&mut self, prompt_id: &str) {
        self.prompts.retain(|p| p.prompt.prompt_id != prompt_id);
        self.answering.retain(|id| id != prompt_id);
    }

    /// Marks an answer in flight. False when the prompt is gone, was already being answered, or the
    /// caller's generation is not the one the prompt carries (a stale card).
    pub fn begin_answer(&mut self, prompt: &talaria_gateway::prompt::PromptRef) -> bool {
        let live = self.prompts.iter().any(|p| &p.prompt == prompt);
        if !live || self.answering.contains(&prompt.prompt_id) {
            return false;
        }
        self.answering.push(prompt.prompt_id.clone());
        true
    }

    /// The answer failed to reach the gateway: the card is answerable again.
    pub fn answer_failed(&mut self, prompt_id: &str) {
        self.answering.retain(|id| id != prompt_id);
    }

    // ----- snapshots --------------------------------------------------------------------------------

    pub fn apply_snapshot(&mut self, snap: &CanonicalSnapshot, reason: Option<SnapshotReason>) {
        self.resumed = true;
        self.revision = snap.revision;
        self.execution_generation = snap.execution_generation;
        self.running = snap.running;
        self.prompts = snap
            .prompts
            .iter()
            .map(|p| PendingPrompt::from_snapshot(&self.session_id, p))
            .collect();
        if let Ok(info) = serde_json::to_value(&snap.info) {
            self.title = s(&info, "title").or_else(|| self.title.take());
            self.model = s(&info, "model").or_else(|| self.model.take());
            self.cwd = s(&info, "cwd").or_else(|| self.cwd.take());
            self.provider = s(&info, "provider").or_else(|| self.provider.take());
            // A snapshot is the whole truth about the pin: absent means the profile's level.
            // The real gateway reports "" for the profile's level, not null.
            self.reasoning = s(&info, "reasoning_effort").filter(|e| !e.is_empty());
        }

        // Pending admissions include the one whose turn is running (`started`): its message is in
        // `messages` already. Only `queued` ones are still waiting.
        let waiting = |p: &&talaria_protocol::types::CanonicalPendingAdmission| {
            p.status == talaria_protocol::types::CanonicalPendingAdmissionStatus::Queued
        };
        let queued_ids: Vec<&str> = snap
            .pending
            .iter()
            .filter(waiting)
            .map(|p| p.input_id.as_str())
            .collect();
        let with_messages =
            snap.messages_omitted != Some(true) && reason != Some(SnapshotReason::Reattached);
        // Queued inputs the gateway no longer lists have started (or were cancelled).
        let before = self.inputs.len();
        self.inputs.retain(|i| {
            !matches!(i.status, InputStatus::Queued { .. })
                || queued_ids.contains(&i.input_id.as_str())
        });
        let dropped_queued = self.inputs.len() != before;

        if with_messages {
            // Hermes's display rows when it sent them (tool rows named, with their arguments).
            self.transcript = match snap.display_messages.as_deref() {
                Some(display) => Transcript::from_display(display, &snap.messages),
                None => Transcript::from_messages(&snap.messages),
            };
            for i in &self.inputs {
                let delivery = match &i.status {
                    InputStatus::Sending => Delivery::Sending,
                    InputStatus::Retrying => Delivery::Retrying,
                    InputStatus::Queued { .. } => Delivery::Queued,
                    InputStatus::Failed(m) => Delivery::Failed(m.clone()),
                };
                let pictures = self.pictures_of(&i.images);
                self.transcript.push_user_with(
                    i.display.as_deref().unwrap_or(&i.text),
                    pictures,
                    delivery,
                    Some(i.input_id.clone()),
                );
            }
            self.link_pictures();
            // Queued inputs from other clients appear too.
            for p in snap.pending.iter().filter(waiting) {
                if !self.inputs.iter().any(|i| i.input_id == p.input_id) {
                    self.transcript
                        .push_user(&p.text, Delivery::Queued, Some(p.input_id.clone()));
                    self.inputs.push(PendingInput {
                        input_id: p.input_id.clone(),
                        text: p.text.clone(),
                        queued: true,
                        display: None,
                        images: Vec::new(),
                        status: InputStatus::Queued {
                            admission_id: p.admission_id.clone(),
                        },
                    });
                }
            }
        } else if dropped_queued {
            // Their rows keep their text; they are no longer queued.
            let live: Vec<&str> = self.inputs.iter().map(|i| i.input_id.as_str()).collect();
            for r in &mut self.transcript.rows {
                if let Row::User {
                    delivery: d @ Delivery::Queued,
                    input_id: Some(id),
                    ..
                } = r
                {
                    if !live.contains(&id.as_str()) {
                        *d = Delivery::Persisted;
                    }
                }
            }
        }
    }

    // ----- events -----------------------------------------------------------------------------------

    pub fn apply_event(&mut self, e: &EventFrame) {
        if let Some(g) = e.execution_generation {
            // The owner stamps every event; interrupt must name the generation that is running now.
            self.execution_generation = self.execution_generation.max(g);
        }
        let p = &e.payload;
        if matches!(
            e.kind.as_str(),
            "message.start"
                | "message.delta"
                | "message.complete"
                | "reasoning.delta"
                | "tool.start"
        ) {
            self.compacting = false;
        }
        match e.kind.as_str() {
            "message.start" => {
                self.running = true;
                self.status_text = None;
                self.last_error = None;
                self.transcript.message_start(str_field(p, "turn_id"));
            }
            "message.delta" => {
                if let Some(text) = str_field(p, "text") {
                    let stamp = match (
                        str_field(p, "turn_id"),
                        p.get("segment").and_then(Value::as_i64),
                    ) {
                        (Some(t), Some(seg)) => {
                            Some((t, seg, p.get("offset").and_then(Value::as_i64)))
                        }
                        _ => None,
                    };
                    self.transcript.message_delta(text, stamp);
                }
            }
            "message.interim" => {
                let stamp = match (
                    str_field(p, "turn_id"),
                    p.get("segment").and_then(Value::as_i64),
                ) {
                    (Some(t), Some(seg)) => Some((t, seg)),
                    _ => None,
                };
                let streamed = p
                    .get("already_streamed")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                self.transcript.message_interim(
                    str_field(p, "text").unwrap_or(""),
                    streamed,
                    stamp,
                );
            }
            // A gateway notice (credits, a slow start, a model switch): shown in the conversation.
            "plugin.card" => {
                if let Some(card) = talaria_gateway::plugin::card_from_event(p) {
                    self.transcript.push_card(card);
                }
            }
            "notification.show" => {
                if let Some(t) = str_field(p, "text").filter(|t| !t.trim().is_empty()) {
                    let body = match str_field(p, "detail").filter(|d| !d.trim().is_empty()) {
                        Some(d) => format!("{t}\n{d}"),
                        None => t.to_owned(),
                    };
                    self.transcript.push_notice(&body);
                }
            }
            "reasoning.delta" | "thinking.delta" => {
                self.transcript
                    .reasoning_delta(str_field(p, "text").unwrap_or(""));
            }
            "reasoning.available" => self
                .transcript
                .reasoning_available(str_field(p, "text").unwrap_or("")),
            "tool.start" => {
                if let Some(id) = str_field(p, "tool_id") {
                    self.transcript.tool_start(
                        id,
                        str_field(p, "name").unwrap_or("tool"),
                        str_field(p, "context"),
                    );
                    self.transcript.tool_set_args(id, tool_args_text(p));
                }
            }
            "tool.progress" => {
                if let Some(id) = str_field(p, "tool_id") {
                    self.transcript
                        .tool_progress(id, p.get("percent").and_then(Value::as_i64));
                }
            }
            "tool.generating" => {
                self.status_text = Some(format!(
                    "Preparing {}",
                    str_field(p, "name").unwrap_or("a tool")
                ));
            }
            "tool.complete" => {
                if let Some(id) = str_field(p, "tool_id") {
                    let summary = str_field(p, "summary").or_else(|| str_field(p, "result_text"));
                    self.transcript.tool_complete(
                        id,
                        str_field(p, "name").unwrap_or("tool"),
                        summary,
                        str_field(p, "inline_diff"),
                    );
                    self.transcript.tool_set_result(id, tool_result(p));
                }
            }
            "status.update" => {
                self.compacting = str_field(p, "kind") == Some("compacting");
                self.status_text = s(p, "text");
            }
            "session.info" => {
                if let Some(t) = s(p, "title") {
                    self.title = Some(t);
                }
                if let Some(m) = s(p, "model") {
                    self.model = Some(m);
                }
                if let Some(c) = s(p, "cwd") {
                    self.cwd = Some(c);
                }
                if let Some(r) = p.get("running").and_then(Value::as_bool) {
                    self.running = r;
                }
            }
            "session.title" => {
                if let Some(t) = s(p, "title") {
                    self.title = Some(t);
                }
            }
            "message.complete" => self.message_complete(p),
            "approval.request" | "clarify.request" => {
                if let Some(prompt) = PendingPrompt::from_event(e) {
                    if !self
                        .prompts
                        .iter()
                        .any(|x| x.prompt.prompt_id == prompt.prompt.prompt_id)
                    {
                        self.prompts.push(prompt);
                    }
                }
            }
            "approval.settled" | "clarify.settled" => {
                if let Some(id) = talaria_gateway::prompt::settled_prompt_id(e) {
                    self.prompt_answered(id);
                }
            }
            "error" => {
                let m = str_field(p, "message").unwrap_or("The gateway reported an error");
                self.last_error = Some(m.to_owned());
                self.transcript.error(m);
            }
            _ => {}
        }
    }

    fn message_complete(&mut self, p: &Value) {
        let end = match str_field(p, "status") {
            Some("error") => TurnEnd::Failed,
            Some("interrupted") => TurnEnd::Interrupted,
            _ => TurnEnd::Complete,
        };
        self.running = false;
        self.status_text = None;
        self.transcript
            .message_complete(str_field(p, "text"), end, str_field(p, "reasoning"));
        if end == TurnEnd::Failed {
            let m = str_field(p, "error")
                .or_else(|| str_field(p, "failure_reason"))
                .unwrap_or("The turn failed");
            self.last_error = Some(m.to_owned());
            self.transcript.error(m);
        }
        // The turn that just finished names the input it answered.
        if let Some(sub) = p
            .get("persisted_turn")
            .and_then(|t| t.get("submission_id"))
            .and_then(Value::as_str)
        {
            if self.inputs.iter().any(|i| i.input_id == sub) {
                self.inputs.retain(|i| i.input_id != sub);
                self.transcript.set_delivery(sub, Delivery::Persisted);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use talaria_gateway::testing::snapshot as snapshot_json;

    use super::*;
    use crate::transcript::ToolState;

    fn ev(kind: &str, payload: Value) -> EventFrame {
        EventFrame {
            kind: kind.into(),
            payload,
            session_id: Some("s1".into()),
            seq: None,
            replay_epoch: None,
            authority_epoch: None,
            execution_generation: Some(1),
            admission_id: None,
        }
    }

    fn snap(with_messages: bool) -> CanonicalSnapshot {
        serde_json::from_value(snapshot_json("s1", 10, "e1", with_messages)).unwrap()
    }

    fn snap_with(patch: impl FnOnce(&mut Value)) -> CanonicalSnapshot {
        let mut v = snapshot_json("s1", 10, "e1", true);
        patch(&mut v);
        serde_json::from_value(v).unwrap()
    }

    fn delivery_of(v: &SessionView, input_id: &str) -> Option<Delivery> {
        v.transcript.rows.iter().find_map(|r| match r {
            Row::User {
                input_id: Some(id),
                delivery,
                ..
            } if id == input_id => Some(delivery.clone()),
            _ => None,
        })
    }

    #[test]
    fn live_events_after_a_running_snapshot_draw_and_finish_once() {
        let snap = snap_with(|v| {
            v["running"] = json!(true);
            v["messages"] = json!([{ "role": "user", "text": "go" }]);
        });
        let mut v = SessionView::new("s1");
        v.apply_snapshot(&snap, None);
        v.apply_event(&ev("reasoning.delta", json!({ "text": "pondering" })));
        assert!(v
            .transcript
            .rows
            .iter()
            .any(|r| matches!(r, Row::Reasoning { open: true, .. })));
        v.apply_event(&ev(
            "tool.start",
            json!({ "tool_id": "t1", "name": "terminal" }),
        ));
        v.apply_event(&ev(
            "tool.complete",
            json!({ "tool_id": "t1", "name": "terminal" }),
        ));
        v.apply_event(&ev("message.delta", json!({ "text": "All done" })));
        v.apply_event(&ev("message.complete", json!({ "text": "All done" })));
        let replies = v
            .transcript
            .rows
            .iter()
            .filter(|r| matches!(r, Row::Assistant { text, .. } if text == "All done"))
            .count();
        assert_eq!(replies, 1, "{:?}", v.transcript.rows);
        assert!(v
            .transcript
            .rows
            .iter()
            .any(|r| matches!(r, Row::Tool { name, .. } if name == "terminal")));
    }

    #[test]
    fn a_snapshot_draws_hermess_display_rows_when_it_sent_them() {
        let snap = snap_with(|v| {
            v["messages"] = json!([{ "role": "tool", "tool_call_id": "tc", "content": "{\"output\": \"raw\"}" }]);
            v["display_messages"] =
                json!([{ "role": "tool", "tool_call_id": "tc", "name": "terminal" }]);
        });
        let mut v = SessionView::new("s1");
        v.apply_snapshot(&snap, None);
        let [Row::Tool { name, output, .. }] = &v.transcript.rows[..] else {
            panic!()
        };
        assert_eq!(name, "terminal");
        assert!(
            output.as_deref().is_some_and(|o| o.contains("raw")),
            "the result comes from the raw row with the same call id"
        );
    }

    #[test]
    fn a_started_submit_is_durable_and_leaves_nothing_to_track() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("hello", false);
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Sending));
        assert_eq!(v.unsettled_intents(), std::slice::from_ref(&intent));
        v.input_settled(
            &intent.input_id,
            Settled::Admitted {
                admission_id: "a1".into(),
                status: "started".into(),
            },
        );
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Persisted));
        assert!(v.inputs.is_empty() && v.unsettled_intents().is_empty());
    }

    #[test]
    fn a_queued_submit_waits_then_becomes_persisted_when_the_gateway_stops_listing_it() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("later", true);
        v.input_settled(
            &intent.input_id,
            Settled::Admitted {
                admission_id: "a2".into(),
                status: "queued".into(),
            },
        );
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Queued));
        assert_eq!(v.queued_admission(&intent.input_id), Some("a2"));
        assert_eq!(v.queued_admission("nope"), None);
        // After a reconnect the gateway no longer lists it: it started.
        v.apply_snapshot(&snap(false), Some(SnapshotReason::Reattached));
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Persisted));
        assert!(v.inputs.is_empty());
        assert_eq!(v.queued_admission(&intent.input_id), None);
    }

    #[test]
    fn the_gateways_is_error_flag_decides_when_present() {
        // A real frame: the output mentions an error but the tool succeeded.
        let ok = json!({"is_error": false, "result": "{\"error\": \"x\"}", "duration_s": 0.1});
        assert!(!tool_result(&ok).failed);
        let bad = json!({"is_error": true, "result": "all fine", "duration_s": 0.1});
        assert!(tool_result(&bad).failed);
        let old = json!({"result": {"error": "boom"}});
        assert!(
            tool_result(&old).failed,
            "frames without the flag still use the heuristic"
        );
    }

    #[test]
    fn attachments_are_listed_once_removed_and_spent_by_the_next_submit() {
        let mut v = SessionView::new("s1");
        v.attached(staged("a"));
        v.attached(staged("a"));
        v.attached(staged("b"));
        assert_eq!(v.attachments.len(), 2);
        v.detached("/g/a.png");
        assert_eq!(v.attachments.len(), 1);
        v.attach_error = Some("too big".into());
        v.submit("look", false);
        assert!(v.attachments.is_empty() && v.attach_error.is_none());
    }

    fn staged(n: &str) -> Attachment {
        Attachment {
            name: format!("{n}.png"),
            path: format!("/g/{n}.png"),
            mime: "image/png".into(),
            source: Some(format!("/Users/u/Desktop/{n}.png").into()),
        }
    }

    #[test]
    fn staged_images_go_with_the_message_its_retry_and_its_stored_row() {
        let mut v = SessionView::new("s1");
        v.attached(staged("a"));
        let intent = v.submit("what is this?", false);
        assert_eq!(
            intent.images,
            vec![PromptImage {
                path: "/g/a.png".into(),
                mime: "image/png".into()
            }]
        );
        assert_eq!(
            v.intent_for(&intent.input_id).unwrap().images,
            intent.images
        );
        let shown = |v: &SessionView| {
            v.transcript.rows.iter().find_map(|r| match r {
                Row::User { pictures, .. } => Some(pictures.clone()),
                _ => None,
            })
        };
        let file = vec![Picture::File("/Users/u/Desktop/a.png".into())];
        assert_eq!(shown(&v), Some(file.clone()));
        // Read back from Hermes, the stored row names the staged path; it draws the dropped file.
        v.inputs.clear();
        let snap = snap_with(|s| {
            s["messages"] = json!([{ "role": "user", "text": "what is this?\n@image:/g/a.png" }]);
        });
        v.apply_snapshot(&snap, None);
        assert_eq!(shown(&v), Some(file));
    }

    #[test]
    fn a_refusal_marks_the_row_failed_and_a_retry_reuses_the_input_id() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("x", false);
        v.input_settled(&intent.input_id, Settled::Refused("session busy".into()));
        assert_eq!(
            delivery_of(&v, &intent.input_id),
            Some(Delivery::Failed("session busy".into()))
        );
        assert!(
            v.unsettled_intents().is_empty(),
            "a failed input is not retried on its own"
        );
        let again = v.retry_failed(&intent.input_id).unwrap();
        assert_eq!(again.input_id, intent.input_id);
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Sending));
    }

    #[test]
    fn an_uncertain_submit_is_retried_and_a_restored_intent_is_not_duplicated() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("x", false);
        v.input_settled(&intent.input_id, Settled::Uncertain);
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Retrying));
        assert_eq!(v.unsettled_intents().len(), 1);
        // The same intent restored again (restart bookkeeping) adds no second row.
        v.restore_intent(&intent);
        assert_eq!(v.inputs.len(), 1);
        assert_eq!(v.transcript.rows.len(), 1);

        let mut fresh = SessionView::new("s1");
        fresh.restore_intent(&intent);
        assert_eq!(fresh.unsettled_intents(), [intent]);
    }

    #[test]
    fn a_voice_stop_removes_the_row() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("stop", false);
        v.input_settled(&intent.input_id, Settled::VoiceStopped);
        assert!(v.transcript.rows.is_empty() && v.inputs.is_empty());
    }

    #[test]
    fn a_full_snapshot_replaces_history_but_keeps_unsent_messages() {
        let mut v = SessionView::new("s1");
        v.transcript
            .push_user("old local junk", Delivery::Persisted, None);
        let unsent = v.submit("not yet sent", false);
        v.apply_snapshot(&snap(true), Some(SnapshotReason::Gap));
        let texts: Vec<String> = v
            .transcript
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::User { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            texts,
            ["hello", "not yet sent"],
            "history replaced; the unsent message survives"
        );
        assert_eq!(delivery_of(&v, &unsent.input_id), Some(Delivery::Sending));
        assert_eq!((v.revision, v.execution_generation), (1, 1));
    }

    #[test]
    fn queued_inputs_from_other_clients_appear_from_the_snapshot() {
        let mut v = SessionView::new("s1");
        let s = snap_with(|j| {
            j["pending"] = json!([{
                "admission_id": "a9", "ref": { "profile_id": "p", "session_id": "s1" }, "sequence": 3,
                "status": "queued", "outcome": null, "authority_epoch": 1, "execution_generation": 1,
                "input_id": "other-in", "text": "from my phone"
            }]);
        });
        v.apply_snapshot(&s, Some(SnapshotReason::Gap));
        assert_eq!(delivery_of(&v, "other-in"), Some(Delivery::Queued));
    }

    #[test]
    fn a_pending_admission_whose_turn_has_started_is_not_queued() {
        // A real gateway lists the running turn's admission as pending with status "started"; its
        // message is already in the history, so it must not come back as a second, queued copy.
        let mut v = SessionView::new("s1");
        let mine = v.submit("mine", false);
        v.input_settled(
            &mine.input_id,
            Settled::Admitted {
                admission_id: "a1".into(),
                status: "queued".into(),
            },
        );
        let id = mine.input_id.clone();
        let s = snap_with(|j| {
            j["pending"] = json!([
                { "admission_id": "a1", "ref": { "profile_id": "p", "session_id": "s1" }, "sequence": 3,
                  "status": "started", "outcome": null, "authority_epoch": 1, "execution_generation": 1,
                  "input_id": id, "text": "mine" },
                { "admission_id": "a8", "ref": { "profile_id": "p", "session_id": "s1" }, "sequence": 4,
                  "status": "started", "outcome": null, "authority_epoch": 1, "execution_generation": 1,
                  "input_id": "theirs", "text": "running elsewhere" }
            ]);
        });
        v.apply_snapshot(&s, Some(SnapshotReason::Gap));
        assert!(v.inputs.is_empty(), "nothing left waiting: {:?}", v.inputs);
        assert_eq!(
            delivery_of(&v, &mine.input_id),
            None,
            "no extra copy of the message"
        );
        assert_eq!(delivery_of(&v, "theirs"), None);
    }

    #[test]
    fn a_skill_is_shown_by_its_invocation_while_its_body_is_what_is_sent() {
        let mut v = SessionView::new("s1");
        let intent = v.submit_shown(
            "SKILL BODY: do the thing",
            Some("/work fix it".into()),
            false,
        );
        assert_eq!(intent.text, "SKILL BODY: do the thing");
        let shown: Vec<_> = v
            .transcript
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::User { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(shown, ["/work fix it"], "scaffolding is never shown");
        // A retry rebuilds the intent with the same body and the same display.
        let again = v.intent_for(&intent.input_id).unwrap();
        assert_eq!(
            (again.text.as_str(), again.display.as_deref()),
            ("SKILL BODY: do the thing", Some("/work fix it"))
        );
        // And it survives being saved and restored after a restart.
        let rec: crate::store::IntentRecord = (&again).into();
        let back: PromptIntent = rec.into();
        assert_eq!(back.display.as_deref(), Some("/work fix it"));
    }

    #[test]
    fn a_gateway_notice_appears_in_the_conversation() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev(
            "notification.show",
            json!({ "text": "Low credits", "level": "warn", "kind": "agent", "detail": "Top up soon." }),
        ));
        v.apply_event(&ev(
            "notification.show",
            json!({ "text": " ", "level": "info", "kind": "ttl" }),
        ));
        let notices: Vec<_> = v
            .transcript
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::Notice { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(notices, ["Low credits\nTop up soon."]);
    }

    #[test]
    fn the_snapshot_says_which_provider_model_and_reasoning_the_session_has() {
        let mut v = SessionView::new("s1");
        let pinned = snap_with(|j| {
            j["info"]["model"] = json!("m2");
            j["info"]["provider"] = json!("anthropic");
            j["info"]["reasoning_effort"] = json!("high");
        });
        v.apply_snapshot(&pinned, None);
        assert_eq!(
            (
                v.model.as_deref(),
                v.provider.as_deref(),
                v.reasoning.as_deref()
            ),
            (Some("m2"), Some("anthropic"), Some("high"))
        );
        // Un-pinning is a snapshot that no longer carries the effort: it must not linger.
        let unpinned = snap_with(|j| {
            j["info"]["model"] = json!("m2");
            j["info"]["reasoning_effort"] = Value::Null;
        });
        v.apply_snapshot(&unpinned, None);
        assert_eq!(v.reasoning, None);
        // A real gateway sends an empty string for "the profile's level".
        v.apply_snapshot(&pinned, None);
        let empty = snap_with(|j| j["info"]["reasoning_effort"] = json!(""));
        v.apply_snapshot(&empty, None);
        assert_eq!(v.reasoning, None);
        assert_eq!(
            v.provider.as_deref(),
            Some("anthropic"),
            "provider is kept when not restated"
        );
    }

    #[test]
    fn prompts_come_from_events_snapshots_and_settle() {
        let mut v = SessionView::new("s1");
        let req = ev(
            "approval.request",
            json!({ "prompt_id": "p1", "command": "rm x", "choices": ["once", "deny"] }),
        );
        v.apply_event(&req);
        v.apply_event(&req); // a replayed duplicate
        assert_eq!(v.prompts.len(), 1);
        assert_eq!(v.activity(), Activity::NeedsInput);
        v.apply_event(&ev("approval.settled", json!({ "prompt_id": "p1" })));
        assert!(v.prompts.is_empty());

        // A snapshot is authoritative for what is still pending.
        v.apply_event(&req);
        v.apply_snapshot(&snap(false), Some(SnapshotReason::Reattached));
        assert!(
            v.prompts.is_empty(),
            "the gateway lists none pending, so the card goes"
        );
        let s = snap_with(|j| {
            j["prompts"] = json!([{ "kind": "clarify", "prompt_id": "c1", "execution_generation": 5,
                "choices": [], "question": "which one?" }]);
        });
        v.apply_snapshot(&s, Some(SnapshotReason::Gap));
        assert_eq!(v.prompts[0].prompt.execution_generation, 5);
    }

    #[test]
    fn a_streamed_turn_builds_rows_and_drives_activity() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("run the tests", false);
        v.input_settled(
            &intent.input_id,
            Settled::Admitted {
                admission_id: "a".into(),
                status: "started".into(),
            },
        );
        assert_eq!(v.activity(), Activity::Idle);

        v.apply_event(&ev("message.start", json!({ "turn_id": "t1" })));
        assert_eq!(v.activity(), Activity::Working);
        v.apply_event(&ev("reasoning.delta", json!({ "text": "plan" })));
        v.apply_event(&ev(
            "message.delta",
            json!({ "text": "Running", "turn_id": "t1", "segment": 0, "offset": 0 }),
        ));
        v.apply_event(&ev(
            "message.interim",
            json!({ "text": "Running", "already_streamed": true, "turn_id": "t1", "segment": 0 }),
        ));
        v.apply_event(&ev(
            "tool.start",
            json!({ "tool_id": "tc", "name": "shell", "context": "cargo test" }),
        ));
        v.apply_event(&ev(
            "tool.progress",
            json!({ "tool_id": "tc", "name": "shell", "progress": 0.5, "percent": 50 }),
        ));
        v.apply_event(&ev(
            "tool.complete",
            json!({ "tool_id": "tc", "name": "shell", "summary": "56 passed" }),
        ));
        v.apply_event(&ev(
            "message.delta",
            json!({ "text": "All green.", "turn_id": "t1", "segment": 1, "offset": 0 }),
        ));
        v.apply_event(&ev(
            "message.complete",
            json!({ "status": "complete", "text": "All green." }),
        ));

        assert_eq!(v.activity(), Activity::Idle);
        let kinds: Vec<&str> = v
            .transcript
            .rows
            .iter()
            .map(|r| match r {
                Row::User { .. } => "user",
                Row::Reasoning { .. } => "reasoning",
                Row::Assistant { .. } => "assistant",
                Row::Tool { .. } => "tool",
                _ => "other",
            })
            .collect();
        assert_eq!(
            kinds,
            ["user", "reasoning", "assistant", "tool", "assistant"]
        );
        assert!(
            matches!(&v.transcript.rows[3], Row::Tool { state: ToolState::Done, summary: Some(s), .. } if s == "56 passed")
        );
    }

    #[test]
    fn a_completed_turn_names_the_input_it_answered() {
        let mut v = SessionView::new("s1");
        let intent = v.submit("queued one", true);
        v.input_settled(
            &intent.input_id,
            Settled::Admitted {
                admission_id: "a".into(),
                status: "queued".into(),
            },
        );
        v.apply_event(&ev("message.start", json!({ "turn_id": "t2" })));
        assert_eq!(
            delivery_of(&v, &intent.input_id),
            Some(Delivery::Queued),
            "an unrelated start proves nothing"
        );
        v.apply_event(&ev(
            "message.complete",
            json!({ "status": "complete", "persisted_turn": { "submission_id": intent.input_id, "row_ids": [1], "complete": true } }),
        ));
        assert_eq!(delivery_of(&v, &intent.input_id), Some(Delivery::Persisted));
        assert!(v.inputs.is_empty());
    }

    #[test]
    fn failures_surface_as_error_activity_until_the_next_turn() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev("message.start", json!({ "turn_id": "t1" })));
        v.apply_event(&ev(
            "message.complete",
            json!({ "status": "error", "error": "provider timeout" }),
        ));
        assert_eq!(v.activity(), Activity::Error);
        assert_eq!(v.last_error.as_deref(), Some("provider timeout"));
        v.apply_event(&ev("message.start", json!({ "turn_id": "t2" })));
        assert_eq!(v.activity(), Activity::Working);
        assert_eq!(v.last_error, None);
    }

    #[test]
    fn a_prompt_can_only_be_answered_once_and_a_stale_card_is_refused() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev(
            "approval.request",
            json!({ "prompt_id": "p1", "command": "ls" }),
        ));
        let live = v.prompts[0].prompt.clone();
        let mut stale = live.clone();
        stale.execution_generation += 1;
        assert!(
            !v.begin_answer(&stale),
            "a card for another generation is refused"
        );
        assert!(v.begin_answer(&live));
        assert!(!v.begin_answer(&live), "a second click does nothing");
        v.answer_failed("p1");
        assert!(v.begin_answer(&live), "a failed answer can be retried");
        v.apply_event(&ev("approval.settled", json!({ "prompt_id": "p1" })));
        assert!(v.prompts.is_empty() && v.answering.is_empty());
    }

    #[test]
    fn event_generations_only_move_forward() {
        let mut v = SessionView::new("s1");
        let mut e = ev("status.update", json!({ "kind": "x", "text": "a" }));
        e.execution_generation = Some(4);
        v.apply_event(&e);
        e.execution_generation = Some(2);
        v.apply_event(&e);
        assert_eq!(v.execution_generation, 4);
    }

    #[test]
    fn a_tool_event_pair_keeps_args_output_duration_and_marks_failure() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev(
            "tool.start",
            json!({ "tool_id": "t", "name": "read_file", "args": { "path": "a.rs" } }),
        ));
        v.apply_event(&ev(
            "tool.complete",
            json!({ "tool_id": "t", "name": "read_file", "duration_s": 0.4, "result": { "error": "not found" } }),
        ));
        let Row::Tool {
            args,
            output,
            duration_s,
            failed,
            ..
        } = &v.transcript.rows[0]
        else {
            panic!()
        };
        assert!(args.as_deref().unwrap().contains("a.rs"));
        assert!(output.as_deref().unwrap().contains("not found"));
        assert_eq!(*duration_s, Some(0.4));
        assert!(failed);
    }

    #[test]
    fn expanding_a_row_toggles_and_survives_more_events() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev("reasoning.delta", json!({ "text": "hmm" })));
        let key = v.transcript.rows[0].key();
        v.toggle_expanded(key);
        v.apply_event(&ev("reasoning.delta", json!({ "text": " more" })));
        assert!(v.expanded.contains(&key));
        v.toggle_expanded(key);
        assert!(!v.expanded.contains(&key));
    }

    #[test]
    fn live_info_updates_title_model_and_running() {
        let mut v = SessionView::new("s1");
        v.apply_event(&ev(
            "session.info",
            json!({ "title": "Refactor", "model": "m1", "running": true }),
        ));
        assert_eq!(
            (v.title.as_deref(), v.model.as_deref(), v.running),
            (Some("Refactor"), Some("m1"), true)
        );
    }
}

/// Files dropped on the message box: images to attach, the text naming the other files (each path
/// in backticks when it holds whitespace, joined by spaces), and how many were left out (a name
/// with control characters). Paths are message input: never logged.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct ComposerDrop {
    pub images: Vec<String>,
    pub text: String,
    pub skipped: usize,
}

impl std::fmt::Debug for ComposerDrop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComposerDrop")
            .field("images", &self.images.len())
            .field("text", &format_args!("<{} bytes>", self.text.len()))
            .field("skipped", &self.skipped)
            .finish()
    }
}

/// Whether `path` names an image the gateway can take as an attachment.
pub fn is_image_path(path: &str) -> bool {
    let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    matches!(
        ext.as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp")
    )
}

/// Sorts dropped files for the message box (`ComposerDrop`).
pub fn composer_drop<P: AsRef<std::path::Path>>(paths: &[P]) -> ComposerDrop {
    let mut out = ComposerDrop::default();
    let mut named = Vec::new();
    for p in paths {
        let s = p.as_ref().to_string_lossy().into_owned();
        if s.is_empty() || s.chars().any(char::is_control) {
            out.skipped += 1;
        } else if is_image_path(&s) {
            out.images.push(s);
        } else if s.chars().any(char::is_whitespace) || s.contains('`') {
            named.push(format!("`{}`", s.replace('`', "")));
        } else {
            named.push(s);
        }
    }
    out.text = named.join(" ");
    out
}

#[cfg(test)]
mod drop_tests {
    use super::*;

    #[test]
    fn images_attach_and_other_files_are_named() {
        let d = composer_drop(&[
            "/Users/test/shot.PNG",
            "/Users/test/My Files/notes.md",
            "/tmp/main.rs",
            "/tmp/bad\nname.txt",
        ]);
        assert_eq!(d.images, ["/Users/test/shot.PNG"]);
        assert_eq!(d.text, "`/Users/test/My Files/notes.md` /tmp/main.rs");
        assert_eq!(d.skipped, 1);
        assert!(!format!("{d:?}").contains("notes"));
        assert!(!is_image_path("/tmp/png"));
    }
}
