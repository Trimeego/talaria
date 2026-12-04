//! Settings → Get started: what a developer needs, read from what is true now; and the tour, a card over
//! the real window (ADR 0018).

use gpui::{div, prelude::*, px, Context, FontWeight, Hsla};
use talaria_core::{
    guide::{self, Spot},
    manage::Panel,
    onboarding::{Cli, CLAUDE_BILLING, CLAUDE_PROVIDER},
};

use super::{
    manage_view::{link, muted, row_box},
    Root,
};
use crate::{theme::THEME, Action};

/// One line of the checklist: done or not, what it is, how it stands, and what to do about it.
fn check(
    done: bool,
    title: &'static str,
    line: String,
    actions: Vec<gpui::AnyElement>,
) -> gpui::Div {
    row_box().child(
        div()
            .flex()
            .gap_3()
            .child(
                div()
                    .w(px(16.))
                    .flex_none()
                    .text_color(if done { THEME.ok } else { THEME.muted })
                    .child(if done { "✓" } else { "○" }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(muted(line))
                    .child(div().flex().gap_3().children(actions)),
            ),
    )
}

/// The tour's outline around the part of the window it is talking about. It takes no clicks.
pub(super) fn outline() -> gpui::Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded_md()
        .border_2()
        .border_color(Hsla::from(THEME.link))
}

impl Root {
    pub(super) fn setup_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let m = self.model.read(cx);
        let st = &m.state;
        let claude = st.manage.claude.clone();
        let confirm = st.manage.confirm_default.is_some();
        let remote = st.profile.contains('@');
        let editor = m.editor.program.clone();
        let cli = st.manage.cli_installed;
        let helper_on = st
            .manage
            .mcp
            .ready()
            .is_some_and(|l| l.iter().any(|s| s.summary.name == "talaria"));
        let helper_busy = st.manage.busy.contains("helper");
        let helper_note = st.manage.notes.get("helper").cloned();
        let connected = matches!(
            st.conn,
            Some(talaria_gateway::supervisor::ConnState::Connected { .. })
        );
        let (model, provider) = st
            .manage
            .cron_models
            .as_ref()
            .map(|o| (o.model.clone(), o.provider.clone()))
            .unwrap_or_default();

        let others_hidden = st.manage.cron_models.as_ref().is_some_and(|o| {
            o.providers
                .iter()
                .any(|p| p.slug != CLAUDE_PROVIDER && st.models.count(&p.slug, &p.models) == 0)
        });
        // Only someone who made no choices has them made here.
        let hides = if st.models.is_empty() {
            "Other providers' models are then hidden from the model pickers (Settings → Models shows them again). "
        } else {
            ""
        };

        let go = |id: &'static str, text: &'static str, panel: Panel, cx: &mut Context<Self>| {
            link(id, text, THEME.link)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.read(cx).dispatch(Action::ShowPanel(Some(panel)))
                }))
                .into_any_element()
        };

        let claude_line = match (&claude.running, claude.cli, claude.plugin) {
            (Some(r), ..) => r.clone(),
            _ if remote => "Set this up on the machine this profile is on.".into(),
            _ if claude.ready() && provider == CLAUDE_PROVIDER => {
                if others_hidden {
                    "Connected. New sessions use your Claude subscription. Other providers' models are hidden; \
                     Choose models below shows them."
                        .into()
                } else {
                    "Connected. New sessions use your Claude subscription.".into()
                }
            }
            _ if claude.ready() => format!("Connected. New sessions use another provider. {hides}"),
            (_, None, _) => "Checking…".into(),
            _ => format!(
                "Talaria installs what is missing, opens Claude's sign-in, and makes it the default for new \
                 sessions. {hides}{CLAUDE_BILLING}"
            ),
        };
        let mut claude_do = vec![];
        if claude.running.is_some() {
            claude_do.push(
                link("setup-claude-cancel", "Cancel", THEME.muted)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.read(cx).dispatch(Action::CancelClaudeSetup)
                    }))
                    .into_any_element(),
            );
        } else if !remote
            && claude.cli.is_some()
            && !(claude.ready() && provider == CLAUDE_PROVIDER)
        {
            let text = if claude.ready() {
                "Use it for new sessions"
            } else if claude.cli == Some(Cli::SignedOut) {
                "Sign in and set up"
            } else {
                "Set up"
            };
            claude_do.push(
                link("setup-claude", text, THEME.link)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model
                            .read(cx)
                            .dispatch(Action::SetUpClaudeSubscription)
                    }))
                    .into_any_element(),
            );
        }
        claude_do.push(go(
            "setup-providers",
            "Other providers…",
            Panel::Providers,
            cx,
        ));

        let helper_do = if helper_on || !connected || remote {
            vec![]
        } else if helper_busy {
            vec![muted("Turning on…").into_any_element()]
        } else {
            vec![link("setup-helper", "Turn on", THEME.link)
                .on_click(
                    cx.listener(|this, _, _, cx| this.model.read(cx).dispatch(Action::AddHelper)),
                )
                .into_any_element()]
        };
        let cli_do = if cli == Some(true) {
            vec![]
        } else {
            vec![link("setup-cli", "Install", THEME.link)
                .on_click(cx.listener(|this, _, window, cx| {
                    window.dispatch_action(Box::new(crate::actions::InstallCli), cx);
                    this.model.read(cx).dispatch(Action::ReloadPanel);
                }))
                .into_any_element()]
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(muted(
                "Everything you need to work with agents here. Do it in any order, or skip it and find it \
                 again in Settings.",
            ))
            .child(check(
                connected,
                "Hermes Agent",
                if connected {
                    "Connected. Hermes runs your sessions.".into()
                } else {
                    "Not connected. Close this screen to install Hermes or try again.".into()
                },
                vec![],
            ))
            .child(check(
                claude.ready(),
                "Claude subscription",
                claude_line,
                claude_do,
            ))
            .when_some(claude.note, |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .when(confirm, |d| {
                d.child(go("setup-confirm", "Decide in Models…", Panel::Models, cx))
            })
            .child(check(
                !model.is_empty(),
                "Model for new sessions",
                if model.is_empty() {
                    "None yet.".into()
                } else {
                    model
                },
                vec![go("setup-models", "Choose models…", Panel::Models, cx)],
            ))
            .child(check(
                editor.is_some(),
                "Editor",
                editor.as_ref().map_or_else(
                    || "The editor your projects open in.".into(),
                    |p| p.display().to_string(),
                ),
                vec![go(
                    "setup-editor",
                    if editor.is_some() { "Change…" } else { "Set editor…" },
                    Panel::Editor,
                    cx,
                )],
            ))
            .child(check(
                cli == Some(true),
                "The talaria command",
                "See and start sessions from any terminal.".into(),
                cli_do,
            ))
            .child(check(
                helper_on,
                "Talaria's helper",
                "Adds an MCP server to Hermes, and to Claude Code if you have it, so a session can explain Talaria, \
                 open its screens and draft a bug report. It cannot change settings or send prompts. New sessions have it after about a minute."
                    .into(),
                helper_do,
            ))
            .when_some(helper_note, |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .child(
                div()
                    .flex()
                    .gap_4()
                    .pt_2()
                    .child(
                        link("setup-tour", "Take the tour", THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.tour_to(Some(0), cx))),
                    )
                    .child(
                        link("setup-first", "Start a session", THEME.link).on_click(cx.listener(
                            |_, _, window, cx| {
                                window.dispatch_action(Box::new(crate::actions::NewSession), cx)
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    /// Opens the tour at a step (with the screen it talks about), or ends it.
    pub(super) fn tour_to(&mut self, step: Option<usize>, cx: &mut Context<Self>) {
        let topics = guide::tour();
        let was = self.tour;
        self.tour = step.filter(|n| *n < topics.len());
        self.title_menu = None;
        let screen = self.tour.and_then(|n| topics[n].screen);
        let m = self.model.clone();
        if let Some(n) = self.tour {
            // A hidden sidebar cannot be pointed at.
            if topics[n].spot == Spot::Sidebar {
                let hidden =
                    m.read(cx).view.sidebar == talaria_core::projects::SidebarPlace::Hidden;
                if hidden {
                    m.update(cx, |m, cx| m.set_view(cx, |v| v.toggle_sidebar()));
                }
            }
        }
        // Ended at any step; quitting halfway through offers it again.
        if was.is_some() && self.tour.is_none() {
            self.tour_settled(cx);
        }
        if m.read(cx).state.manage.panel != screen {
            m.read(cx).dispatch(Action::ShowPanel(screen));
        }
        cx.notify();
    }

    fn tour_settled(&self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            if !m.view.toured {
                m.set_view(cx, |v| v.toured = true)
            }
        });
    }

    /// The tour's offer, a strip under the title bar each time Talaria opens until the user takes the
    /// tour or declines. `TALARIA_DEMO_OFFER=1` shows it in a demo.
    pub(super) fn tour_offer(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let m = self.model.read(cx);
        let connected = matches!(
            m.state.conn,
            Some(talaria_gateway::supervisor::ConnState::Connected { .. })
        );
        let demo = std::env::var_os("TALARIA_DEMO").is_some();
        let show = if demo {
            std::env::var_os("TALARIA_DEMO_OFFER").is_some()
        } else {
            connected && !m.view.toured
        };
        (show && self.tour.is_none()).then(|| {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_4()
                .px_4()
                .py_2()
                .text_sm()
                .bg(THEME.panel)
                .border_b_1()
                .border_color(THEME.border)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child("New to Talaria? See what it can do in a short tour."),
                )
                .child(
                    link("offer-tour", "Take the tour", THEME.link)
                        .on_click(cx.listener(|this, _, _, cx| this.tour_to(Some(0), cx))),
                )
                .child(
                    link("offer-no", "No thanks", THEME.muted)
                        .on_click(cx.listener(|this, _, _, cx| this.tour_settled(cx))),
                )
                .into_any_element()
        })
    }

    pub(super) fn tour_spot(&self) -> Option<Spot> {
        self.tour.map(|n| guide::tour()[n].spot)
    }

    pub(super) fn tour_view(&self, n: usize, cx: &mut Context<Self>) -> gpui::AnyElement {
        let topics = guide::tour();
        let t = topics[n];
        let last = n + 1 == topics.len();
        div()
            .absolute()
            .bottom(px(24.))
            .left_0()
            .w_full()
            .flex()
            .justify_center()
            .child(
                div()
                    .id("tour")
                    .occlude()
                    .w(px(460.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded_lg()
                    .bg(THEME.sidebar)
                    .border_1()
                    .border_color(THEME.border)
                    .shadow_lg()
                    .child(muted(format!("{} of {}", n + 1, topics.len())))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(t.title))
                    .child(div().text_sm().child(t.body))
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .pt_1()
                            .child(
                                div().flex_1().child(
                                    link("tour-end", "End tour", THEME.muted).on_click(
                                        cx.listener(|this, _, _, cx| this.tour_to(None, cx)),
                                    ),
                                ),
                            )
                            .when(n > 0, |d| {
                                d.child(link("tour-back", "Back", THEME.muted).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.tour_to(Some(n - 1), cx)
                                    }),
                                ))
                            })
                            .child(
                                link("tour-next", if last { "Done" } else { "Next" }, THEME.link)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.tour_to(Some(n + 1), cx)
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
