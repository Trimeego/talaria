//! What's new: the change log as a page. The newest release leads; each new feature is a card, and
//! improvements and fixes are rows.

use gpui::{
    div, img, linear_color_stop, linear_gradient, prelude::*, px, Context, FontWeight, Hsla,
    SharedString,
};
use talaria_core::changelog::{self, Entry, Kind, Release};

use super::{splash_view::LOGO, Root};
use crate::{
    icons::{icon, is_icon},
    theme::THEME,
    Action,
};

/// Two cards fit side by side from this width.
const TWO_UP: f32 = 520.;
const GAP: f32 = 12.;

/// Decorative colours, from the palette's syntax colours: the status colours keep their one meaning.
fn tint(n: usize) -> Hsla {
    let s = &THEME.syntax;
    gpui::rgb([s.function, s.keyword, s.property][n % 3]).into()
}

fn tile(e: &Entry, kind: Kind, n: usize, size: f32) -> gpui::Div {
    let fallback = match kind {
        Kind::New => "gift",
        Kind::Better => "zap",
        Kind::Fixed => "wrench",
    };
    let name = if is_icon(&e.icon) { &e.icon } else { fallback };
    let c = tint(n);
    div()
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(c.opacity(0.16))
        .child(icon(name, size * 0.5, c))
}

fn pill(text: impl Into<SharedString>, c: Hsla) -> gpui::Div {
    div()
        .flex_none()
        .px_2()
        .py(px(1.))
        .rounded_full()
        .bg(c.opacity(0.16))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c)
        .child(text.into())
}

impl Root {
    pub(super) fn whats_new_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let width = self.manage_col_w.map_or(600., f32::from);
        let mut page = div().w_full().flex().flex_col().gap(px(36.)).pb_8();
        for (i, r) in changelog::releases().iter().enumerate() {
            page = page.child(self.release(r, i, width, cx));
        }
        page.into_any_element()
    }

    fn release(&self, r: &Release, nth: usize, width: f32, cx: &mut Context<Self>) -> gpui::Div {
        // A beta's news is still "Unreleased": everything since the last stable release.
        let beta = env!("CARGO_PKG_VERSION").contains("-beta.");
        let mine = match &r.version {
            Some(v) => v == env!("CARGO_PKG_VERSION"),
            None => beta,
        };
        let name = match &r.version {
            Some(v) => format!("Talaria {v}"),
            None if beta => format!("Talaria {}", env!("CARGO_PKG_VERSION")),
            None => "Fresh from the workshop".to_owned(),
        };
        let when = match &r.version {
            Some(_) => changelog::long_date(&r.date),
            None if beta => "A beta: new since the last stable release".to_owned(),
            None => "In this build, not released yet".to_owned(),
        };
        let first = nth == 0;
        let heading = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(if first { 26. } else { 19. }))
                            .font_weight(FontWeight::BOLD)
                            .child(name),
                    )
                    .when(mine && first, |d| d.child(pill("You have this", tint(0)))),
            )
            .child(div().text_xs().text_color(THEME.muted).child(when))
            .when(!r.headline.is_empty(), |d| {
                d.child(
                    div()
                        .pt_1()
                        .flex()
                        .flex_col()
                        .text_size(px(if first { 16. } else { 14. }))
                        .child(r.headline.clone()),
                )
            });
        let top = if first {
            div()
                .w_full()
                .p_5()
                .flex()
                .items_center()
                .gap_4()
                .rounded_xl()
                .border_1()
                .border_color(tint(0).opacity(0.3))
                .bg(linear_gradient(
                    120.,
                    linear_color_stop(tint(0).opacity(0.26), 0.),
                    linear_color_stop(tint(1).opacity(0.08), 1.),
                ))
                .child(img(LOGO.clone()).size(px(72.)).flex_none())
                .child(heading)
        } else {
            div()
                .w_full()
                .pt_6()
                .border_t_1()
                .border_color(THEME.separator)
                .flex()
                .child(heading)
        };
        let mut out = div().w_full().flex().flex_col().gap_4().child(top);
        for (k, (kind, entries)) in r.entries.iter().enumerate() {
            let id = format!("wn-{nth}-{k}");
            out = out.child(match kind {
                Kind::New => self.feature_cards(entries, &id, width, cx),
                _ => self.change_rows(*kind, entries, &id, cx),
            });
        }
        out
    }

    /// New features: cards, two to a row where they fit. Widths are exact so their text wraps right.
    fn feature_cards(
        &self,
        entries: &[Entry],
        id: &str,
        width: f32,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let per = if width >= TWO_UP && entries.len() > 1 {
            2
        } else {
            1
        };
        let w = (width - GAP * (per as f32 - 1.)) / per as f32;
        let mut grid = div().w_full().flex().flex_col().gap(px(GAP));
        for (row, pair) in entries.chunks(per).enumerate() {
            // A last card alone takes the whole row.
            let w = if pair.len() < per { width } else { w };
            let mut line = div().w_full().flex().gap(px(GAP));
            for (n, e) in pair.iter().enumerate() {
                let n = row * per + n;
                // Alone in its row, a card lies flat: its icon beside the words.
                let alone = pair.len() == 1 && width >= TWO_UP;
                line = line.child(
                    div()
                        .w(px(w))
                        .flex_none()
                        .p_4()
                        .flex()
                        .when(!alone, |d| d.flex_col())
                        .gap_3()
                        .rounded_xl()
                        .border_1()
                        .border_color(tint(n).opacity(0.22))
                        .bg(linear_gradient(
                            160.,
                            linear_color_stop(tint(n).opacity(0.11), 0.),
                            linear_color_stop(tint(n).opacity(0.02), 1.),
                        ))
                        .child(tile(e, Kind::New, n, 40.))
                        .child(
                            div()
                                .min_w_0()
                                .when(alone, |d| d.flex_1())
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(e.title.clone()),
                                )
                                .child(words(e))
                                .children(self.open_link(e, format!("{id}-{n}"), cx)),
                        ),
                );
            }
            grid = grid.child(line);
        }
        grid
    }

    fn change_rows(
        &self,
        kind: Kind,
        entries: &[Entry],
        id: &str,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let c = tint(if kind == Kind::Better { 1 } else { 2 });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().flex().child(pill(kind.label(), c)))
            .children(entries.iter().enumerate().map(|(n, e)| {
                div()
                    .w_full()
                    .flex()
                    .gap_3()
                    .child(tile(e, kind, if kind == Kind::Better { 1 } else { 2 }, 28.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(e.title.clone()),
                            )
                            .child(words(e))
                            .children(self.open_link(e, format!("{id}-{n}"), cx)),
                    )
            }))
    }

    /// A link to the settings screen an entry names.
    fn open_link(
        &self,
        e: &Entry,
        id: String,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        let panel = e.screen()?;
        Some(
            div()
                .id(SharedString::from(id))
                .cursor_pointer()
                .text_sm()
                .text_color(THEME.link)
                .hover(|d| d.underline())
                .child(format!("Open {} →", panel.label()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.read(cx).dispatch(Action::ShowPanel(Some(panel)))
                })),
        )
    }
}

/// An entry's text; "See Settings → X." goes, since the link below says it.
fn words(e: &Entry) -> gpui::Div {
    let text = match (e.screen(), e.text.rfind("See Settings → ")) {
        (Some(_), Some(at)) => e.text[..at].trim_end(),
        _ => e.text.as_str(),
    };
    div()
        .flex()
        .flex_col()
        .text_sm()
        .text_color(THEME.muted)
        .when(!text.is_empty(), |d| d.child(text.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_in_the_change_log_is_bundled() {
        for e in changelog::releases()
            .iter()
            .flat_map(|r| r.entries.iter().flat_map(|(_, l)| l))
        {
            assert!(is_icon(&e.icon), "no icon {:?} ({})", e.icon, e.title);
        }
    }
}
