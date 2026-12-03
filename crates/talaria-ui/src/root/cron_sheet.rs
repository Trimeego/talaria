//! The panel that slides in over the scheduled tasks to add or change one (ADR 0013): a name, when
//! it runs, a multi-line prompt (or a preset from `talaria_core::cron_tasks::PRESETS`), the model
//! and the folder it runs in. Model and folder use Hermes's command line, so they are offered for
//! this Mac's profiles only. Views only dispatch actions.

use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{
    div, prelude::*, px, Animation, AnimationExt, Context, FontWeight, SharedString, Window,
};
use talaria_core::cron_tasks::{self, JobEdit, PRESETS};
use talaria_core::manage::CronJobRow;

use super::Root;
use crate::{theme::THEME, Action};

/// The panel's width.
const WIDTH: f32 = 460.;

/// What the panel is doing, while it is open.
pub(super) struct CronSheet {
    /// A new number each time it opens, so the slide plays each time.
    serial: u64,
    /// The task being changed, as it was; None for a new one.
    job: Option<Original>,
    /// (provider, model); None for the profile's default.
    model: Option<(String, String)>,
    picker: Option<Picker>,
}

struct Original {
    id: String,
    name: String,
    schedule: String,
    model: Option<(String, String)>,
    /// The prompt when Hermes showed all of it (it shows only the first 100 characters).
    prompt: Option<String>,
    preview: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Presets,
    Models,
}

impl Root {
    pub(super) fn profile_is_local(&self, cx: &Context<Self>) -> bool {
        talaria_core::machines::split(&self.model.read(cx).state.profile)
            .1
            .is_none()
    }

    /// Opens the panel for a new task (`None`) or to change `job`.
    pub(super) fn open_cron_sheet(
        &mut self,
        job: Option<&CronJobRow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let original = job.map(|j| Original {
            id: j.job_id.clone(),
            name: j.name.clone(),
            schedule: j.schedule.clone(),
            model: match (&j.provider, &j.model) {
                (Some(p), Some(m)) if !m.is_empty() => Some((p.clone(), m.clone())),
                _ => None,
            },
            prompt: cron_tasks::preview_is_whole(&j.prompt_preview)
                .then(|| j.prompt_preview.clone()),
            preview: j.prompt_preview.clone(),
        });
        let folder = if original.is_none() {
            self.model.read(cx).new_session_cwd().unwrap_or_default()
        } else {
            String::new()
        };
        let (name, schedule, prompt) = match &original {
            Some(o) => (
                o.name.clone(),
                o.schedule.clone(),
                o.prompt.clone().unwrap_or_default(),
            ),
            None => Default::default(),
        };
        self.cron_name.update(cx, |c, cx| c.set_text(&name, cx));
        self.cron_schedule
            .update(cx, |c, cx| c.set_text(&schedule, cx));
        self.cron_prompt.update(cx, |c, cx| c.set_text(&prompt, cx));
        self.cron_folder.update(cx, |c, cx| c.set_text(&folder, cx));
        self.cron_sheet = Some(CronSheet {
            serial: SERIAL.fetch_add(1, Ordering::Relaxed),
            model: original.as_ref().and_then(|o| o.model.clone()),
            job: original,
            picker: None,
        });
        self.model.update(cx, |m, cx| {
            m.update_state(cx, |s| {
                s.manage.notes.remove("cron:new");
                s.manage.info.remove("cron:new");
            })
        });
        if self.profile_is_local(cx) {
            self.model.read(cx).dispatch(Action::LoadCronModels);
        }
        if std::env::var_os("TALARIA_DEMO").is_none() {
            self.cron_name.read(cx).focus(window);
        }
        cx.notify();
    }

    pub(super) fn close_cron_sheet(&mut self, cx: &mut Context<Self>) {
        self.cron_sheet = None;
        cx.notify();
    }

    /// Adds the task, or sends what changed on it, and closes the panel.
    pub(super) fn save_cron(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.cron_sheet.as_ref() else {
            return;
        };
        let local = self.profile_is_local(cx);
        let name = self.cron_name.read(cx).text().trim().to_owned();
        let schedule = self.cron_schedule.read(cx).text().trim().to_owned();
        let prompt = self.cron_prompt.read(cx).text().trim().to_owned();
        let folder = self.cron_folder.read(cx).text().trim().to_owned();
        let refuse = |this: &mut Self, line: &str, cx: &mut Context<Self>| {
            let line = line.to_owned();
            this.model.update(cx, |m, cx| {
                m.update_state(cx, |s| {
                    s.manage.notes.insert("cron:new".into(), line);
                })
            });
        };
        if !folder.is_empty() && !folder.starts_with('/') {
            return refuse(self, "The folder must be a full path, starting with /.", cx);
        }
        let action = match &sheet.job {
            None => {
                if name.is_empty() || schedule.is_empty() || prompt.is_empty() {
                    return refuse(self, "Fill in a name, when it runs, and a prompt.", cx);
                }
                Action::CronAdd {
                    name,
                    schedule,
                    prompt,
                    model: sheet.model.clone().filter(|_| local),
                    workdir: (local && !folder.is_empty()).then_some(folder),
                }
            }
            Some(o) => {
                if name.is_empty() || schedule.is_empty() {
                    return refuse(self, "A task needs a name and when it runs.", cx);
                }
                let edit = JobEdit {
                    name: (name != o.name).then_some(name),
                    schedule: (schedule != o.schedule).then_some(schedule),
                    // Empty keeps the prompt: Hermes shows only the start of a long one.
                    prompt: (!prompt.is_empty() && Some(&prompt) != o.prompt.as_ref())
                        .then_some(prompt),
                    model: (sheet.model != o.model)
                        .then(|| sheet.model.clone().unwrap_or_default()),
                    workdir: (!folder.is_empty()).then_some(folder),
                };
                if edit.is_empty() {
                    return self.close_cron_sheet(cx);
                }
                Action::CronEdit {
                    job_id: o.id.clone(),
                    edit,
                }
            }
        };
        self.model.read(cx).dispatch(action);
        self.close_cron_sheet(cx);
    }

    fn apply_preset(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(p) = cron_tasks::preset(id) else {
            return;
        };
        self.cron_name.update(cx, |c, cx| c.set_text(p.title, cx));
        self.cron_schedule
            .update(cx, |c, cx| c.set_text(p.schedule, cx));
        self.cron_prompt
            .update(cx, |c, cx| c.set_text(p.prompt, cx));
        if let Some(s) = self.cron_sheet.as_mut() {
            s.picker = None;
        }
        cx.notify();
    }

    /// For screenshots: a preset filled in.
    pub(super) fn apply_cron_preset_demo(&mut self, cx: &mut Context<Self>) {
        self.apply_preset("standup", cx);
    }

    /// For screenshots: the presets (true) or models list open.
    pub(super) fn cron_sheet_demo_picker(&mut self, presets: bool, cx: &mut Context<Self>) {
        self.toggle_picker(
            if presets {
                Picker::Presets
            } else {
                Picker::Models
            },
            cx,
        );
    }

    fn toggle_picker(&mut self, p: Picker, cx: &mut Context<Self>) {
        if let Some(s) = self.cron_sheet.as_mut() {
            s.picker = if s.picker == Some(p) { None } else { Some(p) };
        }
        cx.notify();
    }

    fn pick_model(&mut self, m: Option<(String, String)>, cx: &mut Context<Self>) {
        if let Some(s) = self.cron_sheet.as_mut() {
            s.model = m;
            s.picker = None;
        }
        cx.notify();
    }

    /// The panel, over the right side of the screen, sliding in when it opens.
    pub(super) fn cron_sheet_view(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let sheet = self.cron_sheet.as_ref()?;
        let local = self.profile_is_local(cx);
        let manage = &self.model.read(cx).state.manage;
        let note = manage.notes.get("cron:new").cloned();
        let models = manage.cron_models.clone();
        let editing = sheet.job.as_ref();
        let title = if editing.is_some() {
            "Change scheduled task"
        } else {
            "New scheduled task"
        };
        let picker = sheet.picker;
        let model_label = match &sheet.model {
            Some((p, m)) => {
                let name = models
                    .as_ref()
                    .and_then(|o| o.providers.iter().find(|x| &x.slug == p))
                    .map_or(p.as_str(), |x| x.name.as_str())
                    .to_owned();
                format!("{m} · {name}")
            }
            None => "The profile's default model".to_owned(),
        };
        let prompt_hint = match editing {
            Some(o) if o.prompt.is_none() => Some(format!(
                "Leave empty to keep the current prompt. Hermes shows only its start: “{}”",
                o.preview
            )),
            _ => None,
        };

        let presets = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(dropdown(
                "cron-presets",
                "Start from a preset",
                "Fills in the name, when and the prompt; change them as you like.",
                picker == Some(Picker::Presets),
                cx.listener(|this, _, _, cx| this.toggle_picker(Picker::Presets, cx)),
            ))
            .when(picker == Some(Picker::Presets), |d| {
                d.child(menu_box().children(PRESETS.iter().map(|p| {
                    let id = p.id;
                    div()
                        .id(SharedString::from(format!("preset-{id}")))
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .hover(|d| d.bg(THEME.panel))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(p.title),
                                )
                                .child(div().text_xs().text_color(THEME.muted).child(p.schedule)),
                        )
                        .child(div().text_xs().text_color(THEME.muted).child(p.blurb))
                        .on_click(cx.listener(move |this, _, _, cx| this.apply_preset(id, cx)))
                })))
            });

        let model_picker = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(label("Model"))
            .child(dropdown(
                "cron-model",
                model_label,
                "",
                picker == Some(Picker::Models),
                cx.listener(|this, _, _, cx| this.toggle_picker(Picker::Models, cx)),
            ))
            .when(picker == Some(Picker::Models), |d| {
                let current = sheet.model.clone();
                let mut list = menu_box()
                    .id("cron-model-list")
                    .max_h(px(280.))
                    .overflow_y_scroll()
                    .child(option(
                        "model-default".into(),
                        "The profile's default model",
                        current.is_none(),
                        cx.listener(|this, _, _, cx| this.pick_model(None, cx)),
                    ));
                match &models {
                    None => {
                        list = list.child(div().px_3().py_2().child(muted_text("Loading models…")))
                    }
                    Some(o) => {
                        for p in &o.providers {
                            list = list.child(
                                div()
                                    .px_3()
                                    .pt_2()
                                    .text_xs()
                                    .text_color(THEME.muted)
                                    .child(p.name.clone()),
                            );
                            for m in &p.models {
                                let pick = (p.slug.clone(), m.clone());
                                let on = current.as_ref() == Some(&pick);
                                list = list.child(option(
                                    format!("model-{}-{m}", p.slug),
                                    m.clone(),
                                    on,
                                    cx.listener(move |this, _, _, cx| {
                                        this.pick_model(Some(pick.clone()), cx)
                                    }),
                                ));
                            }
                        }
                    }
                }
                d.child(list)
            });

        let body = div()
            .flex()
            .flex_col()
            .gap_4()
            .when(editing.is_none(), |d| d.child(presets))
            .child(field_col("Name", self.cron_name.clone(), None))
            .child(field_col(
                "When",
                self.cron_schedule.clone(),
                Some("For example: every 2h, weekdays at 9am, every monday 9am, 0 9 * * * (cron), or in 30m (once).".into()),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label("Prompt"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_h(px(180.))
                            .px_2()
                            .py_2()
                            .rounded_md()
                            .bg(THEME.bg)
                            .border_1()
                            .border_color(THEME.border)
                            .text_sm()
                            .child(self.cron_prompt.clone()),
                    )
                    .child(muted_text(
                        prompt_hint.unwrap_or_else(|| "Return adds a line.".to_owned()),
                    )),
            )
            .when(local, |d| {
                d.child(model_picker).child(field_col(
                    "Folder",
                    self.cron_folder.clone(),
                    Some(if editing.is_some() {
                        "Leave empty to keep its folder. A task in a project's folder shows on that project's card.".into()
                    } else {
                        "Where it runs. A task in a project's folder shows on that project's card.".into()
                    }),
                ))
            })
            .when(!local, |d| {
                d.child(muted_text(
                    "Choosing a model or folder, and Run now, are for profiles on this Mac: they use Hermes's command line.",
                ))
            });

        let save_label = if editing.is_some() {
            "Save"
        } else {
            "Add task"
        };
        let panel = div()
            .id(SharedString::from(format!("cron-sheet-{}", sheet.serial)))
            .occlude()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(WIDTH))
            .max_w_full()
            .flex()
            .flex_col()
            .bg(THEME.bg)
            .border_l_1()
            .border_color(THEME.border)
            .shadow_lg()
            .child(
                div()
                    .flex_none()
                    .px_5()
                    .py_3()
                    .border_b_1()
                    .border_color(THEME.border)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .id("cron-sheet-close")
                            .cursor_pointer()
                            .text_sm()
                            .text_color(THEME.muted)
                            .hover(|d| d.text_color(THEME.text))
                            .child("Cancel")
                            .on_click(cx.listener(|this, _, _, cx| this.close_cron_sheet(cx))),
                    ),
            )
            .child(
                div()
                    .id("cron-sheet-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_5()
                    .py_4()
                    .child(body),
            )
            .child(
                div()
                    .flex_none()
                    .px_5()
                    .py_3()
                    .border_t_1()
                    .border_color(THEME.border)
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .id("cron-save")
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(THEME.user_bg)
                            .text_color(THEME.text)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_sm()
                            .child(save_label)
                            .on_click(cx.listener(|this, _, _, cx| this.save_cron(cx))),
                    )
                    .when_some(note, |d, n| {
                        d.child(div().flex_1().text_sm().text_color(THEME.error).child(n))
                    }),
            );
        Some(
            panel
                .with_animation(
                    SharedString::from(format!("cron-sheet-slide-{}", sheet.serial)),
                    Animation::new(std::time::Duration::from_millis(200))
                        .with_easing(gpui::ease_out_quint()),
                    |el, t| el.right(px(-WIDTH * (1. - t))),
                )
                .into_any_element(),
        )
    }
}

fn label(text: &str) -> gpui::Div {
    div()
        .text_sm()
        .text_color(THEME.muted)
        .child(text.to_owned())
}

fn muted_text(text: impl Into<SharedString>) -> gpui::Div {
    div().text_xs().text_color(THEME.muted).child(text.into())
}

/// A labelled field over its whole width, with a hint under it.
fn field_col(
    name: &str,
    input: gpui::Entity<crate::composer::Composer>,
    hint: Option<SharedString>,
) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(label(name))
        .child(
            div()
                .flex()
                .flex_col()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(THEME.bg)
                .border_1()
                .border_color(THEME.border)
                .text_sm()
                .child(input),
        )
        .when_some(hint, |d, h| d.child(muted_text(h)))
}

fn dropdown(
    id: &'static str,
    text: impl Into<SharedString>,
    hint: &'static str,
    open: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .id(id)
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(THEME.border)
                .hover(|d| d.bg(THEME.panel))
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w_0().text_sm().child(text.into()))
                .child(div().text_xs().text_color(THEME.muted).child(if open {
                    "▴"
                } else {
                    "▾"
                }))
                .on_click(on_click),
        )
        .when(!hint.is_empty(), |d| d.child(muted_text(hint)))
}

fn menu_box() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .p_1()
        .rounded_md()
        .border_1()
        .border_color(THEME.border)
        .bg(THEME.bg)
}

fn option(
    id: String,
    text: impl Into<SharedString>,
    on: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded_md()
        .text_sm()
        .hover(|d| d.bg(THEME.panel))
        .when(on, |d| d.font_weight(FontWeight::SEMIBOLD))
        .child(text.into())
        .on_click(on_click)
}
