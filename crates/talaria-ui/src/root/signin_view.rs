//! Settings → Sign-in helpers (ADR 0022): the user's helpers from `signin-helpers.json`, with what
//! is wrong in the file, Run / Edit / Remove for each, and a form to add or change one. The file stays
//! the source of truth: saving rewrites it, keeping helpers and fields this screen does not show.

use gpui::{div, prelude::*, Context, FontWeight, SharedString};

use super::manage_view::{field_w, link, muted, row_box};

/// The form's label column: "Arguments" on one line.
const LABEL_W: f32 = 80.;
use super::Root;
use crate::{theme::THEME, Action};

/// How long a Remove waits for its second click.
const CONFIRM_SECS: u64 = 4;

impl Root {
    pub(super) fn signin_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        // Read the file each time the screen opens: the user may have edited it.
        if !self.signin_seen {
            self.signin_seen = true;
            self.model.update(cx, |m, _| m.reload_signin_helpers());
            // `TALARIA_DEMO_SIGNIN_FORM=new|<id>` opens the form, for screenshots (run under a
            // throwaway HOME: saving writes the file).
            if std::env::var_os("TALARIA_DEMO").is_some() {
                if let Ok(f) = std::env::var("TALARIA_DEMO_SIGNIN_FORM") {
                    self.open_signin_form((f != "new").then_some(f), cx);
                    // `TALARIA_DEMO_SIGNIN_SAVE=<label>|<program>|<arguments>` fills it and saves.
                    if let Ok(v) = std::env::var("TALARIA_DEMO_SIGNIN_SAVE") {
                        let mut parts = v.splitn(3, '|');
                        for b in [&self.signin_label, &self.signin_program, &self.signin_args] {
                            let t = parts.next().unwrap_or_default().to_owned();
                            b.update(cx, |c, cx| c.set_text(&t, cx));
                        }
                        self.save_signin_form(cx);
                    }
                }
            }
        }
        let m = self.model.read(cx);
        let config = m.signins.config.clone();
        let asked: Vec<String> = m
            .signins
            .requests
            .open
            .iter()
            .map(|r| r.helper.clone())
            .collect();
        let path = crate::Model::signin_place()
            .map(|(dir, home)| {
                talaria_core::signin_helpers::home_relative(
                    &dir.join(talaria_core::signin_helpers::FILE_NAME)
                        .display()
                        .to_string(),
                    &home,
                )
            })
            .unwrap_or_default();
        let mut col = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Commands that renew your credentials, such as a cloud or password-manager sign-in. Agents \
                 in terminals cannot type a password or approve a sign-in, so when a command fails on an \
                 expired credential they can ask you to run one of these instead of being restarted. Run \
                 opens a terminal where the helper runs; it closes itself when the helper succeeds.",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(format!("Saved in {path}")),
                    )
                    .child(link("signin-reload", "Reload", THEME.muted).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.signin_note = None;
                            this.model.update(cx, |m, cx| {
                                m.reload_signin_helpers();
                                cx.notify();
                            });
                        },
                    ))),
            );
        let editing = self.signin_form.clone();
        let confirming = self
            .signin_remove
            .as_ref()
            .filter(|(_, at)| at.elapsed().as_secs() < CONFIRM_SECS)
            .map(|(id, _)| id.clone());
        for p in &config.problems {
            // A fault naming a helper ("Helper <id>: …") can be fixed by removing that helper here.
            let faulty = p
                .strip_prefix("Helper ")
                .and_then(|r| r.split_once(": "))
                .map(|(id, _)| id.to_owned())
                .filter(|id| {
                    talaria_core::signin_helpers::plain_id(id)
                        && id.parse::<usize>().is_err()
                        && config.helper(id).is_none()
                });
            let confirm = faulty.is_some() && faulty == confirming;
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(THEME.error)
                            .child(p.clone()),
                    )
                    .when_some(faulty, |d, id| {
                        let rm = id.clone();
                        d.child(
                            link(
                                format!("signin-rm-bad-{id}"),
                                if confirm {
                                    "Click again to remove"
                                } else {
                                    "Remove"
                                },
                                if confirm { THEME.error } else { THEME.muted },
                            )
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.remove_signin(&rm, cx)),
                            ),
                        )
                    }),
            );
        }
        for h in &config.helpers {
            if editing.as_ref() == Some(&Some(h.id.clone())) {
                col = col.child(self.signin_form_view(cx));
                continue;
            }
            let id = h.id.clone();
            let command = {
                let program = crate::Model::signin_place().map_or_else(
                    || h.program.display().to_string(),
                    |(_, home)| {
                        talaria_core::signin_helpers::home_relative(
                            &h.program.display().to_string(),
                            &home,
                        )
                    },
                );
                let args = talaria_core::signin_helpers::join_args(&h.argv);
                if args.is_empty() {
                    program
                } else {
                    format!("{program} {args}")
                }
            };
            let (run_id, edit_id, rm_id) = (id.clone(), id.clone(), id.clone());
            let confirm = confirming.as_deref() == Some(id.as_str());
            col = col.child(
                row_box()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(h.label.clone()),
                            )
                            .when(asked.contains(&id), |d| {
                                d.child(div().text_xs().text_color(THEME.accent).child("Asked for"))
                            })
                            .child(
                                link(format!("signin-run-{id}"), "Run", THEME.link).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.model
                                            .read(cx)
                                            .dispatch(Action::RunSignin(run_id.clone()))
                                    }),
                                ),
                            )
                            .child(
                                link(format!("signin-edit-{id}"), "Edit", THEME.muted).on_click(
                                    cx.listener(move |this, _, window, cx| {
                                        this.open_signin_form(Some(edit_id.clone()), cx);
                                        this.signin_label.update(cx, |c, _| c.focus(window));
                                    }),
                                ),
                            )
                            .child(
                                link(
                                    format!("signin-rm-{id}"),
                                    if confirm {
                                        "Click again to remove"
                                    } else {
                                        "Remove"
                                    },
                                    if confirm { THEME.error } else { THEME.muted },
                                )
                                .on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.remove_signin(&rm_id, cx)
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family("Menlo")
                            .text_color(THEME.muted)
                            .child(command),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(format!("Agents ask for it as “{id}”.")),
                    ),
            );
        }
        if config.helpers.is_empty() && editing.is_none() {
            col = col.child(muted("No helpers yet."));
        }
        match editing {
            Some(None) => col = col.child(self.signin_form_view(cx)),
            Some(Some(_)) => {}
            None => {
                col = col.child(div().flex().child(
                    link("signin-add", "Add a helper…", THEME.link).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.open_signin_form(None, cx);
                            this.signin_label.update(cx, |c, _| c.focus(window));
                        },
                    )),
                ));
            }
        }
        if editing.is_none() {
            if let Some(n) = self.signin_note.clone() {
                col = col.child(div().text_sm().text_color(THEME.error).child(n));
            }
        }
        col.into_any_element()
    }

    /// The add / edit form, filled from the helper being edited.
    fn signin_form_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let adding = matches!(self.signin_form, Some(None));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(THEME.panel)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if adding { "New helper" } else { "Change helper" }),
            )
            .child(field_w("Label", self.signin_label.clone(), LABEL_W))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().flex().flex_col().child(field_w(
                        "Program",
                        self.signin_program.clone(),
                        LABEL_W,
                    )))
                    .child(link("signin-choose", "Choose…", THEME.link).on_click(cx.listener(
                        |this, _, _, cx| this.choose_signin_program(cx),
                    ))),
            )
            .child(field_w("Arguments", self.signin_args.clone(), LABEL_W))
            .child(muted(
                "The program runs in a terminal in your home folder with these arguments. Separate \
                 arguments with spaces; quote one that holds a space. It should renew the credential \
                 where your tools already read it (a cache file, an app's own approval).",
            ))
            .when_some(self.signin_note.clone(), |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        link("signin-save", "Save", THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.save_signin_form(cx))),
                    )
                    .child(link("signin-cancel", "Cancel", THEME.muted).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.signin_form = None;
                            this.signin_note = None;
                            cx.notify();
                        },
                    ))),
            )
            .into_any_element()
    }

    /// Opens the form: empty to add a helper, or filled from helper `id`.
    pub(super) fn open_signin_form(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        let helper = id
            .as_deref()
            .and_then(|i| self.model.read(cx).signins.config.helper(i).cloned());
        let home = crate::Model::signin_place().map(|(_, h)| h);
        let (label, program, args) = match &helper {
            Some(h) => (
                h.label.clone(),
                home.as_deref().map_or_else(
                    || h.program.display().to_string(),
                    |home| {
                        talaria_core::signin_helpers::home_relative(
                            &h.program.display().to_string(),
                            home,
                        )
                    },
                ),
                talaria_core::signin_helpers::join_args(&h.argv),
            ),
            None => Default::default(),
        };
        self.signin_label.update(cx, |c, cx| c.set_text(&label, cx));
        self.signin_program
            .update(cx, |c, cx| c.set_text(&program, cx));
        self.signin_args.update(cx, |c, cx| c.set_text(&args, cx));
        self.signin_form = Some(id);
        self.signin_note = None;
        cx.notify();
    }

    pub(super) fn save_signin_form(&mut self, cx: &mut Context<Self>) {
        let Some(previous) = self.signin_form.clone() else {
            return;
        };
        let label = self.signin_label.read(cx).text().to_owned();
        let program = self.signin_program.read(cx).text().to_owned();
        let args = self.signin_args.read(cx).text().to_owned();
        let saved = self.model.update(cx, |m, cx| {
            let r = m.save_signin_helper(previous.as_deref(), &label, &program, &args);
            cx.notify();
            r
        });
        match saved {
            Ok(_) => {
                self.signin_form = None;
                self.signin_note = None;
            }
            Err(e) => self.signin_note = Some(e),
        }
        cx.notify();
    }

    fn remove_signin(&mut self, id: &str, cx: &mut Context<Self>) {
        let confirmed = self
            .signin_remove
            .as_ref()
            .is_some_and(|(i, at)| i == id && at.elapsed().as_secs() < CONFIRM_SECS);
        if !confirmed {
            self.signin_remove = Some((id.to_owned(), std::time::Instant::now()));
            // Back to "Remove" once the confirmation expires.
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(CONFIRM_SECS))
                    .await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
            cx.notify();
            return;
        }
        self.signin_remove = None;
        let id = id.to_owned();
        let r = self
            .model
            .update(cx, |m, cx| m.remove_signin_helper(&id, cx));
        self.signin_note = r.err();
        cx.notify();
    }

    /// A file picker for the program; the choice goes in the Program field (`~/…` under home).
    fn choose_signin_program(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from("Choose")),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                if let Some(p) = paths.into_iter().next() {
                    let text = crate::Model::signin_place().map_or_else(
                        || p.display().to_string(),
                        |(_, home)| {
                            talaria_core::signin_helpers::home_relative(
                                &p.display().to_string(),
                                &home,
                            )
                        },
                    );
                    let _ = this.update(cx, |t, cx| {
                        t.signin_program.update(cx, |c, cx| c.set_text(&text, cx));
                    });
                }
            }
        })
        .detach();
    }
}
