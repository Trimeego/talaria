//! The panel that slides in over the Providers screen to add or change a custom endpoint (ADR
//! 0014): a name, the address, a key (masked, sent to Hermes only), the model, a Check that asks
//! the endpoint for its models, and whether it becomes the profile's default. Views only dispatch.

use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{
    div, prelude::*, px, Animation, AnimationExt, Context, FontWeight, SharedString, Window,
};
use talaria_core::custom_endpoints::{Draft, Endpoint};

use super::cron_sheet::{field_col, muted_text};
use super::Root;
use crate::{theme::THEME, Action, Secret};

const WIDTH: f32 = 460.;

pub(super) struct EndpointSheet {
    serial: u64,
    /// The endpoint being changed; None for a new one.
    id: Option<String>,
    had_key: bool,
    make_default: bool,
}

impl Root {
    pub(super) fn open_endpoint_sheet(
        &mut self,
        e: Option<&Endpoint>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let (name, url, model) = e.map_or_else(Default::default, |e| {
            (e.name.clone(), e.base_url.clone(), e.model.clone())
        });
        self.ep_name.update(cx, |c, cx| c.set_text(&name, cx));
        self.ep_url.update(cx, |c, cx| c.set_text(&url, cx));
        self.ep_model.update(cx, |c, cx| c.set_text(&model, cx));
        self.ep_key.update(cx, |c, cx| c.clear(cx));
        self.endpoint_sheet = Some(EndpointSheet {
            serial: SERIAL.fetch_add(1, Ordering::Relaxed),
            id: e.map(|e| e.id.clone()),
            had_key: e.is_some_and(|e| e.has_key),
            make_default: e.is_some_and(|e| e.current),
        });
        self.model.update(cx, |m, cx| {
            m.update_state(cx, |s| {
                for k in ["endpoint:form", "endpoint:check"] {
                    s.manage.notes.remove(k);
                }
                s.manage.endpoint_check = None;
                s.manage.endpoint_saved = false;
            })
        });
        if std::env::var_os("TALARIA_DEMO").is_none() {
            self.ep_name.read(cx).focus(window);
        }
        cx.notify();
    }

    pub(super) fn close_endpoint_sheet(&mut self, cx: &mut Context<Self>) {
        self.endpoint_sheet = None;
        self.ep_key.update(cx, |c, cx| c.clear(cx));
        cx.notify();
    }

    pub(super) fn save_endpoint(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.endpoint_sheet.as_ref() else {
            return;
        };
        let key = self.ep_key.read(cx).text().trim().to_owned();
        let draft = Draft {
            id: sheet.id.clone(),
            name: self.ep_name.read(cx).text().trim().to_owned(),
            base_url: self.ep_url.read(cx).text().trim().to_owned(),
            model: self.ep_model.read(cx).text().trim().to_owned(),
            api_key: (!key.is_empty()).then_some(key),
            make_default: sheet.make_default,
        };
        self.model.read(cx).dispatch(Action::SaveEndpoint { draft });
    }

    fn check_endpoint(&mut self, cx: &mut Context<Self>) {
        let key = self.ep_key.read(cx).text().trim().to_owned();
        self.model.read(cx).dispatch(Action::CheckEndpoint {
            base_url: self.ep_url.read(cx).text().trim().to_owned(),
            api_key: (!key.is_empty()).then_some(Secret(key)),
        });
    }

    pub(super) fn endpoint_sheet_view(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let manage = self.model.read(cx).state.manage.clone();
        if manage.endpoint_saved && self.endpoint_sheet.is_some() {
            // Saved: close, and clear the flag for next time.
            let me = cx.entity();
            cx.defer(move |cx| {
                me.update(cx, |this, cx| {
                    this.close_endpoint_sheet(cx);
                    this.model.update(cx, |m, cx| {
                        m.update_state(cx, |s| s.manage.endpoint_saved = false)
                    });
                })
            });
        }
        let sheet = self.endpoint_sheet.as_ref()?;
        let saving = manage.busy.contains("endpoint:form");
        let checking = manage.busy.contains("endpoint:check");
        let note = manage.notes.get("endpoint:form").cloned();
        let check_note = manage.notes.get("endpoint:check").cloned();
        let title = if sheet.id.is_some() {
            "Change custom endpoint"
        } else {
            "New custom endpoint"
        };
        let key_hint = if sheet.had_key {
            "A key is saved. Leave this empty to keep it; a new address needs the key again (Hermes drops a saved key when the address moves)."
        } else {
            "Leave empty if the server needs none. Hermes keeps it in the profile's .env; Talaria keeps no copy."
        };
        let check = manage.endpoint_check.clone();
        let models = div()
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
                            .id("ep-check")
                            .cursor_pointer()
                            .text_sm()
                            .text_color(THEME.link)
                            .child(if checking {
                                "Checking…"
                            } else {
                                "Check the address"
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.check_endpoint(cx))),
                    )
                    .child(muted_text("Asks it for the models it offers.")),
            )
            .when_some(check_note, |d, n| {
                d.child(div().text_sm().text_color(THEME.error).child(n))
            })
            .when_some(check, |d, c| {
                let colour = if c.ok { THEME.ok } else { THEME.error };
                d.child(div().text_sm().text_color(colour).child(c.message.clone()))
                    .when(!c.models.is_empty(), |d| {
                        d.child(div().flex().flex_wrap().gap_1().children(
                            c.models.iter().take(60).enumerate().map(|(i, m)| {
                                let m2 = m.clone();
                                div()
                                    .id(SharedString::from(format!("ep-model-{i}")))
                                    .cursor_pointer()
                                    .px_2()
                                    .py(px(2.))
                                    .rounded_md()
                                    .border_1()
                                    .border_color(THEME.border)
                                    .text_xs()
                                    .hover(|d| d.bg(THEME.panel))
                                    .child(m.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.ep_model.update(cx, |c, cx| c.set_text(&m2, cx));
                                        cx.notify();
                                    }))
                            }),
                        ))
                        .child(muted_text("Click one to use it."))
                    })
            });
        let on = sheet.make_default;
        let default_toggle = div()
            .id("ep-default")
            .cursor_pointer()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(
                div()
                    .size(px(14.))
                    .rounded(px(3.))
                    .border_1()
                    .border_color(if on { THEME.accent } else { THEME.border })
                    .when(on, |d| d.bg(THEME.accent)),
            )
            .child("Make it this profile's default model")
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(s) = this.endpoint_sheet.as_mut() {
                    s.make_default = !s.make_default;
                }
                cx.notify();
            }));
        let body = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(field_col("Name", self.ep_name.clone(), None))
            .child(field_col(
                "Address",
                self.ep_url.clone(),
                Some("The OpenAI-compatible base, usually ending in /v1.".into()),
            ))
            .child(field_col(
                "API key",
                self.ep_key.clone(),
                Some(key_hint.into()),
            ))
            .child(field_col("Model", self.ep_model.clone(), None))
            .child(models)
            .child(default_toggle)
            .child(muted_text(
                "New chats and scheduled tasks that use the default model then use this endpoint.",
            ));
        let panel = div()
            .id(SharedString::from(format!("ep-sheet-{}", sheet.serial)))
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
                            .id("ep-sheet-close")
                            .cursor_pointer()
                            .text_sm()
                            .text_color(THEME.muted)
                            .hover(|d| d.text_color(THEME.text))
                            .child("Cancel")
                            .on_click(cx.listener(|this, _, _, cx| this.close_endpoint_sheet(cx))),
                    ),
            )
            .child(
                div()
                    .id("ep-sheet-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.ep_scroll)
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
                            .id("ep-save")
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(THEME.user_bg)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_sm()
                            .child(if saving { "Saving…" } else { "Save" })
                            .on_click(cx.listener(|this, _, _, cx| this.save_endpoint(cx))),
                    )
                    .when_some(note, |d, n| {
                        d.child(div().flex_1().text_sm().text_color(THEME.error).child(n))
                    }),
            );
        Some(
            panel
                .with_animation(
                    SharedString::from(format!("ep-sheet-slide-{}", sheet.serial)),
                    Animation::new(std::time::Duration::from_millis(200))
                        .with_easing(gpui::ease_out_quint()),
                    |el, t| el.right(px(-WIDTH * (1. - t))),
                )
                .into_any_element(),
        )
    }
}
