//! The management screens that replace the conversation: Inbox, scheduled tasks, skills, tools and MCP
//! servers. They only read core state and dispatch actions.

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::manage::{self, Load, Panel};

use super::Root;
use crate::{theme::THEME, Action};

/// A small text button.
pub(super) fn link(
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

pub(super) fn muted(text: impl Into<SharedString>) -> gpui::Div {
    div().text_sm().text_color(THEME.muted).child(text.into())
}

pub(super) fn row_box() -> gpui::Div {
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
            Panel::Machines => self.machines_view(cx),
            Panel::ModelIcons => self.model_icons_view(cx),
            Panel::Providers => self.providers_view(cx),
            Panel::Usage => self.usage_view(cx),
            Panel::Artifacts => self.artifacts_view(cx),
            Panel::Buddy => self.buddy_view(cx),
            Panel::Phone => self.phone_view(cx),
            Panel::Voice => self.voice_view(cx),
            Panel::Editor => self.editor_view(cx),
            Panel::Signin => self.signin_view(cx),
            Panel::Models => self.models_view(cx),
            Panel::Setup => self.setup_view(cx),
            Panel::General => self.general_view(cx),
            Panel::WhatsNew => self.whats_new_view(cx),
        };
        // The column's width is given exactly, from the scroll area's width last frame: a
        // `w_full().max_w(..)` column in a scroll container is measured at the unclamped width, so
        // its content came out too short and the last lines could not be reached.
        if panel != Panel::Signin {
            self.signin_seen = false;
        }
        let beside = panel.is_setting() && self.settings_beside();
        self.settings_side = beside;
        if panel.is_setting() {
            self.settings_last = Some(panel);
        }
        let avail = self.manage_scroll.bounds().size.width - px(48.);
        let col_w = (avail > px(200.)).then(|| avail.min(px(760.)));
        if col_w != self.manage_col_w {
            self.manage_col_w = col_w;
            let me = cx.entity();
            cx.defer(move |cx| me.update(cx, |_, cx| cx.notify()));
        }
        // TALARIA_DEMO_END=1 shows a screen scrolled to its end, for screenshots.
        if std::env::var_os("TALARIA_DEMO").is_some()
            && std::env::var_os("TALARIA_DEMO_END").is_some()
        {
            self.manage_scroll.scroll_to_bottom();
        }
        let sheet = match panel {
            Panel::Scheduled => self.cron_sheet_view(cx),
            Panel::Providers => self.endpoint_sheet_view(cx),
            _ => None,
        };
        let m_new = cx.entity();
        let list = panel
            .is_setting()
            .then(|| self.settings_list(panel, beside, cx));
        let screen = div()
            .flex_1()
            .flex()
            .flex_col()
            .min_w_0()
            // Without this the screen grows to its content instead of scrolling inside the window.
            .min_h_0()
            // The scheduled-task panel slides in over the screen's right side.
            .relative()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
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
                    .when(panel == Panel::Scheduled, |d| {
                        d.child(
                            div()
                                .id("cron-new")
                                .cursor_pointer()
                                .px_2()
                                .rounded_md()
                                .text_size(px(18.))
                                .text_color(THEME.link)
                                .hover(|d| d.bg(THEME.panel))
                                .child("+")
                                .on_click(move |_, window, cx| {
                                    m_new.update(cx, |this, cx| {
                                        this.open_cron_sheet(None, window, cx)
                                    })
                                }),
                        )
                    })
                    // The app's own choices: nothing to reload.
                    .when(
                        !matches!(
                            panel,
                            Panel::ModelIcons
                                | Panel::Buddy
                                | Panel::Phone
                                | Panel::Voice
                                | Panel::Editor
                                | Panel::Signin
                                | Panel::General
                                | Panel::WhatsNew
                        ),
                        |d| {
                            d.child(link("manage-reload", "Reload", THEME.muted).on_click(
                                move |_, _, cx| m_reload.read(cx).dispatch(Action::ReloadPanel),
                            ))
                        },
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
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.manage_scroll)
                    .px_6()
                    .py_4()
                    .child({
                        let col = div().flex().flex_col().gap_2();
                        match col_w {
                            Some(w) => col.w(w),
                            None => col.w_full().max_w(px(760.)),
                        }
                        .child(body)
                    }),
            )
            .children(sheet);
        // Settings: its sections beside the open one, or above it in a narrow pane.
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .when(!beside, |d| d.flex_col())
            .children(list)
            .child(screen)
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
        let confirm = self.confirm_remove.clone();
        let add_note = manage.notes.get("cron:new").cloned();
        let add_info = manage.info.get("cron:new").cloned();
        let list = loaded(&manage.cron, "scheduled tasks", |jobs| {
            if jobs.is_empty() {
                return muted(
                    "No scheduled tasks in this profile yet. Add one with + above, or start from a preset.",
                )
                .into_any_element();
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(jobs.iter().map(|j| {
                    let key = format!("cron:{}", j.id);
                    let busy = manage.busy.contains(&key);
                    let running = j.running || manage.busy.contains(&format!("{key}:run"));
                    let note = manage.notes.get(&key).cloned();
                    let info = manage.info.get(&key).cloned();
                    let ran = manage.ran.get(&key).cloned();
                    let m4 = self.model.clone();
                    let state = j.state();
                    let state_color = match state {
                        "Last run failed" => THEME.error,
                        "Running" => THEME.working,
                        _ => THEME.muted,
                    };
                    let mut when = j.schedule.clone();
                    if let Some(n) = j.next_run_at.as_deref().filter(|_| j.enabled) {
                        when.push_str(&format!(" · next {}", manage::short_time(n)));
                    }
                    if let Some(l) = j.last_run_at.as_deref() {
                        when.push_str(&format!(" · last {}", manage::short_time(l)));
                    }
                    let model = j.model.clone().filter(|m| !m.is_empty());
                    let error = j
                        .last_error
                        .clone()
                        .or_else(|| j.last_delivery_error.clone());
                    let (m1, m2, m3) = (self.model.clone(), cx.entity(), self.model.clone());
                    let (id1, id2, id3) = (j.id.clone(), j.id.clone(), j.id.clone());
                    let editing = j.clone();
                    let root = cx.entity();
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
                                        .min_w_0()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(j.name.clone()),
                                )
                                .child(div().text_xs().text_color(state_color).child(state))
                                .when(busy, |d| d.child(muted("Working…")))
                                .when(!busy, |d| {
                                    d.map(|d| {
                                        d.child(
                                            link(
                                                format!("cron-run-{id3}"),
                                                if running {
                                                    "Running… Stop"
                                                } else {
                                                    "Run now"
                                                },
                                                THEME.link,
                                            )
                                            .on_click(
                                                move |_, _, cx| {
                                                    m3.read(cx).dispatch(if running {
                                                        Action::CronJob {
                                                            action: "cancel".into(),
                                                            job_id: id3.clone(),
                                                        }
                                                    } else {
                                                        Action::CronRun {
                                                            job_id: id3.clone(),
                                                        }
                                                    })
                                                },
                                            ),
                                        )
                                        .child(
                                            link(format!("cron-edit-{}", j.id), "Edit", THEME.link)
                                                .on_click(move |_, window, cx| {
                                                    let job = editing.clone();
                                                    root.update(cx, |this, cx| {
                                                        this.open_cron_sheet(Some(&job), window, cx)
                                                    });
                                                }),
                                        )
                                    })
                                    .child(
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
                        .when_some(model, |d, m| d.child(muted(format!("Model: {m}"))))
                        .when(!j.prompt.is_empty(), |d| {
                            d.child(muted(prompt_line(&j.prompt)))
                        })
                        .when_some(error, |d, e| {
                            d.child(div().text_sm().text_color(THEME.error).child(e))
                        })
                        .when_some(ran, |d, run| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(THEME.working)
                                            .child("Ran just now."),
                                    )
                                    .child(
                                        link(
                                            format!("cron-result-{}", j.id),
                                            "Open the result",
                                            THEME.link,
                                        )
                                        .on_click(
                                            move |_, _, cx| {
                                                m4.read(cx).dispatch(Action::Select(run.clone()))
                                            },
                                        ),
                                    ),
                            )
                        })
                        .when_some(info, |d, n| {
                            d.child(div().text_sm().text_color(THEME.working).child(n))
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
            .gap_3()
            .when_some(add_note, |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .when_some(add_info.filter(|_| self.cron_sheet.is_none()), |d, n| {
                d.child(muted(n))
            })
            .child(list)
            .child(muted(
                "Results stay in Talaria (the Inbox). Delivery to chat apps is set up in Hermes.",
            ))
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
                    "No MCP servers are configured in this profile yet. Add one from Hermes's catalog below.",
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
                    let note = manage
                        .notes
                        .get(&key)
                        .or_else(|| manage.info.get(&key))
                        .cloned();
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
                            let ok = n.starts_with("Connected") || n.starts_with("Added");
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
            .child(self.mcp_catalog_view(cx))
            .into_any_element()
    }

    /// Hermes's catalog of approved MCP servers not yet added: Add… shows what it runs and asks for
    /// its settings (masked) before adding it.
    fn mcp_catalog_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let manage = self.model.read(cx).state.manage.clone();
        let heading = div()
            .pt_3()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(THEME.muted)
            .child("ADD FROM HERMES'S CATALOG");
        let entries = match &manage.mcp_catalog {
            manage::Load::Ready(l) => l
                .iter()
                .filter(|e| !e.installed)
                .cloned()
                .collect::<Vec<_>>(),
            manage::Load::Failed(e) => {
                return div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(heading)
                    .child(muted(e.clone()))
                    .into_any_element()
            }
            _ => {
                return div()
                    .child(heading)
                    .child(muted("Loading…"))
                    .into_any_element()
            }
        };
        let adding = self.mcp_adding.as_ref().map(|(n, _)| n.clone());
        let mut list = div()
            .flex()
            .flex_col()
            .rounded_md()
            .border_1()
            .border_color(THEME.border);
        if entries.is_empty() {
            return div()
                .flex()
                .flex_col()
                .gap_1()
                .child(heading)
                .child(muted("Every server in the catalog is added."))
                .into_any_element();
        }
        for e in entries {
            let k = format!("mcpcat:{}", e.name);
            let busy = manage.busy.contains(&k);
            let note = manage.notes.get(&k).cloned();
            let info = manage.info.get(&k).cloned();
            let open = adding.as_deref() == Some(e.name.as_str());
            let root = cx.entity();
            let e_open = e.clone();
            let mut row = div()
                .px_3()
                .py(px(6.))
                .border_b_1()
                .border_color(THEME.separator)
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(e.name.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .text_color(THEME.muted)
                                .child(e.description.clone()),
                        )
                        .child(if busy {
                            muted("Adding…").into_any_element()
                        } else {
                            link(
                                format!("mcpcat-{}", e.name),
                                if open { "Close" } else { "Add…" },
                                THEME.link,
                            )
                            .on_click(move |_, window, cx| {
                                root.update(cx, |this, cx| {
                                    if this
                                        .mcp_adding
                                        .as_ref()
                                        .is_some_and(|(n, _)| n == &e_open.name)
                                    {
                                        this.mcp_adding = None;
                                    } else {
                                        let fields: Vec<(
                                            String,
                                            gpui::Entity<crate::composer::Composer>,
                                        )> = e_open
                                            .env
                                            .iter()
                                            .map(|spec| {
                                                let hint = if spec.prompt.is_empty() {
                                                    spec.name.clone()
                                                } else {
                                                    spec.prompt.clone()
                                                };
                                                (
                                                    spec.name.clone(),
                                                    cx.new(|cx| {
                                                        crate::composer::Composer::new(cx, &hint)
                                                            .secret()
                                                    }),
                                                )
                                            })
                                            .collect();
                                        if let Some((_, f)) = fields.first() {
                                            f.read(cx).focus(window);
                                        }
                                        this.mcp_adding = Some((e_open.name.clone(), fields));
                                    }
                                    cx.notify();
                                })
                            })
                            .into_any_element()
                        }),
                );
            if open {
                let fields = self
                    .mcp_adding
                    .as_ref()
                    .map(|(_, f)| f.clone())
                    .unwrap_or_default();
                let mut detail = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_1()
                    .child(muted(format!("Runs: {}", e.runs())));
                if let Some(repo) = &e.install_url {
                    detail = detail.child(muted(format!("Hermes first clones and builds {repo}.")));
                }
                if e.auth_type == "oauth" {
                    detail = detail.child(muted(
                        "Signs in through a browser the first time it connects, on the Mac Hermes runs on.",
                    ));
                }
                if !e.post_install.trim().is_empty() {
                    detail = detail.child(muted(format!("Hermes says: {}", e.post_install.trim())));
                }
                for (name, field) in &fields {
                    let required = e
                        .env
                        .iter()
                        .find(|s| &s.name == name)
                        .is_none_or(|s| s.required);
                    detail = detail.child(super::cron_sheet::field_col(
                        name,
                        field.clone(),
                        Some(if required {
                            "Required. Kept by Hermes in the profile's .env.".into()
                        } else {
                            "Optional.".into()
                        }),
                    ));
                }
                let (root, e2) = (cx.entity(), e.clone());
                detail = detail.child(div().flex().items_center().gap_3().child(
                    link(format!("mcpcat-go-{}", e.name), "Add it", THEME.link).on_click(
                        move |_, _, cx| {
                            root.update(cx, |this, cx| {
                                let env: Vec<(String, crate::Secret)> = this
                                    .mcp_adding
                                    .as_ref()
                                    .map(|(_, f)| {
                                        f.iter()
                                            .map(|(n, c)| {
                                                (
                                                    n.clone(),
                                                    crate::Secret(
                                                        c.read(cx).text().trim().to_owned(),
                                                    ),
                                                )
                                            })
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                this.model.read(cx).dispatch(Action::McpInstall {
                                    entry: e2.clone(),
                                    env,
                                });
                                this.mcp_adding = None;
                                cx.notify();
                            })
                        },
                    ),
                ));
                row = row.child(detail);
            }
            row = row
                .when_some(info, |d, n| {
                    d.child(div().text_sm().text_color(THEME.ok).child(n))
                })
                .when_some(note, |d, n| {
                    d.child(div().text_sm().text_color(THEME.error).child(n))
                });
            list = list.child(row);
        }
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(heading)
            .child(list)
            .into_any_element()
    }

    /// Model icons: each family seen in the sessions, with its models beneath; a choice shows beside
    /// those sessions in the sidebar.
    /// Settings → Editor: the program a project's ⋯ menu opens its folder in.
    fn editor_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let e = self.model.read(cx).editor.clone();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "The program a project opens in, from its ⋯ menu. Give its command, such as code, cursor or \
                 zed, or the program's full path; it is called with the project's folder.",
            ))
            .when_some(e.program.as_ref(), |d, p| {
                d.child(
                    row_box().child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().min_w_0().flex().flex_col().child(p.display().to_string()))
                            .child(link("editor-remove", "Remove", THEME.muted).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.model.read(cx).dispatch(Action::SetEditor(None))
                                }),
                            )),
                    ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .bg(THEME.panel)
                    .child(field("Program", self.editor_box.clone()))
                    .child(if e.busy {
                        muted("Looking for it…").into_any_element()
                    } else {
                        link("editor-save", "Save", THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.save_editor(cx)))
                            .into_any_element()
                    }),
            )
            .when_some(e.note, |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .into_any_element()
    }

    pub(super) fn save_editor(&mut self, cx: &mut Context<Self>) {
        let text = self.editor_box.read(cx).text().trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.model.update(cx, |m, cx| {
            m.editor.busy = true;
            m.editor.note = None;
            m.dispatch(Action::SetEditor(Some(text)));
            cx.notify();
        });
    }

    fn model_icons_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use crate::icons::{icon, is_icon};
        use talaria_core::model_icons::{family_label, grouped, suggested_logo, NO_ICON};
        let (groups, icons) = {
            let m = self.model.read(cx);
            let st = &m.state;
            let mut seen: Vec<String> =
                st.sessions.iter().filter_map(|r| r.model.clone()).collect();
            for p in st.projects.iter().flatten() {
                seen.extend(p.preview.iter().filter_map(|s| s.model.clone()));
            }
            if let Some(d) = &st.project_detail {
                for lane in d.repos.iter().flat_map(|r| &r.lanes) {
                    seen.extend(lane.sessions.iter().filter_map(|s| s.model.clone()));
                }
            }
            seen.extend(m.profiles.iter().filter_map(|p| p.model.clone()));
            (
                grouped(seen.iter().map(String::as_str), &m.model_icons),
                m.model_icons.clone(),
            )
        };
        let mut list = div().flex().flex_col().gap_2().child(muted(
            "Each model family shows its maker's logo beside its sessions in the sidebar. Choose \
             another icon, or none, for a family or for one model; a model's own choice wins.",
        ));
        if groups.is_empty() {
            return list
                .child(muted("No sessions name their model yet."))
                .into_any_element();
        }
        let pick = self.model_icon_pick.clone();
        // The chosen icon, or an empty square of the same size.
        let swatch = |name: Option<&str>| match name.filter(|n| is_icon(n)) {
            // `NO_ICON` and unknown names draw the empty square.
            Some(n) => div()
                .size(px(16.))
                .flex_none()
                .child(icon(n, 16., THEME.text)),
            None => div()
                .size(px(16.))
                .flex_none()
                .rounded_sm()
                .border_1()
                .border_color(THEME.border),
        };
        for (fam, models) in groups {
            let fkey = format!("f:{fam}");
            let label = family_label(&fam);
            let set = icons.families.get(&fam).map(String::as_str);
            let shown = icons.family_icon(&fam).filter(|i| *i != NO_ICON);
            let note = match set {
                Some(NO_ICON) => "no icon",
                Some(_) => "",
                None if shown.is_some() => "default",
                None => "",
            };
            let mut b = row_box().child(
                self.icon_line(
                    &fkey,
                    swatch(shown),
                    div()
                        .flex()
                        .gap_2()
                        .items_baseline()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(label.clone()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(THEME.muted)
                                .child(format!("All {label} models")),
                        )
                        .child(div().text_xs().text_color(THEME.muted).child(note)),
                    set.is_some(),
                    cx,
                ),
            );
            if pick.as_deref() == Some(fkey.as_str()) {
                b = b.child(self.icon_picker(&fkey, suggested_logo(&fam), cx));
            }
            for model in models {
                let mkey = format!("m:{model}");
                let own = icons.models.get(&model).map(String::as_str);
                b = b.child(
                    div().pl_6().child(
                        self.icon_line(
                            &mkey,
                            swatch(match own {
                                Some(NO_ICON) => None,
                                Some(o) => Some(o),
                                None => shown,
                            }),
                            div()
                                .flex()
                                .gap_2()
                                .items_baseline()
                                .child(div().text_sm().child(model.clone()))
                                .child(div().text_xs().text_color(THEME.muted).child(match own {
                                    Some(NO_ICON) => "no icon",
                                    Some(_) => "",
                                    None if shown.is_some() => "family icon",
                                    None => "",
                                })),
                            own.is_some(),
                            cx,
                        ),
                    ),
                );
                if pick.as_deref() == Some(mkey.as_str()) {
                    b = b.child(div().pl_6().child(self.icon_picker(
                        &mkey,
                        suggested_logo(&fam),
                        cx,
                    )));
                }
            }
            list = list.child(b);
        }
        list.into_any_element()
    }

    /// One family or model line: its icon, its name, and Choose… / Clear.
    fn icon_line(
        &self,
        key: &str,
        swatch: gpui::Div,
        name: gpui::Div,
        set: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let (open_key, clear_key) = (key.to_owned(), key.to_owned());
        let open = self.model_icon_pick.as_deref() == Some(key);
        div()
            .flex()
            .items_center()
            .gap_3()
            .py_1()
            .child(swatch)
            .child(div().flex_1().min_w_0().child(name))
            .when(set, |d| {
                d.child(
                    link(
                        format!("mi-clear-{key}"),
                        // A family goes back to its maker's logo; a model to its family's icon.
                        if key.starts_with("f:") {
                            "Use default"
                        } else {
                            "Use family's"
                        },
                        THEME.muted,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model_icon_pick = None;
                        set_icon(this, &clear_key, None, cx);
                    })),
                )
            })
            .child(
                link(
                    format!("mi-open-{key}"),
                    if open { "Done" } else { "Choose…" },
                    THEME.link,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model_icon_pick = if this.model_icon_pick.as_deref() == Some(&open_key) {
                        None
                    } else {
                        Some(open_key.clone())
                    };
                    cx.notify();
                })),
            )
    }

    /// The icon grid: makers' logos (the family's own first), then the project icons.
    fn icon_picker(
        &self,
        key: &str,
        first: Option<&'static str>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        use crate::icons::{icon, PROJECT_ICONS};
        use talaria_core::model_icons::{LOGOS, NO_ICON};
        let mut logos: Vec<&'static str> = vec![NO_ICON];
        logos.extend(first);
        logos.extend(LOGOS.iter().copied().filter(|l| Some(*l) != first));
        let cell = |name: &'static str, cx: &mut Context<Self>| {
            let key = key.to_owned();
            div()
                .id(SharedString::from(format!("mi-{key}-{name}")))
                .size(px(28.))
                .rounded_md()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(THEME.panel))
                .child(if name == NO_ICON {
                    div()
                        .size(px(16.))
                        .rounded_sm()
                        .border_1()
                        .border_color(THEME.muted)
                        .into_any_element()
                } else {
                    icon(name, 16., THEME.text).into_any_element()
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model_icon_pick = None;
                    set_icon(this, &key, Some(name), cx);
                }))
                .tooltip(super::sidebar_view::tip(if name == NO_ICON {
                    "No icon".to_owned()
                } else {
                    name.strip_prefix("logo-").unwrap_or(name).to_owned()
                }))
        };
        let grid = |cells: Vec<gpui::Stateful<gpui::Div>>| {
            div().flex().flex_wrap().gap_1().children(cells)
        };
        let logo_cells: Vec<_> = logos.into_iter().map(|n| cell(n, cx)).collect();
        let other_cells: Vec<_> = PROJECT_ICONS.iter().map(|(_, n)| cell(n, cx)).collect();
        div()
            .mt_1()
            .p_2()
            .rounded_md()
            .bg(THEME.panel)
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(THEME.muted).child("Logos"))
            .child(grid(logo_cells))
            .child(div().text_xs().text_color(THEME.muted).child("Icons"))
            .child(grid(other_cells))
    }

    fn machines_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use talaria_core::machines::{key, Health, LOCAL_NAME};
        let (hosts, suggestions, local_health) = {
            let m = self.model.read(cx);
            (
                m.machines.clone(),
                m.ssh_suggestions.clone(),
                m.machine_health(None),
            )
        };
        let health_color = |h: &Health| match h {
            Health::Connected => THEME.ok,
            Health::Connecting | Health::Retrying(_) => THEME.working,
            Health::Failed(_) => THEME.error,
            Health::Idle => THEME.muted,
        };
        let confirm = self.confirm_remove.clone();
        let mut list = div().flex().flex_col().gap_2().child(
            row_box().child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(LOCAL_NAME),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(health_color(&local_health))
                            .child(local_health.label()),
                    ),
            ),
        );
        for h in &hosts {
            let health = self.model.read(cx).machine_health(Some(&h.alias));
            let rm_key = format!("machine:{}", h.alias);
            let confirming = confirm.as_deref() == Some(rm_key.as_str());
            let (open_model, root) = (self.model.clone(), cx.entity());
            let (alias_open, alias_rm, rm_key2) =
                (h.alias.clone(), h.alias.clone(), rm_key.clone());
            let mut detail = format!("ssh {}", h.alias);
            if let Some(p) = &h.hermes {
                detail.push_str(&format!(" · hermes: {p}"));
            }
            if let Some(p) = &h.hermes_home {
                detail.push_str(&format!(" · HERMES_HOME: {p}"));
            }
            if h.auto_connect {
                detail.push_str(" · connects at launch");
            }
            list = list.child(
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
                                    .child(h.name.clone()),
                            )
                            .child(
                                link(format!("machine-open-{}", h.alias), "Open", THEME.link)
                                    .on_click(move |_, _, cx| {
                                        let k = key(
                                            talaria_core::app::DEFAULT_PROFILE,
                                            Some(&alias_open),
                                        );
                                        open_model.update(cx, |m, cx| {
                                            m.switch_profile(&k, cx);
                                            m.dispatch(Action::ShowPanel(None));
                                        })
                                    }),
                            )
                            .child(
                                link(
                                    format!("machine-rm-{}", h.alias),
                                    if confirming {
                                        "Click again to remove"
                                    } else {
                                        "Remove"
                                    },
                                    if confirming { THEME.error } else { THEME.muted },
                                )
                                .on_click(move |_, _, cx| {
                                    let (alias, k) = (alias_rm.clone(), rm_key2.clone());
                                    root.update(cx, |this, cx| {
                                        this.confirm_then(k, cx, move |this, cx| {
                                            this.model
                                                .read(cx)
                                                .dispatch(Action::RemoveRemote(alias))
                                        })
                                    })
                                }),
                            ),
                    )
                    .child(muted(detail))
                    .child(
                        div()
                            .text_xs()
                            .text_color(health_color(&health))
                            .child(health.label()),
                    ),
            );
        }
        let auto = self.machine_auto;
        let note = self.machine_note.clone();
        let fresh: Vec<String> = suggestions
            .into_iter()
            .filter(|s| !hosts.iter().any(|h| &h.alias == s))
            .collect();
        let form = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(THEME.panel)
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Add a machine"),
            )
            .when(!fresh.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_1()
                        .child(muted("From ~/.ssh/config:"))
                        .children(fresh.into_iter().map(|alias| {
                            let root = cx.entity();
                            let a = alias.clone();
                            link(format!("machine-suggest-{alias}"), alias, THEME.link).on_click(
                                move |_, _, cx| {
                                    let a = a.clone();
                                    root.update(cx, |this, cx| {
                                        this.machine_alias.update(cx, |c, cx| c.set_text(&a, cx));
                                        if this.machine_name.read(cx).text().trim().is_empty() {
                                            this.machine_name
                                                .update(cx, |c, cx| c.set_text(&a, cx));
                                        }
                                        cx.notify();
                                    })
                                },
                            )
                        })),
                )
            })
            .child(field("Name", self.machine_name.clone()))
            .child(field("SSH host", self.machine_alias.clone()))
            .child(field("hermes", self.machine_hermes.clone()))
            .child(field("Home", self.machine_home.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        link(
                            "machine-auto",
                            if auto {
                                "☑ Connect at launch"
                            } else {
                                "☐ Connect at launch"
                            },
                            THEME.text,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.machine_auto = !this.machine_auto;
                            cx.notify();
                        })),
                    )
                    .child(
                        link("machine-add", "Add machine", THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.add_machine(cx))),
                    )
                    .when_some(note, |d, n| {
                        d.child(div().text_sm().text_color(THEME.error).child(n))
                    }),
            );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Talaria reaches another machine with your Mac's own ssh and signs in by itself, so the machine \
                 must accept a key from your SSH agent (or one whose passphrase is saved in Keychain), and its \
                 host key must already be known. Check first that `ssh <host>` works in Terminal without asking \
                 anything. Password sign-in is not supported. Hermes must already be installed there; Talaria \
                 installs nothing.",
            ))
            .child(list)
            .child(form)
            .into_any_element()
    }

    /// Checks the Add a machine form and sends it; the backend saves it and lists it.
    pub(super) fn add_machine(&mut self, cx: &mut Context<Self>) {
        let text = |e: &gpui::Entity<crate::composer::Composer>, cx: &Context<Self>| {
            let t = e.read(cx).text().trim().to_owned();
            (!t.is_empty()).then_some(t)
        };
        let alias = text(&self.machine_alias, cx).unwrap_or_default();
        let host = talaria_core::machines::SshHost {
            name: text(&self.machine_name, cx).unwrap_or_else(|| alias.clone()),
            alias,
            hermes: text(&self.machine_hermes, cx),
            hermes_home: text(&self.machine_home, cx),
            auto_connect: self.machine_auto,
        };
        let problem = if host.alias.is_empty() {
            Some("Fill in the SSH host.")
        } else {
            host.problem()
        };
        if let Some(p) = problem {
            self.machine_note = Some(p.to_owned());
            cx.notify();
            return;
        }
        self.machine_note = None;
        self.model.read(cx).dispatch(Action::AddRemote(host));
        for f in [
            &self.machine_name,
            &self.machine_alias,
            &self.machine_hermes,
            &self.machine_home,
        ] {
            f.update(cx, |c, cx| c.clear(cx));
        }
        self.machine_auto = false;
        cx.notify();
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
    /// Providers: connected first (in use, disconnect), then the rest with the way each connects: an
    /// API key typed here (masked; it goes to Hermes, which keeps it in the profile's `.env`), or
    /// Hermes's own sign-in or guided setup in a Talaria terminal.
    fn providers_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let state = &self.model.read(cx).state;
        let manage = state.manage.clone();
        let local = !state.profile.contains('@');
        let confirm = self.confirm_remove.clone();
        let key_for = self.provider_key_for.clone();
        let key_box = self.provider_key_box.clone();
        let filter_box = self.provider_filter_box.clone();
        let filter = self.provider_filter_box.read(cx).text().trim().to_owned();
        let root = cx.entity();
        let model = self.model.clone();
        let providers_load = manage.providers.clone();
        loaded(&providers_load, "providers", move |providers| {
            let row = |p: &manage::Provider| {
                let k = format!("prov:{}", p.slug);
                let busy = manage.busy.contains(&k);
                let note = manage
                    .notes
                    .get(&k)
                    .or_else(|| manage.info.get(&k))
                    .cloned();
                let in_app =
                    manage.sign_in_flows.get(&p.slug).map(String::as_str) == Some("device_code");
                let mut facts = vec![p.kind().to_owned()];
                if p.connected && p.models > 0 {
                    facts.push(match p.models {
                        1 => "1 model".to_owned(),
                        n => format!("{n} models"),
                    });
                }
                if let Some(u) = &p.api_url {
                    facts.push(u.clone());
                }
                let mut actions = div().flex().items_center().gap_2();
                if busy {
                    actions = actions.child(muted("Working…"));
                } else if p.connected {
                    // An endpoint the user defined lives in Hermes's config; Talaria does not edit it yet.
                    // AWS credentials come from the Mac's AWS setup, which Hermes cannot remove.
                    if p.kind() == "AWS credentials" {
                        actions = actions.child(muted("Through your AWS setup"));
                    } else if p.user_defined || p.is_local() {
                        // Hermes keeps it in the profile's config (a local model: its engine and
                        // downloads); its own setup changes it.
                        if local {
                            let (p2, m) = (p.clone(), model.clone());
                            actions = actions.child(
                                link(format!("pc-{}", p.slug), "Change…", THEME.link).on_click(
                                    move |_, _, cx| {
                                        m.read(cx).dispatch(Action::ProviderSetup(p2.clone()))
                                    },
                                ),
                            );
                        }
                    } else {
                        let (slug, root) = (p.slug.clone(), root.clone());
                        let armed = confirm.as_deref() == Some(k.as_str());
                        actions = actions.child(
                            link(
                                format!("pd-{}", p.slug),
                                if armed {
                                    "Disconnect for good?"
                                } else {
                                    "Disconnect"
                                },
                                THEME.error,
                            )
                            .on_click(move |_, _, cx| {
                                let slug = slug.clone();
                                root.update(cx, |this, cx| {
                                    this.confirm_then(
                                        format!("prov:{slug}"),
                                        cx,
                                        move |this, cx| {
                                            this.model
                                                .read(cx)
                                                .dispatch(Action::DisconnectProvider(slug))
                                        },
                                    );
                                    cx.notify();
                                })
                            }),
                        );
                    }
                } else {
                    match p.setup() {
                        manage::Setup::Key => {
                            let (slug, root) = (p.slug.clone(), root.clone());
                            actions = actions.child(
                                link(format!("pk-{}", p.slug), "Add key…", THEME.link).on_click(
                                    move |_, window, cx| {
                                        root.update(cx, |this, cx| {
                                            this.provider_key_for = Some(slug.clone());
                                            this.provider_key_box.update(cx, |c, cx| {
                                                c.clear(cx);
                                                c.focus(window);
                                            });
                                            cx.notify();
                                        })
                                    },
                                ),
                            );
                        }
                        // Hermes runs this sign-in itself over its dashboard API: any profile.
                        _ if in_app => {
                            let (slug, name, m) = (p.slug.clone(), p.name.clone(), model.clone());
                            actions = actions.child(
                                link(format!("ps-{}", p.slug), "Sign in…", THEME.link).on_click(
                                    move |_, _, cx| {
                                        m.read(cx).dispatch(Action::ProviderSignIn {
                                            slug: slug.clone(),
                                            name: name.clone(),
                                        })
                                    },
                                ),
                            );
                        }
                        manage::Setup::SignIn | manage::Setup::Guided if local => {
                            let (p2, m) = (p.clone(), model.clone());
                            let label = if p.setup() == manage::Setup::SignIn {
                                "Sign in…"
                            } else {
                                "Set up…"
                            };
                            actions = actions.child(
                                link(format!("ps-{}", p.slug), label, THEME.link).on_click(
                                    move |_, _, cx| {
                                        m.read(cx).dispatch(Action::ProviderSetup(p2.clone()))
                                    },
                                ),
                            );
                        }
                        _ => actions = actions.child(muted("Set up on its Mac")),
                    }
                }
                let entering = key_for.as_deref() == Some(p.slug.as_str());
                if !p.connected && !entering && note.is_none() {
                    // One line each: there are dozens.
                    return div()
                        .px_3()
                        .py(px(6.))
                        .border_b_1()
                        .border_color(THEME.separator)
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(div().flex_1().min_w_0().truncate().child(p.name.clone()))
                        .child(div().text_xs().text_color(THEME.muted).child(p.kind()))
                        .child(div().w(px(84.)).flex().justify_end().child(actions))
                        .into_any_element();
                }
                row_box()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(p.name.clone()),
                                    )
                                    .when(p.current, |d| {
                                        d.child(
                                            div()
                                                .text_xs()
                                                .text_color(THEME.ok)
                                                .child("in use"),
                                        )
                                    }),
                            )
                            .child(actions),
                    )
                    .child(
                        div()
                            .flex()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(THEME.muted)
                                    .child(facts.join(" · ")),
                            ),
                    )
                    .when(entering, |d| {
                        let (r1, r2) = (root.clone(), root.clone());
                        d.child(
                            div()
                                .pt_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(field("Key", key_box.clone()))
                                .child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .child(link(format!("pks-{}", p.slug), "Save", THEME.link).on_click(
                                            move |_, _, cx| r1.update(cx, |this, cx| this.save_provider_key(cx)),
                                        ))
                                        .child(link(format!("pkc-{}", p.slug), "Cancel", THEME.muted).on_click(
                                            move |_, _, cx| {
                                                r2.update(cx, |this, cx| {
                                                    this.provider_key_for = None;
                                                    this.provider_key_box.update(cx, |c, cx| c.clear(cx));
                                                    cx.notify();
                                                })
                                            },
                                        ))
                                        .child(muted("Enter saves. The key goes to Hermes only; Talaria keeps no copy.")),
                                ),
                        )
                    })
                    .when_some(note, |d, n| d.child(muted(n)))
                    .into_any_element()
            };
            let wanted = filter.to_lowercase();
            let (custom, rest): (Vec<_>, Vec<_>) = providers
                .iter()
                .filter(|p| {
                    wanted.is_empty()
                        || p.name.to_lowercase().contains(&wanted)
                        || p.slug.contains(&wanted)
                })
                .partition(|p| p.user_defined);
            let (local_rows, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|p| p.is_local());
            let (on, off): (Vec<_>, Vec<_>) = rest.into_iter().partition(|p| p.connected);
            let m_local = model.clone();
            let m_ok = model.clone();
            let changed = manage
                .default_before_setup
                .as_deref()
                .and_then(|before| manage::default_change_note(before, providers));
            let heading = |t: &str| {
                div()
                    .pt_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(THEME.muted)
                    .child(t.to_uppercase())
            };
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(muted(
                    "The model providers this profile can use. Keys are kept by Hermes in the profile's .env. Most account sign-ins happen here: you enter a code on the provider's page. The rest run Hermes's own steps in a terminal, as do AWS, Google Cloud and local models, whose setup also makes what you pick the profile's default model.",
                ))
                .when_some(manage.notes.get("prov:catalog").cloned(), |d, n| d.child(muted(n)))
                .when_some(manage.sign_in.clone(), |d, si| d.child(sign_in_card(si, model.clone())))
                .when_some(changed, |d, note| {
                    d.child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(THEME.accent)
                            // A block (not a flex row) so the sentence wraps; OK sits in the padding.
                            .relative()
                            .pr(px(48.))
                            .text_sm()
                            .child(note)
                            .child(link("prov-default-ok", "OK", THEME.link).absolute().top(px(8.)).right(px(8.)).on_click(
                                move |_, _, cx| {
                                    m_ok.update(cx, |m, cx| {
                                        m.state.manage.default_before_setup = None;
                                        cx.notify();
                                    })
                                },
                            )),
                    )
                })
                .child(field("Filter", filter_box.clone()))
                .child(heading("Connected"))
                .when(on.is_empty(), |d| {
                    d.child(muted(if wanted.is_empty() { "None yet." } else { "None match." }))
                })
                .children(on.into_iter().map(&row))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().child(heading("Custom endpoints")))
                        .child(
                            div().pt_2().child(
                                link("prov-add-custom", "Add a custom endpoint…", THEME.link).on_click({
                                    let root = root.clone();
                                    move |_, window, cx| {
                                        root.update(cx, |this, cx| this.open_endpoint_sheet(None, window, cx))
                                    }
                                }),
                            ),
                        ),
                )
                .child(endpoint_rows(&manage, &custom, &confirm, root.clone()))
                .when(local, |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().flex_1().child(heading("Local models")))
                            .child(
                                div().pt_2().child(
                                    link("prov-add-local", "Set up a local model…", THEME.link).on_click(
                                        move |_, _, cx| {
                                            m_local.read(cx).dispatch(Action::ProviderSetup(
                                                manage::Provider::new_local(),
                                            ))
                                        },
                                    ),
                                ),
                            ),
                    )
                    .children(local_rows.into_iter().map(&row))
                    .child(muted(
                        "A model that runs on this Mac, on Hermes's own engine (llama.cpp). Hermes's setup lists models that fit this Mac's memory, installs the engine, downloads the model (each one's size is shown before you pick) and starts it: choose Local models when it asks for the provider (Hermes offers it on Macs its engine supports). Like the other setups, it makes the model this profile's default.",
                    ))
                })
                .child(heading("Not connected"))
                .when(off.is_empty(), |d| d.child(muted("None match.")))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded_md()
                        .border_1()
                        .border_color(THEME.border)
                        .children(off.into_iter().map(&row)),
                )
                .into_any_element()
        })
    }

    /// Sends the typed key for the provider whose field is open, then empties the field at once.
    pub(super) fn save_provider_key(&mut self, cx: &mut Context<Self>) {
        let Some(slug) = self.provider_key_for.take() else {
            return;
        };
        let key = self.provider_key_box.read(cx).text().trim().to_owned();
        self.provider_key_box.update(cx, |c, cx| c.clear(cx));
        if !key.is_empty() {
            self.model.read(cx).dispatch(Action::SaveProviderKey {
                slug,
                key: crate::Secret(key),
            });
        }
        cx.notify();
    }

    pub(super) fn confirm_then(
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
                .dispatch(Action::NewSessionWithDraft { text, cwd: None }),
        }
    }
}

pub(super) fn field(label: &str, input: gpui::Entity<crate::composer::Composer>) -> gpui::Div {
    field_w(label, input, 64.)
}

/// `field` with a wider label column, for a form whose labels are longer.
pub(super) fn field_w(
    label: &str,
    input: gpui::Entity<crate::composer::Composer>,
    label_w: f32,
) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(label_w))
                .text_sm()
                .text_color(THEME.muted)
                .child(label.to_owned()),
        )
        .child(
            // A flex column, not a block: the field stretches to the row's width whatever the text.
            div()
                .flex_1()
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
}

/// Sets or clears the icon for a picker key (`f:<family>` or `m:<model>`).
fn set_icon(this: &mut Root, key: &str, icon: Option<&str>, cx: &mut Context<Root>) {
    let key = key.to_owned();
    let icon = icon.map(str::to_owned);
    this.model.update(cx, |m, cx| {
        m.set_model_icons(cx, |i| {
            if let Some(f) = key.strip_prefix("f:") {
                i.set_family(f, icon.as_deref());
            } else if let Some(model) = key.strip_prefix("m:") {
                i.set_model(model, icon.as_deref());
            }
        })
    });
    cx.notify();
}

/// A prompt on one line, cut at about two lines' worth.
fn prompt_line(prompt: &str) -> String {
    let flat = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 160 {
        format!("{}…", flat.chars().take(160).collect::<String>())
    } else {
        flat
    }
}

/// A sign-in in progress: the code to enter, the page to enter it on, and a way out. The page
/// opens in the browser; the code is copied on request. Neither is logged.
fn sign_in_card(
    si: talaria_core::manage::SignIn,
    model: gpui::Entity<crate::Model>,
) -> gpui::AnyElement {
    let (url, code) = (si.url.clone(), si.user_code.clone());
    let m = model.clone();
    let body = match &si.error {
        Some(e) => div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_color(THEME.error).child(e.clone())),
        None => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_sm().child(format!(
                "Open {}'s page and enter this code. This screen updates when you are signed in.",
                si.name
            )))
            .child(
                div()
                    .font_family(crate::theme::MONO)
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(si.user_code.clone()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(THEME.muted)
                    .child(si.url.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        link("signin-open", "Open page", THEME.link)
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                    .child(link("signin-copy", "Copy code", THEME.link).on_click(
                        move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone()))
                        },
                    ))
                    .child(muted("Waiting…")),
            ),
    };
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(THEME.accent)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Signing in to {}", si.name)),
                )
                .child(
                    link(
                        "signin-cancel",
                        if si.error.is_some() {
                            "Close"
                        } else {
                            "Cancel"
                        },
                        THEME.muted,
                    )
                    .on_click(move |_, _, cx| m.read(cx).dispatch(Action::CancelSignIn)),
                ),
        )
        .child(body)
        .into_any_element()
}

/// The Custom endpoints section's rows, from Hermes's own list (`GET /api/providers/custom-endpoints`):
/// Change… opens the form, Use by default makes it the profile's model, Remove asks twice.
fn endpoint_rows(
    manage: &manage::Manage,
    from_options: &[&manage::Provider],
    confirm: &Option<String>,
    root: gpui::Entity<Root>,
) -> gpui::AnyElement {
    let list = match &manage.endpoints {
        manage::Load::Ready(l) => l.clone(),
        manage::Load::Failed(e) => return muted(e.clone()).into_any_element(),
        _ if from_options.is_empty() => Vec::new(),
        _ => return muted("Loading…").into_any_element(),
    };
    if list.is_empty() {
        return muted(
            "Any OpenAI-compatible server: a gateway, a company proxy, a model on another machine.",
        )
        .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(list.into_iter().map(|e| {
            let k = format!("endpoint:{}", e.id);
            let busy = manage.busy.contains(&k);
            let note = manage.notes.get(&k).cloned();
            let armed = confirm.as_deref() == Some(k.as_str());
            let mut facts = vec![e.base_url.clone()];
            if !e.model.is_empty() {
                facts.push(e.model.clone());
            }
            if e.has_key {
                facts.push("key saved".into());
            }
            let mut actions = div().flex().items_center().gap_3();
            if busy {
                actions = actions.child(muted("Working…"));
            } else {
                let (r1, e1) = (root.clone(), e.clone());
                actions = actions.child(
                    link(format!("epc-{}", e.id), "Change…", THEME.link).on_click(
                        move |_, window, cx| {
                            r1.update(cx, |this, cx| {
                                this.open_endpoint_sheet(Some(&e1), window, cx)
                            })
                        },
                    ),
                );
                if !e.current {
                    let (r2, id) = (root.clone(), e.id.clone());
                    actions = actions.child(
                        link(format!("epu-{}", e.id), "Use by default", THEME.link).on_click(
                            move |_, _, cx| {
                                r2.read(cx)
                                    .model
                                    .read(cx)
                                    .dispatch(Action::UseEndpoint(id.clone()))
                            },
                        ),
                    );
                }
                let (r3, id, key) = (root.clone(), e.id.clone(), k.clone());
                actions = actions.child(
                    link(
                        format!("epr-{}", e.id),
                        if armed { "Remove for good?" } else { "Remove" },
                        THEME.error,
                    )
                    .on_click(move |_, _, cx| {
                        let (id, key) = (id.clone(), key.clone());
                        r3.update(cx, |this, cx| {
                            this.confirm_then(key, cx, move |this, cx| {
                                this.model.read(cx).dispatch(Action::RemoveEndpoint(id))
                            });
                            cx.notify();
                        })
                    }),
                );
            }
            row_box()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(e.name.clone()),
                                )
                                .when(e.current, |d| {
                                    d.child(div().text_xs().text_color(THEME.ok).child("in use"))
                                }),
                        )
                        .child(actions),
                )
                .child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(facts.join(" · ")),
                )
                .when_some(note, |d, n| d.child(muted(n)))
        }))
        .into_any_element()
}

impl Root {
    /// Usage over a period: the totals, a bar per day, then models, background tasks and tools.
    /// Costs are Hermes's estimates unless a provider reported the actual figure.
    fn usage_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use talaria_core::usage::{self, filled_days, money, task_label, tokens, PERIODS};
        let manage = self.model.read(cx).state.manage.clone();
        let days_now = manage.usage_days.unwrap_or(30);
        let model = self.model.clone();
        let periods = div()
            .flex()
            .gap_3()
            .text_sm()
            .children(PERIODS.iter().map(|&d| {
                let m = model.clone();
                div()
                    .id(SharedString::from(format!("usage-{d}")))
                    .cursor_pointer()
                    .when(d == days_now, |x| {
                        x.font_weight(FontWeight::SEMIBOLD).text_color(THEME.text)
                    })
                    .when(d != days_now, |x| x.text_color(THEME.link))
                    .child(format!("Last {d} days"))
                    .on_click(move |_, _, cx| m.read(cx).dispatch(Action::SetUsagePeriod(d)))
            }));
        let body = loaded(&manage.usage, "usage", |u| {
            let t = &u.totals;
            let actual = t.actual_cost > 0.;
            let tile = |label: &str, value: String, note: String| {
                div()
                    .flex_1()
                    .min_w(px(120.))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(THEME.border)
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(label.to_owned()),
                    )
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(value),
                    )
                    .child(div().text_xs().text_color(THEME.muted).child(note))
            };
            let tiles = div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(tile(
                    "Cost",
                    money(t.cost()),
                    if actual {
                        "as providers reported".into()
                    } else {
                        "estimated by Hermes".into()
                    },
                ))
                .child(tile(
                    "Tokens",
                    tokens(t.input + t.output),
                    format!("{} in · {} out", tokens(t.input), tokens(t.output)),
                ))
                .child(tile("Sessions", t.sessions.to_string(), String::new()))
                .child(tile("Model calls", t.api_calls.to_string(), String::new()));

            // One bar per day: cost when there is any, else tokens.
            let days = filled_days(u, &u.today);
            let by_cost = days.iter().any(|d| d.cost > 0.);
            let value = |d: &usage::Day| if by_cost { d.cost } else { d.tokens as f64 };
            let max = days.iter().map(value).fold(0., f64::max);
            let chart = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_xs().text_color(THEME.muted).child(if by_cost {
                    "Cost per day"
                } else {
                    "Tokens per day"
                }))
                .child(div().h(px(96.)).flex().items_end().gap(px(2.)).children(
                    days.iter().enumerate().map(|(i, d)| {
                        let frac = if max > 0. {
                            (value(d) / max) as f32
                        } else {
                            0.
                        };
                        let label = format!(
                            "{}: {} tokens, {}, {} sessions",
                            d.day,
                            tokens(d.tokens),
                            money(d.cost),
                            d.sessions
                        );
                        div()
                            .id(SharedString::from(format!("usage-day-{i}")))
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .justify_end()
                            .tooltip(super::sidebar_view::tip(label))
                            .child(
                                div()
                                    .w_full()
                                    .h(gpui::relative(frac.max(if value(d) > 0. {
                                        0.03
                                    } else {
                                        0.
                                    })))
                                    .min_h(px(1.))
                                    .rounded_t(px(2.))
                                    .bg(if value(d) > 0. {
                                        THEME.muted
                                    } else {
                                        THEME.separator
                                    }),
                            )
                    }),
                ))
                .child(
                    div()
                        .flex()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(
                            div()
                                .flex_1()
                                .child(days.first().map(|d| d.day.clone()).unwrap_or_default()),
                        )
                        .child(days.last().map(|d| d.day.clone()).unwrap_or_default()),
                );

            let heading = |text: &str| {
                div()
                    .pt_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(THEME.muted)
                    .child(text.to_uppercase())
            };
            let table_row = |id: String, name: String, sub: String, a: String, b: String| {
                div()
                    .id(SharedString::from(id))
                    .px_3()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(THEME.separator)
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().child(name))
                            .when(!sub.is_empty(), |d| {
                                d.child(div().text_xs().text_color(THEME.muted).child(sub))
                            }),
                    )
                    .child(div().w(px(90.)).text_sm().flex().justify_end().child(a))
                    .child(
                        div()
                            .w(px(90.))
                            .text_sm()
                            .text_color(THEME.muted)
                            .flex()
                            .justify_end()
                            .child(b),
                    )
            };
            let table = || {
                div()
                    .flex()
                    .flex_col()
                    .rounded_md()
                    .border_1()
                    .border_color(THEME.border)
            };
            let models = if u.models.is_empty() {
                muted("No model calls in this period.").into_any_element()
            } else {
                table()
                    .children(u.models.iter().enumerate().map(|(i, m)| {
                        let sub = match (m.provider.is_empty(), m.sessions) {
                            (true, 1) => "1 session".to_owned(),
                            (true, s) => format!("{s} sessions"),
                            (false, 1) => format!("{} · 1 session", m.provider),
                            (false, s) => format!("{} · {s} sessions", m.provider),
                        };
                        table_row(
                            format!("um-{i}"),
                            m.model.clone(),
                            sub,
                            tokens(m.tokens),
                            money(m.cost),
                        )
                    }))
                    .into_any_element()
            };
            let tasks = (!u.tasks.is_empty()).then(|| {
                table().children(u.tasks.iter().enumerate().map(|(i, t)| {
                    table_row(
                        format!("ut-{i}"),
                        task_label(&t.task),
                        format!("{} model calls", t.api_calls),
                        tokens(t.tokens),
                        money(t.cost),
                    )
                }))
            });
            let tool_max = u.tools.first().map_or(1, |t| t.1.max(1));
            let tools = (!u.tools.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(u.tools.iter().take(12).map(|(name, count)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .child(div().w(px(160.)).truncate().child(name.clone()))
                            .child(
                                div().flex_1().h(px(8.)).child(
                                    div()
                                        .h_full()
                                        .w(gpui::relative(*count as f32 / tool_max as f32))
                                        .rounded(px(2.))
                                        .bg(THEME.muted),
                                ),
                            )
                            .child(
                                div()
                                    .w(px(48.))
                                    .flex()
                                    .justify_end()
                                    .text_color(THEME.muted)
                                    .child(count.to_string()),
                            )
                    }))
            });
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(tiles)
                .child(chart)
                .child(heading("Models"))
                .child(
                    div()
                        .flex()
                        .text_xs()
                        .text_color(THEME.muted)
                        .px_3()
                        .child(div().flex_1())
                        .child(div().w(px(90.)).flex().justify_end().child("Tokens"))
                        .child(div().w(px(90.)).flex().justify_end().child("Cost"))
                        .pr_3()
                        .gap_3(),
                )
                .child(models)
                .when_some(tasks, |d, t| {
                    d.child(heading("Hermes's own work"))
                        .child(muted(
                            "Calls Hermes makes besides your conversations, by what they are for.",
                        ))
                        .child(t)
                })
                .when_some(tools, |d, t| {
                    d.child(heading("Tools the agent used")).child(t)
                })
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "What this profile used, from Hermes's own records. Costs are Hermes's estimates from each model's published prices unless the provider reported what it charged.",
            ))
            .child(periods)
            .child(body)
            .into_any_element()
    }
}
