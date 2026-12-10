//! The window chrome (ADR 0010), kept minimal: a title bar with the sidebar toggle and New session on
//! the left and two menus (Layout, Settings) on the right; a sidebar of search, what needs the user,
//! what is pinned, one focus block (Recent, Projects or Archived) and the profile rail.

use gpui::{
    div, prelude::*, px, AnyElement, AnyView, Context, FontWeight, MouseButton, Render, Rgba,
    SharedString, Styled, Window,
};
use talaria_core::guide::Spot;
use talaria_core::mcp_app::Summary;
use talaria_core::{
    app::{Section, SessionRow},
    manage::Panel,
    projects::{Focus as SideFocus, ProjectOrder, ProjectSession, ProjectSummary, SidebarPlace},
    session::Activity,
};
use talaria_gateway::supervisor::ConnState;

use super::{session_mark, Root};
use crate::{
    icons::{icon, project_icon},
    theme::THEME,
    Action,
};

/// One session line's content.
struct Line<'a> {
    id: &'a str,
    title: &'a str,
    preview: Option<&'a str>,
    activity: Activity,
    /// Extra left indent, for sessions nested under a project or lane.
    indent: f32,
    /// The session's list row, for its hover actions (pin, rename, archive…).
    row: Option<&'a SessionRow>,
    /// The model it uses, for the icon the user chose for it.
    model: Option<&'a str>,
    /// Where it stands with its project's card in the Projects overview (None outside projects).
    card: Option<CardMark>,
    /// Its place in its lane inside a project, for Move up / Move down (None elsewhere).
    place: Option<talaria_core::row_order::Place>,
}

/// A project session's place on its project's card, which decides its hover action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CardMark {
    /// On the card: it can be dismissed.
    OnCard,
    /// Dismissed: it can be put back.
    Dismissed,
}

impl<'a> Line<'a> {
    fn row(r: &'a SessionRow, activity: Activity) -> Self {
        Self {
            id: &r.session_id,
            title: &r.title,
            preview: r.preview.as_deref(),
            activity,
            indent: 0.,
            row: Some(r),
            model: r.model.as_deref(),
            card: None,
            place: None,
        }
    }
}

/// A row of a project's lane being dragged to a new place (`Root::reorderable`).
struct RowDrag {
    place: talaria_core::row_order::Place,
    name: String,
}

/// What follows the pointer while a row is dragged: its name.
struct RowGhost(String);

impl gpui::Render for RowGhost {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(THEME.panel)
            .border_1()
            .border_color(THEME.border)
            .shadow_md()
            .text_sm()
            .text_color(THEME.text)
            .child(self.0.clone())
    }
}

/// A machine in the profile rail: its name, health colour, and (key, name) of each profile.
type RailGroup = (String, Option<Rgba>, Vec<(String, String)>);

/// Which title-bar menu is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TitleMenu {
    Layout,
    Settings,
}

/// A one-line tooltip.
struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(THEME.panel)
            .border_1()
            .border_color(THEME.border)
            .text_xs()
            .text_color(THEME.text)
            .child(self.0.clone())
    }
}

pub(super) fn tip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut gpui::App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

/// How a sidebar row shows that it is on screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OnScreen {
    No,
    /// On screen beside the pane that has the keyboard (a docked terminal and the session): a tint.
    Beside,
    /// The pane being typed into (or the only one shown): a tint and a bar on its left edge.
    Typing,
}

/// Marks the sidebar row that is on screen (the row must be `relative`). A hover does not cover it.
pub(super) fn mark_selected(
    d: gpui::Stateful<gpui::Div>,
    on: OnScreen,
) -> gpui::Stateful<gpui::Div> {
    match on {
        OnScreen::No => d.hover(|d| d.bg(THEME.panel)),
        OnScreen::Beside => d.bg(THEME.selected_row),
        OnScreen::Typing => d.bg(THEME.selected_row).child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(px(3.))
                .bg(THEME.focus),
        ),
    }
}

impl Root {
    /// How the main pane's row (session or artifact) and the docked terminal's row are marked
    /// when on screen: with a terminal docked beside the main pane, only the one with the keyboard
    /// gets the bar.
    pub(super) fn on_screen(&self, shown: bool, terminal: bool, cx: &gpui::App) -> OnScreen {
        if !shown {
            return OnScreen::No;
        }
        let m = self.model.read(cx);
        let docked = m.view.panes.docks() && m.shown_terminal().is_some();
        if docked && terminal != self.keys_in_terminal {
            OnScreen::Beside
        } else {
            OnScreen::Typing
        }
    }
}

/// A small square icon button.
fn icon_button(id: impl Into<SharedString>, name: &str, active: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .cursor_pointer()
        .size(px(24.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_md()
        .when(active, |d| d.bg(THEME.panel))
        .hover(|d| d.bg(THEME.panel))
        .child(icon(
            name,
            15.,
            if active { THEME.text } else { THEME.muted },
        ))
}

/// A project's colour, or the muted text colour when it has none.
fn tint(color: Option<&str>) -> Rgba {
    color
        .and_then(talaria_core::projects::parse_color)
        .map_or(THEME.muted, |c| Rgba {
            r: c.r,
            g: c.g,
            b: c.b,
            a: 1.0,
        })
}

/// A profile's square colour: a stable hue from its name.
fn profile_hue(name: &str) -> Rgba {
    let h = name
        .bytes()
        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let c = talaria_core::projects::parse_color(&format!("hsl({} 45% 42%)", h % 360))
        .expect("a valid hsl");
    Rgba {
        r: c.r,
        g: c.g,
        b: c.b,
        a: 1.0,
    }
}

fn section_label(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(THEME.muted)
        .child(text.into())
}

impl Root {
    /// The title bar: the window's own buttons sit over its left end.
    pub(super) fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        let hidden = m.view.sidebar == SidebarPlace::Hidden;
        let new_runs = m.state.inbox_new();
        let menu = self.title_menu;
        let (toggle, new) = (self.model.clone(), self.model.clone());
        div()
            .h(px(38.))
            .flex_none()
            .flex()
            .items_center()
            .gap_1()
            .pl(px(80.))
            .pr_2()
            .bg(THEME.sidebar)
            .border_b_1()
            .border_color(THEME.border)
            .child(
                icon_button("tb-sidebar", "panel-left", false)
                    .tooltip(tip(if hidden {
                        "Show sidebar  ⌘B"
                    } else {
                        "Hide sidebar  ⌘B"
                    }))
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |m, cx| m.set_view(cx, |v| v.toggle_sidebar()))
                    }),
            )
            .child(
                icon_button("tb-new", "plus", false)
                    .tooltip(tip("New session  ⌘N"))
                    .on_click(move |_, _, cx| {
                        let m = new.read(cx);
                        m.dispatch(Action::NewSession {
                            cwd: m.new_session_cwd(),
                        })
                    }),
            )
            // The empty middle is where the window is dragged; a double click zooms it.
            .child(
                div()
                    .id("tb-drag")
                    .flex_1()
                    .h_full()
                    .on_click(|ev, window, _| {
                        if ev.click_count() == 2 {
                            window.titlebar_double_click();
                        }
                    }),
            )
            .child(
                icon_button(
                    "tb-layout",
                    "layout-dashboard",
                    menu == Some(TitleMenu::Layout),
                )
                .relative()
                .when(self.tour_spot() == Some(Spot::Layout), |d| {
                    d.child(super::setup_view::outline())
                })
                .tooltip(tip("Layout"))
                .on_click(
                    cx.listener(|this, _, _, cx| this.toggle_title_menu(TitleMenu::Layout, cx)),
                ),
            )
            .child(
                div()
                    .relative()
                    .when(self.tour_spot() == Some(Spot::Settings), |d| {
                        d.child(super::setup_view::outline())
                    })
                    .child(
                        icon_button("tb-settings", "settings", menu == Some(TitleMenu::Settings))
                            .tooltip(tip("Settings and management"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_title_menu(TitleMenu::Settings, cx)
                            })),
                    )
                    // New Inbox runs: a dot, since the Inbox lives in this menu.
                    .when(new_runs > 0, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(2.))
                                .right(px(2.))
                                .size(px(6.))
                                .rounded_full()
                                .bg(THEME.text),
                        )
                    }),
            )
    }

    fn toggle_title_menu(&mut self, which: TitleMenu, cx: &mut Context<Self>) {
        self.title_menu = if self.title_menu == Some(which) {
            None
        } else {
            Some(which)
        };
        cx.notify();
    }

    /// The open title-bar menu, over everything; a click outside closes it.
    pub(super) fn title_menu_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let which = self.title_menu?;
        let m = self.model.read(cx);
        let view = m.view;
        let new_runs = m.state.inbox_new();
        // `checked`: None for a plain item, Some for one of a choice (with its check column).
        let item = |id: &str, label: String, checked: Option<bool>| {
            div()
                .id(SharedString::from(format!("tm-{id}")))
                .cursor_pointer()
                .px_3()
                .py(px(5.))
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .text_color(THEME.text)
                .hover(|d| d.bg(THEME.panel))
                .when_some(checked, |d, on| {
                    d.child(div().w(px(12.)).text_xs().child(if on { "✓" } else { "" }))
                })
                .child(div().flex_1().child(label))
        };
        let close = cx.listener(|this, _, _, cx| {
            this.title_menu = None;
            cx.notify();
        });
        let mut list = div()
            .absolute()
            .top(px(40.))
            .w(px(250.))
            .py_1()
            .rounded_md()
            .bg(THEME.sidebar)
            .border_1()
            .border_color(THEME.border)
            .shadow_lg()
            .flex()
            .flex_col();
        match which {
            TitleMenu::Layout => {
                list = list.right(px(40.));
                let place = |p: SidebarPlace, label: &str, key: &str| {
                    let model = self.model.clone();
                    item(key, label.to_owned(), Some(view.sidebar == p)).on_click(cx.listener(
                        move |this, _, _, cx| {
                            model.update(cx, |m, cx| {
                                m.set_view(cx, |v| {
                                    v.sidebar = p;
                                    if p != SidebarPlace::Hidden {
                                        v.sidebar_side = p;
                                    }
                                })
                            });
                            this.title_menu = None;
                        },
                    ))
                };
                list = list
                    .child(place(SidebarPlace::Left, "Sidebar on the left", "left"))
                    .child(place(
                        SidebarPlace::Right,
                        "Sidebar on the right  ⌘\\",
                        "right",
                    ))
                    .child(place(SidebarPlace::Hidden, "No sidebar  ⌘B", "hidden"))
                    .child(div().my_1().h(px(1.)).bg(THEME.border));
                for l in talaria_core::projects::PaneLayout::ALL {
                    let model = self.model.clone();
                    list = list.child(
                        item(
                            &format!("pl-{l:?}"),
                            l.label().to_owned(),
                            Some(view.panes == l),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            model.update(cx, |m, cx| m.set_view(cx, |v| v.panes = l));
                            this.title_menu = None;
                        })),
                    );
                }
            }
            TitleMenu::Settings => {
                list = list.right(px(8.));
                for p in Panel::MENU {
                    let model = self.model.clone();
                    let label = if p == Panel::Inbox && new_runs > 0 {
                        format!("{}  ·  {new_runs} new", p.label())
                    } else {
                        p.label().to_owned()
                    };
                    list = list.child(item(p.label(), label, None).on_click(cx.listener(
                        move |this, _, _, cx| {
                            model.read(cx).dispatch(Action::ShowPanel(Some(p)));
                            this.title_menu = None;
                            cx.notify();
                        },
                    )));
                }
                list = list
                    .child(div().my_1().h(px(1.)).bg(THEME.border))
                    .child(
                        item("settings", "Settings…  ⌘,".into(), None)
                            .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
                    )
                    .child(
                        item("palette", "Command palette  ⌘K".into(), None).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.title_menu = None;
                                window
                                    .dispatch_action(Box::new(crate::actions::CommandPalette), cx);
                            },
                        )),
                    );
            }
        }
        Some(
            div()
                .absolute()
                .size_full()
                .child(
                    div()
                        .id("tm-backdrop")
                        .absolute()
                        .size_full()
                        .on_click(close),
                )
                .child(list)
                .into_any_element(),
        )
    }

    /// One session line: status dot, title, and (when it says something) a second line.
    fn session_line(&self, line: Line<'_>, cx: &mut Context<Self>) -> AnyElement {
        let Line {
            id,
            title,
            preview,
            activity,
            indent,
            row,
            model,
            card,
            place,
        } = line;
        // The open session's own model when it has one (what the header shows, and current after a
        // /model switch); otherwise the list's.
        let m = self.model.read(cx);
        let live = m.state.open.get(id).and_then(|v| v.model.as_deref());
        let model_icon = m
            .model_icons
            .icon_for(live.or(model))
            .filter(|i| crate::icons::is_icon(i))
            .map(str::to_owned);
        // An ESP Buddy character's face, when this session has one (only a fun extra: missing, the usual icon).
        let agent = talaria_core::buddy::session_key(&m.state.profile, id);
        let face = m.buddy.face(&agent).map(|p| p.to_path_buf());
        let selected = self.model.read(cx).state.selected.as_deref() == Some(id);
        // The ⋯ menu (sessions only: a terminal row has no row and no card).
        let has_menu = row.is_some() || card.is_some();
        let menu_key = format!("{indent}-{id}");
        let menu_open = self.session_menu_open.as_deref() == Some(menu_key.as_str());
        let menu = (has_menu && menu_open)
            .then(|| self.session_menu(id, title, indent, row, card, place.as_ref(), cx));
        let more = has_menu.then(|| {
            let key = menu_key.clone();
            icon_button(format!("sess-more-{menu_key}"), "ellipsis", menu_open)
                .size(px(20.))
                // Floats over the row's right edge: it takes no layout space.
                .absolute()
                .top(px(5.))
                .right_2()
                .bg(THEME.panel)
                .when(!menu_open, |d| {
                    d.invisible().group_hover("session-row", |s| s.visible())
                })
                .tooltip(tip("Session actions"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_session_menu(&key, cx)
                }))
        });
        let model = self.model.clone();
        let sid = id.to_owned();
        let title = if title.is_empty() {
            "Untitled".to_owned()
        } else {
            title.to_owned()
        };
        // A finished turn the user has not looked at calls for them too, in green (not the
        // orange of "needs you").
        let unseen = self.model.read(cx).state.unseen_reply(id);
        let loud = unseen || matches!(activity, Activity::NeedsInput | Activity::Error);
        let subtitle = match activity {
            Activity::NeedsInput => "Waiting for your answer".to_owned(),
            Activity::Error => "Last turn failed".to_owned(),
            Activity::Working => "Working…".to_owned(),
            Activity::Idle if unseen => "Finished · new reply".to_owned(),
            // A preview that only repeats the title (a first message used as the title) says nothing.
            Activity::Idle => preview
                .filter(|p| p.trim() != title.trim())
                .unwrap_or_default()
                .to_owned(),
        };
        let line = div()
            .id(SharedString::from(format!("s-{indent}-{id}")))
            .group("session-row")
            .relative()
            .cursor_pointer()
            .pl(px(12. + indent))
            .pr_3()
            .py(px(5.))
            .border_b_1()
            .border_color(THEME.separator)
            .flex()
            .gap_2()
            .items_start()
            .map(|d| mark_selected(d, self.on_screen(selected, false, cx)))
            .child(session_mark(
                face.as_deref(),
                model_icon.as_deref(),
                activity,
                unseen,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(match self.row_name_field(&menu_key) {
                        Some(field) => field,
                        None => div()
                            .truncate()
                            .text_sm()
                            .text_color(THEME.text)
                            .when(loud, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(title.clone())
                            .into_any_element(),
                    })
                    .when(!subtitle.is_empty(), |d| {
                        d.child(
                            div()
                                .text_xs()
                                .truncate()
                                .text_color(match activity {
                                    Activity::NeedsInput => THEME.accent,
                                    Activity::Error => THEME.error,
                                    Activity::Working => THEME.working,
                                    Activity::Idle if unseen => THEME.ok,
                                    Activity::Idle => THEME.muted,
                                })
                                .child(subtitle),
                        )
                    }),
            )
            .children(more)
            // A right click opens the row's ⋯ menu, as on any Mac list.
            .when(has_menu, |d| {
                let key = menu_key.clone();
                d.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_session_menu(&key, cx)
                    }),
                )
            })
            .on_click(move |_, _, cx| model.read(cx).dispatch(Action::Select(sid.clone())));
        let line = self.reorderable(line, place.as_ref(), &title, cx);
        match menu {
            None => line.into_any_element(),
            Some(menu) => div()
                .flex()
                .flex_col()
                .child(line)
                .child(menu)
                .into_any_element(),
        }
    }

    /// A project session's line, joined to the state the Recents rows use so both agree.
    fn project_session_line(
        &self,
        s: &ProjectSession,
        indent: f32,
        place: Option<talaria_core::row_order::Place>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = &self.model.read(cx).state;
        let card = if talaria_core::projects::is_dismissed(s, &state.dismissed_sessions) {
            CardMark::Dismissed
        } else {
            CardMark::OnCard
        };
        let activity = state.activity_by_id(&s.id);
        let row = state
            .sessions
            .iter()
            .find(|r| r.session_id == s.id)
            .cloned();
        let preview = s.preview.clone();
        let model = s
            .model
            .clone()
            .or_else(|| row.as_ref().and_then(|r| r.model.clone()));
        self.session_line(
            Line {
                id: &s.id,
                title: &s.title,
                preview: preview.as_deref(),
                activity,
                indent,
                row: row.as_ref(),
                model: model.as_deref(),
                card: Some(card),
                place,
            },
            cx,
        )
    }

    /// The header of the focus block: its name, and the small icons that switch it.
    fn focus_header(&self, label: String, cx: &mut Context<Self>) -> gpui::Div {
        let focus = self.model.read(cx).view.focus;
        let button = |f: SideFocus, name: &str, what: &str| {
            let model = self.model.clone();
            icon_button(format!("focus-{what}"), name, focus == f)
                .size(px(22.))
                .tooltip(tip(what.to_owned()))
                .on_click(move |_, _, cx| {
                    model.update(cx, |m, cx| {
                        m.set_view(cx, |v| v.focus = f);
                        if f == SideFocus::Projects {
                            // Re-read on every visit: projects change in other clients too.
                            m.dispatch(Action::LoadProjects);
                        }
                    })
                })
        };
        // Inside a project the name, and the room beside it, goes back to all of them.
        let inside =
            focus == SideFocus::Projects && self.model.read(cx).state.entered_project.is_some();
        let back = self.model.clone();
        let title = div()
            .id("focus-title")
            .flex_1()
            .h(px(22.))
            .flex()
            .items_center()
            .rounded_md()
            .when(inside, |d| {
                d.cursor_pointer()
                    .hover(|d| d.bg(THEME.user_bg))
                    .tooltip(tip("All projects"))
                    .on_click(move |_, _, cx| back.read(cx).dispatch(Action::EnterProject(None)))
            })
            .child(section_label(label.to_uppercase()));
        div()
            .px_3()
            .pt_3()
            .pb_1()
            .flex()
            .items_center()
            .justify_between()
            .child(title)
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .when(focus == SideFocus::Projects, |d| {
                        // The overview's order: A–Z or most recently active (Home leads in both).
                        let order = self.model.read(cx).view.project_order;
                        let model = self.model.clone();
                        let (glyph, what) = match order {
                            ProjectOrder::Name => {
                                ("library", "Sorted A–Z: sort by recent activity")
                            }
                            ProjectOrder::Recent => {
                                ("clock", "Sorted by recent activity: sort A–Z")
                            }
                        };
                        d.child(
                            icon_button("proj-order", glyph, false)
                                .size(px(22.))
                                .tooltip(tip(what))
                                .on_click(move |_, _, cx| {
                                    model.update(cx, |m, cx| {
                                        m.set_view(cx, |v| {
                                            v.project_order = match v.project_order {
                                                ProjectOrder::Name => ProjectOrder::Recent,
                                                ProjectOrder::Recent => ProjectOrder::Name,
                                            }
                                        })
                                    })
                                }),
                        )
                        .child(
                            icon_button("proj-new", "plus", false)
                                .size(px(22.))
                                .tooltip(tip("New project from a folder…"))
                                .on_click(cx.listener(|this, _, _, cx| this.new_project(cx))),
                        )
                        .child(div().mx_1().w(px(1.)).h(px(14.)).my_auto().bg(THEME.border))
                    })
                    .child(button(SideFocus::Projects, "folder", "Projects"))
                    .child(button(SideFocus::Recent, "history", "Recent"))
                    .child(button(
                        SideFocus::Artifacts,
                        "layout-dashboard",
                        "Artifacts",
                    ))
                    .child(button(SideFocus::Archived, "archive", "Archived")),
            )
    }

    /// A folder picker, then a project of that folder (named after it; rename it after).
    fn new_project(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Make a Project".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                if let Some(dir) = paths.first() {
                    let folder = dir.to_string_lossy().into_owned();
                    let _ = this.update(cx, |t, cx| {
                        t.model.read(cx).dispatch(Action::CreateProject { folder })
                    });
                }
            }
        })
        .detach();
    }

    fn glyph(&self, p: &ProjectSummary, cx: &Context<Self>) -> String {
        let state = &self.model.read(cx).state;
        match state.own_icon(p) {
            Some(_) => crate::icons::project_picture(state, p),
            None if p.is_home => "house".to_owned(),
            None => project_icon(p.icon.as_deref()).to_owned(),
        }
    }

    /// The "⋯" that opens a project's editor; shown on hover, or while its editor is open.
    fn project_more(&self, p: &ProjectSummary, group: &'static str) -> gpui::Stateful<gpui::Div> {
        let open = self.project_menu.as_deref() == Some(p.id.as_str());
        icon_button(format!("proj-more-btn-{}", p.id), "ellipsis", open)
            .size(px(20.))
            .when(!open, |d| d.invisible().group_hover(group, |s| s.visible()))
            .tooltip(tip("Project actions"))
    }

    fn project_row(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> AnyElement {
        let model = self.model.clone();
        let id = p.id.clone();
        let renaming = self.project_renaming.as_ref().is_some_and(|r| r.id == p.id);
        let menu_id = p.id.clone();
        let folded = self.model.read(cx).state.folded_projects.contains(&p.id);
        let attention = folded.then(|| self.folded_attention(p, cx)).flatten();
        let tool_state = self.tool_state(p, cx);
        let (fold_model, fold_id) = (self.model.clone(), p.id.clone());
        div()
            .id(SharedString::from(format!("proj-{}", p.id)))
            .group("proj-row")
            .cursor_pointer()
            .px_3()
            .py(px(6.))
            .flex()
            .items_center()
            .gap_2()
            .hover(|d| d.bg(THEME.panel))
            .child(self.project_icon_cell(p, 14., cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(THEME.text)
                    .when(renaming, |d| d.child(self.project_name_box.clone()))
                    .when(!renaming, |d| d.child(p.name.clone())),
            )
            .when(p.is_home, |d| {
                let model = self.model.clone();
                d.child(
                    icon_button("proj-row-new-home", "plus", false)
                        .size(px(20.))
                        .invisible()
                        .group_hover("proj-row", |s| s.visible())
                        .tooltip(tip("New scratch session (no folder)"))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            model.read(cx).dispatch(Action::NewSession { cwd: None })
                        }),
                )
            })
            .when(!p.is_home, |d| {
                let right_id = menu_id.clone();
                d.child(self.project_more(p, "proj-row").on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_project_menu(&menu_id, cx)
                    },
                )))
                // A right click opens the ⋯ menu too.
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_project_menu(&right_id, cx)
                    }),
                )
            })
            .when_some(tool_state, |d, (tool, state)| {
                // The tool's own state (ADR 0021 amendment): a ring, so it never reads as a
                // session's or terminal's dot.
                let color = match state {
                    Summary::Ok => THEME.muted,
                    Summary::Working => THEME.working,
                    Summary::Attention => THEME.accent,
                    Summary::Failed => THEME.error,
                };
                d.child(
                    div()
                        .id(SharedString::from(format!("proj-tool-state-{}", p.id)))
                        .flex_none()
                        .size(px(8.))
                        .rounded_full()
                        .border_2()
                        .border_color(color)
                        .tooltip(tip(&format!("{tool}: {}", state.words()))),
                )
            })
            .when_some(attention, |d, color| {
                d.child(div().flex_none().size(px(6.)).rounded_full().bg(color))
            })
            .child(
                icon_button(
                    "proj-fold",
                    if folded {
                        "chevron-right"
                    } else {
                        "chevron-down"
                    },
                    false,
                )
                .size(px(20.))
                .tooltip(tip(if folded { "Expand" } else { "Collapse" }))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    fold_model.read(cx).dispatch(Action::ToggleFold {
                        id: fold_id.clone(),
                    })
                }),
            )
            .on_click(move |_, _, cx| {
                model
                    .read(cx)
                    .dispatch(Action::EnterProject(Some(id.clone())))
            })
            .into_any_element()
    }

    /// The project's tool and the state it reports (this Mac's profiles only), for its ring.
    fn tool_state(&self, p: &ProjectSummary, cx: &Context<Self>) -> Option<(String, Summary)> {
        if !self.profile_is_local(cx) {
            return None;
        }
        let m = self.model.read(cx);
        let folders: Vec<String> = p.path.iter().chain(p.folders.iter()).cloned().collect();
        let (tool, root) = m.tools.for_folders(&folders)?;
        let state = *m.apps.summaries.get(root)?;
        Some((tool.name.clone(), state))
    }

    /// What a folded project's card would call the user for, as the colour of its dot.
    fn folded_attention(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> Option<Rgba> {
        use talaria_core::terminals::TerminalActivity as T;
        let terminals = self.terminals_of(&p.id, cx);
        let m = self.model.read(cx);
        let mut colors: Vec<Rgba> =
            talaria_core::projects::card_sessions(p, &m.state.dismissed_sessions)
                .into_iter()
                .filter_map(|s| match m.state.activity_by_id(&s.id) {
                    Activity::NeedsInput => Some(THEME.accent),
                    Activity::Error => Some(THEME.error),
                    Activity::Working => Some(THEME.working),
                    Activity::Idle => m.state.unseen_reply(&s.id).then_some(THEME.ok),
                })
                .collect();
        colors.extend(terminals.iter().filter_map(|t| match m.rex.activity(t) {
            T::NeedsYou(_) => Some(THEME.accent),
            T::Failed => Some(THEME.error),
            T::Working => Some(THEME.working),
            T::Finished => Some(THEME.ok),
            T::Idle => None,
        }));
        [THEME.accent, THEME.error, THEME.ok, THEME.working]
            .into_iter()
            .find(|c| colors.contains(c))
    }

    /// A conversation found by what was said in it: its title and the matching snippet, the match
    /// in bold. Clicking opens it.
    fn search_hit_line(&self, h: talaria_core::app::Hit) -> AnyElement {
        let mut text = String::new();
        let mut runs = Vec::new();
        for (piece, hit) in &h.snippet {
            let start = text.len();
            text.push_str(piece);
            if *hit {
                runs.push((
                    start..text.len(),
                    gpui::HighlightStyle {
                        font_weight: Some(FontWeight::SEMIBOLD),
                        color: Some(THEME.text.into()),
                        ..Default::default()
                    },
                ));
            }
        }
        let title = if h.title.trim().is_empty() {
            "Untitled session".to_owned()
        } else {
            h.title.clone()
        };
        let (model, id) = (self.model.clone(), h.session_id.clone());
        div()
            .id(SharedString::from(format!("hit-{}", h.session_id)))
            .cursor_pointer()
            .px_3()
            .py(px(6.))
            .hover(|d| d.bg(THEME.panel))
            // A row holding a shrinking column, as a session's line is: a column on its own
            // measured no width, and every line truncated to "…".
            .flex()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_sm().child(title))
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(gpui::StyledText::new(text).with_highlights(runs)),
                    ),
            )
            .on_click(move |_, _, cx| model.read(cx).dispatch(Action::Select(id.clone())))
            .into_any_element()
    }

    /// Whether the profile on screen is on this Mac (a remote profile's folders are not here).
    fn profile_is_local(&self, cx: &Context<Self>) -> bool {
        talaria_core::machines::split(&self.model.read(cx).state.profile)
            .1
            .is_none()
    }

    fn toggle_project_menu(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.just_closed(&format!("menu:{id}")) {
            return;
        }
        self.project_menu = if self.project_menu.as_deref() == Some(id) {
            None
        } else {
            Some(id.to_owned())
        };
        self.confirm_project_delete = None;
        self.project_appearance = None;
        self.project_tool = None;
        // Project tools (ADR 0015): look for one in the project's folders, on this Mac only.
        if self.project_menu.is_some() && self.profile_is_local(cx) {
            let folders: Vec<String> = self
                .model
                .read(cx)
                .state
                .projects
                .as_ref()
                .and_then(|ps| ps.iter().find(|p| p.id == id))
                .map(|p| p.path.iter().chain(p.folders.iter()).cloned().collect())
                .unwrap_or_default();
            if !folders.is_empty() {
                self.model
                    .read(cx)
                    .dispatch(Action::DetectTools { folders });
            }
        }
        cx.notify();
    }

    /// A project's ⋯ menu, under its row, in sections: Start (New session here, New branch lane),
    /// the project's tool if it has one (ADR 0015), Open in an editor, its card, then the project
    /// itself (Rename, Appearance…, Remove). The icon and colour pickers stay behind Appearance…,
    /// since they are rarely changed.
    fn project_editor(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> AnyElement {
        use super::row_menu::{panel, Item, Section};
        let close = |this: &mut Root| {
            this.project_menu = None;
            this.project_appearance = None;
        };
        let local = self.profile_is_local(cx);
        let mut sections = Vec::new();
        if p.is_auto {
            sections.push(Section::new(
                None,
                vec![Item::note(
                    format!("pauto-{}", p.id),
                    "A folder Hermes groups by itself; changing it makes it a project.",
                )],
            ));
        }

        // Start something here.
        let mut start = Vec::new();
        if let Some(path) = p.path.clone() {
            start.push(Item::new(
                format!("pn-{}", p.id),
                "New session here",
                cx.listener(move |this, _, _, cx| {
                    close(this);
                    this.model.read(cx).dispatch(Action::NewSession {
                        cwd: Some(path.clone()),
                    });
                    cx.notify();
                }),
            ));
        }
        // A branch lane needs the project's repos (known once it is open) and git on this Mac.
        let first_repo = local
            .then(|| self.model.read(cx).state.project_detail.as_ref())
            .flatten()
            .filter(|d| d.summary.id == p.id)
            .and_then(|d| {
                d.repos
                    .iter()
                    .find(|r| r.lanes.iter().any(|l| l.is_git))
                    .and_then(|r| r.path.clone())
            });
        if let Some(repo) = first_repo {
            let project = p.clone();
            start.push(Item::new(
                format!("pl-{}", p.id),
                "New branch lane…",
                cx.listener(move |this, _, window, cx| {
                    close(this);
                    this.lane_form = Some(super::LaneForm {
                        project: project.clone(),
                        repo: repo.clone(),
                        busy: false,
                        error: None,
                    });
                    this.lane_branch_box.update(cx, |c, cx| {
                        c.clear(cx);
                        c.focus(window);
                    });
                    cx.notify();
                }),
            ));
        }
        sections.push(Section::new(None, start));

        // The project's tool (a dev-environment runner, say): this Mac's profiles only.
        if local {
            if let Some(section) = self.tool_section(p, cx) {
                sections.push(section);
            }
        }

        // Open the folder in the user's editor (or choose one), only for a profile on this Mac (a
        // remote profile's folders are not here).
        let mut open = Vec::new();
        if let (Some(path), true) = (p.path.clone(), local) {
            let id = format!("pe-{}", p.id);
            open.push(match self.model.read(cx).editor.program.clone() {
                None => Item::new(
                    id,
                    "Set editor",
                    cx.listener(move |this, _, window, cx| {
                        close(this);
                        this.model
                            .read(cx)
                            .dispatch(Action::ShowPanel(Some(Panel::Editor)));
                        this.editor_box.update(cx, |c, _| c.focus(window));
                        cx.notify();
                    }),
                ),
                Some(program) => {
                    let name = talaria_core::code_editors::label(&program);
                    Item::new(
                        id,
                        format!("Open in {name}"),
                        cx.listener(move |this, _, _, cx| {
                            close(this);
                            let (program, path) = (program.clone(), path.clone());
                            let task = cx.background_executor().spawn(async move {
                                talaria_core::code_editors::open(&program, path.as_ref())
                            });
                            let name = name.clone();
                            cx.spawn(async move |this, cx| {
                                if !task.await {
                                    let text = format!(
                                        "{name} could not open the folder. Check Settings → Editor."
                                    );
                                    let _ =
                                        this.update(cx, |this, cx| this.show_toast(text, None, cx));
                                }
                            })
                            .detach();
                            cx.notify();
                        }),
                    )
                }
            });
        }
        sections.push(Section::new(None, open));

        // Clear the card after a busy stretch; the sessions stay inside the project.
        let (on_card, arts_on_card): (Vec<String>, Vec<String>) = {
            let state = &self.model.read(cx).state;
            (
                talaria_core::projects::card_sessions(p, &state.dismissed_sessions)
                    .into_iter()
                    .map(|s| s.id.clone())
                    .collect(),
                state
                    .artifacts
                    .on_card(&p.id, &state.all_projects(), &state.dismissed_artifacts)
                    .into_iter()
                    .map(|a| a.id.clone())
                    .collect(),
            )
        };
        if !on_card.is_empty() || !arts_on_card.is_empty() {
            let id = p.id.clone();
            let name = p.name.clone();
            sections.push(Section::new(
                Some("Card"),
                vec![Item::new(
                    format!("pda-{}", p.id),
                    "Dismiss all from card",
                    cx.listener(move |this, _, _, cx| {
                        close(this);
                        this.model.read(cx).dispatch(Action::DismissAllFromCard {
                            project_id: id.clone(),
                        });
                        this.show_toast(
                            format!("Cleared {name}'s card"),
                            Some(Action::KeepOnCard {
                                session_ids: on_card.clone(),
                                artifact_ids: arts_on_card.clone(),
                            }),
                            cx,
                        );
                        cx.notify();
                    }),
                )],
            ));
        }

        // The project itself.
        let rename_p = p.clone();
        let mut own = vec![Item::new(
            format!("pr-{}", p.id),
            "Rename",
            cx.listener(move |this, _, window, cx| {
                this.project_renaming = Some(rename_p.clone());
                let name = rename_p.name.clone();
                this.project_name_box.update(cx, |c, cx| {
                    c.set_text(&name, cx);
                    c.focus(window);
                });
                cx.notify();
            }),
        )];
        let looks_id = p.id.clone();
        own.push(Item::new(
            format!("pap-{}", p.id),
            "Appearance…",
            cx.listener(move |this, _, window, cx| {
                this.toggle_icon_popover(&looks_id, window, cx);
            }),
        ));
        if !p.is_auto {
            let armed = self.confirm_project_delete.as_deref() == Some(p.id.as_str());
            let id = p.id.clone();
            own.push(
                Item::new(
                    format!("pd-{}", p.id),
                    if armed {
                        "Click again to remove (folders and sessions stay)"
                    } else {
                        "Remove project…"
                    },
                    cx.listener(move |this, _, _, cx| {
                        if this.confirm_project_delete.as_deref() == Some(id.as_str()) {
                            this.confirm_project_delete = None;
                            close(this);
                            this.model
                                .read(cx)
                                .dispatch(Action::DeleteProject { id: id.clone() });
                        } else {
                            this.confirm_project_delete = Some(id.clone());
                            let armed_for = id.clone();
                            // The confirmation expires (UI principle: destructive confirms expire).
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_secs(4))
                                    .await;
                                let _ = this.update(cx, |t, cx| {
                                    if t.confirm_project_delete.as_deref()
                                        == Some(armed_for.as_str())
                                    {
                                        t.confirm_project_delete = None;
                                        cx.notify();
                                    }
                                });
                            })
                            .detach();
                        }
                        cx.notify();
                    }),
                )
                .danger(),
            );
        }
        if p.is_auto && !p.is_home {
            // Hermes keeps no record of a folder group, so there is nothing to remove: Talaria
            // stops showing it. Undoable, so no confirmation.
            let id = p.id.clone();
            let name = p.name.clone();
            own.push(Item::new(
                format!("ph-{}", p.id),
                "Hide from Projects",
                cx.listener(move |this, _, _, cx| {
                    close(this);
                    this.model
                        .read(cx)
                        .dispatch(Action::HideGroup { id: id.clone() });
                    this.show_toast(
                        format!("{name} hidden from Projects"),
                        Some(Action::ShowGroup { id: id.clone() }),
                        cx,
                    );
                    cx.notify();
                }),
            ));
        }
        sections.push(Section::new(Some("Project"), own));
        let id = p.id.clone();
        // A click anywhere else closes it.
        div()
            .child(panel(0., sections))
            .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                if this.project_menu.as_deref() == Some(id.as_str()) {
                    this.project_menu = None;
                    this.confirm_project_delete = None;
                    this.outside_closed = Some((format!("menu:{id}"), std::time::Instant::now()));
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// The project's tool section: its actions once its program is pinned, else the copies found
    /// to choose from and a build. None when the project uses no tool.
    fn tool_section(
        &self,
        p: &ProjectSummary,
        cx: &mut Context<Self>,
    ) -> Option<super::row_menu::Section> {
        use super::row_menu::{Item, Section};
        use talaria_core::project_tools as pt;
        let tools = &self.model.read(cx).tools;
        let folders: Vec<String> = p.path.iter().chain(p.folders.iter()).cloned().collect();
        let (tool, root) = tools.for_folders(&folders)?;
        let root = root.to_string_lossy().into_owned();
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let short = |path: &std::path::Path| -> String {
            match path.strip_prefix(&home) {
                Ok(rest) => format!("~/{}", rest.display()),
                Err(_) => path.display().to_string(),
            }
        };
        let close = |this: &mut Root| {
            this.project_menu = None;
            this.project_appearance = None;
        };
        let mut items = Vec::new();
        match tools.pinned(&tool.id) {
            Some(program) => {
                let direnv = pt::find_direnv();
                let busy = matches!(
                    tools.runs.get(std::path::Path::new(&root)),
                    Some(pt::Run::Running { .. })
                );
                if busy {
                    items.push(Item::note(
                        format!("pt-{}-busy-{}", tool.id, p.id),
                        "Working in the background; its state shows under the project.",
                    ));
                }
                let root_path = std::path::Path::new(&root);
                let mut waiting = false;
                for a in pt::ordered(&tool.actions) {
                    if busy && a.background {
                        continue;
                    }
                    // Logs and the like only while it is running (its check said so).
                    if !tools.offers(tool, a, root_path) {
                        waiting = true;
                        continue;
                    }
                    let Some(command) = pt::command_line(program, &a.argv) else {
                        continue;
                    };
                    let label = pt::terminal_label(&a.label, &p.name);
                    let cwd = root.clone();
                    let background = a
                        .background
                        .then(|| {
                            pt::background_line(
                                program,
                                &a.argv,
                                std::path::Path::new(&root),
                                direnv.as_deref(),
                            )
                        })
                        .flatten();
                    let run_label = format!("{} · {}", tool.name, a.label);
                    items.push(Item::new(
                        format!("pt-{}-{}-{}", tool.id, a.id, p.id),
                        a.label.clone(),
                        cx.listener(move |this, _, _, cx| {
                            close(this);
                            let action = match &background {
                                Some(line) => Action::RunInBackground {
                                    root: cwd.clone(),
                                    label: run_label.clone(),
                                    line: line.clone(),
                                    terminal_label: label.clone(),
                                    command: command.clone(),
                                },
                                None => Action::RunInTerminal {
                                    cwd: cwd.clone(),
                                    label: label.clone(),
                                    command: command.clone(),
                                },
                            };
                            this.model.read(cx).dispatch(action);
                            cx.notify();
                        }),
                    ));
                }
                if waiting && tools.up.get(root_path) == Some(&false) {
                    items.push(Item::note(
                        format!("pt-{}-notup-{}", tool.id, p.id),
                        "Logs and the like appear while it is running.",
                    ));
                }
            }
            None => {
                match tools.candidates.get(&tool.id) {
                    None => items.push(Item::note(
                        format!("pt-{}-looking-{}", tool.id, p.id),
                        format!("Looking for {}…", tool.program.name),
                    )),
                    Some(found) => {
                        items.push(Item::note(
                            format!("pt-{}-why-{}", tool.id, p.id),
                            format!(
                                "Choose the {} Talaria always calls, for every project:",
                                tool.program.name
                            ),
                        ));
                        for c in found {
                            let label = match &c.version {
                                Some(v) => format!("Use {} ({v})", short(&c.path)),
                                None => format!("Use {}", short(&c.path)),
                            };
                            let (tid, path) =
                                (tool.id.clone(), c.path.to_string_lossy().into_owned());
                            items.push(Item::new(
                                format!("pt-{}-use-{}-{}", tool.id, short(&c.path), p.id),
                                label,
                                cx.listener(move |this, _, _, cx| {
                                    this.model.read(cx).dispatch(Action::PinToolProgram {
                                        tool: tid.clone(),
                                        path: path.clone(),
                                    });
                                    cx.notify();
                                }),
                            ));
                        }
                    }
                }
                if let Some(build) = &tool.program.build {
                    let dir = pt::install_dir(&tool.program, &home);
                    if let Some(command) =
                        pt::build_line(build, std::path::Path::new(&root), &dir, &home)
                    {
                        let label =
                            pt::terminal_label(&format!("Build {}", tool.program.name), &p.name);
                        let cwd = root.clone();
                        items.push(Item::new(
                            format!("pt-{}-build-{}", tool.id, p.id),
                            format!("Build and install into {}…", short(&dir)),
                            cx.listener(move |this, _, _, cx| {
                                close(this);
                                this.model.read(cx).dispatch(Action::RunInTerminal {
                                    cwd: cwd.clone(),
                                    label: label.clone(),
                                    command: command.clone(),
                                });
                                cx.notify();
                            }),
                        ));
                    }
                }
            }
        }
        // The actions stay behind the tool's own row, so the menu stays short.
        let open = self.project_tool.as_deref() == Some(p.id.as_str());
        let busy = matches!(
            tools.runs.get(std::path::Path::new(&root)),
            Some(pt::Run::Running { .. })
        );
        let pid = p.id.clone();
        let reported = self
            .model
            .read(cx)
            .apps
            .summaries
            .get(std::path::Path::new(&root))
            .copied();
        let name = if let Some(s) = reported.filter(|s| *s != Summary::Ok) {
            format!("{} · {}", tool.name, s.words())
        } else if busy {
            format!("{} · working", tool.name)
        } else if tools.up.get(std::path::Path::new(&root)) == Some(&true) {
            format!("{} · running", tool.name)
        } else {
            tool.name.clone()
        };
        let fold = cx.listener(move |this: &mut Root, _: &gpui::ClickEvent, _, cx| {
            this.project_tool = if this.project_tool.as_deref() == Some(pid.as_str()) {
                None
            } else {
                Some(pid.clone())
            };
            cx.notify();
        });
        // A tool with its own dashboard (ADR 0021): the row opens it, the one place to run the tool;
        // the separate commands stay folded behind "More commands" as the fallback.
        if tool.dashboard().is_some() && tools.pinned(&tool.id).is_some() {
            let app = talaria_core::mcp_app::Shown {
                root: std::path::PathBuf::from(&root),
                tool: tool.name.clone(),
                project: p.name.clone(),
                project_id: p.id.clone(),
            };
            let label = match name.split_once(" · ") {
                Some((n, state)) => format!("{n} dashboard · {state}"),
                None => format!("{name} dashboard"),
            };
            let mut shown = vec![Item::new(
                format!("pt-{}-dashboard-{}", tool.id, p.id),
                label,
                cx.listener(move |this, _, _, cx| {
                    close(this);
                    let app = app.clone();
                    // One in a window of its own comes to the front there.
                    let windowed = this
                        .model
                        .read(cx)
                        .dashboards
                        .get(&app.root)
                        .is_some_and(|o| o.windowed);
                    if windowed {
                        let model = this.model.clone();
                        cx.defer(move |cx| super::app_view::open_dashboard_window(cx, model, app));
                    } else {
                        this.model.update(cx, |m, cx| m.show_app(app, cx));
                    }
                    cx.notify();
                }),
            )];
            if !items.is_empty() {
                shown.push(
                    Item::new(
                        format!("pt-{}-more-{}", tool.id, p.id),
                        "More commands",
                        fold,
                    )
                    .disclosure(open)
                    .sub(),
                );
                if open {
                    shown.extend(items.into_iter().map(Item::sub));
                }
            }
            return Some(Section::new(None, shown));
        }
        let mut shown =
            vec![Item::new(format!("pt-{}-open-{}", tool.id, p.id), name, fold).disclosure(open)];
        if open {
            shown.extend(items.into_iter().map(Item::sub));
        }
        Some(Section::new(None, shown))
    }

    /// A project tool's background run, under the project: running, done (dismissable), or failed
    /// with its last line and a way to run it in a terminal instead.
    fn tool_run_line(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> Option<AnyElement> {
        use talaria_core::project_tools::{self as pt, Run};
        let tools = &self.model.read(cx).tools;
        let folders: Vec<String> = p.path.iter().chain(p.folders.iter()).cloned().collect();
        let (tool, root) = tools.for_folders(&folders)?;
        let run = tools.runs.get(root)?.clone();
        // The program said it is out of date: offer its build, in a terminal so its output shows.
        let stale = match &run {
            Run::Done { warnings, .. } => warnings.iter().any(|w| pt::says_out_of_date(w)),
            Run::Failed { last_line, .. } => pt::says_out_of_date(last_line),
            Run::Running { .. } => false,
        };
        let rebuild = stale
            .then(|| {
                let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
                let command = pt::rebuild_line(tool, tools.pinned(&tool.id), root, &home)?;
                let label = pt::terminal_label(&format!("Build {}", tool.program.name), &p.name);
                Some((format!("Rebuild {}", tool.program.name), label, command))
            })
            .flatten();
        let root = root.to_string_lossy().into_owned();
        let model = self.model.clone();
        let rebuild_link = |id: String, root: String, model: gpui::Entity<crate::Model>| {
            rebuild.clone().map(|(text, label, command)| {
                div()
                    .id(SharedString::from(id))
                    .cursor_pointer()
                    .flex_none()
                    .text_color(THEME.link)
                    .child(text)
                    .on_click(move |_, _, cx| {
                        let m = model.read(cx);
                        m.dispatch(Action::DismissToolRun(root.clone()));
                        m.dispatch(Action::RunInTerminal {
                            cwd: root.clone(),
                            label: label.clone(),
                            command: command.clone(),
                        });
                    })
            })
        };
        let dismiss = |id: String, root: String, model: gpui::Entity<crate::Model>| {
            div()
                .id(SharedString::from(id))
                .cursor_pointer()
                .text_xs()
                .text_color(THEME.muted)
                .hover(|d| d.text_color(THEME.text))
                .child("Dismiss")
                .on_click(move |_, _, cx| {
                    model
                        .read(cx)
                        .dispatch(Action::DismissToolRun(root.clone()))
                })
        };
        let line = div()
            .pl(px(28.))
            .pr_3()
            .py(px(3.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .text_xs();
        Some(
            match run {
                Run::Running { label } => line.child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_color(THEME.working)
                                .child(format!("{label}: working…")),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("ptr-stop-{}", p.id)))
                                .cursor_pointer()
                                .text_color(THEME.link)
                                .child("Stop")
                                .on_click({
                                    let (model, root) = (model.clone(), root.clone());
                                    move |_, _, cx| {
                                        model
                                            .read(cx)
                                            .dispatch(Action::DismissToolRun(root.clone()))
                                    }
                                }),
                        ),
                ),
                Run::Done { label, warnings } => line
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(div().flex_1().min_w_0().text_color(THEME.ok).child(
                                match warnings.len() {
                                    0 => format!("{label}: done"),
                                    1 => format!("{label}: done, with a warning"),
                                    n => format!("{label}: done, with {n} warnings"),
                                },
                            ))
                            .children(rebuild_link(
                                format!("ptr-rb-{}", p.id),
                                root.clone(),
                                model.clone(),
                            ))
                            .child(dismiss(format!("ptr-ok-{}", p.id), root, model)),
                    )
                    .children(
                        warnings
                            .iter()
                            .map(|w| div().text_color(THEME.muted).child(w.clone())),
                    ),
                Run::Failed {
                    label,
                    last_line,
                    terminal_label,
                    command,
                } => {
                    let (m2, cwd) = (model.clone(), root.clone());
                    line.child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(THEME.error)
                                    .child(format!("{label}: failed")),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("ptr-term-{}", p.id)))
                                    .cursor_pointer()
                                    .text_color(THEME.link)
                                    .child("Run in a terminal")
                                    .on_click(move |_, _, cx| {
                                        let m = m2.read(cx);
                                        m.dispatch(Action::DismissToolRun(cwd.clone()));
                                        m.dispatch(Action::RunInTerminal {
                                            cwd: cwd.clone(),
                                            label: terminal_label.clone(),
                                            command: command.clone(),
                                        });
                                    }),
                            )
                            .children(rebuild_link(
                                format!("ptr-rbf-{}", p.id),
                                root.clone(),
                                model.clone(),
                            ))
                            .child(dismiss(format!("ptr-x-{}", p.id), root, model)),
                    )
                    .when(!last_line.is_empty(), |d| {
                        d.child(div().truncate().text_color(THEME.muted).child(last_line))
                    })
                }
            }
            .into_any_element(),
        )
    }

    /// A project's icon in its row or title: a click opens the icon and colour popover (not for
    /// Home, which Hermes keeps no record for).
    fn project_icon_cell(
        &self,
        p: &ProjectSummary,
        size: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let glyph = icon(&self.glyph(p, cx), size, tint(p.color.as_deref()));
        if p.is_home {
            return glyph.into_any_element();
        }
        let open = self.project_appearance.as_deref() == Some(p.id.as_str());
        let id = p.id.clone();
        div()
            .id(SharedString::from(format!("proj-icon-{}", p.id)))
            .flex_none()
            .cursor_pointer()
            .rounded_sm()
            .tooltip(tip("Appearance"))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.toggle_icon_popover(&id, window, cx);
            }))
            .child(glyph)
            .when(open, |d| d.child(self.icon_popover(p, cx)))
            .into_any_element()
    }

    /// Opens a project's icon and colour popover, or closes it.
    pub(super) fn toggle_icon_popover(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.just_closed(&format!("icon:{id}")) {
            return;
        }
        self.project_menu = None;
        self.icon_hover = None;
        if self.project_appearance.as_deref() == Some(id) {
            self.project_appearance = None;
        } else {
            self.project_appearance = Some(id.to_owned());
            self.project_icon_box.update(cx, |c, cx| {
                c.clear(cx);
                c.focus(window);
            });
        }
        cx.notify();
    }

    /// Whether a click outside just closed `key` (the press that closed a menu or popover must not
    /// open it again when it lands on the button that toggles it).
    pub(super) fn just_closed(&mut self, key: &str) -> bool {
        let hit = self.outside_closed.as_ref().is_some_and(|(k, at)| {
            k == key && at.elapsed() < std::time::Duration::from_millis(500)
        });
        self.outside_closed = None;
        hit
    }

    /// Picks the best match for the search (Return in the popover's field), then closes it.
    pub(super) fn pick_first_icon(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.project_appearance.clone() else {
            return;
        };
        let query = self.project_icon_box.read(cx).text().trim().to_owned();
        let (hits, _) = crate::icons::CATALOG.search(&query, 1);
        let project = self
            .model
            .read(cx)
            .state
            .all_projects()
            .into_iter()
            .find(|p| p.id == id)
            .cloned();
        if let (Some(name), Some(project)) = (hits.first(), project) {
            let (own, codicon) = icon_choice(Some(name));
            self.model.read(cx).dispatch(Action::SetProjectIcon {
                project,
                own,
                codicon,
            });
            self.project_appearance = None;
        }
        cx.notify();
    }

    /// The icon and colour popover: the project as it looks, a search over every icon, the grid
    /// (only rows in view are drawn), the name of the icon under the pointer, then colours.
    fn icon_popover(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> AnyElement {
        use crate::icons::{project_picture, PROJECT_ICONS};
        use talaria_core::icon_catalog::{label, BRAND};
        let state = &self.model.read(cx).state;
        let own = state.own_icon(p).is_some();
        let desktop = p
            .icon
            .as_deref()
            .and_then(|c| PROJECT_ICONS.iter().find(|(k, _)| *k == c))
            .map(|(_, l)| *l);
        let current: Option<String> = if own {
            Some(project_picture(state, p))
        } else {
            desktop.map(str::to_owned)
        };
        // This project's own pick first, then those other projects wear, to reuse.
        let mut in_use: Vec<String> = state
            .all_projects()
            .iter()
            .filter(|q| q.id != p.id)
            .filter_map(|q| state.own_icon(q).map(str::to_owned))
            .collect();
        in_use.sort();
        in_use.dedup();
        if let Some(mine) = own.then(|| current.clone()).flatten() {
            in_use.retain(|n| *n != mine);
            in_use.insert(0, mine);
        }
        let query = self.project_icon_box.read(cx).text().trim().to_owned();
        let rows = std::rc::Rc::new(icon_rows(&query, in_use));
        let colour = tint(p.color.as_deref());
        let ink: gpui::Hsla = gpui::Hsla::from(THEME.text).opacity(0.85);
        let named = |n: &str| {
            if n == NONE_CELL {
                "No icon".to_owned()
            } else if n.starts_with(BRAND) {
                format!("{} · Font Awesome", label(n))
            } else {
                format!("{} · Lucide", label(n))
            }
        };

        // The project as it looks, and what Hermes Desktop shows when it cannot draw the pick.
        let mut about = div().flex().flex_col().min_w_0().child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(p.name.clone()),
        );
        if own {
            about = about.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_xs()
                    .text_color(THEME.muted)
                    .child("In Hermes Desktop:")
                    .child(icon(desktop.unwrap_or("folder"), 11., THEME.muted))
                    .child(desktop.map_or("Folder".to_owned(), |l| {
                        let t = label(l);
                        let mut c = t.chars();
                        c.next().map_or(t.clone(), |f| {
                            f.to_uppercase().collect::<String>() + c.as_str()
                        })
                    })),
            );
        }
        let preview = div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon(&self.glyph(p, cx), 20., colour))
            .child(about);

        let grid: AnyElement = if rows.is_empty() {
            div()
                .h(px(GRID_H))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .text_sm()
                .child(
                    div()
                        .text_color(THEME.text)
                        .child(format!("No icons match \u{201c}{query}\u{201d}.")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child("Try a broader word, like \u{201c}chart\u{201d}."),
                )
                .into_any_element()
        } else {
            let (model, project, root) = (self.model.clone(), p.clone(), cx.entity().downgrade());
            let current = current.clone();
            let rows = rows.clone();
            gpui::uniform_list(
                SharedString::from(format!("icon-grid-{}", p.id)),
                rows.len(),
                move |range, _, _| {
                    range
                        .map(|i| match &rows[i] {
                            IconRow::Head(t) => div()
                                .h(px(ROW_H))
                                .flex()
                                .items_end()
                                .pb(px(4.))
                                .text_xs()
                                .text_color(THEME.muted)
                                .child(t.clone())
                                .into_any_element(),
                            IconRow::Cells(names) => {
                                // A list row is measured at its content: give it the grid's width.
                                let mut row =
                                    div().w(px(GRID_W)).h(px(ROW_H)).flex().justify_between();
                                for n in names {
                                    let on = match current.as_deref() {
                                        Some(c) => c == n,
                                        None => n == NONE_CELL,
                                    };
                                    let (model, project, root) =
                                        (model.clone(), project.clone(), root.clone());
                                    let (pick, hover) = (n.clone(), n.clone());
                                    let glyph = if n == NONE_CELL {
                                        icon("ban", 15., THEME.muted)
                                    } else if n.starts_with(BRAND) {
                                        icon(n, 14., if on { colour.into() } else { ink })
                                    } else {
                                        icon(n, 16., if on { colour.into() } else { ink })
                                    };
                                    row = row.child(
                                        div()
                                            .id(SharedString::from(format!("ic-{n}")))
                                            .w(px(ROW_H))
                                            .h(px(ROW_H))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .when(on, |d| {
                                                d.bg(gpui::Hsla::from(THEME.text).opacity(0.15))
                                            })
                                            .hover(|d| {
                                                d.bg(gpui::Hsla::from(THEME.text).opacity(0.08))
                                            })
                                            .child(glyph)
                                            .on_hover(move |inside, _, cx| {
                                                let n = hover.clone();
                                                let inside = *inside;
                                                let _ = root.update(cx, |r, cx| {
                                                    if inside {
                                                        r.icon_hover = Some(n);
                                                    } else if r.icon_hover.as_deref()
                                                        == Some(n.as_str())
                                                    {
                                                        r.icon_hover = None;
                                                    }
                                                    cx.notify();
                                                });
                                            })
                                            .on_click(move |_, _, cx| {
                                                cx.stop_propagation();
                                                let name =
                                                    (pick != NONE_CELL).then_some(pick.as_str());
                                                let (own, codicon) = icon_choice(name);
                                                model.read(cx).dispatch(Action::SetProjectIcon {
                                                    project: project.clone(),
                                                    own,
                                                    codicon,
                                                });
                                            }),
                                    );
                                }
                                // Short rows keep the columns.
                                for _ in names.len()..COLS {
                                    row = row.child(div().w(px(ROW_H)));
                                }
                                row.into_any_element()
                            }
                        })
                        .collect()
                },
            )
            .w(px(GRID_W))
            .h(px(GRID_H))
            .into_any_element()
        };

        let shown = self
            .icon_hover
            .clone()
            .or_else(|| current.clone())
            .map_or("No icon".to_owned(), |n| named(&n));
        let hover_line = div()
            .h(px(16.))
            .text_xs()
            .text_color(THEME.muted)
            .truncate()
            .child(shown);

        // Colours: all on one row, the worn one ringed with a check.
        let edit = |project: &ProjectSummary, color: Option<String>| {
            let (model, project) = (self.model.clone(), project.clone());
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                cx.stop_propagation();
                model.read(cx).dispatch(Action::EditProject {
                    project: project.clone(),
                    edit: talaria_core::projects::ProjectEdit {
                        color: Some(color.clone()),
                        ..Default::default()
                    },
                })
            }
        };
        let mut colours = div().flex().items_center().justify_between().child(
            div()
                .id(SharedString::from(format!("pc-{}-none", p.id)))
                .cursor_pointer()
                .size(px(16.))
                .rounded_full()
                .border(px(if p.color.is_none() { 2. } else { 1.5 }))
                .border_color(if p.color.is_none() {
                    THEME.text
                } else {
                    THEME.muted
                })
                .tooltip(tip("No colour"))
                .on_click(edit(p, None)),
        );
        for (i, c) in talaria_core::projects::swatches().into_iter().enumerate() {
            let on = p.color.as_deref() == Some(c.as_str());
            colours = colours.child(
                div()
                    .id(SharedString::from(format!("pc-{}-{i}", p.id)))
                    .cursor_pointer()
                    .size(px(16.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(tint(Some(&c)))
                    .when(on, |d| {
                        d.border_2().border_color(THEME.text).child(icon(
                            "check",
                            9.,
                            gpui::white(),
                        ))
                    })
                    .on_click(edit(p, Some(c.clone()))),
            );
        }

        let card = div()
            .id("icon-popover")
            .occlude()
            .w(px(300.))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded_lg()
            .bg(THEME.bg)
            .border_1()
            .border_color(THEME.border)
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if let Some(id) = this.project_appearance.take() {
                    this.outside_closed = Some((format!("icon:{id}"), std::time::Instant::now()));
                    this.icon_hover = None;
                    cx.notify();
                }
            }))
            .child(preview)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .text_sm()
                    .child(self.project_icon_box.clone()),
            )
            .child(grid)
            .child(hover_line)
            .child(colours);
        gpui::deferred(
            gpui::anchored()
                .snap_to_window_with_margin(px(8.))
                .child(div().pt(px(size_gap())).child(card)),
        )
        .with_priority(1)
        .into_any_element()
    }

    /// The open sign-in requests (ADR 0022): the helper, who asked, the agent's one line (shown here
    /// only), and Run / Dismiss. Only a click here (or the palette) starts a helper.
    fn signin_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let m = self.model.read(cx);
        let open: Vec<_> = m
            .signins
            .requests
            .open
            .iter()
            .map(|r| {
                let pane = r.terminal.as_deref().and_then(|t| m.signin_pane_name(t));
                (r.clone(), pane)
            })
            .collect();
        if open.is_empty() {
            return Vec::new();
        }
        let mut out = vec![div()
            .px_3()
            .pt_3()
            .pb_1()
            .child(section_label("SIGN-IN NEEDED".to_owned()).text_color(THEME.accent))
            .into_any_element()];
        for (r, pane) in open {
            let mut facts = Vec::new();
            if let Some(p) = pane {
                facts.push(format!("Asked by {p}"));
            }
            if r.asks > 1 {
                facts.push(format!("asked {} times", r.asks));
            }
            let (run_model, run_id) = (self.model.clone(), r.helper.clone());
            let id = r.helper.clone();
            out.push(
                div()
                    .px_3()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(THEME.separator)
                    .flex()
                    .gap_2()
                    .items_start()
                    .child(div().mt(px(2.)).child(icon("key-round", 12., THEME.accent)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(THEME.text)
                                    .child(r.label.clone()),
                            )
                            .when(!facts.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(facts.join(" · ")),
                                )
                            })
                            .when_some(r.reason.clone(), |d, reason| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(format!("“{reason}”")),
                                )
                            })
                            .when_some(r.failed, |d, exit| {
                                d.child(div().text_xs().text_color(THEME.error).child(format!(
                                    "The last try failed (exit status {exit}): see its terminal."
                                )))
                            })
                            .child(
                                div()
                                    .flex()
                                    .gap_3()
                                    .text_xs()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("signin-run-{id}")))
                                            .cursor_pointer()
                                            .text_color(THEME.link)
                                            .child(if r.failed.is_some() {
                                                "Run again"
                                            } else {
                                                "Run"
                                            })
                                            .on_click(move |_, _, cx| {
                                                run_model
                                                    .read(cx)
                                                    .dispatch(Action::RunSignin(run_id.clone()))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("signin-x-{id}")))
                                            .cursor_pointer()
                                            .text_color(THEME.muted)
                                            .hover(|d| d.text_color(THEME.text))
                                            .child("Dismiss")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let helper = id.clone();
                                                this.model.update(cx, |m, cx| {
                                                    m.dismiss_signin(&helper, cx)
                                                });
                                            })),
                                    ),
                            ),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    fn project_error_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let e = self.model.read(cx).state.project_error.clone()?;
        Some(
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(THEME.error)
                .child(e)
                .into_any_element(),
        )
    }

    /// The Projects overview: each project with the sessions on its card (all but those dismissed).
    fn projects_overview(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let projects = self.model.read(cx).state.projects.clone();
        let Some(mut projects) = projects else {
            return vec![muted_line("Loading projects…")];
        };
        if projects.is_empty() {
            let mut out = vec![muted_line(
                "No projects yet. Hermes groups sessions by the folder they work in.",
            )];
            out.extend(self.hidden_group_lines(cx));
            return out;
        }
        talaria_core::projects::sort_overview(
            &mut projects,
            self.model.read(cx).view.project_order,
        );
        let mut out: Vec<AnyElement> = self.project_error_line(cx).into_iter().collect();
        for p in &projects {
            out.push(self.project_row(p, cx));
            out.extend(self.tool_run_line(p, cx));
            if self.project_menu.as_deref() == Some(p.id.as_str()) {
                out.push(self.project_editor(p, cx));
            }
            if self.model.read(cx).state.folded_projects.contains(&p.id) {
                continue;
            }
            out.extend(self.dashboard_lines(&p.id, "card", 14., cx));
            out.extend(self.job_cards(p, cx));
            // Every artifact made in the project, pinned or not, until dismissed (ADR 0016 amendment).
            let on_card: Vec<_> = {
                let st = &self.model.read(cx).state;
                st.artifacts
                    .on_card(&p.id, &st.all_projects(), &st.dismissed_artifacts)
                    .into_iter()
                    .cloned()
                    .collect()
            };
            for a in &on_card {
                out.push(self.artifact_line(a, super::artifact_view::ArtPlace::Card(&p.id), cx));
            }
            let dismissed = self.model.read(cx).state.dismissed_sessions.clone();
            let shown = talaria_core::projects::card_sessions(p, &dismissed);
            for s in &shown {
                out.push(self.project_session_line(s, 14., None, cx));
            }
            // Every open terminal, idle ones too: one that finished must not get lost.
            for t in self.terminals_of(&p.id, cx) {
                out.push(self.terminal_line(&t, 14., p.path.as_deref(), None, cx));
            }
            let more = p.session_count as usize;
            if more > shown.len() {
                let model = self.model.clone();
                let id = p.id.clone();
                out.push(
                    div()
                        .id(SharedString::from(format!("proj-more-{}", p.id)))
                        .cursor_pointer()
                        .pl(px(34.))
                        .py(px(4.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .text_color(THEME.muted)
                        .hover(|d| d.text_color(THEME.text))
                        .child(icon("ellipsis", 12., THEME.muted))
                        .child(format!("Show all {more} sessions"))
                        .on_click(move |_, _, cx| {
                            model
                                .read(cx)
                                .dispatch(Action::EnterProject(Some(id.clone())))
                        })
                        .into_any_element(),
                );
            }
        }
        out.extend(self.hidden_group_lines(cx));
        out
    }

    /// The folder groups hidden from the overview, behind one quiet line at its end: a click lists
    /// them, and a click on one shows it again. Nothing when none is hidden.
    fn hidden_group_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let hidden: Vec<(String, String)> = self
            .model
            .read(cx)
            .state
            .hidden_projects
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        if hidden.is_empty() {
            return Vec::new();
        }
        let open = self.hidden_open;
        let label = match hidden.len() {
            1 => "1 hidden folder".to_owned(),
            n => format!("{n} hidden folders"),
        };
        let mut out = vec![div()
            .id("proj-hidden")
            .cursor_pointer()
            .px_3()
            .py(px(4.))
            .flex()
            .items_center()
            .gap_2()
            .text_xs()
            .text_color(THEME.muted)
            .hover(|d| d.text_color(THEME.text))
            .child(icon(
                if open {
                    "chevron-down"
                } else {
                    "chevron-right"
                },
                12.,
                THEME.muted,
            ))
            .child(label)
            .on_click(cx.listener(|this, _, _, cx| {
                this.hidden_open = !this.hidden_open;
                cx.notify();
            }))
            .into_any_element()];
        if open {
            for (id, name) in hidden {
                let model = self.model.clone();
                out.push(
                    div()
                        .id(SharedString::from(format!("proj-unhide-{id}")))
                        .cursor_pointer()
                        .pl(px(34.))
                        .pr_3()
                        .py(px(4.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_xs()
                        .text_color(THEME.muted)
                        .hover(|d| d.text_color(THEME.text))
                        .child(div().flex_1().min_w_0().truncate().child(name))
                        .child("Show")
                        .on_click(move |_, _, cx| {
                            model
                                .read(cx)
                                .dispatch(Action::ShowGroup { id: id.clone() })
                        })
                        .into_any_element(),
                );
            }
        }
        out
    }

    /// Inside one project: its repos, their branch and worktree lanes, and each lane's sessions.
    fn project_inside(&self, id: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let state = &self.model.read(cx).state;
        let detail = state.project_detail.clone();
        let summary = state
            .projects
            .as_ref()
            .and_then(|ps| ps.iter().find(|p| p.id == id))
            .cloned()
            .or_else(|| detail.as_ref().map(|d| d.summary.clone()));
        let back = self.model.clone();
        let mut out = vec![div()
            .id("proj-back")
            .cursor_pointer()
            .px_3()
            .py(px(4.))
            .flex()
            .items_center()
            .gap_2()
            .text_xs()
            .text_color(THEME.muted)
            .hover(|d| d.text_color(THEME.text))
            .child(icon("chevron-left", 12., THEME.muted))
            .child("All projects")
            .on_click(move |_, _, cx| back.read(cx).dispatch(Action::EnterProject(None)))
            .into_any_element()];
        out.extend(self.project_error_line(cx));
        if let Some(p) = &summary {
            let renaming = self.project_renaming.as_ref().is_some_and(|r| r.id == p.id);
            let menu_id = p.id.clone();
            // Home is the scratch area: its sessions have no project folder.
            let new_here = (p.path.is_some() || p.is_home).then(|| {
                let (model, path) = (self.model.clone(), p.path.clone());
                icon_button("proj-new-session", "plus", false)
                    .size(px(20.))
                    .tooltip(tip(if p.is_home {
                        "New scratch session (no folder)"
                    } else {
                        "New session in this project"
                    }))
                    .on_click(move |_, _, cx| {
                        model
                            .read(cx)
                            .dispatch(Action::NewSession { cwd: path.clone() })
                    })
            });
            out.push(
                div()
                    .group("proj-title")
                    .px_3()
                    .py(px(6.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.project_icon_cell(p, 16., cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(THEME.text)
                            .when(renaming, |d| d.child(self.project_name_box.clone()))
                            .when(!renaming, |d| d.child(p.name.clone())),
                    )
                    .children(new_here)
                    .when(
                        (p.is_home || p.path.is_some()) && self.offers_terminals(cx),
                        |d| {
                            let id = p.id.clone();
                            let is_home = p.is_home;
                            let open = self.terminal_menu.as_deref() == Some(p.id.as_str());
                            d.child(
                                icon_button("proj-new-terminal", "terminal", open)
                                    .size(px(20.))
                                    .tooltip(tip(if is_home {
                                        "New terminal in your home folder…"
                                    } else {
                                        "New terminal…"
                                    }))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.terminal_menu =
                                            if this.terminal_menu.as_deref() == Some(id.as_str()) {
                                                None
                                            } else {
                                                Some(id.clone())
                                            };
                                        cx.notify();
                                    })),
                            )
                        },
                    )
                    .when(!p.is_home, |d| {
                        let right_id = menu_id.clone();
                        d.child(self.project_more(p, "proj-title").on_click(cx.listener(
                            move |this, _, _, cx| this.toggle_project_menu(&menu_id, cx),
                        )))
                        // A right click opens the ⋯ menu too.
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_project_menu(&right_id, cx)
                            }),
                        )
                    })
                    .into_any_element(),
            );
            if self.terminal_menu.as_deref() == Some(p.id.as_str()) {
                out.push(self.terminal_menu_view(p, cx));
            }
            out.extend(self.tool_run_line(p, cx));
            if self.project_menu.as_deref() == Some(p.id.as_str()) {
                out.push(self.project_editor(p, cx));
            }
            if self
                .lane_form
                .as_ref()
                .is_some_and(|f| f.project.id == p.id)
            {
                out.push(self.lane_form_view(detail.as_ref(), cx));
            }
            out.extend(self.dashboard_lines(&p.id, "in", 0., cx));
            out.extend(self.job_cards(p, cx));
            // All of the project's artifacts; dismissed ones say so and can go back on the card.
            let mine: Vec<(talaria_core::artifacts::Artifact, bool)> = {
                let st = &self.model.read(cx).state;
                st.artifacts
                    .of_project(&p.id, &st.all_projects())
                    .into_iter()
                    .map(|a| {
                        let gone =
                            talaria_core::artifacts::is_dismissed(a, &st.dismissed_artifacts);
                        (a.clone(), gone)
                    })
                    .collect()
            };
            for (a, gone) in &mine {
                out.push(self.artifact_line(
                    a,
                    super::artifact_view::ArtPlace::Inside(&p.id, *gone),
                    cx,
                ));
            }
        }
        out.extend(self.rex_error_line(cx));
        let Some(detail) = detail else {
            out.push(muted_line("Loading…"));
            return out;
        };
        let terms = self.terminals_of(id, cx);
        let lane_terms: Vec<(Option<String>, talaria_rex::Terminal)> = terms
            .into_iter()
            .map(|t| (talaria_core::terminals::lane_of(&detail, &t), t))
            .collect();
        let in_lane = |lane: &str| {
            lane_terms
                .iter()
                .filter(|(l, _)| l.as_deref() == Some(lane))
                .map(|(_, t)| t.clone())
                .collect::<Vec<_>>()
        };
        if detail.session_ids().next().is_none() && lane_terms.is_empty() {
            out.push(muted_line("No sessions or terminals in this project yet."));
        }
        let root = summary.as_ref().and_then(|p| p.path.clone());
        let many_repos = detail.repos.len() > 1;
        // Lanes Talaria made that Hermes does not list yet (no message sent there so far).
        let same = |a: &str, b: &str| a.trim_end_matches('/') == b.trim_end_matches('/');
        let pending: Vec<super::NewLane> = self
            .new_lanes
            .iter()
            .filter(|l| l.project_id == id)
            .filter(|l| {
                !detail
                    .repos
                    .iter()
                    .flat_map(|r| &r.lanes)
                    .any(|h| h.path.as_deref().is_some_and(|hp| same(hp, &l.path)))
            })
            .cloned()
            .collect();
        let in_pending = |path: &str| {
            lane_terms
                .iter()
                .filter(|(l, t)| {
                    l.is_none()
                        && t.cwd
                            .as_deref()
                            .is_some_and(|c| talaria_rex::is_under(c, path))
                })
                .map(|(_, t)| t.clone())
                .collect::<Vec<_>>()
        };
        for repo in &detail.repos {
            let repo_pending: Vec<&super::NewLane> = pending
                .iter()
                .filter(|l| repo.path.as_deref().is_some_and(|rp| same(rp, &l.repo)))
                .collect();
            if repo_pending.is_empty()
                && repo
                    .lanes
                    .iter()
                    .all(|l| l.sessions.is_empty() && in_lane(&l.id).is_empty())
            {
                continue;
            }
            if many_repos {
                out.push(
                    div()
                        .px_3()
                        .pt_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon("folder-git-2", 13., THEME.muted))
                        .child(
                            div()
                                .truncate()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(THEME.text)
                                .child(repo.label.clone()),
                        )
                        .into_any_element(),
                );
            }
            let indent = if many_repos { 14. } else { 0. };
            for lane in &repo.lanes {
                let lane_terminals = in_lane(&lane.id);
                if lane.sessions.is_empty() && lane_terminals.is_empty() {
                    continue;
                }
                let main_like = lane.is_main || !lane.is_git;
                out.push(self.lane_header(
                    summary.as_ref(),
                    &lane.label,
                    lane.path.as_deref(),
                    main_like,
                    indent,
                    cx,
                ));
                out.extend(self.lane_rows(
                    id,
                    &lane.id,
                    &lane.sessions,
                    &lane_terminals,
                    indent + 14.,
                    lane.path.as_deref(),
                    cx,
                ));
            }
            for l in repo_pending {
                out.push(self.lane_header(
                    summary.as_ref(),
                    &l.label,
                    Some(&l.path),
                    false,
                    indent,
                    cx,
                ));
                let terms = in_pending(&l.path);
                if terms.is_empty() {
                    out.push(
                        div()
                            .pl(px(12. + indent + 14.))
                            .pr_3()
                            .pb_1()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child("New lane: its sessions list here once a message is sent.")
                            .into_any_element(),
                    );
                }
                out.extend(self.lane_rows(
                    id,
                    &format!("new:{}", l.path),
                    &[],
                    &terms,
                    indent + 14.,
                    Some(&l.path),
                    cx,
                ));
            }
        }
        // Terminals in the project's Rex session but working somewhere outside its folders.
        let loose: Vec<_> = lane_terms
            .iter()
            .filter(|(l, t)| {
                l.is_none()
                    && !pending.iter().any(|n| {
                        t.cwd
                            .as_deref()
                            .is_some_and(|c| talaria_rex::is_under(c, &n.path))
                    })
            })
            .collect();
        if !loose.is_empty() {
            out.push(
                div()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("terminal", 12., THEME.muted))
                    .child(div().text_xs().text_color(THEME.muted).child("Terminals"))
                    .into_any_element(),
            );
            let loose: Vec<talaria_rex::Terminal> =
                loose.into_iter().map(|(_, t)| t.clone()).collect();
            out.extend(self.lane_rows(id, "loose", &[], &loose, 14., root.as_deref(), cx));
        }
        out
    }

    /// Lets a row inside a project be dragged to another place in its lane, and take drops from
    /// rows of the same lane: one dragged down lands after it, one dragged up before it, and an
    /// accent line on that edge shows where. Rows outside projects (no place) are left as they are.
    fn reorderable(
        &self,
        row: gpui::Stateful<gpui::Div>,
        place: Option<&talaria_core::row_order::Place>,
        name: &str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let Some(place) = place.cloned() else {
            return row;
        };
        let target = place.clone();
        let over = place.clone();
        row.on_drag(
            RowDrag {
                place,
                name: name.to_owned(),
            },
            |d, _, _, cx| cx.new(|_| RowGhost(d.name.clone())),
        )
        .drag_over::<RowDrag>(move |style, d, _, _| match over.drop_edge(&d.place) {
            Some(true) => style.border_t_2().border_color(THEME.accent),
            Some(false) => style.border_b_2().border_color(THEME.accent),
            None => style,
        })
        .on_drop(cx.listener(move |this, d: &RowDrag, _, cx| {
            if let Some(order) = target.dropped(&d.place) {
                this.model.read(cx).dispatch(Action::SetRowOrder {
                    lane: target.lane.clone(),
                    order,
                });
                cx.notify();
            }
        }))
    }

    /// A lane's rows inside a project, sessions and terminals in the order the user gave them
    /// (`talaria_core::row_order`; new rows first, listed order otherwise).
    #[allow(clippy::too_many_arguments)]
    fn lane_rows(
        &self,
        project: &str,
        lane: &str,
        sessions: &[ProjectSession],
        terminals: &[talaria_rex::Terminal],
        indent: f32,
        root: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        use talaria_core::row_order as order;
        let lane = order::lane_key(project, lane);
        let listed: Vec<String> = sessions
            .iter()
            .map(|s| order::session(&s.id))
            .chain(terminals.iter().map(|t| order::terminal(&t.block_id)))
            .collect();
        let arranged = order::arrange(listed, self.model.read(cx).state.row_orders.get(&lane));
        arranged
            .iter()
            .filter_map(|key| {
                let place = Some(order::Place {
                    lane: lane.clone(),
                    key: key.clone(),
                    arranged: arranged.clone(),
                });
                if let Some(s) = sessions.iter().find(|s| order::session(&s.id) == *key) {
                    return Some(self.project_session_line(s, indent, place, cx));
                }
                let t = terminals
                    .iter()
                    .find(|t| order::terminal(&t.block_id) == *key)?;
                Some(self.terminal_line(t, indent, root, place, cx))
            })
            .collect()
    }

    /// A lane's header: house or branch icon and name; on hover, a new session or Claude Code in the
    /// lane's folder, and for a worktree, Remove worktree (asks twice; the branch stays).
    fn lane_header(
        &self,
        project: Option<&ProjectSummary>,
        label: &str,
        path: Option<&str>,
        main_like: bool,
        indent: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let local = self.shows_terminals(cx);
        let group = SharedString::from(format!("lane-{}", path.unwrap_or(label)));
        let armed = path.is_some_and(|p| self.confirm_lane_remove.as_deref() == Some(p));
        let mut buttons = div().flex().items_center().gap_1().when(!armed, |d| {
            d.invisible().group_hover(group.clone(), |s| s.visible())
        });
        if let Some(path) = path {
            let cwd = path.to_owned();
            let model = self.model.clone();
            buttons = buttons.child(
                icon_button(format!("ln-s-{path}"), "plus", false)
                    .size(px(18.))
                    .tooltip(tip("New session in this lane"))
                    .on_click(move |_, _, cx| {
                        model.read(cx).dispatch(Action::NewSession {
                            cwd: Some(cwd.clone()),
                        })
                    }),
            );
            if let (true, Some(p)) = (local, project) {
                let (cwd, p) = (path.to_owned(), p.clone());
                buttons = buttons.child(
                    icon_button(format!("ln-c-{path}"), "bot", false)
                        .size(px(18.))
                        .tooltip(tip("Claude Code in this lane"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let reuse = this.rex_session_of(&p.id, cx);
                            let m = this.model.read(cx);
                            m.open_terminal(
                                p.clone(),
                                true,
                                reuse,
                                m.terminals_in_rex(),
                                Some(cwd.clone()),
                            );
                        })),
                );
            }
            if let (true, false, Some(p)) = (local, main_like, project) {
                let (path, pid) = (path.to_owned(), p.id.clone());
                buttons = buttons.child(if armed {
                    div()
                        .id(SharedString::from(format!("ln-rm-{path}")))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(THEME.error)
                        .child("Remove worktree? (branch stays)")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_lane(pid.clone(), path.clone(), cx)
                        }))
                        .into_any_element()
                } else {
                    icon_button(format!("ln-rm-{path}"), "archive", false)
                        .size(px(18.))
                        .tooltip(tip("Remove this worktree…"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.confirm_lane_remove = Some(path.clone());
                            cx.notify();
                        }))
                        .into_any_element()
                });
            }
        }
        div()
            .id(SharedString::from(format!("lh-{group}")))
            .group(group)
            .pl(px(12. + indent))
            .pr_3()
            .pt_2()
            .pb_1()
            .flex()
            .items_center()
            .gap_2()
            .child(icon(
                if main_like { "house" } else { "git-branch" },
                12.,
                THEME.muted,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(THEME.muted)
                    .child(label.to_owned()),
            )
            .child(buttons)
            .into_any_element()
    }

    /// The "New branch lane" form: the branch, the repo when there are several, and how to start.
    fn lane_form_view(
        &self,
        detail: Option<&talaria_core::projects::ProjectDetail>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(form) = self.lane_form.as_ref() else {
            return div().into_any_element();
        };
        let repos: Vec<(String, String)> = detail
            .into_iter()
            .flat_map(|d| &d.repos)
            .filter(|r| r.lanes.iter().any(|l| l.is_git))
            .filter_map(|r| r.path.clone().map(|p| (r.label.clone(), p)))
            .collect();
        let button = |id: &str, label: &str, primary: bool| {
            div()
                .id(SharedString::from(format!("lf-{id}")))
                .cursor_pointer()
                .px_2()
                .py(px(3.))
                .rounded_md()
                .text_xs()
                .bg(if primary { THEME.user_bg } else { THEME.panel })
                .border_1()
                .border_color(THEME.border)
                .hover(|d| d.bg(THEME.border))
                .child(label.to_owned())
        };
        let mut repo_row = div().flex().flex_wrap().gap_1();
        if repos.len() > 1 {
            for (label, path) in repos {
                let on = path == form.repo;
                repo_row = repo_row.child(button(&format!("repo-{path}"), &label, on).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.lane_form.as_mut() {
                            f.repo = path.clone();
                        }
                        cx.notify();
                    }),
                ));
            }
        }
        div()
            .mx_2()
            .mb_1()
            .p_2()
            .rounded_md()
            .bg(THEME.panel)
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(THEME.muted).child(
                "A worktree for the branch, beside the repo. A new branch starts from the repo's current commit.",
            ))
            .child(self.lane_branch_box.clone())
            .child(repo_row)
            .when_some(form.error.clone(), |d, e| {
                d.child(div().text_xs().text_color(THEME.error).child(e))
            })
            .child(if form.busy {
                div()
                    .text_xs()
                    .text_color(THEME.working)
                    .child("Making the worktree…")
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(button("session", "Start a session", true).on_click(cx.listener(
                        |this, _, _, cx| this.start_lane(false, cx),
                    )))
                    .child(button("claude", "Start Claude Code", false).on_click(cx.listener(
                        |this, _, _, cx| this.start_lane(true, cx),
                    )))
                    .child(button("cancel", "Cancel", false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.lane_form = None;
                            cx.notify();
                        },
                    )))
                    .into_any_element()
            })
            .into_any_element()
    }

    /// The latest run of each scheduled job working in these folders: its name and when it ran, marked
    /// for attention until dismissed (`talaria_core::job_cards`). No result text (the user's call):
    /// clicking opens the run with its result; × hides it until the next run.
    fn job_cards(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let state = &self.model.read(cx).state;
        let projects = state.all_projects();
        // Only on the project that owns the run's folder (one card, even in nested projects).
        let pid = p.id.clone();
        let cards: Vec<SessionRow> =
            talaria_core::job_cards::cards(&state.scheduled, &p.folders, &state.dismissed_runs)
                .into_iter()
                .filter(|r| {
                    talaria_core::projects::folder_owner(r.cwd.as_deref().unwrap_or(""), &projects)
                        == p.id
                })
                .cloned()
                .collect();
        cards
            .into_iter()
            .map(|r| {
                let job = talaria_core::job_cards::job_key(&r);
                let id = r.session_id.clone();
                let title = if r.title.is_empty() {
                    "Scheduled task".to_owned()
                } else {
                    r.title.clone()
                };
                let (open, dismiss) = (self.model.clone(), self.model.clone());
                let dismiss_id = id.clone();
                div()
                    .id(SharedString::from(format!("jc-{pid}-{id}")))
                    .cursor_pointer()
                    .mx_2()
                    .my_1()
                    .px_2()
                    .py(px(6.))
                    .rounded_md()
                    .bg(THEME.panel)
                    .border_l_2()
                    .border_color(THEME.accent)
                    .hover(|d| d.bg(THEME.user_bg))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("clock", 12., THEME.accent))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(THEME.text)
                                    .child(title),
                            )
                            .when_some(r.last_active_at.map(ago), |d, t| {
                                d.child(
                                    div().flex_none().text_xs().text_color(THEME.muted).child(t),
                                )
                            })
                            .child(
                                div()
                                    .id(SharedString::from(format!("jc-x-{pid}-{id}")))
                                    .flex_none()
                                    .px_1()
                                    .rounded_sm()
                                    .text_sm()
                                    .text_color(THEME.muted)
                                    .hover(|d| d.text_color(THEME.text).bg(THEME.border))
                                    .tooltip(tip("Dismiss until the next run"))
                                    .child("×")
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        dismiss.read(cx).dispatch(Action::DismissRun {
                                            job: job.clone(),
                                            session_id: dismiss_id.clone(),
                                        })
                                    }),
                            ),
                    )
                    .on_click(move |_, _, cx| open.read(cx).dispatch(Action::Select(id.clone())))
                    .into_any_element()
            })
            .collect()
    }

    /// Terminals are this Mac's: they show in projects of a profile on this Mac only.
    fn shows_terminals(&self, cx: &mut Context<Self>) -> bool {
        talaria_core::machines::split(&self.model.read(cx).state.profile)
            .1
            .is_none()
    }

    /// The machine of the remote profile on screen when Talaria runs there too (ADR 0020).
    fn peer_on_screen(&self, cx: &mut Context<Self>) -> Option<String> {
        let m = self.model.read(cx);
        let alias = talaria_core::machines::split(&m.state.profile).1?;
        let peer = m.peers.by_alias.get(alias)?;
        (peer.link == talaria_core::peers::Link::Ready).then(|| alias.to_owned())
    }

    /// Whether terminals can be opened in the profile on screen's projects: on this Mac, or on a
    /// remote that runs Talaria.
    fn offers_terminals(&self, cx: &mut Context<Self>) -> bool {
        self.shows_terminals(cx) || self.peer_on_screen(cx).is_some()
    }

    /// One project's terminals, in Rex's order.
    pub(super) fn terminals_of(
        &self,
        project_id: &str,
        cx: &mut Context<Self>,
    ) -> Vec<talaria_rex::Terminal> {
        if !self.shows_terminals(cx) {
            // A remote profile's: Talaria's terminals on that Mac, by its own project ids (ADR 0020).
            let m = self.model.read(cx);
            let projects = m.state.projects.as_deref().unwrap_or_default();
            return m
                .peers
                .in_project(&m.state.profile, project_id, projects)
                .into_iter()
                .map(|t| t.terminal.clone())
                .collect();
        }
        let m = self.model.read(cx);
        let Some(projects) = m.state.projects.as_ref() else {
            return Vec::new();
        };
        let profile = &m.state.profile;
        let owner = talaria_core::terminals::assign(&m.rex.terminals, projects, |p| {
            talaria_core::terminals::session_key(profile, p)
                .and_then(|k| m.rex.sessions.get(&k).cloned())
        });
        m.rex
            .terminals
            .list
            .iter()
            .filter(|t| owner.get(&t.block_id).map(String::as_str) == Some(project_id))
            .cloned()
            .collect()
    }

    /// A terminal's line: a terminal glyph (a robot for Claude Code) tinted in the colours a session's
    /// dot uses, its program or title, and what it is doing. Click: a Talaria terminal opens in the
    /// main pane; for a Rex one, Rex comes forward at it.
    fn terminal_line(
        &self,
        t: &talaria_rex::Terminal,
        indent: f32,
        root: Option<&str>,
        place: Option<talaria_core::row_order::Place>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use talaria_core::terminals::TerminalActivity as A;
        let m = self.model.read(cx);
        let activity = match m.peers.find(&t.block_id) {
            Some(remote) => remote.activity,
            None => m.rex.activity(t),
        };
        let status = t.status();
        let color = match activity {
            A::NeedsYou(_) => THEME.accent,
            A::Failed => THEME.error,
            A::Working => THEME.working,
            // Finished something the user has not opened since: a call for them, in green.
            A::Finished => THEME.ok,
            A::Idle => THEME.muted,
        };
        let loud = matches!(activity, A::NeedsYou(_) | A::Failed | A::Finished);
        // The program's own words are fine here (the project list); never in notifications or menus.
        let mut subtitle = match (&activity, status.msg) {
            (A::Working | A::NeedsYou(_), Some(m)) => m,
            _ => activity.label().to_owned(),
        };
        if subtitle.is_empty() {
            subtitle = match (t.cwd.as_deref(), root) {
                (Some(c), Some(r)) if talaria_rex::is_under(c, r) => c
                    .trim_end_matches('/')
                    .strip_prefix(r.trim_end_matches('/'))
                    .map(|rest| rest.trim_start_matches('/').to_owned())
                    .unwrap_or_default(),
                (Some(c), _) => c.rsplit('/').next().unwrap_or(c).to_owned(),
                _ => String::new(),
            };
        }
        let name = self.model.read(cx).rex.name_of(t);
        // The icon follows the program, whatever the user named it.
        let glyph = if talaria_core::terminals::display_name(t) == "Claude Code" {
            "bot"
        } else {
            "terminal"
        };
        let model = self.model.clone();
        let target = t.clone();
        let embedded = talaria_rex::is_embedded(&t.block_id);
        let shown = self.model.read(cx).shown_terminal() == Some(t.block_id.as_str());
        let panes = t.panes.len();
        // Every terminal has a ⋯ menu (Rename; a character with an ESP Buddy); Talaria's own can
        // also be ended there.
        let has_menu = true;
        let menu_key = format!("t-{indent}-{}", t.block_id);
        let demo_open = self.session_menu_open.is_none()
            && std::env::var("TALARIA_DEMO_MENU").as_deref() == Ok("terminal");
        let menu_open =
            has_menu && (demo_open || self.session_menu_open.as_deref() == Some(menu_key.as_str()));
        let menu = menu_open.then(|| self.terminal_menu(t, &menu_key, indent, place.as_ref(), cx));
        let more = has_menu.then(|| {
            let key = menu_key.clone();
            icon_button(format!("term-more-{menu_key}"), "ellipsis", menu_open)
                .size(px(20.))
                // Floats over the row's right edge: it takes no layout space.
                .absolute()
                .top(px(5.))
                .right_2()
                .bg(THEME.panel)
                .when(!menu_open, |d| {
                    d.invisible().group_hover("terminal-row", |s| s.visible())
                })
                .tooltip(tip("Terminal actions"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_session_menu(&key, cx)
                }))
        });
        let line = div()
            .id(SharedString::from(format!("t-{indent}-{}", t.block_id)))
            .group("terminal-row")
            .relative()
            // A right click opens the row's ⋯ menu, as on any Mac list.
            .on_mouse_down(MouseButton::Right, {
                let key = menu_key.clone();
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_session_menu(&key, cx)
                })
            })
            .cursor_pointer()
            .map(|d| mark_selected(d, self.on_screen(shown, true, cx)))
            .pl(px(12. + indent))
            .pr_3()
            .py(px(5.))
            .border_b_1()
            .border_color(THEME.separator)
            .flex()
            .gap_2()
            .items_start()
            .child({
                let agent = talaria_core::buddy::terminal_key(&t.block_id);
                let face = self
                    .model
                    .read(cx)
                    .buddy
                    .face(&agent)
                    .map(|p| p.to_path_buf());
                match face {
                    Some(f) => {
                        let status = (!matches!(activity, A::Idle)).then_some(color);
                        let g = glyph;
                        crate::root::face_mark(
                            &f,
                            status,
                            matches!(activity, A::Working),
                            move || {
                                div()
                                    .mt(px(2.))
                                    .child(icon(g, 12., color))
                                    .into_any_element()
                            },
                        )
                    }
                    None => div()
                        .mt(px(3.))
                        .child(icon(glyph, 12., color))
                        .into_any_element(),
                }
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(match self.row_name_field(&menu_key) {
                                Some(field) => field,
                                None => div()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .text_color(THEME.text)
                                    .when(loud, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .child(name.clone())
                                    .into_any_element(),
                            })
                            // Split into panes: a small muted mark and the count, on the name's line.
                            .when(panes > 1, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .gap(px(2.))
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(icon("columns-2", 10., THEME.muted))
                                        .child(panes.to_string()),
                                )
                            }),
                    )
                    .when(!subtitle.is_empty(), |d| {
                        d.child(
                            div()
                                .text_xs()
                                .truncate()
                                .text_color(match activity {
                                    A::NeedsYou(_) => THEME.accent,
                                    A::Failed => THEME.error,
                                    A::Working => THEME.working,
                                    A::Finished => THEME.ok,
                                    A::Idle => THEME.muted,
                                })
                                .child(subtitle),
                        )
                    }),
            )
            .when(!embedded, |d| d.tooltip(tip("Open in Rex")))
            .map(|d| self.reorderable(d, place.as_ref(), &name, cx))
            .when(panes > 1, |d| d.tooltip(tip(format!("{panes} panes"))))
            .children(more)
            .on_click(move |_, _, cx| {
                model.update(cx, |m, cx| {
                    if embedded {
                        m.show_terminal(&target.block_id, cx);
                        return;
                    }
                    m.rex.mark_seen(&target.block_id);
                    m.dispatch(Action::FocusTerminal(target.clone()));
                    cx.notify();
                })
            });
        match menu {
            None => line.into_any_element(),
            Some(menu) => div()
                .flex()
                .flex_col()
                .child(line)
                .child(menu)
                .into_any_element(),
        }
    }

    /// A terminal's ⋯ menu: Rename, its ESP Buddy character, and for Talaria's own End (every
    /// pane), which asks for a second click that expires. Ending it closes its place in the window.
    fn terminal_menu(
        &self,
        t: &talaria_rex::Terminal,
        menu_key: &str,
        indent: f32,
        place: Option<&talaria_core::row_order::Place>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        use super::row_menu::{panel, Item, Section};
        let (block, panes) = (t.block_id.as_str(), t.panes.len());
        let own = talaria_core::terminals::display_name(t);
        let current = self.model.read(cx).rex.name_of(t);
        let (rkey, rblock) = (menu_key.to_owned(), block.to_owned());
        let rename = Item::new(
            format!("tm-ren-{indent}-{block}"),
            "Rename",
            cx.listener(move |this, _, window, cx| {
                this.start_row_rename(
                    rkey.clone(),
                    super::RowName::Terminal {
                        block: rblock.clone(),
                        own: own.clone(),
                    },
                    &current,
                    window,
                    cx,
                );
            }),
        );
        let confirming = self.confirm_end.as_deref() == Some(block);
        let label = match (confirming, panes) {
            (true, n) if n > 1 => format!("Click again to end all {n} panes"),
            (true, _) => "Click again to end it".to_owned(),
            (false, n) if n > 1 => format!("End terminal ({n} panes)"),
            (false, _) => "End terminal".to_owned(),
        };
        let b = block.to_owned();
        let end = Item::new(
            format!("tm-end-{indent}-{block}"),
            label,
            cx.listener(move |this, _, _, cx| {
                if this.confirm_end.as_deref() == Some(b.as_str()) {
                    this.confirm_end = None;
                    this.session_menu_open = None;
                    this.model.update(cx, |m, cx| m.end_terminal(&b, cx));
                } else {
                    this.confirm_end = Some(b.clone());
                    // The confirmation expires.
                    let b2 = b.clone();
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_secs(4))
                            .await;
                        let _ = this.update(cx, |t, cx| {
                            if t.confirm_end.as_deref() == Some(b2.as_str()) {
                                t.confirm_end = None;
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }
                cx.notify();
            }),
        )
        .danger();
        let agent = talaria_core::buddy::terminal_key(block);
        let mut sections = vec![Section::new(None, vec![rename])];
        sections.extend(self.move_section(place, &format!("tm-{indent}-{block}"), cx));
        sections.extend(self.character_section(&agent, cx));
        if talaria_rex::is_embedded(block) {
            sections.push(Section::new(None, vec![end]));
        }
        panel(indent, sections)
    }

    /// Under an entered project's title: open a terminal, or Claude Code, in its folder.
    fn terminal_menu_view(&self, p: &ProjectSummary, cx: &mut Context<Self>) -> AnyElement {
        let mut menu = div()
            .mx_2()
            .mb_1()
            .py_1()
            .rounded_md()
            .bg(THEME.panel)
            .flex()
            .flex_col();
        // Home's terminals are Talaria's: a Rex terminal would not come back to Home's card.
        let remote = !self.shows_terminals(cx) || p.is_home;
        let (in_rex, installed) = {
            let m = self.model.read(cx);
            (
                m.terminals_in_rex() && !remote,
                m.rex_installed() && !remote,
            )
        };
        if in_rex && self.model.read(cx).rex.available == Some(false) {
            menu = menu.child(muted_line(
                "Rex is not installed, so terminals open in Talaria.",
            ));
        }
        let reuse = self.rex_session_of(&p.id, cx);
        // The setting's choice first; the other place below it, when Rex is on this Mac.
        let mut choices = vec![
            (false, "terminal", "Terminal", in_rex),
            (true, "bot", "Claude Code", in_rex),
        ];
        if installed {
            let (t, c) = if in_rex {
                ("Terminal in Talaria", "Claude Code in Talaria")
            } else {
                ("Terminal in Rex", "Claude Code in Rex")
            };
            choices.push((false, "terminal", t, !in_rex));
            choices.push((true, "bot", c, !in_rex));
        }
        for (claude, glyph, label, rex) in choices {
            let (model, project, reuse) = (self.model.clone(), p.clone(), reuse.clone());
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("nt-{claude}-{rex}")))
                    .cursor_pointer()
                    .px_2()
                    .py(px(5.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .text_color(THEME.text)
                    .hover(|d| d.bg(THEME.separator))
                    .child(icon(glyph, 13., THEME.muted))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.terminal_menu = None;
                        model.read(cx).open_terminal(
                            project.clone(),
                            claude,
                            reuse.clone(),
                            rex,
                            None,
                        );
                        cx.notify();
                    })),
            );
        }
        menu.into_any_element()
    }

    /// The Rex session a project's terminals are in, so a new Rex terminal joins them.
    pub(super) fn rex_session_of(&self, project: &str, cx: &mut Context<Self>) -> Option<String> {
        self.terminals_of(project, cx)
            .into_iter()
            .find(|t| !talaria_rex::is_embedded(&t.block_id))
            .map(|t| t.session_id)
    }

    fn rex_error_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let remote = !self.shows_terminals(cx);
        let ready = self.peer_on_screen(cx).is_some();
        let m = self.model.read(cx);
        // A remote profile: why its Mac's terminals may be out of date, while some are listed
        // (ADR 0020). A remote without Talaria says nothing: it simply has no terminals.
        let away = remote
            .then(|| talaria_core::machines::split(&m.state.profile).1)
            .flatten()
            .and_then(|alias| {
                let peer = m.peers.by_alias.get(alias)?;
                match &peer.link {
                    talaria_core::peers::Link::Away(why) if !peer.terminals.is_empty() => {
                        Some(format!("{why} Its terminals may be out of date."))
                    }
                    _ => None,
                }
            });
        let e = m.rex.error.clone().filter(|_| !remote || ready).or(away)?;
        Some(
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(THEME.muted)
                .child(e)
                .into_any_element(),
        )
    }

    fn archived_list(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let archived: Vec<SessionRow> = self.model.read(cx).state.archived.clone();
        if archived.is_empty() {
            return vec![muted_line("Nothing is archived.")];
        }
        archived
            .into_iter()
            .map(|r| {
                let (id, restore_id) = (r.session_id.clone(), r.session_id.clone());
                let (model, restore_model) = (self.model.clone(), self.model.clone());
                let title = if r.title.is_empty() {
                    "Untitled".to_owned()
                } else {
                    r.title.clone()
                };
                div()
                    .id(SharedString::from(format!("arch-row-{}", r.session_id)))
                    .cursor_pointer()
                    .px_3()
                    .py(px(5.))
                    .border_b_1()
                    .border_color(THEME.separator)
                    .flex()
                    .gap_2()
                    .items_center()
                    .hover(|d| d.bg(THEME.panel))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(THEME.muted)
                            .child(title),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("restore-{}", r.session_id)))
                            .cursor_pointer()
                            .text_xs()
                            .underline()
                            .text_color(THEME.text)
                            .child("Restore")
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                restore_model.read(cx).dispatch(Action::Unarchive {
                                    session_id: restore_id.clone(),
                                })
                            }),
                    )
                    .on_click(move |_, _, cx| model.read(cx).dispatch(Action::Select(id.clone())))
                    .into_any_element()
            })
            .collect()
    }

    /// The profile rail: a square per profile, grouped by machine. The one on screen carries the
    /// connection's state as a dot.
    fn profile_rail(&self, cx: &mut Context<Self>) -> gpui::Div {
        use talaria_core::machines::{key, Health, LOCAL_NAME};
        let m = self.model.read(cx);
        let conn = match &m.state.conn {
            None | Some(ConnState::Connecting { .. }) => (THEME.muted, "Connecting…"),
            Some(ConnState::Connected { .. }) => (THEME.ok, "Connected"),
            Some(ConnState::Reconnecting { .. }) => (THEME.working, "Reconnecting…"),
            Some(ConnState::Failed { .. }) => (THEME.error, "Not connected"),
        };
        // (machine name, health colour, [(key, profile name)])
        let mut groups: Vec<RailGroup> = Vec::new();
        let local: Vec<(String, String)> = m
            .profiles
            .iter()
            .filter(|p| p.machine.is_none())
            .map(|p| (p.key(), p.name.clone()))
            .collect();
        let current = m.state.profile.clone();
        groups.push((
            LOCAL_NAME.to_owned(),
            None,
            if local.is_empty() {
                vec![(current.clone(), current.clone())]
            } else {
                local
            },
        ));
        for h in &m.machines {
            let mut chips: Vec<(String, String)> = m
                .profiles
                .iter()
                .filter(|p| p.machine.as_deref() == Some(h.alias.as_str()))
                .map(|p| (p.key(), p.name.clone()))
                .collect();
            if chips.is_empty() {
                let d = talaria_core::app::DEFAULT_PROFILE;
                chips.push((key(d, Some(&h.alias)), d.to_owned()));
            }
            let health = match m.machine_health(Some(&h.alias)) {
                Health::Connected => Some(THEME.ok),
                Health::Connecting | Health::Retrying(_) => Some(THEME.working),
                Health::Failed(_) => Some(THEME.error),
                Health::Idle => None,
            };
            groups.push((h.name.clone(), health, chips));
        }
        let many = groups.len() > 1;
        let mut rail = div()
            .px_2()
            .py_2()
            .border_t_1()
            .border_color(THEME.border)
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1();
        for (i, (machine, health, chips)) in groups.into_iter().enumerate() {
            if i > 0 {
                rail = rail.child(div().mx_1().w(px(1.)).h(px(16.)).bg(THEME.border));
            }
            if many && i > 0 {
                rail = rail.when_some(health, |d, c| {
                    d.child(div().size(px(5.)).rounded_full().bg(c))
                });
            }
            for (k, name) in chips {
                let active = k == current;
                let needs = !active && m.parked_needs_you(&k);
                let model = self.model.clone();
                let target = k.clone();
                let label = if active {
                    format!("{name} · {machine} · {}", conn.1)
                } else {
                    format!("{name} · {machine}")
                };
                let initial: String = name
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().collect())
                    .unwrap_or_default();
                rail = rail.child(
                    div()
                        .id(SharedString::from(format!("rail-{k}")))
                        .relative()
                        .cursor_pointer()
                        .size(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::white())
                        .bg(profile_hue(&name))
                        .when(!active, |d| d.opacity(0.55).hover(|d| d.opacity(0.85)))
                        .when(active, |d| d.border_1().border_color(THEME.text))
                        .child(initial)
                        .when(active, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .bottom(px(-2.))
                                    .right(px(-2.))
                                    .size(px(8.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(THEME.sidebar)
                                    .bg(conn.0),
                            )
                        })
                        .when(needs, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top(px(-2.))
                                    .right(px(-2.))
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(THEME.accent),
                            )
                        })
                        .tooltip(tip(label))
                        .on_click(move |_, _, cx| {
                            model.update(cx, |m, cx| m.switch_profile(&target, cx))
                        }),
                );
            }
        }
        let add = self.model.clone();
        rail.child(div().flex_1()).child(
            icon_button("rail-add", "plus", false)
                .size(px(22.))
                .tooltip(tip("Add a machine"))
                .on_click(move |_, _, cx| {
                    add.read(cx)
                        .dispatch(Action::ShowPanel(Some(Panel::Machines)))
                }),
        )
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let signins = self.signin_lines(cx);
        let m = self.model.read(cx);
        let focus = m.view.focus;
        let state = &m.state;
        let searching = state.search.is_some();
        let entered = state.entered_project.clone();
        let sections = state.sidebar_sections();
        let mut list = div()
            .id("session-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col();
        let mut recents = Vec::new();
        // Terminals on this Mac waiting for the user join the sessions that are (ADR 0010).
        let waiting_terminals: Vec<talaria_rex::Terminal> = if searching {
            Vec::new()
        } else {
            m.rex
                .terminals
                .list
                .iter()
                .filter(|t| {
                    matches!(
                        m.rex.activity(t),
                        talaria_core::terminals::TerminalActivity::NeedsYou(_)
                    )
                })
                .cloned()
                .collect()
        };
        let has_needs_you = sections.iter().any(|(s, _)| *s == Section::NeedsYou);
        // Sign-ins asked for (ADR 0022) lead the list: an agent is stuck until the user runs one.
        for line in signins {
            list = list.child(line);
        }
        let mut pinned_artifacts: Vec<talaria_core::artifacts::Artifact> =
            m.state.artifacts.pinned().cloned().collect();
        pinned_artifacts.sort_by(|a, b| b.changed().total_cmp(&a.changed()));
        if !has_needs_you && !waiting_terminals.is_empty() {
            list = list.child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .child(section_label("NEEDS YOU".to_owned()).text_color(THEME.accent)),
            );
            for t in &waiting_terminals {
                list = list.child(self.terminal_line(t, 0., None, None, cx));
            }
        }
        for (section, rows) in sections {
            let title = match section {
                Section::NeedsYou => "Needs you",
                Section::Pinned => "Pinned",
                Section::Results => "Results",
                Section::Recents => {
                    recents = rows;
                    continue;
                }
            };
            list = list.child(
                div().px_3().pt_3().pb_1().child(
                    section_label(title.to_uppercase())
                        .when(section == Section::NeedsYou, |d| d.text_color(THEME.accent)),
                ),
            );
            if rows.is_empty() {
                list = list.child(muted_line(
                    if self.model.read(cx).state.search_hits().is_empty() {
                        "No session matches."
                    } else {
                        "No session title matches."
                    },
                ));
            }
            for (r, activity) in rows {
                list = list.child(self.session_line(Line::row(&r, activity), cx));
            }
            if section == Section::Pinned && !searching {
                for a in &pinned_artifacts {
                    list = list.child(self.artifact_line(
                        a,
                        super::artifact_view::ArtPlace::Pinned,
                        cx,
                    ));
                }
                pinned_artifacts.clear();
            }
            if section == Section::NeedsYou {
                for t in &waiting_terminals {
                    list = list.child(self.terminal_line(t, 0., None, None, cx));
                }
            }
            if section == Section::Results {
                if let Some(e) = self.model.read(cx).state.search_hits_error() {
                    list = list.child(muted_line(&e));
                }
                let hits = self.model.read(cx).state.search_hits();
                if !hits.is_empty() {
                    list = list.child(
                        div()
                            .px_3()
                            .pt_3()
                            .pb_1()
                            .child(section_label("IN CONVERSATIONS".to_owned())),
                    );
                    for h in hits {
                        list = list.child(self.search_hit_line(h));
                    }
                }
            }
        }
        // Pinned artifacts (ADR 0016), under pinned sessions or in a section of their own.
        if !searching && !pinned_artifacts.is_empty() {
            list = list.child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .child(section_label("PINNED".to_owned())),
            );
            for a in &pinned_artifacts {
                list =
                    list.child(self.artifact_line(a, super::artifact_view::ArtPlace::Pinned, cx));
            }
        }
        // A search shows what it found in place of the focus block.
        if !searching {
            let label = match focus {
                SideFocus::Recent => "Recent",
                SideFocus::Projects => "Projects",
                SideFocus::Artifacts => "Artifacts",
                SideFocus::Archived => "Archived",
            }
            .to_owned();
            list = list.child(self.focus_header(label, cx));
            let body: Vec<AnyElement> = match (focus, entered) {
                (SideFocus::Recent, _) => recents
                    .into_iter()
                    .map(|(r, a)| self.session_line(Line::row(&r, a), cx))
                    .collect(),
                (SideFocus::Projects, Some(id)) => self.project_inside(&id, cx),
                (SideFocus::Projects, None) => self.projects_overview(cx),
                (SideFocus::Artifacts, _) => self.artifacts_list(cx),
                (SideFocus::Archived, _) => self.archived_list(cx),
            };
            list = list.children(body);
        }
        let right = self.model.read(cx).view.sidebar == SidebarPlace::Right;
        div()
            .w(px(280.))
            .h_full()
            .flex()
            .flex_col()
            .flex_none()
            .bg(THEME.sidebar)
            .when(right, |d| d.border_l_1())
            .when(!right, |d| d.border_r_1())
            .border_color(THEME.border)
            .child(
                div()
                    .mx_3()
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(THEME.panel)
                    .text_sm()
                    .child(self.search_box.clone()),
            )
            .child(list)
            .child(self.profile_rail(cx))
            .relative()
            .when(self.tour_spot() == Some(Spot::Sidebar), |d| {
                d.child(super::setup_view::outline())
            })
    }
}

fn muted_line(text: &str) -> AnyElement {
    div()
        .px_3()
        .py_2()
        .text_sm()
        .text_color(THEME.muted)
        .child(text.to_owned())
        .into_any_element()
}

/// How long ago a time (seconds since 1970) was: "just now", "12m ago", "3h ago", "2d ago".
pub(super) fn ago(at: f64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let s = (now - at).max(0.0) as u64;
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{}m ago", s / 60),
        3600..86400 => format!("{}h ago", s / 3600),
        _ => format!("{}d ago", s / 86400),
    }
}

/// Columns in the icon grid, its row height and its height (only rows in view are drawn).
const COLS: usize = 9;
const ROW_H: f32 = 30.;
const GRID_H: f32 = 240.;
/// The popover's inner width (300 pt less its 12 pt padding).
const GRID_W: f32 = 276.;
/// The grid's "No icon" cell.
const NONE_CELL: &str = ":none";

fn size_gap() -> f32 {
    22.
}

#[derive(Clone)]
enum IconRow {
    Head(String),
    Cells(Vec<String>),
}

/// The grid's rows: with no search, the icons in use and Hermes Desktop's own (after "No icon");
/// with one, every match, icons then logos.
fn icon_rows(query: &str, in_use: Vec<String>) -> Vec<IconRow> {
    use crate::icons::{CATALOG, PROJECT_ICONS};
    let mut rows = Vec::new();
    let mut add = |head: String, names: Vec<String>| {
        if names.is_empty() {
            return;
        }
        rows.push(IconRow::Head(head));
        for chunk in names.chunks(COLS) {
            rows.push(IconRow::Cells(chunk.to_vec()));
        }
    };
    if query.is_empty() {
        add("In use".into(), in_use);
        let mut shared = vec![NONE_CELL.to_owned()];
        shared.extend(PROJECT_ICONS.iter().map(|(_, l)| (*l).to_owned()));
        add("Also in Hermes Desktop".into(), shared);
    } else {
        let (hits, _) = CATALOG.search(query, usize::MAX);
        let (logos, icons): (Vec<_>, Vec<_>) = hits
            .into_iter()
            .map(str::to_owned)
            .partition(|n| n.starts_with(talaria_core::icon_catalog::BRAND));
        add(format!("Icons \u{b7} {}", icons.len()), icons);
        add(format!("Logos \u{b7} {}", logos.len()), logos);
    }
    rows
}

/// What picking `name` (None: no icon) sends: the pick Talaria keeps when Hermes Desktop cannot
/// draw it, and the codicon Hermes's record gets (Desktop's own, or its closest).
fn icon_choice(name: Option<&str>) -> (Option<String>, Option<String>) {
    use crate::icons::{CATALOG, PROJECT_ICONS};
    let Some(name) = name else {
        return (None, None);
    };
    let codicon = CATALOG.closest(name, PROJECT_ICONS).map(str::to_owned);
    let desktops = PROJECT_ICONS.iter().any(|(_, l)| *l == name);
    ((!desktops).then(|| name.to_owned()), codicon)
}
