//! A session transcript assembled from snapshots and streamed events.
//!
//! Streamed text is idempotent: a delta stamped with `turn_id`, `segment` and `offset` (UTF-16 code units of
//! that segment already sent) is applied at most once, so a frame delivered twice, by a replay under new
//! sequence numbers for instance, never paints beside itself.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use talaria_protocol::types::TranscriptMessage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RowKey(pub u64);

/// Where a user's message stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// Typed here, not yet acknowledged.
    Sending,
    /// The connection dropped mid-send; the same intent is being retried.
    Retrying,
    /// Admitted behind a running turn.
    Queued,
    /// Durable on the gateway.
    Persisted,
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolState {
    Running,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    User {
        key: RowKey,
        text: String,
        delivery: Delivery,
        input_id: Option<String>,
        /// The gateway's row id, once the message is stored. Branch and rewind name a message by it.
        message_id: Option<i64>,
        /// Images sent with it (`pictures`), drawn under its text.
        pictures: Vec<crate::pictures::Picture>,
    },
    /// Model reasoning; shown collapsed.
    Reasoning {
        key: RowKey,
        text: String,
        open: bool,
    },
    Assistant {
        key: RowKey,
        text: String,
        open: bool,
    },
    Tool {
        key: RowKey,
        tool_id: String,
        name: String,
        context: Option<String>,
        state: ToolState,
        percent: Option<i64>,
        summary: Option<String>,
        diff: Option<String>,
        /// What the tool was called with, as the gateway showed it.
        args: Option<String>,
        /// What it returned (capped); the one-line `summary` is separate.
        output: Option<String>,
        duration_s: Option<f64>,
        failed: bool,
        /// When Talaria saw it start (live only), for the running timer; None for stored rows.
        started: Option<std::time::Instant>,
    },
    Notice {
        key: RowKey,
        text: String,
    },
    /// A card a plugin posted into the conversation (no model turn). Its text is the plugin's own.
    Card {
        key: RowKey,
        plugin_id: String,
        card_id: String,
        text: String,
    },
    Error {
        key: RowKey,
        message: String,
    },
}

impl Row {
    pub fn key(&self) -> RowKey {
        match self {
            Row::User { key, .. }
            | Row::Reasoning { key, .. }
            | Row::Assistant { key, .. }
            | Row::Tool { key, .. }
            | Row::Notice { key, .. }
            | Row::Card { key, .. }
            | Row::Error { key, .. } => *key,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEnd {
    Complete,
    Interrupted,
    Failed,
}

/// How far a turn's reply has been applied.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SegmentCursor {
    turn_id: String,
    segment: i64,
    /// UTF-16 code units of `segment` already applied.
    end: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Transcript {
    pub rows: Vec<Row>,
    next_key: u64,
    cursor: Option<SegmentCursor>,
    /// The `turn_id` of the newest `message.start`.
    pub turn_id: Option<String>,
    /// How the latest turn ended, until the next one starts.
    pub last_end: Option<TurnEnd>,
}

/// What a tool handed back.
#[derive(Debug, Clone, Default)]
pub struct ToolResult {
    pub output: Option<String>,
    pub duration_s: Option<f64>,
    pub failed: bool,
}

const OUTPUT_CAP: usize = 20_000;

/// The line a display-only marker row shows, for the kinds Hermes's clients know; None leaves the row
/// to be shown as what it is.
fn marker_text(kind: &str, meta: &serde_json::Value) -> Option<String> {
    let display = meta
        .get("display_text")
        .and_then(serde_json::Value::as_str)
        .filter(|t| !t.trim().is_empty())
        .map(str::to_owned);
    Some(match kind {
        "model_switch" => "Model changed.".to_owned(),
        "personality_switch" => "Personality changed.".to_owned(),
        "auto_continue" => "Resumed an interrupted turn.".to_owned(),
        "async_delegation_complete" | "process_complete" => {
            display.unwrap_or_else(|| "Background work finished.".to_owned())
        }
        _ => return None,
    })
}

/// Keeps a row from growing without bound; says how much was left out.
pub fn cap_output(s: &str) -> String {
    if s.chars().count() <= OUTPUT_CAP {
        return s.to_owned();
    }
    let kept: String = s.chars().take(OUTPUT_CAP).collect();
    let more = s.chars().count() - OUTPUT_CAP;
    format!("{kept}\n… {more} more characters not shown")
}

/// Whether tool output reports an error. The gateway has no failure flag on `tool.complete`, so this
/// reads the common shapes: a JSON object with a non-empty `error`, or `success: false`.
pub fn looks_failed(output: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(output.trim()) else {
        return false;
    };
    json_failed(&v)
}

pub fn json_failed(v: &Value) -> bool {
    let Some(o) = v.as_object() else { return false };
    let err = o.get("error").is_some_and(|e| match e {
        Value::String(s) => !s.is_empty(),
        Value::Null => false,
        Value::Bool(b) => *b,
        _ => true,
    });
    err || o.get("success") == Some(&Value::Bool(false))
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// The part of `s` after its first `n` UTF-16 code units. A split inside a surrogate pair drops that character.
fn after_utf16(s: &str, n: usize) -> &str {
    let mut units = 0;
    for (i, ch) in s.char_indices() {
        if units >= n {
            return &s[i..];
        }
        units += ch.len_utf16();
    }
    ""
}

impl Transcript {
    pub fn new() -> Self {
        Self::default()
    }

    fn key(&mut self) -> RowKey {
        self.next_key += 1;
        RowKey(self.next_key)
    }

    /// Rebuilds from stored messages. Rows come back closed: a snapshot holds no half-streamed text.
    /// Hermes's display rows, with each tool's result taken from the raw rows: the display projection
    /// names a tool row and carries its arguments, but leaves most results out.
    pub fn from_display(display: &[TranscriptMessage], raw: &[TranscriptMessage]) -> Self {
        let result_of = |id: &str| {
            raw.iter()
                .find(|m| m.role == "tool" && m.tool_call_id.as_deref() == Some(id))
                .map(|m| m.content.clone())
        };
        let rows: Vec<TranscriptMessage> = display
            .iter()
            .map(|m| {
                let mut m = m.clone();
                let empty = m.text.as_deref().is_none_or(str::is_empty)
                    && m.content.as_str().is_none_or(str::is_empty);
                if m.role == "tool" && empty {
                    if let Some(c) = m.tool_call_id.as_deref().and_then(result_of) {
                        m.content = c;
                    }
                }
                m
            })
            .collect();
        Self::from_messages(&rows)
    }

    pub fn from_messages(messages: &[TranscriptMessage]) -> Self {
        let mut t = Transcript::new();
        for m in messages {
            let text = m
                .text
                .clone()
                .or_else(|| m.content.as_str().map(str::to_owned))
                .unwrap_or_default();
            // Display-only rows (as Hermes's own clients read them): a compaction handoff is not
            // shown, markers become a line, a plugin card its card. None of them is the user talking.
            if m.role != "tool" {
                match m.display_kind.as_deref() {
                    Some("hidden") => continue,
                    Some("plugin_card") => {
                        match talaria_gateway::plugin::card_from_row(&m.display_metadata, &text) {
                            Some(c) => t.push_card(c),
                            None if !text.trim().is_empty() => t.push_notice(&text),
                            None => {}
                        }
                        continue;
                    }
                    Some(kind) => {
                        if let Some(line) = marker_text(kind, &m.display_metadata) {
                            t.push_notice(&line);
                            continue;
                        }
                    }
                    None => {}
                }
            }
            match m.role.as_str() {
                "user" => {
                    let key = t.key();
                    let (text, pictures) = crate::pictures::split(&text);
                    t.rows.push(Row::User {
                        key,
                        text,
                        delivery: Delivery::Persisted,
                        input_id: None,
                        message_id: m.row_id,
                        pictures,
                    });
                }
                "assistant" => {
                    if let Some(r) = m.reasoning.as_ref().filter(|r| !r.is_empty()) {
                        let key = t.key();
                        t.rows.push(Row::Reasoning {
                            key,
                            text: r.clone(),
                            open: false,
                        });
                    }
                    if !text.is_empty() {
                        let key = t.key();
                        t.rows.push(Row::Assistant {
                            key,
                            text,
                            open: false,
                        });
                    }
                }
                "tool" => {
                    let key = t.key();
                    // A stored result is often a whole JSON reply: it belongs in the expandable
                    // output, not the row's one-line summary.
                    let one_line =
                        !text.is_empty() && !text.contains('\n') && text.chars().count() <= 120;
                    t.rows.push(Row::Tool {
                        key,
                        tool_id: m.tool_call_id.clone().unwrap_or_default(),
                        name: m
                            .name
                            .clone()
                            .filter(|n| !n.is_empty())
                            .unwrap_or_else(|| "tool".to_owned()),
                        context: m.context.clone(),
                        state: ToolState::Done,
                        percent: None,
                        summary: one_line.then(|| text.clone()),
                        diff: None,
                        args: m
                            .args
                            .as_ref()
                            .filter(|a| !a.is_empty())
                            .and_then(|a| serde_json::to_string_pretty(a).ok()),
                        output: (!text.is_empty()).then(|| cap_output(&text)),
                        duration_s: None,
                        failed: looks_failed(&text),
                        started: None,
                    });
                }
                _ => {}
            }
        }
        t
    }

    /// Appends a user message that exists only locally so far.
    pub fn push_user(
        &mut self,
        text: &str,
        delivery: Delivery,
        input_id: Option<String>,
    ) -> RowKey {
        self.push_user_with(text, Vec::new(), delivery, input_id)
    }

    /// A message the user is sending, with the images that go with it.
    pub fn push_user_with(
        &mut self,
        text: &str,
        pictures: Vec<crate::pictures::Picture>,
        delivery: Delivery,
        input_id: Option<String>,
    ) -> RowKey {
        let key = self.key();
        self.rows.push(Row::User {
            key,
            text: text.to_owned(),
            delivery,
            input_id,
            message_id: None,
            pictures,
        });
        key
    }

    pub fn set_delivery(&mut self, input_id: &str, delivery: Delivery) {
        for r in &mut self.rows {
            if let Row::User {
                input_id: Some(id),
                delivery: d,
                ..
            } = r
            {
                if id == input_id {
                    *d = delivery;
                    return;
                }
            }
        }
    }

    pub fn remove_user(&mut self, input_id: &str) {
        self.rows
            .retain(|r| !matches!(r, Row::User { input_id: Some(id), .. } if id == input_id));
    }

    /// Adds a plugin's card, once: a replayed or repeated card with the same ids is not shown twice.
    pub fn push_card(&mut self, card: talaria_gateway::plugin::Card) {
        let seen = self.rows.iter().any(|r| {
            matches!(r, Row::Card { plugin_id, card_id, .. }
                if *plugin_id == card.plugin_id && *card_id == card.card_id)
        });
        if seen {
            return;
        }
        let key = self.key();
        self.rows.push(Row::Card {
            key,
            plugin_id: card.plugin_id,
            card_id: card.card_id,
            text: card.text,
        });
    }

    pub fn push_notice(&mut self, text: &str) {
        let key = self.key();
        self.rows.push(Row::Notice {
            key,
            text: text.to_owned(),
        });
    }

    fn close_open(&mut self) {
        for r in &mut self.rows {
            match r {
                Row::Assistant { open, .. } | Row::Reasoning { open, .. } => *open = false,
                _ => {}
            }
        }
    }

    fn close_reasoning(&mut self) {
        for r in &mut self.rows {
            if let Row::Reasoning { open, .. } = r {
                *open = false;
            }
        }
    }

    pub fn message_start(&mut self, turn_id: Option<&str>) {
        self.close_open();
        self.turn_id = turn_id.map(str::to_owned);
        self.last_end = None;
        self.cursor = turn_id.map(|t| SegmentCursor {
            turn_id: t.to_owned(),
            segment: 0,
            end: 0,
        });
    }

    /// Applies one streamed chunk. `stamp` is `(turn_id, segment, offset)` when the gateway stamped it.
    pub fn message_delta(&mut self, text: &str, stamp: Option<(&str, i64, Option<i64>)>) {
        let mut apply = text;
        if let Some((turn_id, segment, offset)) = stamp {
            let offset = offset.unwrap_or(0).max(0) as usize;
            let end = offset + utf16_len(text);
            match &mut self.cursor {
                Some(c) if c.turn_id == turn_id && segment == c.segment => {
                    if end <= c.end {
                        return; // a re-send of what is already applied
                    }
                    // Overlap keeps only the unseen tail; a gap (lost frames) applies whole.
                    apply = after_utf16(text, c.end.saturating_sub(offset));
                    c.end = end;
                }
                Some(c) if c.turn_id == turn_id && segment < c.segment => return,
                _ => {
                    self.cursor = Some(SegmentCursor {
                        turn_id: turn_id.to_owned(),
                        segment,
                        end,
                    });
                    // A later segment starts a fresh reply box.
                    self.close_assistant();
                }
            }
        }
        if apply.is_empty() {
            return;
        }
        self.close_reasoning();
        if let Some(Row::Assistant {
            text: t,
            open: true,
            ..
        }) = self.rows.last_mut()
        {
            t.push_str(apply);
            return;
        }
        let key = self.key();
        self.rows.push(Row::Assistant {
            key,
            text: apply.to_owned(),
            open: true,
        });
    }

    fn close_assistant(&mut self) {
        for r in &mut self.rows {
            if let Row::Assistant { open, .. } = r {
                *open = false;
            }
        }
    }

    /// An interim assistant message seals the segment before tool lines. Its text is shown only if no
    /// delta already streamed it.
    pub fn message_interim(
        &mut self,
        text: &str,
        already_streamed: bool,
        stamp: Option<(&str, i64)>,
    ) {
        if let Some((turn_id, segment)) = stamp {
            if matches!(&self.cursor, Some(c) if c.turn_id == turn_id && segment < c.segment) {
                return; // an earlier copy of this seal already moved past the segment
            }
            self.cursor = Some(SegmentCursor {
                turn_id: turn_id.to_owned(),
                segment: segment + 1,
                end: 0,
            });
        }
        if !already_streamed && !text.is_empty() {
            self.close_reasoning();
            self.close_assistant();
            let key = self.key();
            self.rows.push(Row::Assistant {
                key,
                text: text.to_owned(),
                open: false,
            });
        }
        self.close_assistant();
    }

    pub fn reasoning_delta(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(Row::Reasoning {
            text: t,
            open: true,
            ..
        }) = self.rows.last_mut()
        {
            t.push_str(text);
            return;
        }
        let key = self.key();
        self.rows.push(Row::Reasoning {
            key,
            text: text.to_owned(),
            open: true,
        });
    }

    /// A completed reasoning block from a provider that does not stream it.
    pub fn reasoning_available(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.close_reasoning();
        let key = self.key();
        self.rows.push(Row::Reasoning {
            key,
            text: text.to_owned(),
            open: false,
        });
    }

    pub fn tool_start(&mut self, tool_id: &str, name: &str, context: Option<&str>) {
        self.close_open();
        if self
            .rows
            .iter()
            .any(|r| matches!(r, Row::Tool { tool_id: id, .. } if id == tool_id))
        {
            return;
        }
        let key = self.key();
        self.rows.push(Row::Tool {
            key,
            tool_id: tool_id.to_owned(),
            name: name.to_owned(),
            context: context.map(str::to_owned),
            state: ToolState::Running,
            percent: None,
            summary: None,
            diff: None,
            args: None,
            output: None,
            duration_s: None,
            failed: false,
            started: Some(std::time::Instant::now()),
        });
    }

    pub fn tool_progress(&mut self, tool_id: &str, percent: Option<i64>) {
        for r in &mut self.rows {
            if let Row::Tool {
                tool_id: id,
                percent: p,
                ..
            } = r
            {
                if id == tool_id {
                    *p = percent;
                }
            }
        }
    }

    pub fn tool_complete(
        &mut self,
        tool_id: &str,
        name: &str,
        summary: Option<&str>,
        diff: Option<&str>,
    ) {
        for r in &mut self.rows {
            if let Row::Tool {
                tool_id: id,
                state,
                summary: s,
                diff: d,
                percent,
                duration_s,
                started,
                ..
            } = r
            {
                if id == tool_id {
                    if duration_s.is_none() {
                        *duration_s = started.map(|t| t.elapsed().as_secs_f64());
                    }
                    *state = ToolState::Done;
                    *percent = None;
                    *s = summary.map(str::to_owned);
                    *d = diff.map(str::to_owned);
                    return;
                }
            }
        }
        // Completed with no start seen (a replay window began mid-turn): show it done.
        let key = self.key();
        self.rows.push(Row::Tool {
            key,
            tool_id: tool_id.to_owned(),
            name: name.to_owned(),
            context: None,
            state: ToolState::Done,
            percent: None,
            summary: summary.map(str::to_owned),
            diff: diff.map(str::to_owned),
            args: None,
            output: None,
            duration_s: None,
            failed: false,
            started: None,
        });
    }

    /// Records what a tool was called with.
    pub fn tool_set_args(&mut self, tool_id: &str, text: Option<String>) {
        for r in &mut self.rows {
            if let Row::Tool {
                tool_id: id, args, ..
            } = r
            {
                if id == tool_id {
                    *args = text;
                    return;
                }
            }
        }
    }

    /// Records what a finished tool returned, how long it took, and whether it failed.
    pub fn tool_set_result(&mut self, tool_id: &str, result: ToolResult) {
        for r in &mut self.rows {
            if let Row::Tool {
                tool_id: id,
                output,
                duration_s,
                failed,
                ..
            } = r
            {
                if id == tool_id {
                    *output = result.output.as_deref().map(cap_output);
                    // The gateway's own figure, else the time Talaria measured.
                    *duration_s = result.duration_s.or(*duration_s);
                    *failed = result.failed;
                    return;
                }
            }
        }
    }

    pub fn error(&mut self, message: &str) {
        self.close_open();
        let key = self.key();
        self.rows.push(Row::Error {
            key,
            message: message.to_owned(),
        });
        self.last_end = Some(TurnEnd::Failed);
    }

    /// Ends the turn. Streamed text is kept as it is; the final text only fills in a reply that never streamed.
    pub fn message_complete(
        &mut self,
        final_text: Option<&str>,
        end: TurnEnd,
        reasoning: Option<&str>,
    ) {
        let streamed_assistant = self
            .rows
            .iter()
            .rev()
            .take_while(|r| !matches!(r, Row::User { .. }))
            .any(|r| matches!(r, Row::Assistant { text, .. } if !text.is_empty()));
        let streamed_reasoning = self
            .rows
            .iter()
            .rev()
            .take_while(|r| !matches!(r, Row::User { .. }))
            .any(|r| matches!(r, Row::Reasoning { .. }));
        self.close_open();
        if !streamed_reasoning {
            if let Some(r) = reasoning.filter(|r| !r.is_empty()) {
                let key = self.key();
                self.rows.push(Row::Reasoning {
                    key,
                    text: r.to_owned(),
                    open: false,
                });
            }
        }
        if !streamed_assistant {
            if let Some(t) = final_text.filter(|t| !t.is_empty()) {
                let key = self.key();
                self.rows.push(Row::Assistant {
                    key,
                    text: t.to_owned(),
                    open: false,
                });
            }
        }
        for r in &mut self.rows {
            if let Row::Tool {
                state,
                duration_s,
                started,
                ..
            } = r
            {
                // A turn that ended cannot still be running a tool.
                if *state == ToolState::Running && duration_s.is_none() {
                    *duration_s = started.map(|t| t.elapsed().as_secs_f64());
                }
                *state = ToolState::Done;
            }
        }
        self.cursor = None;
        self.last_end = Some(end);
    }
}

/// Reads an `Option<&str>` field from a payload.
pub(crate) fn str_field<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    #[test]
    fn stored_user_messages_carry_their_row_id_and_local_ones_do_not_yet() {
        let msgs: Vec<TranscriptMessage> = serde_json::from_value(serde_json::json!([
            { "role": "user", "text": "hi", "row_id": 21, "content": "hi", "display_metadata": null },
            { "role": "assistant", "text": "hello", "row_id": 22, "content": "hello", "display_metadata": null }
        ]))
        .unwrap();
        let t = Transcript::from_messages(&msgs);
        assert!(matches!(
            t.rows[0],
            Row::User {
                message_id: Some(21),
                ..
            }
        ));
        let mut t = Transcript::new();
        t.push_user("typing", Delivery::Sending, Some("i1".into()));
        assert!(matches!(
            t.rows[0],
            Row::User {
                message_id: None,
                ..
            }
        ));
    }

    use super::*;

    fn text_of(t: &Transcript) -> Vec<String> {
        t.rows
            .iter()
            .filter_map(|r| match r {
                Row::Assistant { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn deltas_accumulate_into_one_open_reply() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_delta("Hel", Some(("t1", 0, Some(0))));
        t.message_delta("lo", Some(("t1", 0, Some(3))));
        assert_eq!(text_of(&t), ["Hello"]);
        assert!(matches!(t.rows[0], Row::Assistant { open: true, .. }));
    }

    #[test]
    fn a_resent_delta_is_not_applied_twice() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_delta("Hello", Some(("t1", 0, Some(0))));
        t.message_delta("Hello", Some(("t1", 0, Some(0))));
        t.message_delta("llo", Some(("t1", 0, Some(2))));
        assert_eq!(text_of(&t), ["Hello"]);
    }

    #[test]
    fn an_overlapping_delta_keeps_only_the_unseen_tail() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_delta("Hello", Some(("t1", 0, Some(0))));
        t.message_delta("lo world", Some(("t1", 0, Some(3))));
        assert_eq!(text_of(&t), ["Hello world"]);
    }

    #[test]
    fn offsets_count_utf16_code_units() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        // "😀" is two UTF-16 units; the next chunk starts at offset 2.
        t.message_delta("😀", Some(("t1", 0, Some(0))));
        t.message_delta("😀!", Some(("t1", 0, Some(0))));
        assert_eq!(text_of(&t), ["😀!"]);
    }

    #[test]
    fn a_new_segment_starts_a_new_reply_after_a_tool() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_delta("Let me look.", Some(("t1", 0, Some(0))));
        t.message_interim("Let me look.", true, Some(("t1", 0)));
        t.tool_start("tc1", "search", Some("rust"));
        t.tool_complete("tc1", "search", Some("3 hits"), None);
        t.message_delta("Found it.", Some(("t1", 1, Some(0))));
        assert_eq!(text_of(&t), ["Let me look.", "Found it."]);
        assert!(matches!(
            t.rows[1],
            Row::Tool {
                state: ToolState::Done,
                ..
            }
        ));
    }

    #[test]
    fn a_resent_seal_does_not_open_a_second_segment() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_delta("a", Some(("t1", 0, Some(0))));
        t.message_interim("a", true, Some(("t1", 0)));
        t.message_delta("b", Some(("t1", 1, Some(0))));
        t.message_interim("a", true, Some(("t1", 0))); // replayed seal of segment 0
        t.message_delta("c", Some(("t1", 1, Some(1))));
        assert_eq!(text_of(&t), ["a", "bc"]);
    }

    #[test]
    fn an_interim_not_already_streamed_is_shown() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.message_interim("Checking the repo", false, Some(("t1", 0)));
        assert_eq!(text_of(&t), ["Checking the repo"]);
    }

    #[test]
    fn unstamped_deltas_just_append() {
        let mut t = Transcript::new();
        t.message_start(None);
        t.message_delta("a", None);
        t.message_delta("b", None);
        assert_eq!(text_of(&t), ["ab"]);
    }

    #[test]
    fn reasoning_streams_into_its_own_row_and_closes_when_the_reply_starts() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.reasoning_delta("think");
        t.reasoning_delta("ing");
        t.message_delta("Answer", Some(("t1", 0, Some(0))));
        assert!(
            matches!(&t.rows[0], Row::Reasoning { text, open: false, .. } if text == "thinking")
        );
        assert!(matches!(&t.rows[1], Row::Assistant { text, .. } if text == "Answer"));
    }

    #[test]
    fn complete_keeps_streamed_text_and_fills_a_reply_that_never_streamed() {
        let mut streamed = Transcript::new();
        streamed.push_user("hi", Delivery::Persisted, None);
        streamed.message_start(Some("t1"));
        streamed.message_delta("Streamed", Some(("t1", 0, Some(0))));
        streamed.message_complete(Some("Different final"), TurnEnd::Complete, None);
        assert_eq!(text_of(&streamed), ["Streamed"]);
        assert_eq!(streamed.last_end, Some(TurnEnd::Complete));

        let mut silent = Transcript::new();
        silent.push_user("hi", Delivery::Persisted, None);
        silent.message_start(Some("t2"));
        silent.message_complete(Some("Only final"), TurnEnd::Complete, Some("why"));
        assert_eq!(text_of(&silent), ["Only final"]);
        assert!(silent
            .rows
            .iter()
            .any(|r| matches!(r, Row::Reasoning { text, .. } if text == "why")));
    }

    #[test]
    fn a_finished_turn_leaves_no_running_tool() {
        let mut t = Transcript::new();
        t.message_start(Some("t1"));
        t.tool_start("tc", "shell", None);
        t.message_complete(None, TurnEnd::Interrupted, None);
        assert!(matches!(
            t.rows[0],
            Row::Tool {
                state: ToolState::Done,
                ..
            }
        ));
        assert_eq!(t.last_end, Some(TurnEnd::Interrupted));
    }

    #[test]
    fn a_running_tool_keeps_its_start_and_ends_with_a_duration() {
        let dur = |t: &Transcript| match &t.rows[0] {
            Row::Tool {
                duration_s,
                started,
                state,
                ..
            } => (*duration_s, started.is_some(), *state),
            _ => unreachable!(),
        };
        // No figure from the gateway: the measured time stands.
        let mut t = Transcript::new();
        t.tool_start("a", "shell", None);
        assert!(matches!(dur(&t), (None, true, ToolState::Running)));
        t.tool_complete("a", "shell", None, None);
        t.tool_set_result(
            "a",
            ToolResult {
                output: None,
                duration_s: None,
                failed: false,
            },
        );
        assert!(matches!(dur(&t), (Some(_), true, ToolState::Done)));
        // The gateway's own figure wins.
        let mut t = Transcript::new();
        t.tool_start("b", "shell", None);
        t.tool_complete("b", "shell", None, None);
        t.tool_set_result(
            "b",
            ToolResult {
                output: None,
                duration_s: Some(42.0),
                failed: false,
            },
        );
        assert_eq!(dur(&t).0, Some(42.0));
        // A turn that ends mid-tool stops its clock.
        let mut t = Transcript::new();
        t.message_start(Some("t"));
        t.tool_start("c", "shell", None);
        t.message_complete(None, TurnEnd::Interrupted, None);
        assert!(matches!(dur(&t), (Some(_), true, ToolState::Done)));
    }

    #[test]
    fn a_tool_completing_without_a_start_is_shown_done() {
        let mut t = Transcript::new();
        t.tool_complete("tc9", "read_file", Some("ok"), None);
        assert!(
            matches!(&t.rows[0], Row::Tool { name, state: ToolState::Done, .. } if name == "read_file")
        );
    }

    #[test]
    fn tool_args_output_duration_and_failure_are_kept() {
        let mut t = Transcript::new();
        t.tool_start("tc", "shell", Some("cargo test"));
        t.tool_set_args("tc", Some("{\"command\":\"cargo test\"}".into()));
        t.tool_complete("tc", "shell", Some("1 failed"), None);
        t.tool_set_result(
            "tc",
            ToolResult {
                output: Some("boom".into()),
                duration_s: Some(2.5),
                failed: true,
            },
        );
        let Row::Tool {
            args,
            output,
            duration_s,
            failed,
            state,
            ..
        } = &t.rows[0]
        else {
            panic!()
        };
        assert_eq!(args.as_deref(), Some("{\"command\":\"cargo test\"}"));
        assert_eq!(
            (output.as_deref(), *duration_s, *failed, *state),
            (Some("boom"), Some(2.5), true, ToolState::Done)
        );
    }

    #[test]
    fn failure_is_read_from_common_result_shapes() {
        assert!(looks_failed(r#"{"error":"no such file"}"#));
        assert!(looks_failed(r#"{"success": false, "output": ""}"#));
        assert!(!looks_failed(r#"{"error": null, "ok": 1}"#));
        assert!(!looks_failed("plain text with the word error in it"));
        assert!(!looks_failed(r#"[1,2,3]"#));
    }

    #[test]
    fn huge_output_is_capped_with_a_note() {
        let big = "x".repeat(OUTPUT_CAP + 50);
        let c = cap_output(&big);
        assert!(c.ends_with("50 more characters not shown"));
        assert_eq!(cap_output("short"), "short");
    }

    #[test]
    fn a_duplicate_tool_start_does_not_add_a_second_row() {
        let mut t = Transcript::new();
        t.tool_start("tc", "shell", None);
        t.tool_start("tc", "shell", None);
        assert_eq!(t.rows.len(), 1);
    }

    #[test]
    fn display_only_rows_are_not_shown_as_the_user_talking() {
        let msgs: Vec<TranscriptMessage> = serde_json::from_value(serde_json::json!([
            { "role": "user", "text": "[compaction handoff]", "display_kind": "hidden" },
            { "role": "user", "text": "[model switched to x]", "display_kind": "model_switch" },
            { "role": "user", "text": "[plugin weather]", "display_kind": "plugin_card",
              "display_metadata": { "display_text": "Rain at 4pm",
                                    "plugin_card": { "plugin_id": "weather", "card_id": "c1" } } },
            { "role": "user", "text": "[done]", "display_kind": "process_complete",
              "display_metadata": { "display_text": "Build finished" } },
            { "role": "user", "text": "odd", "display_kind": "something_new" },
            { "role": "user", "text": "hello" }
        ]))
        .unwrap();
        let mut t = Transcript::from_messages(&msgs);
        let shown: Vec<String> = t
            .rows
            .iter()
            .map(|r| match r {
                Row::User { text, .. } => format!("user:{text}"),
                Row::Notice { text, .. } => format!("notice:{text}"),
                Row::Card {
                    plugin_id, text, ..
                } => format!("card:{plugin_id}:{text}"),
                _ => "other".into(),
            })
            .collect();
        assert_eq!(
            shown,
            [
                "notice:Model changed.",
                "card:weather:Rain at 4pm",
                "notice:Build finished",
                "user:odd",
                "user:hello"
            ]
        );
        // The live event for the same card adds nothing.
        t.push_card(talaria_gateway::plugin::Card {
            plugin_id: "weather".into(),
            card_id: "c1".into(),
            text: "Rain at 4pm".into(),
            directive: None,
        });
        assert_eq!(t.rows.len(), shown.len());
    }

    #[test]
    fn snapshot_messages_become_closed_rows() {
        let msgs: Vec<TranscriptMessage> = serde_json::from_value(serde_json::json!([
            { "role": "user", "text": "hello" },
            { "role": "assistant", "text": "hi there", "reasoning": "greet" },
            { "role": "tool", "name": "shell", "tool_call_id": "tc", "text": "done" },
            { "role": "system", "text": "ignored" }
        ]))
        .unwrap();
        let t = Transcript::from_messages(&msgs);
        let kinds: Vec<&str> = t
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
        assert_eq!(kinds, ["user", "reasoning", "assistant", "tool"]);
        assert!(t.rows.iter().all(|r| !matches!(
            r,
            Row::Assistant { open: true, .. } | Row::Reasoning { open: true, .. }
        )));
    }

    #[test]
    fn a_stored_tool_row_keeps_raw_output_out_of_its_summary() {
        let raw = "{\"output\": \"line one\\nline two\", \"exit_code\": 0, \"error\": null, \"padding\": \"................................................................................\"}";
        let msgs: Vec<TranscriptMessage> = serde_json::from_value(serde_json::json!([
            { "role": "tool", "tool_call_id": "tc", "content": raw },
            { "role": "tool", "name": "terminal", "tool_call_id": "tc2",
              "context": "ls -la", "args": { "command": "ls -la" } }
        ]))
        .unwrap();
        let t = Transcript::from_messages(&msgs);
        let Row::Tool {
            name,
            summary,
            output,
            ..
        } = &t.rows[0]
        else {
            panic!()
        };
        assert_eq!(name, "tool", "a nameless row still reads as a tool");
        assert_eq!(
            summary, &None,
            "a long JSON reply is not the one-line summary"
        );
        assert!(output.as_deref().is_some_and(|o| o.contains("exit_code")));
        let Row::Tool {
            name,
            args,
            context,
            ..
        } = &t.rows[1]
        else {
            panic!()
        };
        assert_eq!(name, "terminal");
        assert_eq!(context.as_deref(), Some("ls -la"));
        assert!(args.as_deref().is_some_and(|a| a.contains("\"command\"")));
    }

    #[test]
    fn utf16_slicing_drops_a_split_surrogate_pair() {
        assert_eq!(after_utf16("a😀b", 1), "😀b");
        assert_eq!(
            after_utf16("a😀b", 2),
            "b",
            "a split pair is dropped, not corrupted"
        );
        assert_eq!(after_utf16("a😀b", 3), "b");
        assert_eq!(after_utf16("ab", 5), "");
    }
}
