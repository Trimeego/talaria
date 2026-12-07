//! An artifact in the main pane (ADR 0016): a header naming what made it and its version (the page
//! cannot pass itself off as Talaria), then Markdown drawn natively, or HTML and PDF in the locked-down
//! web view laid over the body. Titles, content and data are never logged.

use std::rc::Rc;

use gpui::{canvas, div, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::{
    artifact_page,
    artifacts::{self, Body, Kind, Open},
    manage::Panel,
    markdown,
};

use super::{sidebar_view::tip, Root};
use crate::icons::icon;
use crate::theme::THEME;
use crate::web_view::{self, Content};
use crate::Action;

/// What the web view should show this frame.
#[derive(Clone)]
pub(super) enum WebBody {
    Html { key: String, page: Rc<str> },
    Pdf { key: String, bytes: Rc<[u8]> },
}

/// Where an artifact row is drawn, which decides its hover action and keeps its ids unique.
#[derive(Clone, Copy)]
pub(super) enum ArtPlace<'a> {
    /// The Pinned section: Unpin.
    Pinned,
    /// A project's card in the overview: Dismiss.
    Card(&'a str),
    /// Inside a project; true when dismissed from the card (Keep on card).
    Inside(&'a str, bool),
    /// The Artifacts focus.
    List,
}

impl ArtPlace<'_> {
    fn key(&self) -> String {
        match self {
            ArtPlace::Pinned => "pin".into(),
            ArtPlace::Card(p) => format!("card-{p}"),
            ArtPlace::Inside(p, _) => format!("in-{p}"),
            ArtPlace::List => "list".into(),
        }
    }

    fn indent(&self) -> f32 {
        match self {
            ArtPlace::Card(_) | ArtPlace::Inside(..) => 14.,
            _ => 0.,
        }
    }
}

pub(super) fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Markdown => "file-text",
        Kind::Pdf => "file",
        _ => "layout-dashboard",
    }
}

pub(super) fn header_button(
    id: impl Into<SharedString>,
    name: &'static str,
    on: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .cursor_pointer()
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .hover(|d| d.bg(THEME.panel))
        .child(icon(name, 15., if on { THEME.accent } else { THEME.muted }))
}

fn menu_item(
    id: &'static str,
    label: &'static str,
    note: Option<&'static str>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .cursor_pointer()
        .px_3()
        .py_1p5()
        .flex()
        .flex_col()
        .rounded_md()
        .hover(|d| d.bg(THEME.panel))
        .child(div().text_sm().text_color(THEME.text).child(label))
        .when_some(note, |d, n| {
            d.child(div().text_xs().text_color(THEME.muted).child(n))
        })
}

impl Root {
    /// Whether a gpui overlay could be drawn where the web view sits: the native view would cover it,
    /// so it hides meanwhile.
    pub(super) fn overlay_open(&self) -> bool {
        self.palette.is_some()
            || self.about
            || self.tour.is_some()
            || self.title_menu.is_some()
            || self.artifact_menu
            || self.toast.is_some()
            || self.session_menu_open.is_some()
            || self.project_appearance.is_some()
            || self.artifact_ask.is_some()
            || self.artifact_activity
            || self.app_ask.is_some()
            || self.app_activity
        // Not `picker_for`: a model picker is drawn in its own session, never over an artifact, and one left
        // open there kept every artifact blank.
    }

    /// The web view's content for the shown artifact, preparing the page once per version.
    fn web_body(&mut self, open: &Open) -> Option<WebBody> {
        let f = open.fetched.as_ref()?;
        let key = artifacts::content_key(f);
        match (&f.body, f.artifact.kind) {
            (Body::Pdf(bytes), _) => {
                if self.web_pdf.as_ref().is_none_or(|(k, _)| *k != key) {
                    self.web_pdf = Some((key.clone(), Rc::from(bytes.as_slice())));
                }
                let bytes = self.web_pdf.as_ref().map(|(_, b)| b.clone())?;
                Some(WebBody::Pdf { key, bytes })
            }
            (Body::Text(_), Kind::Markdown) => None,
            (Body::Text(html), _) => {
                if self.web_page.as_ref().is_none_or(|(k, _)| *k != key) {
                    let data = f.data.as_ref().map(|d| d.to_string());
                    let libs = web_view::libraries();
                    let page = artifact_page::prepare(html, data.as_deref(), &libs);
                    self.web_page = Some((key.clone(), Rc::from(page)));
                    self.web_data = Some(artifacts::data_key(f));
                } else if self.web_data.as_deref() != Some(&artifacts::data_key(f)) {
                    // Same page, new data: hand it over without reloading.
                    if self.web.borrow().loaded_key() == Some(key.as_str()) {
                        let json = f.data.as_ref().map_or("null".to_owned(), |d| d.to_string());
                        self.web
                            .borrow()
                            .eval(&artifact_page::data_update_script(&json));
                        self.web_data = Some(artifacts::data_key(f));
                    }
                }
                let page = self.web_page.as_ref().map(|(_, p)| p.clone())?;
                Some(WebBody::Html { key, page })
            }
        }
    }

    /// Whether the web view has something to show this frame (else it is hidden).
    pub(super) fn web_wanted(&self, cx: &Context<Self>) -> bool {
        let m = self.model.read(cx);
        let Some(id) = m.shown_artifact() else {
            return false;
        };
        let open = m.state.artifacts.open.as_ref().filter(|o| o.id == id);
        let shows = open.and_then(|o| o.fetched.as_ref()).is_some_and(|f| {
            !matches!((&f.body, f.artifact.kind), (Body::Text(_), Kind::Markdown))
        });
        shows && !self.overlay_open()
    }

    pub(super) fn artifact_pane(&mut self, id: &str, cx: &mut Context<Self>) -> gpui::AnyElement {
        self.deliver_page_replies(cx);
        let model = self.model.clone();
        let (meta, open) = {
            let st = &model.read(cx).state.artifacts;
            (st.get(id).cloned(), st.open.clone().filter(|o| o.id == id))
        };
        let Some(open) = open else {
            return div().flex_1().into_any_element();
        };
        let fetched = open.fetched.clone();
        let a = fetched
            .as_ref()
            .map(|f| f.artifact.clone())
            .or(meta.clone())
            .unwrap_or_default();
        let shown_version = fetched.as_ref().map_or(a.version, |f| f.version);
        let versions = fetched
            .as_ref()
            .map(|f| f.versions.clone())
            .unwrap_or_default();
        let pos = versions.iter().position(|v| *v == shown_version);
        let newest = meta.as_ref().map_or(a.version, |m| m.version);
        let pinned = meta.as_ref().map_or(a.pinned, |m| m.pinned);

        let mut sub = vec![format!("v{shown_version}")];
        if shown_version != newest {
            sub.push(format!("an older version (newest v{newest})"));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        sub.extend(artifacts::header_facts(&a, open.schedules.as_deref(), now));
        // Who made it, unless a schedule is named already (it says as much, and the line is full).
        if !open.schedules.as_ref().is_some_and(|t| !t.is_empty()) {
            sub.extend(artifacts::source_label(&a));
        }

        let step = |label: &'static str, to: Option<i64>| {
            let model = model.clone();
            let id = id.to_owned();
            header_button(
                SharedString::from(format!("art-ver-{label}")),
                if label == "prev" {
                    "chevron-left"
                } else {
                    "chevron-right"
                },
                false,
            )
            .when(to.is_none(), |d| d.opacity(0.35))
            .tooltip(tip(if label == "prev" {
                "Older version"
            } else {
                "Newer version"
            }))
            .when_some(to, move |d, v| {
                d.on_click(move |_, _, cx| {
                    let follow = if v == newest { None } else { Some(v) };
                    model.update(cx, |m, cx| m.show_artifact(&id, follow, cx));
                })
            })
        };
        let renaming = self.artifact_renaming.as_deref() == Some(id);
        let prev = pos
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| versions.get(i).copied());
        let next = pos.and_then(|i| versions.get(i + 1).copied());
        let chip = if shown_version == newest {
            self.sessions_chip(id, shown_version, cx)
        } else {
            None
        };
        let is_html = a.kind == Kind::Html;

        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(THEME.border)
            .child(icon(kind_icon(a.kind), 16., THEME.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .when(renaming, |d| {
                        d.child(div().w(px(380.)).child(self.rename_box.clone()))
                    })
                    .when(!renaming, |d| {
                        d.child(
                            div()
                                .text_color(THEME.text)
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(if a.title.is_empty() {
                                    "Artifact".to_owned()
                                } else {
                                    a.title.clone()
                                }),
                        )
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(THEME.muted)
                            .truncate()
                            .child(sub.join(" · ")),
                    ),
            )
            .when_some(chip, |d, c| d.child(c))
            .when(versions.len() > 1, |d| {
                d.child(step("prev", prev)).child(step("next", next))
            })
            .child({
                let (model, id) = (model.clone(), id.to_owned());
                header_button("art-pin", "pin", pinned)
                    .tooltip(tip(if pinned {
                        "Unpin"
                    } else {
                        "Pin to the sidebar"
                    }))
                    .on_click(move |_, _, cx| {
                        model.read(cx).dispatch(Action::PinArtifact {
                            id: id.clone(),
                            pinned: !pinned,
                        })
                    })
            })
            .child(
                header_button("art-menu", "ellipsis", self.artifact_menu)
                    .tooltip(tip("More"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.artifact_menu = !this.artifact_menu;
                        this.confirm_artifact_delete = false;
                        cx.notify();
                    })),
            )
            .child({
                let model = model.clone();
                header_button("art-close", "x", false)
                    .tooltip(tip("Close"))
                    .on_click(move |_, _, cx| model.update(cx, |m, cx| m.close_artifact(cx)))
            });

        let notice = |text: String, error: bool| {
            div()
                .flex_none()
                .px_4()
                .py_1p5()
                .text_xs()
                .bg(THEME.panel)
                .text_color(if error { THEME.error } else { THEME.muted })
                .child(text)
        };
        let banner = if open.offline {
            Some(notice(
                "Talaria's saved copy: this profile's Hermes could not be reached.".into(),
                false,
            ))
        } else if let (Some(e), true) = (&open.error, fetched.is_some()) {
            Some(notice(e.clone(), true))
        } else {
            None
        };

        let body: gpui::AnyElement = match (&fetched, self.web_body(&open)) {
            (None, _) if open.loading => centered("Opening…", false),
            (None, _) => {
                let msg = open
                    .error
                    .clone()
                    .unwrap_or_else(|| "This artifact could not be opened.".into());
                let (model, id) = (model.clone(), id.to_owned());
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(div().text_color(THEME.error).max_w(px(520.)).child(msg))
                    .child(
                        div()
                            .id("art-retry")
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(THEME.panel)
                            .text_color(THEME.text)
                            .child("Try again")
                            .on_click(move |_, _, cx| {
                                model.update(cx, |m, cx| m.show_artifact(&id, None, cx))
                            }),
                    )
                    .into_any_element()
            }
            (Some(f), None) => {
                let text = match &f.body {
                    Body::Text(t) => t.clone(),
                    Body::Pdf(_) => String::new(),
                };
                let w = self
                    .artifact_col_w
                    .map_or(760., |w| (w - 64.).clamp(240., 760.));
                div()
                    .id("artifact-md")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.artifact_scroll)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .py_6()
                            .child(
                                div()
                                    .w(px(w))
                                    .flex()
                                    .flex_col()
                                    .text_color(THEME.text)
                                    .child(self.blocks(
                                        &markdown::parse(&text),
                                        &format!("art{}", f.artifact.id),
                                        "",
                                    )),
                            ),
                    )
                    .into_any_element()
            }
            (Some(_), Some(web)) => {
                let pane = self.web.clone();
                let dark = !crate::theme::is_light();
                let visible = !self.overlay_open();
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        if !visible {
                            pane.borrow_mut().hide();
                            return;
                        }
                        let content = match &web {
                            WebBody::Html { key, page } => Content::Html { key, html: page },
                            WebBody::Pdf { key, bytes } => Content::Pdf { key, bytes },
                        };
                        let state = pane.borrow_mut().show(window, bounds, &content, dark);
                        // gpui ignores a refresh asked for while it draws: ask for the next frame.
                        if demo_check(&pane, window) || state == web_view::State::Preparing {
                            window.on_next_frame(|w, _| w.refresh());
                        }
                    },
                )
                .flex_1()
                .size_full()
                .into_any_element()
            }
        };
        // The Markdown column's width, from the scroll area's bounds last frame.
        let bw = f32::from(self.artifact_scroll.bounds().size.width);
        self.artifact_col_w = (bw > 0.).then_some(bw);

        let menu = self.artifact_menu.then(|| {
            let (m1, m2, m3) = (model.clone(), model.clone(), model.clone());
            let (id1, id3, id4) = (id.to_owned(), id.to_owned(), id.to_owned());
            let title4 = a.title.clone();
            let a2 = a.clone();
            let confirm = self.confirm_artifact_delete;
            div()
                .absolute()
                .top(px(44.))
                .right(px(12.))
                .w(px(250.))
                .p_1()
                .flex()
                .flex_col()
                .rounded_lg()
                .border_1()
                .border_color(THEME.border)
                .bg(THEME.bg)
                .shadow_lg()
                .child(
                    menu_item(
                        "art-browser",
                        "Open in Browser",
                        Some("Leaves Talaria's sandbox: the page can reach the network."),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.artifact_menu = false;
                        m1.read(cx)
                            .dispatch(Action::OpenArtifactInBrowser(id1.clone()));
                        cx.notify();
                    })),
                )
                .child(
                    menu_item(
                        "art-refresh",
                        "Keep Updated…",
                        Some("A scheduled task that refreshes its data."),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.artifact_menu = false;
                        m2.read(cx)
                            .dispatch(Action::ShowPanel(Some(Panel::Scheduled)));
                        this.open_cron_sheet(None, window, cx);
                        let name = format!("Refresh {}", a2.title);
                        let prompt = artifacts::refresh_prompt(&a2);
                        let folder = a2.cwd.clone();
                        this.cron_name.update(cx, |c, cx| c.set_text(&name, cx));
                        this.cron_schedule
                            .update(cx, |c, cx| c.set_text("0 8 * * *", cx));
                        this.cron_prompt.update(cx, |c, cx| c.set_text(&prompt, cx));
                        if !folder.is_empty() {
                            this.cron_folder.update(cx, |c, cx| c.set_text(&folder, cx));
                        }
                        cx.notify();
                    })),
                )
                .when(is_html, |d| {
                    d.child(
                        menu_item(
                            "art-activity",
                            "Activity…",
                            Some("What changed its data and the sessions it started."),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.open_activity(cx))),
                    )
                })
                .child(
                    menu_item("art-rename", "Rename…", None).on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.artifact_menu = false;
                            this.artifact_renaming = Some(id4.clone());
                            let t = title4.clone();
                            this.rename_box.update(cx, |c, cx| {
                                c.set_text(&t, cx);
                                c.focus(window);
                            });
                            cx.notify();
                        },
                    )),
                )
                .child(
                    menu_item(
                        "art-delete",
                        if confirm {
                            "Click again to delete"
                        } else {
                            "Delete…"
                        },
                        Some("Every version, for good."),
                    )
                    .when(confirm, |d| d.text_color(THEME.error))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.confirm_artifact_delete {
                            this.artifact_menu = false;
                            this.confirm_artifact_delete = false;
                            m3.read(cx).dispatch(Action::DeleteArtifact(id3.clone()));
                            m3.update(cx, |m, cx| m.close_artifact(cx));
                        } else {
                            this.confirm_artifact_delete = true;
                        }
                        cx.notify();
                    })),
                )
        });

        let ask = self.ask_sheet(cx);
        let activity = self.activity_sheet(cx);
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            .child(header)
            .when_some(banner, |d, b| d.child(b))
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .when_some(menu, |d, m| d.child(m))
            .when_some(ask, |d, s| d.child(s))
            .when_some(activity, |d, s| d.child(s))
            .into_any_element()
    }
}

/// `TALARIA_DEMO_WEBCHECK=<dir>` (with `TALARIA_DEMO_ARTIFACT`): four seconds after the demo page
/// shows, write what WebKit drew. True while still waiting (keep painting).
pub(super) fn demo_check(
    pane: &Rc<std::cell::RefCell<web_view::WebPane>>,
    window: &gpui::Window,
) -> bool {
    thread_local! {
        static STARTED: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
        static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static SCRIPTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    let Some(dir) = std::env::var_os("TALARIA_DEMO_WEBCHECK") else {
        return false;
    };
    // Demo windows only: the check writes the page's text to disk.
    let demo = std::env::var("TALARIA_DEMO").ok();
    if demo.is_none()
        || (std::env::var_os("TALARIA_DEMO_ARTIFACT").is_none()
            && demo.as_deref() != Some("mcp-app"))
        || DONE.with(|d| d.get())
    {
        return false;
    }
    let wait = std::env::var("TALARIA_DEMO_WEBCHECK_AT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    let started = STARTED.with(|s| *s.get().get_or_insert_with(std::time::Instant::now));
    STARTED.with(|s| s.set(Some(started)));
    // `TALARIA_DEMO_WEBCHECK_SCRIPT=<js>` runs in the page halfway (it acts as the page would, e.g.
    // calling `talaria.update`, since synthetic clicks do not reach the window).
    if started.elapsed() >= std::time::Duration::from_millis(wait * 500)
        && !SCRIPTED.with(|s| s.get())
    {
        SCRIPTED.with(|s| s.set(true));
        if let Ok(js) = std::env::var("TALARIA_DEMO_WEBCHECK_SCRIPT") {
            pane.borrow().eval(&js);
        }
    }
    if started.elapsed() < std::time::Duration::from_secs(wait) {
        return true;
    }
    DONE.with(|d| d.set(true));
    let dir = std::path::Path::new(&dir);
    if std::env::var_os("TALARIA_DEMO_WEBCHECK_KEYS").is_some() {
        pane.borrow_mut().demo_check_keys(window, dir);
    } else {
        pane.borrow().demo_check(dir);
    }
    false
}

fn centered(text: &'static str, error: bool) -> gpui::AnyElement {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .text_color(if error { THEME.error } else { THEME.muted })
        .child(text)
        .into_any_element()
}

impl Root {
    /// An artifact's row in the sidebar (Pinned, project cards): its kind, title and when it changed.
    pub(super) fn artifact_line(
        &self,
        a: &artifacts::Artifact,
        place: ArtPlace,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let model = self.model.clone();
        let shown = model.read(cx).shown_artifact() == Some(a.id.as_str());
        let id = a.id.clone();
        // Ids carry the place (and project): the same artifact may be drawn in Pinned and on its
        // card, and two rows with one id share gpui's click state, so neither opens.
        let key = place.key();
        let indent = place.indent();
        let action: Option<(&'static str, &'static str, Action)> = match place {
            ArtPlace::Pinned => Some((
                "x",
                "Unpin",
                Action::PinArtifact {
                    id: a.id.clone(),
                    pinned: false,
                },
            )),
            ArtPlace::Card(_) => Some((
                "x",
                "Dismiss from card",
                Action::DismissArtifact(a.id.clone()),
            )),
            ArtPlace::Inside(_, true) => Some((
                "undo-2",
                "Keep on card",
                Action::KeepArtifactOnCard(a.id.clone()),
            )),
            ArtPlace::Inside(_, false) | ArtPlace::List => None,
        };
        let hover_action = action.map(|(glyph, what, act)| {
            let dismiss = matches!(act, Action::DismissArtifact(_));
            let (undo_id, title) = (a.id.clone(), a.title.clone());
            div()
                .id(SharedString::from(format!("art-act-{key}-{}", a.id)))
                .absolute()
                .top(px(5.))
                .right_2()
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(THEME.panel)
                .invisible()
                .group_hover("artifact-row", |s| s.visible())
                .child(icon(glyph, 12., THEME.muted))
                .tooltip(tip(what))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.model.read(cx).dispatch(act.clone());
                    if dismiss {
                        let name = if title.is_empty() {
                            "Artifact".to_owned()
                        } else {
                            title.clone()
                        };
                        this.show_toast(
                            format!(
                                "{name} is off the card; it stays in the project and in Artifacts"
                            ),
                            Some(Action::KeepArtifactOnCard(undo_id.clone())),
                            cx,
                        );
                    }
                    cx.notify();
                }))
        });
        let mut sub = Vec::new();
        // Changes by anyone but the person: their own clicks on the page are not updates.
        let updated = artifacts::updated_by_others(a);
        if updated > 0.0 {
            sub.push(format!("updated {}", super::sidebar_view::ago(updated)));
        }
        sub.extend(artifacts::source_label(a));
        if let ArtPlace::List = place {
            let m = model.read(cx);
            let projects = m.state.all_projects();
            let owner = artifacts::owner(a, &projects);
            if let Some(p) = projects.iter().find(|p| p.id == owner) {
                sub.push(p.name.clone());
            }
        }
        if let ArtPlace::Inside(_, true) = place {
            sub.push("not on the card".to_owned());
        }
        div()
            .id(SharedString::from(format!("art-{key}-{}", a.id)))
            .group("artifact-row")
            .relative()
            .cursor_pointer()
            .map(|d| super::sidebar_view::mark_selected(d, self.on_screen(shown, false, cx)))
            .pl(px(12. + indent))
            .pr_3()
            .py(px(5.))
            .border_b_1()
            .border_color(THEME.separator)
            .flex()
            .gap_2()
            .items_start()
            .child(
                div()
                    .mt(px(3.))
                    .child(icon(kind_icon(a.kind), 12., THEME.muted)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_sm().text_color(THEME.text).child(
                        if a.title.is_empty() {
                            "Artifact".to_owned()
                        } else {
                            a.title.clone()
                        },
                    ))
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(sub.join(" · ")),
                    ),
            )
            .children(hover_action)
            .on_click(move |_, _, cx| model.update(cx, |m, cx| m.show_artifact(&id, None, cx)))
            .into_any_element()
    }

    /// The Artifacts focus: every artifact of the profile, newest first, dismissed ones included.
    pub(super) fn artifacts_list(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let st = &self.model.read(cx).state.artifacts;
        let missing = matches!(st.plugin, artifacts::Plugin::Missing);
        let mut list: Vec<artifacts::Artifact> = st.list.clone();
        if list.is_empty() {
            return vec![div()
                .px_3()
                .py_2()
                .text_sm()
                .text_color(THEME.muted)
                .child(if missing {
                    "This profile's Hermes cannot make artifacts yet: install the plugin from \
                     Settings → Artifacts."
                } else {
                    "No artifacts yet. Ask a session for a dashboard, report or page to keep."
                })
                .into_any_element()];
        }
        list.sort_by(|a, b| b.changed().total_cmp(&a.changed()));
        list.iter()
            .map(|a| self.artifact_line(a, ArtPlace::List, cx))
            .collect()
    }

    /// Settings → Artifacts: every artifact of the profile, or the offer to install the plugin.
    pub(super) fn artifacts_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use talaria_core::artifacts::Plugin;
        let model = self.model.clone();
        let (plugin, mut list, local, busy, note, version) = {
            let m = model.read(cx);
            let st = &m.state.artifacts;
            (
                st.plugin.clone(),
                st.list.clone(),
                !m.state.profile.contains('@'),
                st.plugin_busy,
                st.plugin_note.clone(),
                st.plugin_version.clone(),
            )
        };
        list.sort_by(|a, b| b.changed().total_cmp(&a.changed()));
        let button = |id: &'static str, label: &'static str, primary: bool| {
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
        };
        let intro = div().text_sm().text_color(THEME.muted).child(
            "Pages, documents and dashboards your sessions make with the artifact tools. Pin one \
                 to keep it in the sidebar; a scheduled task can keep its data current.",
        );
        let body: gpui::AnyElement = match plugin.clone() {
            Plugin::Missing => {
                let (m1, m2, m3) = (model.clone(), model.clone(), model.clone());
                let failed = note.is_some();
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().text_color(THEME.text).child(
                        "This profile's Hermes does not have the talaria-artifacts plugin, so its \
                         sessions cannot make artifacts yet. Install adds it through Hermes (its \
                         security check runs as for any plugin) and keeps it up to date with Talaria.",
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                button("art-install", if busy { "Installing…" } else { "Install" }, true)
                                    .when(!busy, |d| {
                                        d.on_click(move |_, _, cx| {
                                            m1.read(cx).dispatch(Action::InstallArtifactsPlugin)
                                        })
                                    }),
                            )
                            // Hermes's own command, if its API could not do it.
                            .when(failed && local && !busy, |d| {
                                d.child(button("art-install-term", "Install in a Terminal", false).on_click(
                                    move |_, _, cx| {
                                        m3.read(cx).dispatch(Action::InstallArtifactsPluginInTerminal)
                                    },
                                ))
                            })
                            .child(button("art-check", "Check Again", false).on_click(
                                move |_, _, cx| m2.read(cx).dispatch(Action::RefreshArtifacts),
                            )),
                    )
                    .when(failed && !local, |d| {
                        d.child(div().text_xs().text_color(THEME.muted).child(format!(
                            "Or run this on that machine, then check again: {}",
                            artifacts::install_command(&model.read(cx).state.profile)
                        )))
                    })
                    .into_any_element()
            }
            Plugin::Unknown => div()
                .text_sm()
                .text_color(THEME.muted)
                .child("Looking for artifacts…")
                .into_any_element(),
            Plugin::Failed(e) => div()
                .text_sm()
                .text_color(THEME.error)
                .child(format!("Could not read artifacts: {e}"))
                .into_any_element(),
            Plugin::Ready if list.is_empty() => div()
                .text_sm()
                .text_color(THEME.muted)
                .child("No artifacts yet. Ask a session for a dashboard, a page or a document.")
                .into_any_element(),
            Plugin::Ready => div()
                .flex()
                .flex_col()
                .children(list.iter().map(|a| {
                    let (open, pin) = (model.clone(), model.clone());
                    let (id, pid, pinned) = (a.id.clone(), a.id.clone(), a.pinned);
                    let mut sub = vec![format!("v{}", a.version)];
                    let updated = artifacts::updated_by_others(a);
                    if updated > 0.0 {
                        sub.push(format!("updated {}", super::sidebar_view::ago(updated)));
                    }
                    if let Some(at) = a.last_changes.user {
                        sub.push(format!("you changed it {}", super::sidebar_view::ago(at)));
                    }
                    sub.extend(artifacts::source_label(a));
                    div()
                        .id(SharedString::from(format!("al-{}", a.id)))
                        .cursor_pointer()
                        .px_2()
                        .py_2()
                        .flex()
                        .items_center()
                        .gap_3()
                        .border_b_1()
                        .border_color(THEME.separator)
                        .hover(|d| d.bg(THEME.panel))
                        .child(icon(kind_icon(a.kind), 16., THEME.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().truncate().text_color(THEME.text).child(
                                    if a.title.is_empty() {
                                        "Artifact".to_owned()
                                    } else {
                                        a.title.clone()
                                    },
                                ))
                                .child(
                                    div()
                                        .truncate()
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(sub.join(" · ")),
                                ),
                        )
                        .child(
                            header_button(
                                SharedString::from(format!("al-pin-{}", a.id)),
                                "pin",
                                pinned,
                            )
                            .tooltip(tip(if pinned {
                                "Unpin"
                            } else {
                                "Pin to the sidebar"
                            }))
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                pin.read(cx).dispatch(Action::PinArtifact {
                                    id: pid.clone(),
                                    pinned: !pinned,
                                })
                            }),
                        )
                        .on_click(move |_, _, cx| {
                            open.update(cx, |m, cx| m.show_artifact(&id, None, cx))
                        })
                }))
                .into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(intro)
            .child(body)
            .when(matches!(plugin, Plugin::Ready) || busy, |d| {
                let line = if busy {
                    "Updating the artifacts plugin to this Talaria's version…".to_owned()
                } else if talaria_core::artifacts::outdated(version.as_deref()) {
                    format!(
                        "The artifacts plugin is older than this Talaria's ({}).",
                        talaria_core::artifacts::bundled_version()
                    )
                } else {
                    format!(
                        "Artifacts plugin {}, up to date.",
                        version.clone().unwrap_or_default()
                    )
                };
                d.child(div().text_xs().text_color(THEME.muted).child(line))
            })
            .when_some(note.clone(), |d, n| {
                d.child(div().text_xs().text_color(THEME.error).child(n))
            })
            .child(self.claude_skill_section(cx))
            .into_any_element()
    }

    /// Claude Code makes artifacts with `hermes artifacts`; the skill tells it how (this Mac only).
    fn claude_skill_section(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use talaria_core::claude_skill::SkillState;
        let model = self.model.clone();
        let (st, note) = {
            let a = &model.read(cx).state.artifacts;
            (a.claude_skill, a.skill_note.clone())
        };
        let (line, action) = match st {
            None => ("Looking for the skill…", None),
            Some(SkillState::Missing) => (
                "Claude Code can make artifacts too, with `hermes artifacts`. The skill tells it \
                 when and how: Install copies it to ~/.claude/skills/talaria-artifacts.",
                Some("Install for Claude Code"),
            ),
            Some(SkillState::Edited) => (
                "Claude Code's copy of the skill has been edited, so Talaria leaves it alone. \
                 Update replaces it with this Talaria's.",
                Some("Update the Skill"),
            ),
            // Replaced at startup; still here only if that failed.
            Some(SkillState::Stale) => (
                "Claude Code has an older Talaria's copy of the skill.",
                Some("Update the Skill"),
            ),
            Some(SkillState::Current) => (
                "Claude Code has the skill (~/.claude/skills/talaria-artifacts): ask it for a \
                 dashboard or report to keep in Talaria. New Claude Code sessions pick it up.",
                None,
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .pt_4()
            .border_t_1()
            .border_color(THEME.separator)
            .child(
                div()
                    .text_color(THEME.text)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Claude Code"),
            )
            .child(div().text_sm().text_color(THEME.muted).child(line))
            .when_some(action, |d, label| {
                d.child(
                    div().flex().child(
                        div()
                            .id("art-skill")
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(THEME.panel)
                            .text_color(THEME.text)
                            .hover(|d| d.opacity(0.85))
                            .child(label)
                            .on_click(move |_, _, cx| {
                                model.read(cx).dispatch(Action::InstallClaudeSkill)
                            }),
                    ),
                )
            })
            .when_some(note, |d, n| {
                d.child(div().text_xs().text_color(THEME.error).child(n))
            })
            .into_any_element()
    }
}
