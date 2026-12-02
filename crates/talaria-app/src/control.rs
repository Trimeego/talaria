//! Answers `talaria open`, `send` and `sessions` from the control socket, on the UI thread.

use gpui::Context;
use serde_json::{json, Value};
use talaria_status::control::Request;
use talaria_ui::{Action, Model};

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

pub fn handle(m: &mut Model, req: Request, cx: &mut Context<Model>) -> Value {
    match req {
        Request::Open { session_id } => {
            if let Some(id) = session_id {
                let profile = profile_of(m, &id).unwrap_or_else(|| m.state.profile.clone());
                if profile != m.state.profile {
                    m.switch_profile(&profile, cx);
                }
                m.dispatch(Action::Select(id));
            }
            cx.activate(true);
            json!({ "ok": true, "message": "Opened Talaria." })
        }
        Request::Send {
            text,
            session_id,
            new,
        } => {
            let target = session_id
                .map(|id| {
                    (
                        profile_of(m, &id).unwrap_or_else(|| m.state.profile.clone()),
                        id,
                    )
                })
                .or_else(|| {
                    (!new)
                        .then(|| m.state.selected.clone())
                        .flatten()
                        .map(|id| (m.state.profile.clone(), id))
                });
            match target {
                Some((profile, id)) => {
                    let title = title_of(m, &profile, &id);
                    m.dispatch_to(
                        &profile,
                        Action::SendExternal {
                            session_id: id.clone(),
                            text,
                        },
                    );
                    // Handed to Talaria, which keeps it until the gateway confirms (and resends after
                    // a restart), so the CLI need not wait for the turn.
                    json!({ "ok": true, "session_id": id, "profile": profile,
                            "message": format!("Sent to “{title}” ({profile}).") })
                }
                None => {
                    m.dispatch(Action::QuickEntry { text });
                    json!({ "ok": true, "profile": m.state.profile,
                            "message": "Sent in a new session." })
                }
            }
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
            json!({ "ok": true, "sessions": sessions })
        }
    }
}
