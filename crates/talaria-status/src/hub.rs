use std::{collections::BTreeMap, sync::Mutex};

use tokio::sync::broadcast;

use crate::{time::now_rfc3339, Aggregate, Kind, Record, State, LOCAL, TERMINALS, VERSION};

/// One session as the app sees it. The hub adds the connection, version and `since`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub session_id: String,
    pub title: String,
    pub state: State,
}

struct Inner {
    /// Keyed by (profile, session id): the pair that is unique on a connection.
    records: BTreeMap<(String, String), Record>,
    aggregate: State,
}

/// Holds the current state of every session and fans changes out to subscribers as ready-to-send lines.
pub struct Hub {
    inner: Mutex<Inner>,
    tx: broadcast::Sender<String>,
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}

impl Hub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                records: BTreeMap::new(),
                aggregate: State::Idle,
            }),
            tx: broadcast::channel(1024).0,
        }
    }

    /// Replaces `profile`'s sessions with `items`. Only changes are sent: a session keeps its `since`
    /// while its state is unchanged, and one that is no longer listed is dropped without a message.
    pub fn publish(&self, profile: &str, items: &[Item]) {
        let mut g = self.inner.lock().unwrap();
        let mut lines = Vec::new();
        let now = now_rfc3339();
        let mut next: BTreeMap<(String, String), Record> = BTreeMap::new();
        for it in items {
            let key = (profile.to_owned(), it.session_id.clone());
            let record = match g.records.get(&key) {
                Some(old) if old.state == it.state && old.title == it.title => old.clone(),
                Some(old) => Record {
                    title: it.title.clone(),
                    state: it.state,
                    since: if old.state == it.state {
                        old.since.clone()
                    } else {
                        now.clone()
                    },
                    ..old.clone()
                },
                None => Record {
                    v: VERSION,
                    // A remote's key is `<profile>@<ssh alias>` (ADR 0009): the alias is the connection.
                    connection: profile.split_once('@').map_or(LOCAL, |(_, m)| m).into(),
                    profile: profile.split_once('@').map_or(profile, |(p, _)| p).into(),
                    session_id: it.session_id.clone(),
                    title: it.title.clone(),
                    state: it.state,
                    since: now.clone(),
                    kind: if profile == TERMINALS {
                        Kind::Terminal
                    } else {
                        Kind::Session
                    },
                },
            };
            if g.records.get(&key) != Some(&record) {
                lines.push(serde_json::to_string(&record).unwrap());
            }
            next.insert(key, record);
        }
        g.records.retain(|(p, _), _| p != profile);
        g.records.extend(next);
        let aggregate = g
            .records
            .values()
            .map(|r| r.state)
            .max()
            .unwrap_or(State::Idle);
        if aggregate != g.aggregate {
            g.aggregate = aggregate;
            lines.push(
                serde_json::to_string(&Aggregate {
                    v: VERSION,
                    aggregate,
                })
                .unwrap(),
            );
        }
        // Sent under the lock so a subscriber's snapshot and its stream cannot interleave out of order.
        for l in lines {
            let _ = self.tx.send(l);
        }
    }

    /// Every record then the aggregate, and a receiver for what changes after. Taken together under
    /// the lock, so nothing is missed or repeated between them.
    pub fn subscribe(&self) -> (Vec<String>, broadcast::Receiver<String>) {
        let g = self.inner.lock().unwrap();
        (Self::snapshot_of(&g), self.tx.subscribe())
    }

    pub fn snapshot(&self) -> Vec<String> {
        Self::snapshot_of(&self.inner.lock().unwrap())
    }

    fn snapshot_of(g: &Inner) -> Vec<String> {
        let mut v: Vec<String> = g
            .records
            .values()
            .map(|r| serde_json::to_string(r).unwrap())
            .collect();
        v.push(
            serde_json::to_string(&Aggregate {
                v: VERSION,
                aggregate: g.aggregate,
            })
            .unwrap(),
        );
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, state: State) -> Item {
        Item {
            session_id: id.into(),
            title: format!("t-{id}"),
            state,
        }
    }

    fn drain(rx: &mut broadcast::Receiver<String>) -> Vec<String> {
        let mut v = Vec::new();
        while let Ok(l) = rx.try_recv() {
            v.push(l);
        }
        v
    }

    #[test]
    fn aggregate_is_the_most_urgent_state_and_only_changes_are_sent() {
        let hub = Hub::new();
        let (snap, mut rx) = hub.subscribe();
        assert_eq!(snap, [r#"{"v":1,"aggregate":"idle"}"#]);
        hub.publish(
            "default",
            &[item("a", State::Working), item("b", State::Idle)],
        );
        let sent = drain(&mut rx);
        assert_eq!(sent.len(), 3, "two new records and the aggregate: {sent:?}");
        assert_eq!(sent[2], r#"{"v":1,"aggregate":"working"}"#);
        // The same facts again send nothing.
        hub.publish(
            "default",
            &[item("a", State::Working), item("b", State::Idle)],
        );
        assert!(drain(&mut rx).is_empty());
        hub.publish(
            "default",
            &[item("a", State::NeedsInput), item("b", State::Idle)],
        );
        let sent = drain(&mut rx);
        assert!(sent[0].contains(r#""state":"needs_input""#));
        assert_eq!(sent[1], r#"{"v":1,"aggregate":"needs_input"}"#);
        // needs_input > error > working > idle.
        hub.publish(
            "default",
            &[item("a", State::Error), item("b", State::Working)],
        );
        assert!(drain(&mut rx)
            .last()
            .unwrap()
            .contains(r#""aggregate":"error""#));
    }

    #[test]
    fn a_remote_session_names_its_machine_as_the_connection() {
        let hub = Hub::new();
        let (_, mut rx) = hub.subscribe();
        hub.publish("default@lab", &[item("a", State::Working)]);
        hub.publish("default", &[item("a", State::Idle)]);
        let sent = drain(&mut rx);
        assert!(
            sent[0].contains(r#""connection":"lab","profile":"default""#),
            "{sent:?}"
        );
        assert!(sent
            .iter()
            .any(|l| l.contains(r#""connection":"local","profile":"default""#)));
    }

    #[test]
    fn since_moves_only_when_the_state_does_and_profiles_do_not_mix() {
        let hub = Hub::new();
        hub.publish("default", &[item("a", State::Working)]);
        let first: Record = serde_json::from_str(&hub.snapshot()[0]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let mut renamed = item("a", State::Working);
        renamed.title = "new title".into();
        hub.publish("default", &[renamed]);
        let again: Record = serde_json::from_str(&hub.snapshot()[0]).unwrap();
        assert_eq!(again.since, first.since);
        assert_eq!(again.title, "new title");
        // Another profile publishing the same session id is a different record, and does not drop the first.
        hub.publish("work", &[item("a", State::Idle)]);
        assert_eq!(hub.snapshot().len(), 3);
        // Publishing an empty list for one profile clears only that profile.
        hub.publish("work", &[]);
        assert_eq!(hub.snapshot().len(), 2);
    }

    #[test]
    fn a_snapshot_never_contains_text_beyond_the_listed_fields() {
        let hub = Hub::new();
        hub.publish("default", &[item("a", State::Idle)]);
        let v: serde_json::Value = serde_json::from_str(&hub.snapshot()[0]).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "connection",
                "profile",
                "session_id",
                "since",
                "state",
                "title",
                "v"
            ]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn terminals_are_tagged_and_sessions_stay_as_they_were() {
        let hub = Hub::new();
        hub.publish(crate::TERMINALS, &[item("block:1", State::NeedsInput)]);
        hub.publish("default", &[item("s", State::Idle)]);
        let lines = hub.snapshot();
        let term = lines.iter().find(|l| l.contains("block:1")).unwrap();
        let session = lines
            .iter()
            .find(|l| l.contains(r#""session_id":"s""#))
            .unwrap();
        let terminal: Record = serde_json::from_str(term).unwrap();
        assert_eq!(terminal.kind, crate::Kind::Terminal);
        assert!(
            !session.contains("kind"),
            "a session's line is unchanged: {session}"
        );
        assert!(
            lines.last().unwrap().contains("needs_input"),
            "terminals count in the aggregate"
        );
    }
}
