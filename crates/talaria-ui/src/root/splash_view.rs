//! The splash screen shown until the first launch has something true to show, and the About box,
//! which shows the same card. Both use the app's theme only.

use std::sync::{Arc, LazyLock};

use gpui::{div, img, prelude::*, px, Context, FontWeight, SharedString};

use super::Root;
use crate::theme::{MONO, THEME};

/// The longest the splash waits before showing the window anyway (which then says what is wrong).
pub(super) const SPLASH_MAX: std::time::Duration = std::time::Duration::from_secs(12);

pub(super) static LOGO: LazyLock<Arc<gpui::Image>> = LazyLock::new(|| {
    Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Png,
        include_bytes!("../../../../xtask/resources/AppIcon-1024.png").to_vec(),
    ))
});

const REPO: &str = "https://github.com/Trimeego/talaria";

/// Shortcuts worth knowing on day one.
const KEYS: &[(&str, &str)] = &[
    ("⌘K", "Command palette: sessions, projects and commands"),
    ("⌘N", "New session"),
    ("⌘⇧Space", "Ask Hermes from any app"),
    ("⌘B", "Show or hide the sidebar"),
    ("⌘\\", "Move the sidebar to the other side"),
];

/// Things that are not obvious from the window.
const FACTS: &[&str] = &[
    "Terminals you open in a project keep running when Talaria quits, and come back when it opens.",
    "Claude Code waiting in a terminal shows in Needs you, like a session waiting for an answer.",
    "Run talaria status in any terminal to see what needs you.",
];

impl Root {
    /// The whole window while the first launch loads: the card, and what is loading now.
    pub(super) fn splash_view(&self, step: &'static str) -> gpui::AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(THEME.bg)
            .text_color(THEME.text)
            // Room for the window buttons; double click zooms, as on the title bar.
            .child(
                div()
                    .id("splash-drag")
                    .h(px(38.))
                    .flex_none()
                    .on_click(|ev, window, _| {
                        if ev.click_count() == 2 {
                            window.titlebar_double_click();
                        }
                    }),
            )
            .child(
                div()
                    .id("splash")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .pb_6()
                    .child(card(Some(step), None)),
            )
            .into_any_element()
    }

    /// About Talaria: the splash card over the window, closed by a click outside, Close or Escape.
    pub(super) fn about_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let close = cx.listener(|this, _, _, cx| {
            this.about = false;
            cx.notify();
        });
        let news = cx.listener(|this, _, _, cx| {
            this.about = false;
            this.model.read(cx).dispatch(crate::Action::ShowPanel(Some(
                talaria_core::manage::Panel::WhatsNew,
            )));
            cx.notify();
        });
        div()
            .id("about-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(gpui::rgba(0x0000_0055))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.about = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("about")
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .rounded_lg()
                    .border_1()
                    .border_color(THEME.border)
                    .bg(THEME.bg)
                    .shadow_lg()
                    .p_6()
                    .child(card(None, Some((Box::new(close), Box::new(news))))),
            )
            .into_any_element()
    }
}

type OnClose = Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static>;

/// The shared card: logo, name, version, then either what is loading or a Close button, then the
/// shortcuts, a few facts and the project's address.
fn card(loading: Option<&'static str>, buttons: Option<(OnClose, OnClose)>) -> gpui::Div {
    div()
        .w(px(520.))
        .max_w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(img(LOGO.clone()).size(px(112.)).flex_none())
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_size(px(26.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Talaria"),
                )
                .child(
                    div()
                        .text_color(THEME.muted)
                        .child("A native Mac app for Hermes Agent"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(format!("Version {}", env!("CARGO_PKG_VERSION"))),
                ),
        )
        .when_some(loading, |d, step| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .text_color(THEME.working)
                    .child(div().size(px(7.)).rounded_full().bg(THEME.working))
                    .child(step),
            )
        })
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .rounded_lg()
                .bg(THEME.panel)
                .border_1()
                .border_color(THEME.border)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(THEME.muted)
                        .child("GOOD TO KNOW"),
                )
                .child(div().flex().flex_col().gap_1p5().children(KEYS.iter().map(
                    |(key, what)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_sm()
                            .child(
                                div()
                                    .w(px(86.))
                                    .flex_none()
                                    .font_family(MONO)
                                    .text_color(THEME.text)
                                    .child(*key),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .text_color(THEME.muted)
                                    .child(*what),
                            )
                    },
                )))
                .child(div().h(px(1.)).bg(THEME.separator))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .children(FACTS.iter().map(|fact| {
                            div()
                                .flex()
                                .gap_2()
                                .text_sm()
                                .text_color(THEME.muted)
                                .child(div().flex_none().child("•"))
                                .child(div().flex_1().min_w_0().flex().flex_col().child(*fact))
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .text_xs()
                .text_color(THEME.muted)
                .child("Open source")
                .child(
                    div()
                        .id("about-repo")
                        .cursor_pointer()
                        .text_color(THEME.link)
                        .hover(|d| d.underline())
                        .child(SharedString::from("github.com/Trimeego/talaria"))
                        .on_click(|_, _, cx| cx.open_url(REPO)),
                ),
        )
        .when_some(buttons, |d, (close, news)| {
            let button = |id: &'static str, text: &'static str, go: OnClose| {
                div()
                    .id(id)
                    .cursor_pointer()
                    .px_4()
                    .py_1()
                    .rounded_md()
                    .bg(THEME.user_bg)
                    .text_sm()
                    .child(text)
                    .on_click(go)
            };
            d.child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("about-news", "What's new", news))
                    .child(button("about-close", "Close", close)),
            )
        })
}
