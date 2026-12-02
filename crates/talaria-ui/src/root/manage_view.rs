//! The management screens that replace the conversation: Inbox, scheduled tasks, skills, tools and MCP
//! servers. They only read core state and dispatch actions.

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::manage::{self, Load, Panel};

use super::Root;
use crate::{theme::THEME, Action};

/// A small text button.
fn link(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    color: gpui::Rgba,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .cursor_pointer()
        .px_1()
        .text_sm()
        .text_color(color)
        .hover(|d| d.text_color(THEME.text))
        .child(label.into())
}

fn muted(text: impl Into<SharedString>) -> gpui::Div {
    div().text_sm().text_color(THEME.muted).child(text.into())
}

fn row_box() -> gpui::Div {
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(THEME.border)
        .flex()
        .flex_col()
        .gap_1()
}

/// Loading, failed, or what to draw for the loaded value.
fn loaded<T>(
    l: &Load<T>,
    what: &str,
    draw: impl FnOnce(&T) -> gpui::AnyElement,
) -> gpui::AnyElement {
    match l {
        Load::Idle | Load::Loading => muted(format!("Loading {what}…")).into_any_element(),
        Load::Failed(e) => div()
            .text_sm()
            .text_color(THEME.error)
            .child(format!("Could not load {what}: {e}"))
            .into_any_element(),
        Load::Ready(t) => draw(t),
    }
}

impl Root {
    /// The sidebar's list of management screens, with the Inbox's count of new runs.
    pub(super) fn manage_nav(&self, cx: &mut Context<Self>) -> gpui::Div {
        let state = &self.model.read(cx).state;
        let current = state.manage.panel;
        let new_runs = state.inbox_new();
        div()
            .px_2()
            .py_1()
            .border_t_1()
            .border_color(THEME.border)
            .flex()
            .flex_col()
            .children(Panel::NAV.into_iter().map(|p| {
                let active = current == Some(p);
                let model = self.model.clone();
                div()
                    .id(SharedString::from(format!("nav-{}", p.label())))
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .when(active, |d| d.bg(THEME.panel).text_color(THEME.text))
                    .when(!active, |d| {
                        d.text_color(THEME.muted)
                            .hover(|d| d.text_color(THEME.text))
                    })
                    .child(p.label())
                    .when(p == Panel::Inbox && new_runs > 0, |d| {
                        d.child(
                            div()
                                .px_1()
                                .rounded_md()
                                .text_xs()
                                .bg(THEME.accent)
                                .text_color(THEME.bg)
                                .child(format!("{new_runs} new")),
                        )
                    })
                    .on_click(move |_, _, cx| {
                        let target = if active { None } else { Some(p) };
                        model.read(cx).dispatch(Action::ShowPanel(target));
                    })
            }))
    }

    pub(super) fn manage_view(&mut self, panel: Panel, cx: &mut Context<Self>) -> gpui::AnyElement {
        let model = self.model.clone();
        let (m_reload, m_close) = (model.clone(), model.clone());
        let body = match panel {
            Panel::Inbox => self.inbox_view(cx),
            Panel::Scheduled => self.scheduled_view(cx),
            Panel::Skills => self.skills_view(cx),
            Panel::Tools => self.tools_view(cx),
            Panel::Mcp => self.mcp_view(cx),
            Panel::Commands => self.commands_view(cx),
        };
        div()
            .flex_1()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .px_6()
                    .py_3()
                    .border_b_1()
                    .border_color(THEME.border)
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(panel.label()),
                    )
                    .child(
                        link("manage-reload", "Reload", THEME.muted).on_click(move |_, _, cx| {
                            m_reload.read(cx).dispatch(Action::ReloadPanel)
                        }),
                    )
                    .child(
                        link("manage-close", "Back to conversation", THEME.link).on_click(
                            move |_, _, cx| m_close.read(cx).dispatch(Action::ShowPanel(None)),
                        ),
                    ),
            )
            .child(
                div()
                    .id("manage-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .px_6()
                    .py_4()
                    .child(div().max_w(px(760.)).flex().flex_col().gap_2().child(body)),
            )
            .into_any_element()
    }

    fn inbox_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let state = &self.model.read(cx).state;
        let runs = manage::inbox(&state.scheduled, state.manage.inbox_prev);
        if runs.is_empty() {
            return muted(
                "No scheduled-task runs yet. When a scheduled task runs, its conversation lands here.",
            )
            .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(muted(
                "Conversations started by scheduled tasks, newest first.",
            ))
            .children(runs.into_iter().map(|(r, new)| {
                let model = self.model.clone();
                let id = r.session_id.clone();
                let title = if r.title.is_empty() {
                    "Untitled run".to_owned()
                } else {
                    r.title.clone()
                };
                row_box()
                    .id(SharedString::from(format!("run-{id}")))
                    .cursor_pointer()
                    .hover(|d| d.bg(THEME.panel))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(new, |d| {
                                d.child(div().size(px(6.)).rounded_full().bg(THEME.accent))
                            })
                            .child(div().flex_1().child(title))
                            .when(r.running, |d| {
                                d.child(div().text_xs().text_color(THEME.working).child("Running"))
                            }),
                    )
                    .when_some(r.preview.clone().filter(|p| !p.is_empty()), |d, p| {
                        d.child(muted(p))
                    })
                    .on_click(move |_, _, cx| model.read(cx).dispatch(Action::Select(id.clone())))
            }))
            .into_any_element()
    }

    fn scheduled_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let manage = self.model.read(cx).state.manage.clone();
        let adding = manage.busy.contains("cron:new");
        let add_note = manage.notes.get("cron:new").cloned();
        let form = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(THEME.panel)
            .child(div().font_weight(FontWeight::SEMIBOLD).child("New scheduled task"))
            .child(field("Name", self.cron_name.clone()))
            .child(field("When", self.cron_schedule.clone()))
            .child(muted(
                "For example: every 2h, weekdays at 9am, every monday 9am, 0 9 * * * (cron), or in 30m (once).",
            ))
            .child(field("Prompt", self.cron_prompt.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        link("cron-add", if adding { "Adding…" } else { "Add task" }, THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.add_cron(cx))),
                    )
                    .when_some(add_note, |d, n| {
                        d.child(div().text_sm().text_color(THEME.error).child(n))
                    }),
            )
            .child(muted(
                "Results stay in Talaria (the Inbox). Delivery to chat apps is set up in Hermes.",
            ));
        let confirm = self.confirm_remove.clone();
        let list = loaded(&manage.cron, "scheduled tasks", |jobs| {
            if jobs.is_empty() {
                return muted("No scheduled tasks in this profile.").into_any_element();
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(jobs.iter().map(|j| {
                    let key = format!("cron:{}", j.job_id);
                    let busy = manage.busy.contains(&key);
                    let note = manage.notes.get(&key).cloned();
                    let state = manage::job_state(j);
                    let state_color = match state.as_str() {
                        "Last run failed" => THEME.error,
                        "Running" => THEME.working,
                        _ => THEME.muted,
                    };
                    let mut when = format!("When: {}", j.schedule);
                    if let Some(n) = j.next_run_at.as_deref().filter(|_| j.enabled) {
                        when.push_str(&format!(" · next {}", manage::short_time(n)));
                    }
                    if let Some(l) = j.last_run_at.as_deref() {
                        when.push_str(&format!(" · last {}", manage::short_time(l)));
                    }
                    let error = j
                        .last_error
                        .clone()
                        .or_else(|| j.last_fire_error.clone())
                        .or_else(|| j.last_delivery_error.clone());
                    let (m1, m2) = (self.model.clone(), cx.entity());
                    let (id1, id2) = (j.job_id.clone(), j.job_id.clone());
                    let enabled = j.enabled;
                    let confirming = confirm.as_deref() == Some(key.as_str());
                    row_box()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .flex_1()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(j.name.clone()),
                                )
                                .child(div().text_xs().text_color(state_color).child(state))
                                .when(busy, |d| d.child(muted("Working…")))
                                .when(!busy, |d| {
                                    d.child(
                                        link(
                                            format!("cron-toggle-{id1}"),
                                            if enabled { "Pause" } else { "Resume" },
                                            THEME.link,
                                        )
                                        .on_click(
                                            move |_, _, cx| {
                                                m1.read(cx).dispatch(Action::CronJob {
                                                    action: if enabled {
                                                        "pause"
                                                    } else {
                                                        "resume"
                                                    }
                                                    .into(),
                                                    job_id: id1.clone(),
                                                })
                                            },
                                        ),
                                    )
                                    .child(
                                        link(
                                            format!("cron-remove-{id2}"),
                                            if confirming {
                                                "Remove for good?"
                                            } else {
                                                "Remove"
                                            },
                                            THEME.error,
                                        )
                                        .on_click(
                                            move |_, _, cx| {
                                                let key = format!("cron:{id2}");
                                                let id = id2.clone();
                                                m2.update(cx, |this, cx| {
                                                    this.confirm_then(key, cx, move |this, cx| {
                                                        this.model.read(cx).dispatch(
                                                            Action::CronJob {
                                                                action: "remove".into(),
                                                                job_id: id,
                                                            },
                                                        )
                                                    })
                                                })
                                            },
                                        ),
                                    )
                                }),
                        )
                        .child(muted(when))
                        .when(!j.prompt_preview.is_empty(), |d| {
                            d.child(muted(format!("Prompt: {}", j.prompt_preview)))
                        })
                        .when_some(error, |d, e| {
                            d.child(div().text_sm().text_color(THEME.error).child(e))
                        })
                        .when_some(note, |d, n| {
                            d.child(div().text_sm().text_color(THEME.error).child(n))
                        })
                        .into_any_element()
                }))
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(list)
            .child(form)
            .into_any_element()
    }

    fn skills_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let state = &self.model.read(cx).state;
        let manage = state.manage.clone();
        let selected = state.selected.clone();
        let has_session = selected.is_some();
        let reload_model = self.model.clone();
        let reloading = manage.busy.contains("skills");
        let body =
            loaded(&manage.skills, "skills", |cats| {
                if cats.is_empty() {
                    return muted("No skills are installed in this profile.").into_any_element();
                }
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(cats.iter().map(|(cat, names)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(THEME.muted)
                                    .child(cat.replace('-', " ").to_uppercase()),
                            )
                            .child(div().flex().flex_wrap().gap_2().children(names.iter().map(
                                |n| {
                                    let name = n.clone();
                                    let root = cx.entity();
                                    div()
                                        .id(SharedString::from(format!("skill-{n}")))
                                        .cursor_pointer()
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(THEME.border)
                                        .text_sm()
                                        .hover(|d| d.bg(THEME.panel))
                                        .child(format!("/{n}"))
                                        .on_click(move |_, _, cx| {
                                            let name = name.clone();
                                            root.update(cx, |this, cx| this.use_skill(&name, cx));
                                        })
                                },
                            )))
                    }))
                    .into_any_element()
            });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(muted(if has_session {
                        "Click a skill to put its command in the open conversation's message box."
                    } else {
                        "Click a skill to start a new conversation with its command."
                    }))
                    // Hermes scopes a rescan to a session's profile and project, and refuses one without.
                    .when_some(selected, |d, sid| {
                        d.child(
                            link(
                                "skills-rescan",
                                if reloading {
                                    "Rescanning…"
                                } else {
                                    "Rescan skill folders"
                                },
                                THEME.link,
                            )
                            .on_click(move |_, _, cx| {
                                reload_model.read(cx).dispatch(Action::ReloadSkills {
                                    session_id: sid.clone(),
                                })
                            }),
                        )
                    }),
            )
            .when_some(manage.notes.get("skills").cloned(), |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .child(body)
            .into_any_element()
    }

    fn tools_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let manage = self.model.read(cx).state.manage.clone();
        let body = loaded(&manage.toolsets, "toolsets", |rows| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .children(rows.iter().map(|t| {
                    let key = format!("toolset:{}", t.name);
                    let busy = manage.busy.contains(&key);
                    let note = manage.notes.get(&key).cloned();
                    let model = self.model.clone();
                    let (name, on) = (t.name.clone(), t.enabled);
                    let count = match t
                        .tools
                        .as_ref()
                        .map(Vec::len)
                        .unwrap_or(t.tool_count as usize)
                    {
                        1 => "1 tool".to_owned(),
                        n => format!("{n} tools"),
                    };
                    div()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(THEME.border)
                        .flex()
                        .items_start()
                        .gap_3()
                        .child(
                            div()
                                .id(SharedString::from(format!("ts-{name}")))
                                .cursor_pointer()
                                .w(px(64.))
                                .flex_none()
                                .text_sm()
                                .text_color(if on { THEME.ok } else { THEME.muted })
                                .child(if busy {
                                    "…"
                                } else if on {
                                    "● On"
                                } else {
                                    "○ Off"
                                })
                                .when(!busy, |d| {
                                    d.on_click(move |_, _, cx| {
                                        model.read(cx).dispatch(Action::SetToolset {
                                            name: name.clone(),
                                            enabled: !on,
                                        })
                                    })
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(t.name.clone()),
                                        )
                                        .child(muted(count)),
                                )
                                .when(!t.description.is_empty(), |d| {
                                    d.child(muted(t.description.clone()))
                                })
                                .when_some(note, |d, n| {
                                    d.child(div().text_sm().text_color(THEME.error).child(n))
                                }),
                        )
                }))
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Toolsets this profile's agent may use. A change applies to conversations started after it.",
            ))
            .child(body)
            .into_any_element()
    }

    fn mcp_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let manage = self.model.read(cx).state.manage.clone();
        let confirm = self.confirm_remove.clone();
        let body = loaded(&manage.mcp, "MCP servers", |servers| {
            if servers.is_empty() {
                return muted(
                    "No MCP servers are configured in this profile. Adding one from Talaria is not built yet; \
                     `hermes mcp add` in a terminal works, and it shows here after Reload.",
                )
                .into_any_element();
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(servers.iter().map(|s| {
                    let name = s.summary.name.clone();
                    let key = format!("mcp:{name}");
                    let busy = manage.busy.contains(&key);
                    let note = manage.notes.get(&key).cloned();
                    let state = s.state();
                    let failed = state.starts_with("Failed");
                    let target = s
                        .summary
                        .url
                        .clone()
                        .or_else(|| s.summary.command.clone())
                        .unwrap_or_default();
                    let from_plugin = s.summary.plugin.clone();
                    let (m1, root) = (self.model.clone(), cx.entity());
                    let (n1, n2) = (name.clone(), name.clone());
                    let confirming = confirm.as_deref() == Some(key.as_str());
                    row_box()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .flex_1()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(name.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if failed { THEME.error } else { THEME.muted })
                                        .child(state),
                                )
                                .when(busy, |d| d.child(muted("Working…")))
                                .when(!busy, |d| {
                                    d.child(
                                        link(format!("mcp-test-{n1}"), "Test", THEME.link)
                                            .on_click(move |_, _, cx| {
                                                m1.read(cx).dispatch(Action::McpTest(n1.clone()))
                                            }),
                                    )
                                    .when(
                                        from_plugin.is_none(),
                                        |d| {
                                            d.child(
                                                link(
                                                    format!("mcp-remove-{n2}"),
                                                    if confirming {
                                                        "Remove for good?"
                                                    } else {
                                                        "Remove"
                                                    },
                                                    THEME.error,
                                                )
                                                .on_click(move |_, _, cx| {
                                                    let name = n2.clone();
                                                    root.update(cx, |this, cx| {
                                                        this.confirm_then(
                                                            format!("mcp:{name}"),
                                                            cx,
                                                            move |this, cx| {
                                                                this.model.read(cx).dispatch(
                                                                    Action::McpRemove(name),
                                                                )
                                                            },
                                                        )
                                                    })
                                                }),
                                            )
                                        },
                                    )
                                }),
                        )
                        .child(muted(format!("{} · {}", s.summary.transport, target)))
                        .when_some(from_plugin, |d, p| {
                            d.child(muted(format!("From the {p} plugin.")))
                        })
                        .when_some(note, |d, n| {
                            let ok = n.starts_with("Connected");
                            d.child(
                                div()
                                    .text_sm()
                                    .text_color(if ok { THEME.ok } else { THEME.error })
                                    .child(n),
                            )
                        })
                        .into_any_element()
                }))
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Servers that give this profile's agent more tools. Secrets are never shown.",
            ))
            .child(body)
            .into_any_element()
    }

    fn commands_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let manage = self.model.read(cx).state.manage.clone();
        let skills_model = self.model.clone();
        let body = loaded(&manage.commands, "commands", |c| {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .children(c.categories.iter().map(|(cat, pairs)| {
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .pb_1()
                                .text_xs()
                                .text_color(THEME.muted)
                                .child(cat.to_uppercase()),
                        )
                        .children(pairs.iter().map(|(cmd, desc)| {
                            let root = cx.entity();
                            // What goes in the box: the command's name, ready for its argument.
                            let name = cmd.split_whitespace().next().unwrap_or(cmd).to_owned();
                            div()
                                .id(SharedString::from(format!("cmd-{cat}-{cmd}")))
                                .cursor_pointer()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .flex()
                                .gap_3()
                                .hover(|d| d.bg(THEME.panel))
                                .child(
                                    div()
                                        .w(px(220.))
                                        .flex_none()
                                        .text_sm()
                                        .font_family(crate::theme::MONO)
                                        .child(cmd.clone()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .text_sm()
                                        .text_color(THEME.muted)
                                        .child(desc.clone()),
                                )
                                .on_click(move |_, _, cx| {
                                    let name = name.clone();
                                    root.update(cx, |this, cx| {
                                        this.use_skill(name.trim_start_matches('/'), cx)
                                    });
                                })
                        }))
                }))
                .child(
                    link(
                        "cmd-skills",
                        format!("{} skills are commands too: see Skills", c.skill_count),
                        THEME.link,
                    )
                    .on_click(move |_, _, cx| {
                        skills_model
                            .read(cx)
                            .dispatch(Action::ShowPanel(Some(Panel::Skills)))
                    }),
                )
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Every command Hermes offers here. Click one to put it in the message box. Commands that only \
                 make sense in a terminal are left out.",
            ))
            .child(body)
            .into_any_element()
    }

    /// First click arms a destructive action for four seconds; a second click within them runs it.
    fn confirm_then(
        &mut self,
        key: String,
        cx: &mut Context<Self>,
        run: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        if self.confirm_remove.as_deref() == Some(key.as_str()) {
            self.confirm_remove = None;
            run(self, cx);
        } else {
            self.confirm_remove = Some(key.clone());
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(4))
                    .await;
                let _ = this.update(cx, |t, cx| {
                    if t.confirm_remove.as_deref() == Some(key.as_str()) {
                        t.confirm_remove = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    /// Reads the three form fields and adds the task when all are filled.
    pub(super) fn add_cron(&mut self, cx: &mut Context<Self>) {
        let name = self.cron_name.read(cx).text().trim().to_owned();
        let schedule = self.cron_schedule.read(cx).text().trim().to_owned();
        let prompt = self.cron_prompt.read(cx).text().trim().to_owned();
        if name.is_empty() || schedule.is_empty() || prompt.is_empty() {
            self.model.update(cx, |m, cx| {
                m.update_state(cx, |s| {
                    s.manage.notes.insert(
                        "cron:new".into(),
                        "Fill in a name, when, and a prompt.".into(),
                    );
                })
            });
            return;
        }
        self.model.read(cx).dispatch(Action::CronAdd {
            name,
            schedule,
            prompt,
        });
        for f in [&self.cron_name, &self.cron_schedule, &self.cron_prompt] {
            f.update(cx, |c, cx| c.clear(cx));
        }
    }

    /// A skill's command in the message box of the open conversation, or a new conversation.
    fn use_skill(&mut self, name: &str, cx: &mut Context<Self>) {
        let text = format!("/{name} ");
        let selected = self.model.read(cx).state.selected.clone();
        match selected {
            Some(_) => {
                self.composer.update(cx, |c, cx| c.set_text(&text, cx));
                self.model.read(cx).dispatch(Action::ShowPanel(None));
            }
            None => self
                .model
                .read(cx)
                .dispatch(Action::NewSessionWithDraft { text }),
        }
    }
}

fn field(label: &str, input: gpui::Entity<crate::composer::Composer>) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(64.))
                .text_sm()
                .text_color(THEME.muted)
                .child(label.to_owned()),
        )
        .child(
            div()
                .flex_1()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(THEME.bg)
                .border_1()
                .border_color(THEME.border)
                .text_sm()
                .child(input),
        )
}
