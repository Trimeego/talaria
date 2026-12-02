//! Per-session replay cursors: the last event `seq` seen and the `replay_epoch` that numbered it.
//!
//! Sequence numbers are per session and in-process on the gateway, so a cursor is only meaningful with its
//! epoch. A changed epoch means the numbering restarted and events in between are gone.

use std::collections::HashMap;

use crate::rpc::EventFrame;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub seq: i64,
    pub epoch: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observed {
    /// New information: pass it on.
    Deliver,
    /// Already seen (a live frame racing a replay, or a replayed frame seen live): drop it.
    Duplicate,
    /// The numbering restarted. Deliver it, but the transcript needs a fresh snapshot.
    EpochChanged,
}

#[derive(Debug, Default)]
pub struct Cursors {
    map: HashMap<String, Cursor>,
}

impl Cursors {
    pub fn get(&self, session_id: &str) -> Option<&Cursor> {
        self.map.get(session_id)
    }

    pub fn set(&mut self, session_id: &str, seq: i64, epoch: Option<String>) {
        self.map
            .insert(session_id.to_owned(), Cursor { seq, epoch });
    }

    pub fn forget(&mut self, session_id: &str) {
        self.map.remove(session_id);
    }

    /// Advances the cursor to the head a replay reported without dispatching anything.
    pub fn advance_to(&mut self, session_id: &str, seq: i64) {
        if let Some(c) = self.map.get_mut(session_id) {
            c.seq = c.seq.max(seq);
        }
    }

    pub fn observe(&mut self, e: &EventFrame) -> Observed {
        let (Some(sid), Some(seq)) = (e.session_id.as_deref(), e.seq) else {
            // No ordering contract to violate.
            return Observed::Deliver;
        };
        let Some(cur) = self.map.get_mut(sid) else {
            // A session we are not tracking: nothing to compare against, nothing to dedupe.
            return Observed::Deliver;
        };
        if let (Some(old), Some(new)) = (cur.epoch.as_deref(), e.replay_epoch.as_deref()) {
            if old != new {
                *cur = Cursor {
                    seq,
                    epoch: e.replay_epoch.clone(),
                };
                return Observed::EpochChanged;
            }
        }
        if seq <= cur.seq {
            return Observed::Duplicate;
        }
        cur.seq = seq;
        if cur.epoch.is_none() {
            cur.epoch = e.replay_epoch.clone();
        }
        Observed::Deliver
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    fn ev(sid: Option<&str>, seq: Option<i64>, epoch: Option<&str>) -> EventFrame {
        EventFrame {
            kind: "message.delta".into(),
            payload: Value::Null,
            session_id: sid.map(Into::into),
            seq,
            replay_epoch: epoch.map(Into::into),
            authority_epoch: None,
            execution_generation: None,
            admission_id: None,
        }
    }

    #[test]
    fn delivers_newer_and_drops_seen_sequences() {
        let mut c = Cursors::default();
        c.set("s", 5, Some("e1".into()));
        assert_eq!(
            c.observe(&ev(Some("s"), Some(5), Some("e1"))),
            Observed::Duplicate
        );
        assert_eq!(
            c.observe(&ev(Some("s"), Some(4), Some("e1"))),
            Observed::Duplicate
        );
        assert_eq!(
            c.observe(&ev(Some("s"), Some(6), Some("e1"))),
            Observed::Deliver
        );
        assert_eq!(c.get("s").unwrap().seq, 6);
    }

    #[test]
    fn epoch_change_resets_the_cursor_and_flags_a_gap() {
        let mut c = Cursors::default();
        c.set("s", 97, Some("old".into()));
        // A restarted gateway renumbers from 1; without the epoch check this would look like a duplicate.
        assert_eq!(
            c.observe(&ev(Some("s"), Some(1), Some("new"))),
            Observed::EpochChanged
        );
        assert_eq!(
            c.get("s").unwrap(),
            &Cursor {
                seq: 1,
                epoch: Some("new".into())
            }
        );
        assert_eq!(
            c.observe(&ev(Some("s"), Some(2), Some("new"))),
            Observed::Deliver
        );
    }

    #[test]
    fn unsequenced_and_untracked_events_always_deliver() {
        let mut c = Cursors::default();
        c.set("s", 5, None);
        assert_eq!(c.observe(&ev(None, Some(1), None)), Observed::Deliver);
        assert_eq!(c.observe(&ev(Some("s"), None, None)), Observed::Deliver);
        assert_eq!(
            c.observe(&ev(Some("other"), Some(1), None)),
            Observed::Deliver
        );
    }

    #[test]
    fn a_missing_epoch_on_the_cursor_is_adopted_from_the_first_event() {
        let mut c = Cursors::default();
        c.set("s", 1, None);
        assert_eq!(
            c.observe(&ev(Some("s"), Some(2), Some("e"))),
            Observed::Deliver
        );
        assert_eq!(c.get("s").unwrap().epoch.as_deref(), Some("e"));
    }

    #[test]
    fn advance_never_moves_backwards() {
        let mut c = Cursors::default();
        c.set("s", 10, None);
        c.advance_to("s", 4);
        assert_eq!(c.get("s").unwrap().seq, 10);
        c.advance_to("s", 12);
        assert_eq!(c.get("s").unwrap().seq, 12);
    }
}
