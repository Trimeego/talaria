//! Settings → Models: the default for new sessions, and which models sessions may pick.

use gpui::{div, prelude::*, px, Context, FontWeight};

use super::{
    manage_view::{link, muted, row_box},
    Root,
};
use crate::{icons::icon, theme::THEME, Action};

impl Root {
    pub(super) fn models_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let state = &self.model.read(cx).state;
        let chosen = state.models.clone();
        let busy = state.manage.busy.contains("model:default");
        let note = state.manage.notes.get("model:default").cloned();
        let ask = state.manage.confirm_default.clone();
        let Some(options) = state.manage.cron_models.clone() else {
            return muted("Loading models…").into_any_element();
        };
        let mut page = div().flex().flex_col().gap_3().child(muted(
            "Only the models you tick here can be picked, in sessions and scheduled tasks. New sessions start with \
             the default. Hermes's own menus, outside Talaria, still list everything.",
        ));
        let default_name = options
            .providers
            .iter()
            .find(|p| p.slug == options.provider)
            .map_or(options.provider.clone(), |p| p.name.clone());
        page =
            page.child(
                row_box()
                    .child(
                        div()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child("New sessions use"),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(
                        if options.model.is_empty() {
                            "No default model yet".to_owned()
                        } else {
                            format!("{} · {default_name}", options.model)
                        },
                    ))
                    .when(busy, |d| d.child(muted("Changing…"))),
            );
        if let Some((provider, model, why)) = ask {
            page = page.child(row_box().child(why).child(
                link("model-confirm", format!("Use {model} anyway"), THEME.link).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.model.read(cx).dispatch(Action::SetDefaultModel {
                            provider: provider.clone(),
                            model: model.clone(),
                            confirmed: true,
                        })
                    }),
                ),
            ));
        }
        if let Some(n) = note {
            page = page.child(div().text_sm().text_color(THEME.error).child(n));
        }
        if options.providers.is_empty() {
            page = page.child(muted(
                "No provider is connected. Connect one in Settings → Providers.",
            ));
        }
        // Providers nothing is chosen from wait behind one line, unless nothing is chosen at all.
        const MORE: &str = "*more";
        let (mine, others): (Vec<_>, Vec<_>) = options.providers.iter().partition(|p| {
            chosen.count(&p.slug, &p.models) > 0 || self.models_open.contains(&p.slug)
        });
        let show_others = mine.is_empty() || self.models_open.contains(MORE);
        let (n_mine, n_others) = (mine.len(), others.len());
        for (i, p) in mine.into_iter().chain(others).enumerate() {
            if i == n_mine && n_mine > 0 {
                let text = match (show_others, n_others) {
                    (true, _) => "Fewer providers".to_owned(),
                    (_, 1) => "1 more provider…".to_owned(),
                    (_, n) => format!("{n} more providers…"),
                };
                page = page.child(link("models-more", text, THEME.link).on_click(cx.listener(
                    |this, _, _, cx| {
                        if !this.models_open.remove(MORE) {
                            this.models_open.insert(MORE.to_owned());
                        }
                        cx.notify();
                    },
                )));
            }
            if i >= n_mine && !show_others {
                break;
            }
            let open = self.models_open.contains(&p.slug);
            let n = chosen.count(&p.slug, &p.models);
            let (s_open, s_all) = (p.slug.clone(), p.slug.clone());
            let mut card = row_box().child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id(gpui::SharedString::from(format!("mo-{}", p.slug)))
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon(
                                if open {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                },
                                12.,
                                THEME.muted,
                            ))
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if n == 0 { THEME.muted } else { THEME.text })
                                    .child(p.name.clone()),
                            )
                            .child(div().flex_none().text_xs().text_color(THEME.muted).child(
                                match n {
                                    0 => "none".to_owned(),
                                    n if n == p.models.len() => format!("all {n}"),
                                    n => format!("{n} of {}", p.models.len()),
                                },
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.models_open.remove(&s_open) {
                                    this.models_open.insert(s_open.clone());
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        link(
                            format!("ma-{}", p.slug),
                            if n == 0 { "Add all" } else { "Remove" },
                            THEME.link,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.choose_models(cx, |c| c.set_provider(&s_all, n == 0))
                        })),
                    ),
            );
            if open {
                for m in &p.models {
                    let on = chosen.allows(&p.slug, m);
                    let is_default = options.provider == p.slug && &options.model == m;
                    let (slug, all, model) = (p.slug.clone(), p.models.clone(), m.clone());
                    let (dp, dm) = (p.slug.clone(), m.clone());
                    card = card.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .child(
                                div()
                                    .id(gpui::SharedString::from(format!("mt-{}-{m}", p.slug)))
                                    .cursor_pointer()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .gap_2()
                                    .child(div().w(px(16.)).flex_none().child(if on {
                                        "✓"
                                    } else {
                                        ""
                                    }))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_color(if on { THEME.text } else { THEME.muted })
                                            .child(m.clone()),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.choose_models(cx, |c| c.set(&slug, &all, &model, !on))
                                    })),
                            )
                            .child(if is_default {
                                muted("Default").into_any_element()
                            } else {
                                link(format!("md-{}-{m}", p.slug), "Make default", THEME.link)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.model.read(cx).dispatch(Action::SetDefaultModel {
                                            provider: dp.clone(),
                                            model: dm.clone(),
                                            confirmed: false,
                                        })
                                    }))
                                    .into_any_element()
                            }),
                    );
                }
            }
            page = page.child(card);
        }
        page.into_any_element()
    }

    fn choose_models(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut talaria_core::models::Selectable),
    ) {
        let m = self.model.read(cx);
        let mut chosen = m.state.models.clone();
        f(&mut chosen);
        m.dispatch(Action::SetModels(chosen));
    }
}
