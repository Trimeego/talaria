//! Interactive artifacts (ADR 0016 amendment): what an artifact's page asks through `window.talaria`,
//! the sheet asking the user before its actions may start sessions, and the artifact's Activity screen
//! (every data change and every session the shown page version started). Nothing a page sends is logged.

use std::collections::BTreeMap;

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use serde_json::Value;
use talaria_core::{
    artifact_bridge::{self as bridge, ArtifactAction, Request},
    artifact_page, artifacts,
};

use super::Root;
use crate::theme::THEME;
use crate::Action;

/// A run waiting for the user's yes.
#[derive(Clone)]
pub(crate) struct AskRun {
    pub id: String,
    pub version: i64,
    pub key: String,
    pub req: u64,
    pub title: String,
    pub folder: String,
    pub action: ArtifactAction,
    pub values: BTreeMap<String, Value>,
}

fn button(id: &'static str, label: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(if primary { THEME.focus } else { THEME.panel })
        .text_color(if primary { THEME.bg } else { THEME.text })
        .hover(|d| d.opacity(0.85))
        .child(label)
}

/// Who made a data change, in words.
fn actor_label(actor: &str) -> &'static str {
    match actor {
        "user" => "You, on the page",
        "task" => "A scheduled task",
        "cli" => "The command line",
        _ => "An agent",
    }
}

/// A change's path in words: `items › id t3 › done`.
fn path_label(path: &[Value]) -> String {
    if path.is_empty() {
        return "the whole data".into();
    }
    path.iter()
        .map(|s| match s {
            Value::String(k) => k.clone(),
            Value::Number(n) => format!("#{n}"),
            Value::Object(o) => o
                .iter()
                .next()
                .map(|(k, v)| format!("{k} {}", v.as_str().map_or(v.to_string(), str::to_owned)))
                .unwrap_or_default(),
            v => v.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" › ")
}

impl Root {
    /// A request from the page showing `key`. Talaria decides which artifact it is about: the one on
    /// screen, and only while its newest version is shown and loaded.
    pub(super) fn page_message(&mut self, key: String, message: String, cx: &mut Context<Self>) {
        let req = match bridge::parse(&message) {
            Ok(r) => r,
            Err((Some(req), why)) => return self.page_reply(&key, req, bridge::refused(&why), cx),
            Err((None, _)) => return,
        };
        let refuse = |this: &mut Self, why: &str, cx: &mut Context<Self>| {
            let resend = matches!(req, Request::Update { .. });
            this.page_reply(&key, req.req(), bridge::refused(why), cx);
            if resend {
                this.resend_data(&key, cx);
            }
        };
        let m = self.model.read(cx);
        let Some(open) = m.state.artifacts.open.clone() else {
            return;
        };
        let Some(f) = open.fetched.clone() else {
            return;
        };
        let id = f.artifact.id.clone();
        if artifacts::content_key(&f) != key
            || m.shown_artifact() != Some(id.as_str())
            || self.web.borrow().loaded_key() != Some(key.as_str())
        {
            return refuse(self, "This page is no longer shown.", cx);
        }
        if open.version.is_some() {
            return refuse(
                self,
                "This is an older version of the page: go to the newest to make changes.",
                cx,
            );
        }
        if open.offline {
            return refuse(
                self,
                "Talaria cannot reach this profile's Hermes, so the change was not saved.",
                cx,
            );
        }
        let allowed = m.state.artifacts.allowed(&id, f.version);
        match req.clone() {
            Request::Update { req, changes } => {
                m.dispatch(Action::PatchArtifactData {
                    id,
                    key,
                    req,
                    changes,
                });
            }
            Request::Run {
                req,
                action,
                values,
            } => {
                let Some(act) = f.actions.iter().find(|a| a.name == action).cloned() else {
                    return refuse(self, "This artifact has no such action.", cx);
                };
                let values = match bridge::check_values(&act, &values) {
                    Ok(v) => v,
                    Err(e) => return refuse(self, &e, cx),
                };
                if allowed {
                    m.dispatch(Action::RunArtifactAction {
                        id,
                        version: f.version,
                        key,
                        req,
                        action,
                        values,
                    });
                } else if self.artifact_ask.is_some() {
                    refuse(self, "Talaria is already asking about another run.", cx);
                } else {
                    self.artifact_ask = Some(AskRun {
                        id,
                        version: f.version,
                        key,
                        req,
                        title: f.artifact.title.clone(),
                        folder: f.artifact.cwd.clone(),
                        action: act,
                        values,
                    });
                    self.artifact_menu = false;
                    cx.notify();
                }
            }
        }
    }

    /// Settles the page's promise for request `req`, if that page is still loaded.
    pub(super) fn page_reply(
        &mut self,
        key: &str,
        req: u64,
        answer: Value,
        _cx: &mut Context<Self>,
    ) {
        let web = self.web.borrow();
        if web.loaded_key() == Some(key) {
            web.eval(&bridge::reply_script(req, &answer));
        }
    }

    /// Hands the page its data again (a refused change: put the box back).
    fn resend_data(&mut self, key: &str, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let Some(f) = m
            .state
            .artifacts
            .open
            .as_ref()
            .and_then(|o| o.fetched.as_ref())
        else {
            return;
        };
        if artifacts::content_key(f) != key {
            return;
        }
        let json = f.data.as_ref().map_or("null".to_owned(), |d| d.to_string());
        self.web
            .borrow()
            .eval(&artifact_page::data_update_script(&json));
    }

    /// Answers the backend queued for pages: each goes to its page if still loaded. An error for a
    /// data change sends the data again so the page shows what is saved.
    pub(super) fn deliver_page_replies(&mut self, cx: &mut Context<Self>) {
        let replies = self
            .model
            .update(cx, |m, _| std::mem::take(&mut m.state.artifacts.replies));
        for (key, req, answer) in replies {
            let failed = answer.get("ok").and_then(Value::as_bool) != Some(true);
            self.page_reply(&key, req, answer, cx);
            if failed {
                self.resend_data(&key, cx);
            }
        }
    }

    /// The user answered the sheet.
    fn answer_ask(&mut self, allow: bool, cx: &mut Context<Self>) {
        let Some(ask) = self.artifact_ask.take() else {
            return;
        };
        let m = self.model.read(cx);
        if allow {
            m.dispatch(Action::AllowArtifactActions {
                id: ask.id.clone(),
                version: ask.version,
            });
            m.dispatch(Action::RunArtifactAction {
                id: ask.id,
                version: ask.version,
                key: ask.key,
                req: ask.req,
                action: ask.action.name,
                values: ask.values,
            });
        } else {
            self.page_reply(
                &ask.key,
                ask.req,
                bridge::refused("The user did not allow this artifact to start sessions."),
                cx,
            );
        }
        cx.notify();
    }

    /// The sheet asking before an artifact's actions may start sessions.
    pub(super) fn ask_sheet(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let ask = self.artifact_ask.clone()?;
        let folder = if ask.folder.is_empty() {
            "your home folder".to_owned()
        } else {
            ask.folder.clone()
        };
        let prompt: String = ask.action.prompt.chars().take(400).collect();
        let values = if ask.values.is_empty() {
            None
        } else {
            Some(
                ask.values
                    .iter()
                    .map(|(k, v)| {
                        format!("{k}: {}", v.as_str().map_or(v.to_string(), str::to_owned))
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        };
        let line = |t: String| div().text_sm().text_color(THEME.text).child(t);
        let muted = |t: String| div().text_xs().text_color(THEME.muted).child(t);
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::Hsla::from(THEME.bg).opacity(0.6))
                .child(
                    div()
                        .id("art-ask")
                        .occlude()
                        .w(px(460.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(THEME.border)
                        .bg(THEME.bg)
                        .shadow_lg()
                        .child(
                            div()
                                .text_color(THEME.text)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Let “{}” start sessions?", ask.title)),
                        )
                        .child(line(format!(
                            "The page asks to run “{}”. That starts a background session in {folder}, \
                             which uses your tokens.",
                            ask.action.title
                        )))
                        .child(line(format!(
                            "If you allow it, this version of the page can start sessions when you click in \
                             it, up to {} an hour, until the page changes. Every run is listed under ⋯ → \
                             Activity.",
                            bridge::RUNS_PER_HOUR
                        )))
                        .child(
                            div()
                                .p_2()
                                .rounded_md()
                                .bg(THEME.panel)
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(muted("What the agent will be asked".into()))
                                .child(div().text_xs().text_color(THEME.text).child(prompt))
                                .when_some(values, |d, v| d.child(muted(format!("Values from the page: {v}")))),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .pt_1()
                                .child(button("art-ask-no", "Not now", false).on_click(cx.listener(
                                    |this, _, _, cx| this.answer_ask(false, cx),
                                )))
                                .child(
                                    button("art-ask-yes", "Allow for this artifact", true).on_click(
                                        cx.listener(|this, _, _, cx| this.answer_ask(true, cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }

    /// A header label while the artifact may start sessions: how many it started; opens Activity.
    pub(super) fn sessions_chip(
        &mut self,
        id: &str,
        version: i64,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let m = self.model.read(cx);
        if !m.state.artifacts.allowed(id, version) {
            return None;
        }
        let runs = m
            .state
            .artifacts
            .open
            .as_ref()
            .and_then(|o| o.activity.as_ref())
            .filter(|a| a.page_version == version)
            .map(|a| a.runs.len());
        let key = format!("{id}:{version}");
        if self.activity_asked.as_deref() != Some(key.as_str()) {
            self.activity_asked = Some(key);
            m.dispatch(Action::LoadArtifactActivity {
                id: id.to_owned(),
                version,
            });
        }
        let label = match runs {
            Some(1) => "Can start sessions · 1 run".to_owned(),
            Some(n) => format!("Can start sessions · {n} runs"),
            None => "Can start sessions".to_owned(),
        };
        Some(
            div()
                .id("art-sessions")
                .cursor_pointer()
                .px_2()
                .py_0p5()
                .rounded_md()
                .border_1()
                .border_color(THEME.border)
                .text_xs()
                .text_color(THEME.muted)
                .hover(|d| d.bg(THEME.panel))
                .child(label)
                .tooltip(super::sidebar_view::tip("Activity, and stop allowing"))
                .on_click(cx.listener(|this, _, _, cx| this.open_activity(cx)))
                .into_any_element(),
        )
    }

    pub(super) fn open_activity(&mut self, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        if let Some(f) = m
            .state
            .artifacts
            .open
            .as_ref()
            .and_then(|o| o.fetched.as_ref())
        {
            m.dispatch(Action::LoadArtifactActivity {
                id: f.artifact.id.clone(),
                version: f.version,
            });
        }
        self.artifact_menu = false;
        self.artifact_activity = true;
        cx.notify();
    }

    /// Every data change and session of the shown page version, newest first.
    pub(super) fn activity_sheet(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.artifact_activity {
            return None;
        }
        let model = self.model.clone();
        let m = model.read(cx);
        let open = m.state.artifacts.open.clone()?;
        let f = open.fetched.clone()?;
        let id = f.artifact.id.clone();
        let allowed = m.state.artifacts.allowed(&id, f.version);
        let activity = open.activity.filter(|a| a.page_version == f.version);
        let actions: BTreeMap<String, String> = f
            .actions
            .iter()
            .map(|a| (a.name.clone(), a.title.clone()))
            .collect();
        let ago = super::sidebar_view::ago;

        let mut rows: Vec<gpui::AnyElement> = Vec::new();
        let heading = |t: &'static str| {
            div()
                .pt_2()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(THEME.muted)
                .child(t)
        };
        match &activity {
            None => rows.push(
                div()
                    .text_sm()
                    .text_color(THEME.muted)
                    .child("Reading…")
                    .into_any_element(),
            ),
            Some(a) => {
                rows.push(heading("SESSIONS STARTED").into_any_element());
                if a.runs.is_empty() {
                    rows.push(
                        div()
                            .text_sm()
                            .text_color(THEME.muted)
                            .child("None.")
                            .into_any_element(),
                    );
                }
                for (i, r) in a.runs.iter().enumerate() {
                    let title = actions
                        .get(&r.action)
                        .cloned()
                        .unwrap_or_else(|| r.action.clone());
                    let sid = r.session_id.clone();
                    let model = model.clone();
                    rows.push(
                        div()
                            .id(SharedString::from(format!("art-run-{i}")))
                            .flex()
                            .gap_2()
                            .py_0p5()
                            .text_sm()
                            .child(div().flex_1().text_color(THEME.text).child(title))
                            .child(div().text_color(THEME.muted).child(ago(r.at)))
                            .when(!sid.is_empty(), |d| {
                                d.cursor_pointer().hover(|d| d.bg(THEME.panel)).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.artifact_activity = false;
                                        model.update(cx, |m, cx| m.close_artifact(cx));
                                        model.read(cx).dispatch(Action::Select(sid.clone()));
                                        cx.notify();
                                    }),
                                )
                            })
                            .into_any_element(),
                    );
                }
                rows.push(heading("DATA CHANGES").into_any_element());
                if a.changes.is_empty() {
                    rows.push(
                        div()
                            .text_sm()
                            .text_color(THEME.muted)
                            .child("None.")
                            .into_any_element(),
                    );
                }
                for c in &a.changes {
                    let what = if c.replaced {
                        "replaced all of the data".to_owned()
                    } else {
                        c.ops
                            .iter()
                            .take(3)
                            .map(|o| format!("{} {}", o.op, path_label(&o.path)))
                            .collect::<Vec<_>>()
                            .join("; ")
                            + &if c.ops.len() > 3 {
                                format!(" and {} more", c.ops.len() - 3)
                            } else {
                                String::new()
                            }
                    };
                    rows.push(
                        div()
                            .flex()
                            .flex_col()
                            .py_0p5()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .text_sm()
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_color(THEME.text)
                                            .child(actor_label(&c.actor)),
                                    )
                                    .child(div().text_color(THEME.muted).child(ago(c.at))),
                            )
                            .child(div().text_xs().text_color(THEME.muted).child(what))
                            .into_any_element(),
                    );
                }
            }
        }

        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::Hsla::from(THEME.bg).opacity(0.6))
                .child(
                    div()
                        .id("art-activity")
                        .occlude()
                        .w(px(500.))
                        .max_h(px(560.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .rounded_lg()
                        .border_1()
                        .border_color(THEME.border)
                        .bg(THEME.bg)
                        .shadow_lg()
                        .child(
                            div()
                                .text_color(THEME.text)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Activity of “{}”, v{}", f.artifact.title, f.version)),
                        )
                        .child(div().text_xs().text_color(THEME.muted).child(
                            "What changed its data, and the sessions it started, while this version of the page \
                             was live.",
                        ))
                        .child(
                            div()
                                .id("art-activity-list")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .flex()
                                .flex_col()
                                .children(rows),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .pt_2()
                                .child(div().flex_1().min_w_0().text_xs().text_color(THEME.muted).child(
                                    if allowed {
                                        "This version may start sessions when you click in it."
                                    } else if f.actions.is_empty() {
                                        "This page has no actions."
                                    } else {
                                        "This version may not start sessions; it asks first."
                                    },
                                ))
                                .when(allowed, |d| {
                                    let (model, id) = (model.clone(), id.clone());
                                    d.child(button("art-revoke", "Stop allowing", false).flex_none().on_click(
                                        move |_, _, cx| {
                                            model.read(cx).dispatch(Action::RevokeArtifactActions(id.clone()))
                                        },
                                    ))
                                })
                                .child(button("art-activity-done", "Done", true).flex_none().on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.artifact_activity = false;
                                        cx.notify();
                                    },
                                ))),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn paths_read_as_words() {
        assert_eq!(path_label(&[]), "the whole data");
        assert_eq!(
            path_label(&[json!("items"), json!({ "id": "t3" }), json!("done")]),
            "items › id t3 › done"
        );
        assert_eq!(path_label(&[json!("items"), json!(2)]), "items › #2");
        assert_eq!(actor_label("user"), "You, on the page");
    }
}
