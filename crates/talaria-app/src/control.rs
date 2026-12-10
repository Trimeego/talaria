//! Answers `talaria open`, `send` and `sessions` from the control socket, on the UI thread.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
};

use gpui::Context;
use serde_json::{json, Value};
use talaria_status::control::Request;
use talaria_ui::{Action, Model};
use tokio::sync::oneshot;

/// What the control socket is told: an answer now, or one the backend gives when it has acted.
pub enum Reply {
    Now(Value),
    Later(oneshot::Receiver<Value>),
}

static NEXT: AtomicU64 = AtomicU64::new(1);
static WAITING: Mutex<Option<HashMap<u64, oneshot::Sender<Value>>>> = Mutex::new(None);

pub fn ticket() -> (u64, oneshot::Receiver<Value>) {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    WAITING
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .insert(id, tx);
    (id, rx)
}

/// The backend's answer for a ticket. A ticket answered twice, or never asked for, is ignored.
pub fn finish(ticket: u64, v: Value) {
    let tx = WAITING
        .lock()
        .unwrap()
        .as_mut()
        .and_then(|m| m.remove(&ticket));
    if let Some(tx) = tx {
        let _ = tx.send(v);
    }
}

fn unknown(id: &str) -> Value {
    json!({ "ok": false, "error": format!(
        "No profile lists a session {id}; `talaria sessions` shows the ones Talaria knows."
    ) })
}

/// Which profile knows `session_id` (listed, scheduled or open), if any.
fn profile_of(m: &Model, session_id: &str) -> Option<String> {
    m.all_states()
        .find(|st| {
            st.open.contains_key(session_id)
                || st
                    .sessions
                    .iter()
                    .chain(st.scheduled.iter())
                    .chain(st.archived.iter())
                    .any(|r| r.session_id == session_id)
        })
        .map(|st| st.profile.clone())
}

fn title_of(m: &Model, profile: &str, session_id: &str) -> String {
    m.all_states()
        .filter(|st| st.profile == profile)
        .flat_map(|st| st.sessions.iter().chain(st.scheduled.iter()))
        .find(|r| r.session_id == session_id)
        .map(|r| r.title.clone())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| session_id.to_owned())
}

pub fn handle(m: &mut Model, req: Request, cx: &mut Context<Model>) -> Reply {
    match req {
        Request::Open { session_id } => {
            if let Some(id) = session_id {
                let Some(profile) = profile_of(m, &id) else {
                    return Reply::Now(unknown(&id));
                };
                if profile != m.state.profile {
                    m.switch_profile(&profile, cx);
                }
                m.dispatch(Action::Select(id));
            }
            cx.activate(true);
            Reply::Now(json!({ "ok": true, "message": "Opened Talaria." }))
        }
        Request::Screen { screen } => {
            let Some(p) = talaria_core::manage::Panel::from_slug(&screen) else {
                return Reply::Now(json!({ "ok": false, "error": "no such screen" }));
            };
            m.dispatch(Action::ShowPanel(Some(p)));
            cx.activate(true);
            Reply::Now(json!({ "ok": true }))
        }
        Request::Send {
            text,
            session_id,
            new,
        } => {
            let target = match session_id {
                Some(id) => match profile_of(m, &id) {
                    Some(p) => Some((p, id)),
                    None => return Reply::Now(unknown(&id)),
                },
                None if !new => m
                    .state
                    .selected
                    .clone()
                    .map(|id| (m.state.profile.clone(), id)),
                None => None,
            };
            let (t, rx) = ticket();
            let (profile, id) = match target {
                Some((p, id)) => (p, Some(id)),
                None => (m.state.profile.clone(), None),
            };
            let title = id.as_deref().map(|i| title_of(m, &profile, i));
            m.dispatch_to(
                &profile,
                Action::SendExternal {
                    session_id: id,
                    text,
                    ticket: t,
                },
            );
            // The backend answers with ok/error; the wording is added here, where titles are known.
            let (tx, out) = oneshot::channel();
            tokio::spawn(async move {
                let mut v = rx.await.unwrap_or_else(
                    |_| json!({ "ok": false, "error": "Talaria stopped before sending" }),
                );
                if let (Some(t), true) = (title, v["ok"] == true) {
                    v["message"] = json!(format!("Sent to “{t}” ({profile})."));
                }
                let _ = tx.send(v);
            });
            Reply::Later(out)
        }
        Request::AgentEvent(e) => {
            // Without a buddy nothing needs to know.
            if m.buddy.registered() {
                m.agents.hear(&e, std::time::Instant::now());
                if m.buddy.config.assigned.keys().any(|k| k.starts_with("t:")) {
                    cx.notify();
                }
            }
            Reply::Now(json!({ "ok": true }))
        }
        Request::SigninHelpers => {
            m.reload_signin_helpers();
            let helpers: Vec<Value> = m
                .signins
                .config
                .helpers
                .iter()
                .map(|h| json!({ "id": h.id, "label": h.label }))
                .collect();
            // Faults name a helper and its kind of fault only, never the file's text.
            let problems = &m.signins.config.problems;
            Reply::Now(json!({ "ok": true, "helpers": helpers, "problems": problems }))
        }
        Request::RequestSignin {
            helper,
            reason,
            terminal,
            wait,
        } => {
            m.reload_signin_helpers();
            let Some(h) = m.signins.config.helper(&helper).cloned() else {
                return Reply::Now(json!({ "ok": false, "error": format!(
                    "The user has no sign-in helper “{helper}”; talaria_signin_helpers lists theirs."
                ) }));
            };
            let pane = terminal.as_deref().and_then(|p| m.signin_pane_name(p));
            let (fresh, rx) = m.ask_signin(&h, reason, terminal, wait, cx);
            // Only while the window is not in front: otherwise the request is right there.
            #[cfg(target_os = "macos")]
            if fresh && cx.active_window().is_none() {
                crate::macos::notify_signin(&h.label, pane.as_deref());
            }
            let _ = (fresh, pane);
            match rx {
                Some(rx) => {
                    let (tx, out) = oneshot::channel();
                    tokio::spawn(async move {
                        let v = rx.await.unwrap_or_else(
                            |_| json!({ "ok": false, "error": "Talaria stopped before the sign-in" }),
                        );
                        let _ = tx.send(v);
                    });
                    Reply::Later(out)
                }
                None => Reply::Now(json!({ "ok": true, "message": "Asked the user." })),
            }
        }
        Request::SigninDone { helper, exit } => {
            m.signin_finished(&helper, exit, cx);
            Reply::Now(json!({ "ok": true }))
        }
        Request::Sessions => {
            let mut rows: Vec<(f64, Value)> = m
                .all_states()
                .flat_map(|st| {
                    st.sessions.iter().map(move |r| {
                        let state = talaria_status::State::from(st.activity_of(r));
                        (
                            r.last_active_at.unwrap_or(0.0),
                            json!({
                                "profile": st.profile, "session_id": r.session_id,
                                "title": r.title, "state": state.as_str(),
                                "last_active_at": r.last_active_at, "pinned": r.pinned,
                            }),
                        )
                    })
                })
                .collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            let sessions: Vec<Value> = rows.into_iter().take(50).map(|(_, v)| v).collect();
            Reply::Now(json!({ "ok": true, "sessions": sessions }))
        }
    }
}
