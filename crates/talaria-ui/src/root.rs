//! The main window: sidebar, transcript and composer.

use gpui::{
    div, prelude::*, px, App, Bounds, Context, Entity, FontWeight, IntoElement, ParentElement,
    ScrollHandle, SharedString, Styled, Subscription, Window, WindowBounds, WindowOptions,
};
use talaria_core::{
    app::{Section, SessionRow},
    markdown::{self, Block},
    session::{Activity, SessionView},
    transcript::{Delivery, Row, ToolState},
};
use talaria_gateway::{prompt::PromptKind, supervisor::ConnState};

use crate::{
    composer::{Composer, ComposerEvent},
    theme::{MONO, THEME},
    Action, Model,
};

pub struct Root {
    model: Entity<Model>,
    composer: Entity<Composer>,
    scroll: ScrollHandle,
    /// Follow new output only while the reader is at the bottom.
    stick: bool,
    last_selected: Option<String>,
    /// The session whose draft the composer currently shows.
    draft_for: Option<String>,
    /// Session whose delete awaits a second click.
    confirm_delete: Option<String>,
    _subs: Vec<Subscription>,
}

pub fn open_main_window(cx: &mut App, model: Entity<Model>) {
    let bounds = Bounds::centered(None, gpui::size(px(1100.), px(760.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |window, cx| {
            let root = cx.new(|cx| Root::new(model, cx));
            let focus = root.read(cx).composer.clone();
            window.focus(&gpui::Focusable::focus_handle(focus.read(cx), cx));
            root
        },
    )
    .expect("open the main window");
    cx.activate(true);
}

impl Root {
    pub fn new(model: Entity<Model>, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(Composer::new);
        let mut subs = vec![cx.observe(&model, |this, model, cx| {
            // Switching sessions: keep what was typed for the old one, show the new one's draft.
            let selected = model.read(cx).state.selected.clone();
            if selected != this.draft_for {
                let typed = this.composer.read(cx).text().to_owned();
                if let Some(old) = this.draft_for.take() {
                    model.read(cx).dispatch(Action::Draft {
                        session_id: old,
                        text: typed,
                    });
                }
                let next = selected
                    .as_ref()
                    .and_then(|id| model.read(cx).state.drafts.get(id).cloned())
                    .unwrap_or_default();
                this.composer.update(cx, |c, cx| c.set_text(&next, cx));
                this.draft_for = selected;
            }
            cx.notify();
        })];
        subs.push(
            cx.subscribe(&composer, |this, composer, ev: &ComposerEvent, cx| {
                let selected = this.model.read(cx).state.selected.clone();
                let Some(session_id) = selected else { return };
                match ev {
                    ComposerEvent::Submit(text) => {
                        let queued = this
                            .model
                            .read(cx)
                            .state
                            .open
                            .get(&session_id)
                            .is_some_and(|v| v.running);
                        let draft_session = session_id.clone();
                        this.model.read(cx).dispatch(Action::Submit {
                            session_id,
                            text: text.clone(),
                            queued,
                        });
                        composer.update(cx, |c, cx| c.clear(cx));
                        this.model.read(cx).dispatch(Action::Draft {
                            session_id: draft_session,
                            text: String::new(),
                        });
                    }
                    ComposerEvent::Interrupt => {
                        let running = this
                            .model
                            .read(cx)
                            .state
                            .open
                            .get(&session_id)
                            .filter(|v| v.running)
                            .map(|v| v.execution_generation);
                        if let Some(execution_generation) = running {
                            this.model.read(cx).dispatch(Action::Interrupt {
                                session_id,
                                execution_generation,
                            });
                        }
                    }
                }
            }),
        );
        Self {
            model,
            composer,
            scroll: ScrollHandle::new(),
            stick: true,
            last_selected: None,
            draft_for: None,
            confirm_delete: None,
            _subs: subs,
        }
    }

    /// Pin, archive and delete for one sidebar row, shown on hover. Delete asks twice.
    fn row_actions(&self, r: &SessionRow, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let btn = |id: String, label: &str, color: gpui::Rgba| {
            div()
                .id(SharedString::from(id))
                .cursor_pointer()
                .px_1()
                .text_xs()
                .text_color(color)
                .child(label.to_owned())
        };
        let id = r.session_id.clone();
        let confirming = self.confirm_delete.as_deref() == Some(id.as_str());
        let (m1, i1, pinned) = (self.model.clone(), id.clone(), r.pinned);
        let (m2, i2) = (self.model.clone(), id.clone());
        let i3 = id.clone();
        div()
            .id(SharedString::from(format!("acts-{id}")))
            // Floats over the row's right edge: hidden actions take no layout space.
            .absolute()
            .top_1()
            .right_2()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(THEME.panel)
            .border_1()
            .border_color(THEME.border)
            .flex()
            .gap_2()
            .when(!confirming, |d| {
                d.invisible().group_hover("session-row", |s| s.visible())
            })
            .child(
                btn(
                    format!("pin-{id}"),
                    if pinned { "Unpin" } else { "Pin" },
                    THEME.muted,
                )
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    m1.read(cx).dispatch(Action::Pin {
                        session_id: i1.clone(),
                        pinned: !pinned,
                    })
                }),
            )
            .child(
                btn(format!("arch-{id}"), "Archive", THEME.muted).on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    m2.read(cx).dispatch(Action::Archive {
                        session_id: i2.clone(),
                    })
                }),
            )
            .child(
                btn(
                    format!("del-{id}"),
                    if confirming {
                        "Delete for good?"
                    } else {
                        "Delete"
                    },
                    THEME.error,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    if this.confirm_delete.as_deref() == Some(i3.as_str()) {
                        this.confirm_delete = None;
                        this.model.read(cx).dispatch(Action::Delete {
                            session_id: i3.clone(),
                        });
                    } else {
                        this.confirm_delete = Some(i3.clone());
                        // The second click is only good for a few seconds.
                        let expiring = i3.clone();
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_secs(4))
                                .await;
                            let _ = this.update(cx, |t, cx| {
                                if t.confirm_delete.as_deref() == Some(expiring.as_str()) {
                                    t.confirm_delete = None;
                                    cx.notify();
                                }
                            });
                        })
                        .detach();
                    }
                    cx.notify();
                })),
            )
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = &self.model.read(cx).state;
        let selected = state.selected.clone();
        let (conn_label, conn_color) = match &state.conn {
            None | Some(ConnState::Connecting { .. }) => ("Connecting…", THEME.muted),
            Some(ConnState::Connected { .. }) => ("Connected", THEME.ok),
            Some(ConnState::Reconnecting { .. }) => ("Reconnecting…", THEME.working),
            Some(ConnState::Failed { .. }) => ("Not connected", THEME.error),
        };
        let sections = state.sidebar_sections();
        let model = self.model.clone();
        let mut list = div().id("session-list").flex_1().overflow_y_scroll();
        for (section, rows) in sections {
            let (title, color) = match section {
                Section::NeedsYou => ("Needs you", THEME.accent),
                Section::Pinned => ("Pinned", THEME.muted),
                Section::Recents => ("Recents", THEME.muted),
            };
            list = list.child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(title.to_uppercase()),
            );
            for (r, activity) in rows {
                let actions = self.row_actions(&r, cx);
                let is_sel = selected.as_deref() == Some(r.session_id.as_str());
                let id = r.session_id.clone();
                let model = model.clone();
                let title = if r.title.is_empty() {
                    "Untitled".to_owned()
                } else {
                    r.title.clone()
                };
                let loud = matches!(activity, Activity::NeedsInput | Activity::Error);
                list = list.child(
                    div()
                        .id(SharedString::from(format!("s-{}", r.session_id)))
                        .group("session-row")
                        .relative()
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .flex()
                        .gap_2()
                        .items_start()
                        .when(is_sel, |d| d.bg(THEME.panel))
                        .hover(|d| d.bg(THEME.panel))
                        .child(status_dot(&r.session_id, activity))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .truncate()
                                        .text_color(THEME.text)
                                        .when(loud, |d| d.font_weight(FontWeight::SEMIBOLD))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .truncate()
                                        .text_color(match activity {
                                            Activity::NeedsInput => THEME.accent,
                                            Activity::Error => THEME.error,
                                            Activity::Working => THEME.working,
                                            Activity::Idle => THEME.muted,
                                        })
                                        .child(match activity {
                                            Activity::NeedsInput => {
                                                "Waiting for your answer".to_owned()
                                            }
                                            Activity::Error => "Last turn failed".to_owned(),
                                            Activity::Working => "Working…".to_owned(),
                                            Activity::Idle => r.preview.clone().unwrap_or_default(),
                                        }),
                                ),
                        )
                        .child(actions)
                        .on_click(move |_, _, cx| {
                            model.read(cx).dispatch(Action::Select(id.clone()))
                        }),
                );
            }
        }
        div()
            .w(px(280.))
            .h_full()
            .flex()
            .flex_col()
            .bg(THEME.sidebar)
            .border_r_1()
            .border_color(THEME.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_3()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(THEME.text)
                            .child("Talaria"),
                    )
                    .child(
                        div()
                            .id("new-session")
                            .cursor_pointer()
                            .px_2()
                            .rounded_md()
                            .bg(THEME.panel)
                            .text_color(THEME.text)
                            .child("+ New")
                            .on_click({
                                let model = model.clone();
                                move |_, _, cx| model.read(cx).dispatch(Action::NewSession)
                            }),
                    ),
            )
            .child(list)
            .child(
                div()
                    .px_3()
                    .py_2()
                    .border_t_1()
                    .border_color(THEME.border)
                    .flex()
                    .gap_2()
                    .items_center()
                    .text_sm()
                    .text_color(conn_color)
                    .child(div().size_2().rounded_full().bg(conn_color))
                    .child(conn_label),
            )
    }

    fn blocks(blocks: &[Block], prefix: &str) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(blocks.iter().enumerate().map(|(n, b)| {
                let id = format!("{prefix}-{n}");
                match b {
                    Block::Paragraph(spans) => div().child(spans_text(spans)),
                    Block::Heading { level, spans } => div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(match level {
                            1 => 22.,
                            2 => 19.,
                            _ => 16.,
                        }))
                        .child(spans_text(spans)),
                    Block::Code { text, .. } => {
                        let copy = text.clone();
                        div().child(
                            div()
                                .id(SharedString::from(format!("code-{id}")))
                                .group("code")
                                .relative()
                                .rounded_md()
                                .bg(THEME.code_bg)
                                .child(
                                    div()
                                        .id(SharedString::from(format!("codescroll-{id}")))
                                        .px_3()
                                        .py_2()
                                        .font_family(MONO)
                                        .text_sm()
                                        // Long lines scroll sideways; nothing is cut off.
                                        .overflow_x_scroll()
                                        .child(text.clone()),
                                )
                                .child(
                                    copy_button(format!("copy-{id}"), "Copy", copy, "code")
                                        .absolute()
                                        .top_1()
                                        .right_1(),
                                ),
                        )
                    }
                    Block::Quote(inner) => div()
                        .pl_3()
                        .border_l_2()
                        .border_color(THEME.border)
                        .text_color(THEME.muted)
                        .child(Self::blocks(inner, &id)),
                    Block::List { start, items } => {
                        div().flex().flex_col().gap_1().pl_4().children(
                            items.iter().enumerate().map(|(i, item)| {
                                let marker = match start {
                                    Some(s) => format!("{}.", s + i as u64),
                                    None => "•".to_owned(),
                                };
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(div().text_color(THEME.muted).child(marker))
                                    .child(div().flex_1().child(Self::blocks(item, &id)))
                            }),
                        )
                    }
                    Block::Rule => div().h(px(1.)).bg(THEME.border),
                }
            }))
    }

    fn row(&self, row: &Row, view: &SessionView) -> gpui::AnyElement {
        match row {
            Row::User {
                text,
                delivery,
                input_id,
                ..
            } => {
                let status: Option<(String, gpui::Rgba)> = match delivery {
                    Delivery::Sending => Some(("Sending…".into(), THEME.muted)),
                    Delivery::Retrying => {
                        Some(("Reconnecting, will send again…".into(), THEME.working))
                    }
                    Delivery::Queued => {
                        Some(("Queued behind the running turn".into(), THEME.muted))
                    }
                    Delivery::Failed(m) => Some((format!("Not sent: {m}"), THEME.error)),
                    Delivery::Persisted => None,
                };
                let failed = matches!(delivery, Delivery::Failed(_));
                let model = self.model.clone();
                let session_id = view.session_id.clone();
                let input_id = input_id.clone();
                div()
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .max_w(px(620.))
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(THEME.user_bg)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().child(text.clone()))
                            .when_some(status, |d, (s, c)| {
                                d.child(div().text_xs().text_color(c).child(s))
                            })
                            .when(failed && input_id.is_some(), |d| {
                                let input_id = input_id.clone().unwrap_or_default();
                                let (m1, s1, i1) =
                                    (model.clone(), session_id.clone(), input_id.clone());
                                d.child(
                                    div()
                                        .flex()
                                        .gap_3()
                                        .text_xs()
                                        .child(
                                            div()
                                                .id("retry-input")
                                                .cursor_pointer()
                                                .underline()
                                                .text_color(THEME.text)
                                                .child("Retry")
                                                .on_click(move |_, _, cx| {
                                                    m1.read(cx).dispatch(Action::RetryInput {
                                                        session_id: s1.clone(),
                                                        input_id: i1.clone(),
                                                    })
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id("discard-input")
                                                .cursor_pointer()
                                                .text_color(THEME.muted)
                                                .child("Discard")
                                                .on_click(move |_, _, cx| {
                                                    model.read(cx).dispatch(Action::DiscardInput {
                                                        session_id: session_id.clone(),
                                                        input_id: input_id.clone(),
                                                    })
                                                }),
                                        ),
                                )
                            }),
                    )
                    .into_any_element()
            }
            Row::Assistant { key, text, open } => div()
                .id(SharedString::from(format!("msg-{}", key.0)))
                .group("msg")
                .relative()
                .text_color(THEME.text)
                .child(Self::blocks(&markdown::parse(text), &format!("a{}", key.0)))
                // A reply still streaming has nothing final to copy yet.
                .when(!*open, |d| {
                    d.child(
                        copy_button(format!("copymsg-{}", key.0), "Copy", text.clone(), "msg")
                            .absolute()
                            .top_0()
                            .right_0(),
                    )
                })
                .into_any_element(),
            Row::Reasoning { text, open, .. } => div()
                .text_sm()
                .text_color(THEME.muted)
                .pl_3()
                .border_l_2()
                .border_color(THEME.border)
                .child(if *open {
                    format!("Thinking… {text}")
                } else {
                    "Thought for a moment".to_owned()
                })
                .into_any_element(),
            Row::Tool {
                name,
                context,
                state,
                percent,
                summary,
                ..
            } => div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(THEME.panel)
                .text_sm()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .text_color(if *state == ToolState::Running {
                                    THEME.working
                                } else {
                                    THEME.ok
                                })
                                .child(if *state == ToolState::Running {
                                    "▸"
                                } else {
                                    "✓"
                                }),
                        )
                        .child(div().font_family(MONO).child(name.clone()))
                        .when_some(context.clone(), |d, c| {
                            d.child(div().flex_1().truncate().text_color(THEME.muted).child(c))
                        })
                        .when_some(*percent, |d, p| {
                            d.child(div().text_color(THEME.muted).child(format!("{p}%")))
                        }),
                )
                .when_some(summary.clone(), |d, s| {
                    d.child(div().text_xs().text_color(THEME.muted).child(s))
                })
                .into_any_element(),
            Row::Notice { text, .. } => div()
                .text_sm()
                .text_color(THEME.muted)
                .child(text.clone())
                .into_any_element(),
            Row::Error { message, .. } => div()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(THEME.error)
                .text_color(THEME.error)
                .child(message.clone())
                .into_any_element(),
        }
    }

    fn prompts(&self, view: &SessionView) -> Vec<gpui::AnyElement> {
        view.prompts
            .iter()
            .map(|p| {
                let busy = view.answering.contains(&p.prompt.prompt_id);
                let title = match p.kind {
                    PromptKind::Approval => "Approval needed",
                    PromptKind::Clarify => "Hermes is asking",
                };
                let body = p
                    .command
                    .clone()
                    .or_else(|| p.question.clone())
                    .or_else(|| p.description.clone());
                let model = self.model.clone();
                div()
                    .px_3()
                    .py_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(THEME.accent)
                    .bg(THEME.panel)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(THEME.accent)
                            .child(title),
                    )
                    .when_some(body, |d, b| {
                        d.child(div().font_family(MONO).text_sm().child(b))
                    })
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .children(p.choices.iter().enumerate().map(|(i, choice)| {
                                let (model, prompt, choice) =
                                    (model.clone(), p.prompt.clone(), choice.clone());
                                let kind = p.kind;
                                div()
                                    .id(SharedString::from(format!(
                                        "choice-{}-{i}",
                                        p.prompt.prompt_id
                                    )))
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(THEME.user_bg)
                                    .when(busy, |d| d.opacity(0.5))
                                    .when(!busy, |d| {
                                        d.cursor_pointer().hover(|d| d.bg(THEME.border))
                                    })
                                    .child(choice.clone())
                                    .on_click(move |_, _, cx| {
                                        if busy {
                                            return;
                                        }
                                        let a = match kind {
                                            PromptKind::Approval => Action::Approve {
                                                prompt: prompt.clone(),
                                                choice: choice.clone(),
                                            },
                                            PromptKind::Clarify => Action::Clarify {
                                                prompt: prompt.clone(),
                                                answer: choice.clone(),
                                            },
                                        };
                                        model.read(cx).dispatch(a);
                                    })
                            })),
                    )
                    .into_any_element()
            })
            .collect()
    }

    /// ⌘1, ⌘2, … pick the choice of the first open prompt; no choice is ever the default.
    fn on_shortcut(&mut self, ev: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let m = &ev.keystroke.modifiers;
        if !m.platform || m.shift || m.alt {
            return;
        }
        let Some(n) = ev
            .keystroke
            .key
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=9).contains(n))
        else {
            return;
        };
        let model = self.model.read(cx);
        let Some(view) = model.state.selected_view() else {
            return;
        };
        let Some(p) = view
            .prompts
            .iter()
            .find(|p| !view.answering.contains(&p.prompt.prompt_id))
        else {
            return;
        };
        let Some(choice) = p.choices.get(n - 1) else {
            return;
        };
        let (prompt, choice) = (p.prompt.clone(), choice.clone());
        let action = match p.kind {
            PromptKind::Approval => Action::Approve { prompt, choice },
            PromptKind::Clarify => Action::Clarify {
                prompt,
                answer: choice,
            },
        };
        model.dispatch(action);
    }

    fn main_pane(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let model = self.model.clone();
        let state = &model.read(cx).state;
        let failed = match &state.conn {
            Some(ConnState::Failed { message }) => Some(message.clone()),
            _ => None,
        };
        let Some(view) = state.selected_view().cloned() else {
            return div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(THEME.muted)
                .child(
                    div()
                        .text_color(THEME.text)
                        .text_size(px(20.))
                        .child("Pick a session or start a new one"),
                )
                .when_some(failed, |d, m| {
                    d.child(div().text_color(THEME.error).max_w(px(560.)).child(m))
                        .child(
                            div()
                                .id("retry-conn")
                                .cursor_pointer()
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(THEME.panel)
                                .text_color(THEME.text)
                                .child("Retry")
                                .on_click({
                                    let model = model.clone();
                                    move |_, _, cx| model.read(cx).dispatch(Action::RetryConnection)
                                }),
                        )
                })
                .into_any_element();
        };
        let title = view
            .title
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Untitled".into());
        let activity = match view.activity() {
            Activity::Idle => ("", THEME.muted),
            Activity::Working => ("Working…", THEME.working),
            Activity::NeedsInput => ("Needs your input", THEME.accent),
            Activity::Error => ("Last turn failed", THEME.error),
        };
        let rows: Vec<gpui::AnyElement> = view
            .transcript
            .rows
            .iter()
            .map(|r| self.row(r, &view))
            .collect();
        let prompts = self.prompts(&view);
        div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .py_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(THEME.border)
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(THEME.text)
                            .child(title),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .items_center()
                            .when_some(view.status_text.clone(), |d, s| {
                                d.child(div().text_xs().text_color(THEME.muted).child(s))
                            })
                            .child(div().text_xs().text_color(activity.1).child(activity.0))
                            .when(view.running, |d| {
                                let model = self.model.clone();
                                let id = view.session_id.clone();
                                let generation = view.execution_generation;
                                d.child(
                                    div()
                                        .id("interrupt")
                                        .cursor_pointer()
                                        .px_2()
                                        .rounded_md()
                                        .bg(THEME.panel)
                                        .text_color(THEME.text)
                                        .child("Stop")
                                        .on_click(move |_, _, cx| {
                                            model.read(cx).dispatch(Action::Interrupt {
                                                session_id: id.clone(),
                                                execution_generation: generation,
                                            })
                                        }),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .id("transcript")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .text_color(THEME.text)
                    .children(rows)
                    .children(prompts),
            )
            .child(
                div()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(THEME.border)
                    .child(self.composer.clone()),
            )
            .into_any_element()
    }
}

fn spans_text(spans: &[markdown::Span]) -> gpui::StyledText {
    use gpui::{HighlightStyle, StyledText, UnderlineStyle};
    let mut text = String::new();
    let mut runs = Vec::new();
    for s in spans {
        let start = text.len();
        text.push_str(&s.text);
        let mut h = HighlightStyle::default();
        if s.style.bold {
            h.font_weight = Some(FontWeight::BOLD);
        }
        if s.style.italic {
            h.font_style = Some(gpui::FontStyle::Italic);
        }
        if s.style.code {
            h.background_color = Some(THEME.code_bg.into());
        }
        if s.style.link {
            h.color = Some(THEME.link.into());
            h.underline = Some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            });
        }
        if s.style.strike {
            h.strikethrough = Some(gpui::StrikethroughStyle {
                thickness: px(1.),
                ..Default::default()
            });
        }
        if h != HighlightStyle::default() {
            runs.push((start..text.len(), h));
        }
    }
    StyledText::new(text).with_highlights(runs)
}

impl gpui::Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Follow the stream only if the reader had not scrolled up; a newly opened session starts at the end.
        let selected = self.model.read(cx).state.selected.clone();
        if selected != self.last_selected {
            self.last_selected = selected;
            self.stick = true;
        } else {
            let max = self.scroll.max_offset().height;
            self.stick = max <= px(0.) || (self.scroll.offset().y + max) > px(-48.);
        }
        if self.stick {
            self.scroll.scroll_to_bottom();
        }
        div()
            .size_full()
            .on_key_down(
                cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| this.on_shortcut(ev, cx)),
            )
            .flex()
            .bg(THEME.bg)
            .text_color(THEME.text)
            .child(self.sidebar(cx))
            .child(self.main_pane(cx))
    }
}

/// A small "Copy" control that appears when its group is hovered and confirms in place.
fn copy_button(
    id: String,
    label: &str,
    text: String,
    group: &'static str,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .invisible()
        .group_hover(group, |s| s.visible())
        .cursor_pointer()
        .px_2()
        .rounded_md()
        .text_xs()
        .bg(THEME.panel)
        .text_color(THEME.muted)
        .hover(|d| d.text_color(THEME.text))
        .child(label.to_owned())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        })
}

/// A fixed-size status marker so titles stay aligned. Orange is reserved for "needs you".
fn status_dot(id: &str, activity: Activity) -> gpui::AnyElement {
    use gpui::{Animation, AnimationExt};
    let dot = div().mt(px(5.)).size(px(8.)).rounded_full();
    match activity {
        Activity::NeedsInput => dot.bg(THEME.accent).into_any_element(),
        Activity::Error => dot.bg(THEME.error).into_any_element(),
        Activity::Working => dot
            .bg(THEME.working)
            .with_animation(
                SharedString::from(format!("pulse-{id}")),
                Animation::new(std::time::Duration::from_millis(1200)).repeat(),
                |d, t| d.opacity(0.35 + 0.65 * (1.0 - (2.0 * t - 1.0).abs())),
            )
            .into_any_element(),
        Activity::Idle => dot.into_any_element(),
    }
}
