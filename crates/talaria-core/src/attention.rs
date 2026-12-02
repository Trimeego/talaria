//! What needs the user across every profile: the Dock badge count, the menu-bar list, and which
//! prompts are new enough to notify about. gpui-free; the app turns it into macOS calls.

use std::collections::HashSet;

use talaria_gateway::prompt::PromptKind;

use crate::{app::AppState, session::Activity};

/// One open prompt (an approval or a question) waiting on the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub profile: String,
    pub session_id: String,
    pub title: String,
    pub prompt_id: String,
    pub kind: PromptKind,
    /// The command to approve, or the question asked. Shown in a notification.
    pub text: String,
}

/// A session doing something, for the menu-bar list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Busy {
    pub profile: String,
    pub session_id: String,
    pub title: String,
    pub activity: Activity,
}

fn title_of(st: &AppState, id: &str) -> String {
    st.open
        .get(id)
        .and_then(|v| v.title.clone())
        .or_else(|| {
            st.sessions
                .iter()
                .find(|r| r.session_id == id)
                .map(|r| r.title.clone())
        })
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "Untitled".into())
}

/// Every open prompt in every profile, in a stable order (profile, then session, then prompt).
pub fn waiting<'a>(states: impl IntoIterator<Item = &'a AppState>) -> Vec<Waiting> {
    let mut out = Vec::new();
    for st in states {
        for (id, v) in &st.open {
            for p in &v.prompts {
                let text = match p.kind {
                    PromptKind::Approval => p.command.clone().or_else(|| p.description.clone()),
                    PromptKind::Clarify => p.question.clone(),
                }
                .unwrap_or_default();
                out.push(Waiting {
                    profile: st.profile.clone(),
                    session_id: id.clone(),
                    title: title_of(st, id),
                    prompt_id: p.prompt.prompt_id.clone(),
                    kind: p.kind,
                    text,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        (&a.profile, &a.session_id, &a.prompt_id).cmp(&(&b.profile, &b.session_id, &b.prompt_id))
    });
    out
}

/// Sessions working or failed (not waiting: those are in `waiting`), for the menu-bar list.
pub fn busy<'a>(states: impl IntoIterator<Item = &'a AppState>) -> Vec<Busy> {
    let mut out = Vec::new();
    for st in states {
        for (id, title, a) in st.status_items() {
            if matches!(a, Activity::Working | Activity::Error) {
                out.push(Busy {
                    profile: st.profile.clone(),
                    session_id: id,
                    title: if title.is_empty() {
                        "Untitled".into()
                    } else {
                        title
                    },
                    activity: a,
                });
            }
        }
    }
    out.sort_by(|a, b| (&a.profile, &a.title).cmp(&(&b.profile, &b.title)));
    out
}

/// The badge text: how many sessions wait on the user, or nothing.
pub fn badge(waiting: &[Waiting]) -> Option<String> {
    let sessions: HashSet<(&str, &str)> = waiting
        .iter()
        .map(|w| (w.profile.as_str(), w.session_id.as_str()))
        .collect();
    (!sessions.is_empty()).then(|| sessions.len().to_string())
}

/// Remembers which prompts were already seen, so each is notified about once.
#[derive(Debug, Default)]
pub struct Seen(HashSet<(String, String, String)>);

impl Seen {
    /// The prompts in `now` not seen before. Prompts that went away are forgotten, so a prompt id
    /// that comes back (a new turn reusing it) notifies again.
    pub fn new_since(&mut self, now: &[Waiting]) -> Vec<Waiting> {
        let key = |w: &Waiting| (w.profile.clone(), w.session_id.clone(), w.prompt_id.clone());
        let current: HashSet<_> = now.iter().map(key).collect();
        let fresh = now
            .iter()
            .filter(|w| !self.0.contains(&key(w)))
            .cloned()
            .collect();
        self.0 = current;
        fresh
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use talaria_gateway::{rpc::EventFrame, supervisor::Msg};

    use super::*;

    fn ask(st: &mut AppState, session: &str, prompt: &str, command: &str) {
        let _ = st.apply(Msg::Event {
            frame: EventFrame {
                kind: "approval.request".into(),
                payload: json!({ "prompt_id": prompt, "command": command, "choices": ["once", "deny"] }),
                session_id: Some(session.into()),
                seq: None,
                replay_epoch: None,
                authority_epoch: None,
                execution_generation: Some(1),
                admission_id: None,
            },
            replayed: false,
        });
    }

    #[test]
    fn prompts_across_profiles_count_sessions_and_notify_once_each() {
        let mut a = AppState::for_profile("default");
        let mut b = AppState::for_profile("work");
        ask(&mut a, "s1", "p1", "rm -rf build");
        ask(&mut a, "s1", "p2", "git push");
        ask(&mut b, "w1", "q1", "send_email");
        let w = waiting([&a, &b]);
        assert_eq!(w.len(), 3);
        assert_eq!(
            badge(&w).as_deref(),
            Some("2"),
            "two sessions, three prompts"
        );
        assert_eq!(w[0].text, "rm -rf build");
        assert_eq!(w[2].profile, "work");

        let mut seen = Seen::default();
        assert_eq!(seen.new_since(&w).len(), 3);
        assert!(seen.new_since(&w).is_empty(), "nothing new the second time");
        ask(&mut b, "w1", "q2", "delete_file");
        let fresh = seen.new_since(&waiting([&a, &b]));
        assert_eq!(fresh.len(), 1);
        assert_eq!(fresh[0].prompt_id, "q2");
        assert_eq!(badge(&[]), None);
    }
}
