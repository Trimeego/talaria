//! Turns what Talaria knows of the sessions into what happened since the last look, for the conductor.

use std::collections::HashMap;

use talaria_gateway::{
    prompt::{PromptKind, PromptRef},
    supervisor::ConnState,
};

use super::{speakable, Event, Pending, Target};
use crate::{
    app::AppState,
    session::{Activity, SessionView},
    transcript::{Row, TurnEnd},
};

/// A session's key: no profile or session id holds a tab.
pub fn key(profile: &str, session: &str) -> String {
    format!("{profile}\t{session}")
}

pub fn split(key: &str) -> Option<(&str, &str)> {
    key.split_once('\t')
}

/// The session on screen: what the user talks to.
pub fn focus(state: &AppState) -> Option<Target> {
    let id = state.selected.as_deref()?;
    let title = state
        .status_items()
        .into_iter()
        .find(|(i, _, _)| i == id)
        .map(|(_, t, _)| t)
        .unwrap_or_default();
    Some(target(&state.profile, id, &title))
}

fn target(profile: &str, id: &str, title: &str) -> Target {
    Target {
        key: key(profile, id),
        name: match title.trim() {
            "" => "This session".into(),
            t => t.to_owned(),
        },
    }
}

#[derive(Default)]
pub struct Watch {
    busy: HashMap<String, Target>,
    open: Vec<PromptRef>,
}

impl Watch {
    pub fn look<'a>(&mut self, states: impl IntoIterator<Item = &'a AppState>) -> Vec<Event> {
        let mut out = Vec::new();
        let mut open = Vec::new();
        for st in states {
            // What a lost connection last showed says nothing about now: the prompts it held stay
            // known, but are not new.
            let live = matches!(st.conn, Some(ConnState::Connected { .. }));
            for (id, title, activity) in st.status_items() {
                let t = target(&st.profile, &id, &title);
                let view = st.open.get(&id);
                for p in view.iter().flat_map(|v| &v.prompts) {
                    open.push(p.prompt.clone());
                    if live && !self.open.contains(&p.prompt) {
                        out.push(Event::Needs(Pending {
                            target: t.clone(),
                            prompt: p.prompt.clone(),
                            kind: p.kind,
                            // Only the command itself may be judged and read out, never a
                            // description in its place.
                            text: match p.kind {
                                PromptKind::Approval => p.command.clone(),
                                PromptKind::Clarify => p.question.clone(),
                            }
                            .unwrap_or_default(),
                            choices: p.choices.clone(),
                        }));
                    }
                }
                if !live {
                    continue;
                }
                match activity {
                    Activity::Working | Activity::NeedsInput => {
                        if self.busy.insert(t.key.clone(), t.clone()).is_none() {
                            out.push(Event::Started(t));
                        }
                    }
                    Activity::Idle | Activity::Error => {
                        if self.busy.remove(&t.key).is_some() {
                            out.push(ended(t, activity, view));
                        }
                    }
                }
            }
        }
        out.extend(
            self.open
                .iter()
                .filter(|r| !open.contains(r))
                .map(|r| Event::Settled(r.clone())),
        );
        self.open = open;
        out
    }
}

fn ended(t: Target, activity: Activity, view: Option<&SessionView>) -> Event {
    if activity == Activity::Error {
        return Event::Failed(t);
    }
    let Some(v) = view.filter(|v| v.resumed) else {
        return Event::Finished(t);
    };
    // The user stopped it: they know.
    if v.transcript.last_end == Some(TurnEnd::Interrupted) {
        return Event::Stopped(t);
    }
    let reply = v
        .transcript
        .rows
        .iter()
        .rev()
        .take_while(|r| !matches!(r, Row::User { .. }))
        .find_map(|r| match r {
            Row::Assistant { text, .. } => Some(text.as_str()),
            _ => None,
        });
    match reply.and_then(speakable::opening) {
        Some(line) => Event::Replied { target: t, line },
        None => Event::Finished(t),
    }
}
