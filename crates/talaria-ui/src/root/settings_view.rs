//! Settings: the list of sections beside the open one, and the General section. The sections are the
//! management screens in `Panel::SETTINGS`.

use gpui::{div, point, prelude::*, px, Context, SharedString};
use talaria_core::{
    manage::Panel,
    projects::{Appearance, Tint},
    terminals::TerminalBackend,
};

use super::{
    manage_view::{link, muted, row_box},
    Root,
};
use crate::{theme::THEME, Action};

/// The section list's width beside the content.
pub(super) const LIST_W: f32 = 190.;
/// Below this width (list and content) the list is a row above the content instead.
const SIDE_FROM: f32 = 640.;

/// One of a few choices.
pub(super) fn choice(id: String, label: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(if on { THEME.link } else { THEME.border })
        .text_sm()
        .text_color(if on { THEME.text } else { THEME.muted })
        .hover(|d| d.text_color(THEME.text))
        .child(label)
}

pub(super) fn group(title: &'static str) -> gpui::Div {
    row_box().gap_2().child(title)
}

pub(super) fn choices() -> gpui::Div {
    div().flex().flex_wrap().gap_2()
}

impl Root {
    /// ⌘, and the menus: the section looked at last, or General.
    pub(super) fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.title_menu = None;
        let m = self.model.read(cx);
        if !m.state.manage.panel.is_some_and(Panel::is_setting) {
            m.dispatch(Action::ShowPanel(Some(
                self.settings_last.unwrap_or(Panel::General),
            )));
        }
        cx.notify();
    }

    /// Whether the section list fits beside the content, from what was drawn last frame.
    pub(super) fn settings_beside(&self) -> bool {
        let content = self.manage_scroll.bounds().size.width;
        let list = if self.settings_side { LIST_W } else { 0. };
        content <= px(0.) || content + px(list) >= px(SIDE_FROM)
    }

    pub(super) fn settings_list(
        &self,
        open: Panel,
        beside: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let mut list = div()
            .id("settings-list")
            .flex()
            .flex_none()
            .border_color(THEME.border)
            .px_3()
            .py_3();
        list = if beside {
            list.w(px(LIST_W))
                .h_full()
                .flex_col()
                .gap(px(2.))
                .border_r_1()
                .overflow_y_scroll()
        } else {
            list.w_full().flex_wrap().gap_1().border_b_1()
        };
        for (i, (title, panels)) in Panel::SETTINGS.iter().enumerate() {
            if beside {
                list = list.child(
                    div()
                        .flex_none()
                        .px_2()
                        .pb_1()
                        .when(i > 0, |d| d.pt_4())
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(*title),
                );
            }
            for p in *panels {
                let p = *p;
                list = list.child(
                    div()
                        .id(SharedString::from(format!("set-{}", p.slug())))
                        .flex_none()
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .text_sm()
                        .text_color(if p == open { THEME.text } else { THEME.muted })
                        .when(p == open, |d| d.bg(THEME.panel))
                        .hover(|d| d.text_color(THEME.text))
                        .child(p.label())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.manage_scroll.set_offset(point(px(0.), px(0.)));
                            this.model.read(cx).dispatch(Action::ShowPanel(Some(p)));
                            if p == Panel::Editor {
                                this.editor_box.update(cx, |c, _| c.focus(window));
                            }
                        })),
                );
            }
        }
        list.into_any_element()
    }

    pub(super) fn general_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let m = self.model.read(cx);
        let view = m.view;
        let linked = m.state.manage.cli_installed == Some(true);
        let mut appearance = choices();
        for a in Appearance::ALL {
            appearance = appearance.child(
                choice(format!("ap-{a:?}"), a.label(), view.appearance == a).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.model
                            .update(cx, |m, cx| m.set_view(cx, |v| v.appearance = a));
                        window.refresh();
                    },
                )),
            );
        }
        let mut tint = choices();
        for t in Tint::ALL {
            let on = crate::theme::tint() == t.index();
            tint = tint.child(
                choice(format!("tint-{t:?}"), t.label(), on).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.model
                            .update(cx, |m, cx| m.set_view(cx, |v| v.tint = t));
                        window.refresh();
                    },
                )),
            );
        }
        let mut terminals = choices();
        for b in [TerminalBackend::Embedded, TerminalBackend::Rex] {
            terminals = terminals.child(
                choice(format!("tb-{b:?}"), b.label(), view.terminals == b).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.model
                            .update(cx, |m, cx| m.set_view(cx, |v| v.terminals = b))
                    },
                )),
            );
        }
        let updates = m.beta_updates.map(|beta| {
            let mut channel = choices();
            for (label, on) in [("Stable", false), ("Beta", true)] {
                channel = channel.child(
                    choice(format!("updates-{label}"), label, beta == on).on_click(
                        move |_, window, cx| {
                            window.dispatch_action(
                                Box::new(crate::actions::SetBetaUpdates { on }),
                                cx,
                            )
                        },
                    ),
                );
            }
            group("Updates")
                .child(channel)
                .child(muted(if beta {
                    "New features as soon as they can be tried: expect rough edges. Going back to \
                     Stable keeps this version until a newer stable one is out."
                } else {
                    "Finished releases only. Beta brings new features sooner, with rough edges."
                }))
                .child(
                    link("general-check", "Check for updates now", THEME.link).on_click(
                        |_, window, cx| {
                            window.dispatch_action(Box::new(crate::actions::CheckForUpdates), cx)
                        },
                    ),
                )
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(group("Light or dark").child(appearance))
            .child(group("Colour").child(tint))
            .child(group("New terminals").child(terminals))
            .child(
                group("The talaria command")
                    .child(muted("See and start sessions from any terminal."))
                    .child(if linked {
                        muted("Installed").into_any_element()
                    } else {
                        link("general-cli", "Install", THEME.link)
                            .on_click(cx.listener(|this, _, window, cx| {
                                window.dispatch_action(Box::new(crate::actions::InstallCli), cx);
                                this.model.read(cx).dispatch(Action::ReloadPanel);
                            }))
                            .into_any_element()
                    }),
            )
            .children(updates)
            .into_any_element()
    }
}
