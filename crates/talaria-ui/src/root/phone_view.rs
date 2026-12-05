//! Settings → Phone (ADR 0019): whether phones can connect, the code that pairs one, and the paired
//! phones. Without it being switched on, nothing listens.

use gpui::{canvas, div, fill, point, prelude::*, px, size, Bounds, Context, FontWeight};
use talaria_core::phone::Link;

use super::{
    manage_view::{link, muted, row_box},
    settings_view::{choice, choices, group},
    Root,
};
use crate::{theme::THEME, Action, PhoneAction};

/// The code's side on screen, its white margin included.
const SIDE: f32 = 232.;

/// A QR code, dark on white whatever the palette, as scanners expect.
fn picture(text: &str) -> Option<gpui::AnyElement> {
    let code = qrcode::QrCode::new(text).ok()?;
    let n = code.width();
    let dark: Vec<bool> = code
        .to_colors()
        .into_iter()
        .map(|c| c == qrcode::Color::Dark)
        .collect();
    Some(
        div()
            .flex_none()
            .size(px(SIDE))
            .rounded_lg()
            .bg(gpui::white())
            .child(
                canvas(
                    |_, _, _| {},
                    move |b: Bounds<gpui::Pixels>, _, window, _| {
                        // Whole pixels, so no light seams show between the squares.
                        let s = (SIDE / (n + 8) as f32).floor();
                        let edge = ((SIDE - s * n as f32) / 2.).floor();
                        for (i, _) in dark.iter().enumerate().filter(|(_, d)| **d) {
                            let at = point(
                                b.origin.x + px(edge + (i % n) as f32 * s),
                                b.origin.y + px(edge + (i / n) as f32 * s),
                            );
                            window.paint_quad(fill(
                                Bounds::new(at, size(px(s), px(s))),
                                gpui::black(),
                            ));
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element(),
    )
}

impl Root {
    pub(super) fn phone_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let p = self.model.read(cx).phone.clone();
        let on = p.config.enabled;
        let act = |a: PhoneAction| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| {
                this.model.read(cx).dispatch(Action::Phone(a.clone()))
            })
        };
        let mut switch = group("Available on the go")
            .child(muted(
                "Reach your sessions and terminals from your phone. Talaria keeps this Mac awake while it is \
                 plugged in.",
            ))
            .child(
                choices()
                    .child(choice("phone-off".into(), "Off", !on).on_click(act(PhoneAction::Enable(false))))
                    .child(choice("phone-on".into(), "On", on).on_click(act(PhoneAction::Enable(true)))),
            );
        let mut page = div().flex().flex_col().gap_3();
        match &p.link {
            Link::Off => {}
            Link::Starting => switch = switch.child(muted("Connecting to Tailscale…")),
            Link::Failed(why) => {
                switch = switch.child(div().text_color(THEME.error).child(why.clone()))
            }
            Link::SignIn(_) => {
                switch = switch
                    .child(muted(
                        "Tailscale keeps the connection private, between your own devices. Sign in with the \
                         account you will use on your phone.",
                    ))
                    .child(
                        link("phone-sign-in", "Sign in to Tailscale", THEME.link)
                            .on_click(act(PhoneAction::SignIn)),
                    )
            }
            Link::Ready(_) => {
                switch = switch.child(muted("Ready. Only your own devices can connect."))
            }
        }
        page = page.child(switch);
        if let Link::Ready(address) = &p.link {
            let code = p.code.as_ref().and_then(|c| picture(&c.text(address)));
            let pair = group("Pair a phone");
            page = page.child(match code {
                Some(code) => pair.child(
                    div().flex().items_center().gap_5().child(code).child(
                        div().flex().flex_col().flex_1().min_w_0().gap_2().child(muted(
                            "Open Talaria on your phone and point it at this code. It works once, for five \
                             minutes.",
                        )),
                    ),
                ),
                None => pair.child(
                    link("phone-code", "Show a code", THEME.link)
                        .on_click(act(PhoneAction::NewCode)),
                ),
            });
        }
        if !p.config.devices.is_empty() {
            let mut list = group("Paired phones");
            for d in &p.config.devices {
                let id = d.id.clone();
                let sure = self.confirm_remove.as_deref() == Some(format!("phone:{id}").as_str());
                let here = p.connected.contains(&d.id);
                list = list.child(
                    row_box()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(div().font_weight(FontWeight::MEDIUM).child(d.name.clone()))
                                .child(muted(if here {
                                    "Connected now"
                                } else {
                                    "Not connected"
                                })),
                        )
                        .child(
                            link(
                                gpui::SharedString::from(format!("phone-remove-{}", d.id)),
                                if sure { "Remove this phone?" } else { "Remove" },
                                THEME.error,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let id = id.clone();
                                    this.confirm_then(format!("phone:{id}"), cx, move |this, cx| {
                                        this.model
                                            .read(cx)
                                            .dispatch(Action::Phone(PhoneAction::Remove(id)))
                                    })
                                },
                            )),
                        ),
                );
            }
            page = page.child(list);
        }
        if matches!(p.link, Link::Ready(_)) {
            page = page.child(group("Tailscale").child(
                link("phone-sign-out", "Sign out", THEME.muted).on_click(act(PhoneAction::SignOut)),
            ));
        }
        page.into_any_element()
    }
}
