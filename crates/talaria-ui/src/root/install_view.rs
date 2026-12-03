//! "Hermes Agent is not on this Mac": the offer to install it, the plan the user confirms first, the
//! install's steps as it runs, and what went wrong if it stopped.

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::hermes_install::{Install, StepState, INSTALLER_URL};

use super::Root;
use crate::theme::{MONO, THEME};
use crate::Action;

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

/// A line of the plan: a block (not a flex row) so it wraps; the bullet sits in its padding.
fn point(text: &'static str) -> gpui::Div {
    div()
        .relative()
        .pl(px(16.))
        .child(div().absolute().left_0().top_0().child("•"))
        .child(text)
}

impl Root {
    /// The card shown in the empty main pane while this Mac has no Hermes.
    pub(super) fn install_card(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let install = self.model.read(cx).state.install.clone();
        let model = self.model.clone();
        let mut card = div()
            .w(px(560.))
            .p_5()
            .rounded_lg()
            .border_1()
            .border_color(THEME.border)
            .bg(THEME.sidebar)
            .flex()
            .flex_col()
            .gap_3()
            .text_sm()
            .text_color(THEME.text);
        let heading = |t: &'static str| {
            div()
                .text_size(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(t)
        };
        match &install {
            Install::Idle if !self.install_plan => {
                let m = model.clone();
                card = card
                    .child(heading("Hermes Agent is not on this Mac"))
                    .child(div().text_color(THEME.muted).child(
                        "Talaria is a window onto Hermes Agent. It can install Hermes for you with Hermes's official installer, or you can install it yourself and press Retry.",
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("install-show", "Install Hermes…", true).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.install_plan = true;
                                    cx.notify();
                                }),
                            ))
                            .child(button("install-retry", "Retry", false).on_click(
                                move |_, _, cx| m.read(cx).dispatch(Action::RetryConnection),
                            )),
                    );
            }
            Install::Idle => {
                let m = model.clone();
                card = card
                    .child(heading("Install Hermes Agent"))
                    .child(div().text_color(THEME.muted).child("Before you start, what will happen:"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(point("Talaria downloads Hermes's installer over HTTPS from its official address. Hermes publishes no checksum to compare it with."))
                            .child(point("It runs as you, without administrator rights. Hermes goes into ~/.hermes and the hermes command into ~/.local/bin, which the installer adds to your PATH in your shell's startup files (such as ~/.zshrc and ~/.zprofile)."))
                            .child(point("Hermes brings its own Python and tools and, by default, a Chromium browser and a computer-use driver for its browsing and computer-use tools."))
                            .child(point("If git is missing, Homebrew may install it, or macOS may ask to install Apple's Command Line Tools: click Install there, and the install waits for it."))
                            .child(point("Steps that ask questions (API keys, a background service) are skipped. Add a model provider afterwards in Settings → Providers.")),
                    )
                    .child(
                        div()
                            .font_family(MONO)
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(INSTALLER_URL),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("install-go", "Install now", true).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.install_plan = false;
                                    m.read(cx).dispatch(Action::InstallHermes);
                                    cx.notify();
                                }),
                            ))
                            .child(button("install-back", "Cancel", false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.install_plan = false;
                                    cx.notify();
                                }),
                            )),
                    );
            }
            Install::Starting => {
                card = card
                    .child(heading("Installing Hermes Agent"))
                    .child(
                        div()
                            .text_color(THEME.muted)
                            .child("Downloading Hermes's installer…"),
                    )
                    .child(self.install_cancel(cx));
            }
            Install::Running { steps, line } => {
                card = card
                    .child(heading("Installing Hermes Agent"))
                    .child(steps_view(steps))
                    .when_some(line.clone(), |d, l| {
                        d.child(
                            div()
                                .font_family(MONO)
                                .text_xs()
                                .text_color(THEME.muted)
                                .truncate()
                                .child(l),
                        )
                    })
                    .child(self.install_cancel(cx));
            }
            Install::Failed { steps, message } => {
                let (m1, m2, m3) = (model.clone(), model.clone(), model.clone());
                card = card
                    .child(heading("Hermes was not installed"))
                    .when(!steps.is_empty(), |d| d.child(steps_view(steps)))
                    .child(div().text_color(THEME.error).child(message.clone()))
                    .child(div().text_color(THEME.muted).child(
                        "Try again, or run the installer in a terminal, where it can ask questions and show everything it does.",
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("install-again", "Try again", true).on_click(
                                move |_, _, cx| m1.read(cx).dispatch(Action::InstallHermes),
                            ))
                            .child(button("install-term", "Run it in a terminal", false).on_click(
                                move |_, _, cx| m2.read(cx).dispatch(Action::InstallHermesInTerminal),
                            ))
                            // After installing in the terminal (or by hand).
                            .child(button("install-retry2", "Retry", false).on_click(
                                move |_, _, cx| m3.read(cx).dispatch(Action::RetryConnection),
                            )),
                    );
            }
            Install::Done => {
                let failed = match &self.model.read(cx).state.conn {
                    Some(talaria_gateway::supervisor::ConnState::Failed { message, .. }) => {
                        Some(message.clone())
                    }
                    _ => None,
                };
                card = card.child(heading("Hermes Agent is installed"));
                card = match failed {
                    None => card.child(div().text_color(THEME.muted).child("Connecting…")),
                    // Connecting after the install did not work: say why, and offer Retry.
                    Some(message) => {
                        let (m1, m2) = (model.clone(), model.clone());
                        card.child(div().text_color(THEME.error).child(message))
                            .child(div().text_color(THEME.muted).child(
                                "Talaria could not connect to it yet. Retry, or run the installer in a terminal to see what it needs.",
                            ))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(button("install-retry3", "Retry", true).on_click(
                                        move |_, _, cx| m1.read(cx).dispatch(Action::RetryConnection),
                                    ))
                                    .child(button("install-term2", "Run it in a terminal", false).on_click(
                                        move |_, _, cx| m2.read(cx).dispatch(Action::InstallHermesInTerminal),
                                    )),
                            )
                    }
                };
            }
        }
        card.into_any_element()
    }

    fn install_cancel(&self, _cx: &mut Context<Self>) -> gpui::Div {
        let m = self.model.clone();
        // In a row, so the button is as wide as its label.
        div().flex().child(
            button("install-cancel", "Cancel", false)
                .on_click(move |_, _, cx| m.read(cx).dispatch(Action::CancelHermesInstall)),
        )
    }
}

fn steps_view(steps: &[(talaria_core::hermes_install::Stage, StepState)]) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(steps.iter().map(|(s, st)| {
            let (mark, color, note) = match st {
                StepState::Waiting => ("○", THEME.muted, ""),
                StepState::Running => ("●", THEME.working, ""),
                StepState::Done => ("✓", THEME.ok, ""),
                StepState::Skipped => ("–", THEME.muted, "  (skipped: it asks questions)"),
                StepState::Failed => ("×", THEME.error, ""),
            };
            div()
                .flex()
                .gap_2()
                .child(div().w(px(14.)).text_color(color).child(mark))
                .child(
                    div()
                        .text_color(if *st == StepState::Waiting {
                            THEME.muted
                        } else {
                            THEME.text
                        })
                        .child(SharedString::from(format!("{}{note}", s.title))),
                )
        }))
}
