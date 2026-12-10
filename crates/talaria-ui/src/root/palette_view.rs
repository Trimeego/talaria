//! The command palette (⌘K): sessions, screens, commands and profiles, filtered as you type.
//! ⌘⇧P opens it on profiles only.

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::manage::Panel;

use super::{Focus, Root};
use crate::{theme::THEME, Action};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PaletteMode {
    All,
    Profiles,
}

#[derive(Debug, Clone)]
enum Entry {
    Session(String),
    Profile(String),
    Panel(Option<Panel>),
    NewSession,
    NewInFolder,
    Find,
    Export(&'static str),
    /// Switch the sidebar's focus block.
    Focus(talaria_core::projects::Focus),
    /// Open a project in the sidebar.
    Project(String),
    ToggleSidebar,
    SwapSidebar,
    /// Open a Rex terminal (Claude Code when true) in the entered project.
    /// A project, Claude Code or a shell, and in Rex or not.
    NewTerminal(Box<talaria_core::projects::ProjectSummary>, bool, bool),
    /// Run one of the user's sign-in helpers (ADR 0022).
    Signin(String),
}

#[derive(Debug, Clone)]
struct Item {
    label: String,
    detail: String,
    entry: Entry,
}

const SHOWN: usize = 12;

impl Root {
    pub(super) fn open_palette(&mut self, mode: PaletteMode, cx: &mut Context<Self>) {
        self.palette = Some(mode);
        self.palette_sel = 0;
        // The user may have edited their sign-in helpers since.
        self.model.update(cx, |m, _| m.reload_signin_helpers());
        self.palette_box.update(cx, |c, cx| {
            c.clear(cx);
            c.set_menu(true);
        });
        self.focus_next = Some(Focus::Palette);
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.palette = None;
        self.palette_box.update(cx, |c, cx| c.clear(cx));
        self.focus_next = Some(Focus::Composer);
        cx.notify();
    }

    fn palette_items(&self, cx: &Context<Self>) -> Vec<Item> {
        let m = self.model.read(cx);
        let mut out = Vec::new();
        let profile_items = m
            .profiles
            .iter()
            .filter(|p| p.key() != m.state.profile)
            .map(|p| {
                let on = match &p.machine {
                    Some(a) => m
                        .machines
                        .iter()
                        .find(|h| &h.alias == a)
                        .map_or(a.clone(), |h| h.name.clone()),
                    None => talaria_core::machines::LOCAL_NAME.to_owned(),
                };
                Item {
                    label: format!("Switch to profile: {} ({on})", p.name),
                    detail: p.model.clone().unwrap_or_default(),
                    entry: Entry::Profile(p.key()),
                }
            });
        if self.palette == Some(PaletteMode::Profiles) {
            return profile_items.collect();
        }
        let cmd = |label: &str, entry: Entry| Item {
            label: label.to_owned(),
            detail: String::new(),
            entry,
        };
        out.push(cmd("New session", Entry::NewSession));
        out.push(cmd("New session in folder…", Entry::NewInFolder));
        out.push(cmd("Find sessions", Entry::Find));
        if m.state.selected.is_some() {
            out.push(cmd("Export as Markdown…", Entry::Export("md")));
            out.push(cmd("Export as JSON…", Entry::Export("json")));
            out.push(cmd("Export as HTML…", Entry::Export("html")));
        }
        for p in Panel::ALL {
            out.push(cmd(&format!("Open {}", p.label()), Entry::Panel(Some(p))));
        }
        if m.state.manage.panel.is_some() {
            out.push(cmd("Back to conversation", Entry::Panel(None)));
        }
        {
            use talaria_core::projects::Focus as F;
            out.push(cmd("Show recent sessions", Entry::Focus(F::Recent)));
            out.push(cmd("Show projects", Entry::Focus(F::Projects)));
            out.push(cmd("Show archived sessions", Entry::Focus(F::Archived)));
        }
        let entered = m.state.entered_project.as_ref().and_then(|id| {
            m.state
                .projects
                .iter()
                .flatten()
                .find(|p| &p.id == id && p.path.is_some() && !p.is_home)
        });
        let local = talaria_core::machines::split(&m.state.profile).1.is_none();
        if let (Some(p), true) = (entered, local) {
            let in_rex = m.terminals_in_rex();
            out.push(cmd(
                &format!("New terminal in {}", p.name),
                Entry::NewTerminal(Box::new(p.clone()), false, in_rex),
            ));
            out.push(cmd(
                &format!("New Claude Code terminal in {}", p.name),
                Entry::NewTerminal(Box::new(p.clone()), true, in_rex),
            ));
            if m.rex_installed() {
                let other = if in_rex { "Talaria" } else { "Rex" };
                out.push(cmd(
                    &format!("New {other} terminal in {}", p.name),
                    Entry::NewTerminal(Box::new(p.clone()), false, !in_rex),
                ));
                out.push(cmd(
                    &format!("New Claude Code terminal in {}, in {other}", p.name),
                    Entry::NewTerminal(Box::new(p.clone()), true, !in_rex),
                ));
            }
        }
        for h in &m.signins.config.helpers {
            out.push(Item {
                label: h.label.clone(),
                detail: "Sign-in helper".to_owned(),
                entry: Entry::Signin(h.id.clone()),
            });
        }
        out.push(cmd("Toggle sidebar", Entry::ToggleSidebar));
        out.push(cmd("Move sidebar to the other side", Entry::SwapSidebar));
        for p in m.state.projects.iter().flatten() {
            out.push(Item {
                label: p.name.clone(),
                detail: "Project".to_owned(),
                entry: Entry::Project(p.id.clone()),
            });
        }
        out.extend(profile_items);
        for r in m.state.sessions.iter() {
            let title = if r.title.is_empty() {
                "Untitled".to_owned()
            } else {
                r.title.clone()
            };
            let folder = r
                .cwd
                .as_deref()
                .and_then(|c| c.rsplit('/').find(|s| !s.is_empty()))
                .unwrap_or_default()
                .to_owned();
            out.push(Item {
                label: title,
                detail: folder,
                entry: Entry::Session(r.session_id.clone()),
            });
        }
        out
    }

    fn palette_matches(&self, cx: &Context<Self>) -> Vec<Item> {
        let items = self.palette_items(cx);
        let query = self.palette_box.read(cx).text().to_owned();
        talaria_core::palette::rank(&query, items.iter().map(|i| i.label.as_str()))
            .into_iter()
            .take(SHOWN)
            .map(|i| items[i].clone())
            .collect()
    }

    pub(super) fn palette_move(&mut self, by: i32, cx: &mut Context<Self>) {
        let n = self.palette_matches(cx).len();
        if n == 0 {
            return;
        }
        self.palette_sel = (self.palette_sel as i32 + by).rem_euclid(n as i32) as usize;
        cx.notify();
    }

    pub(super) fn palette_accept(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.palette_matches(cx).into_iter().nth(self.palette_sel) else {
            return;
        };
        self.run_entry(item.entry, cx);
    }

    fn run_entry(&mut self, entry: Entry, cx: &mut Context<Self>) {
        self.close_palette(cx);
        let model = self.model.clone();
        match entry {
            Entry::Session(id) => model.read(cx).dispatch(Action::Select(id)),
            Entry::Profile(name) => model.update(cx, |m, cx| m.switch_profile(&name, cx)),
            Entry::Panel(p) => model.read(cx).dispatch(Action::ShowPanel(p)),
            Entry::NewSession => {
                let m = model.read(cx);
                m.dispatch(Action::NewSession {
                    cwd: m.new_session_cwd(),
                })
            }
            Entry::NewInFolder => self.new_in_folder(cx),
            Entry::Find => self.focus_next = Some(Focus::Search),
            Entry::Export(fmt) => self.export(fmt, cx),
            Entry::Focus(f) => model.update(cx, |m, cx| m.set_view(cx, |v| v.focus = f)),
            Entry::Project(id) => model.update(cx, |m, cx| {
                m.set_view(cx, |v| {
                    v.focus = talaria_core::projects::Focus::Projects;
                    if v.sidebar == talaria_core::projects::SidebarPlace::Hidden {
                        v.toggle_sidebar();
                    }
                });
                m.dispatch(Action::EnterProject(Some(id)));
            }),
            Entry::ToggleSidebar => {
                model.update(cx, |m, cx| m.set_view(cx, |v| v.toggle_sidebar()))
            }
            Entry::SwapSidebar => model.update(cx, |m, cx| m.set_view(cx, |v| v.swap_side())),
            Entry::Signin(id) => model.read(cx).dispatch(Action::RunSignin(id)),
            Entry::NewTerminal(project, claude, rex) => {
                let reuse = self.rex_session_of(&project.id, cx);
                model
                    .read(cx)
                    .open_terminal(*project, claude, reuse, rex, None);
            }
        }
    }

    pub(super) fn palette_view(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let matches = self.palette_matches(cx);
        let sel = self.palette_sel.min(matches.len().saturating_sub(1));
        let empty = if self.palette == Some(PaletteMode::Profiles) {
            "No other profiles."
        } else {
            "Nothing matches."
        };
        div()
            .id("palette-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(gpui::rgba(0x0000_0055))
            .flex()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| this.close_palette(cx)))
            .child(
                div()
                    .id("palette")
                    .mt(px(80.))
                    .w(px(560.))
                    .max_h(px(480.))
                    .flex()
                    .flex_col()
                    .rounded_lg()
                    .border_1()
                    .border_color(THEME.border)
                    .bg(THEME.panel)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_b_1()
                            .border_color(THEME.border)
                            .child(self.palette_box.clone()),
                    )
                    .when(matches.is_empty(), |d| {
                        d.child(
                            div()
                                .px_3()
                                .py_2()
                                .text_sm()
                                .text_color(THEME.muted)
                                .child(empty),
                        )
                    })
                    .children(matches.into_iter().enumerate().map(|(i, item)| {
                        let entry = item.entry.clone();
                        div()
                            .id(SharedString::from(format!("pal-{i}")))
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_sm()
                            .when(i == sel, |d| d.bg(THEME.selection))
                            .hover(|d| d.bg(THEME.selection))
                            .child(
                                div()
                                    .flex_1()
                                    .when(i == sel, |d| d.font_weight(FontWeight::MEDIUM))
                                    .child(item.label),
                            )
                            .child(div().text_xs().text_color(THEME.muted).child(item.detail))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.run_entry(entry.clone(), cx)
                            }))
                    }))
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .border_t_1()
                            .border_color(THEME.border)
                            .text_xs()
                            .text_color(THEME.muted)
                            .child("↑↓ to move · Enter to open · Esc to close"),
                    ),
            )
            .into_any_element()
    }
}
