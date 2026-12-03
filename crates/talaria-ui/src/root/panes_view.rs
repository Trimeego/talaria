//! One of Talaria's own terminals in its place (ADR 0011, 0012): a header with its name, folder, pane
//! controls and End, then its panes laid out as the model's [`PaneTree`] says. Dividers drag to
//! resize; a zoomed pane is drawn alone while the others stay attached; the panes without the
//! keyboard are dimmed a little when there are several.

use gpui::{div, prelude::*, px, AnyElement, Context, Entity, SharedString};
use talaria_core::panes::{Dir, Nav, Node, PaneTree, Path};

use super::{sidebar_view::tip, Root};
use crate::{
    icons::icon,
    terminal_view::TerminalView,
    theme::{MONO, THEME},
    Action,
};

/// What a divider carries while it is dragged: its terminal and its split.
#[derive(Clone)]
pub(super) struct PaneDivider {
    block: String,
    path: Path,
}

/// Nothing follows the pointer while a divider is dragged.
struct DragGhost;

impl gpui::Render for DragGhost {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// How far a divider moves for one ⌘⌃-arrow.
const RESIZE_STEP: f32 = 0.05;

impl Root {
    /// The layout to draw for terminal `block`: the model's, or (before the host has listed it) its
    /// first pane alone.
    fn tree_for(&self, block: &str, cx: &Context<Self>) -> Option<PaneTree> {
        let first = talaria_terminal::host_id(block)?;
        let tree = self.model.read(cx).pane_tree(block);
        Some(if tree.root.is_some() {
            tree
        } else {
            PaneTree::single(first)
        })
    }

    /// The view of pane `pane`, made on first use. None when libghostty could not make its objects.
    fn pane_view(&mut self, pane: &str, cx: &mut Context<Self>) -> Option<Entity<TerminalView>> {
        if let Some(v) = self.terminal_views.get(pane) {
            return Some(v.clone());
        }
        let tv = TerminalView::new(pane.to_owned(), cx)?;
        // No observer: a view's own notify redraws it, without re-rendering everything around it.
        let v = cx.new(|_| tv);
        self.terminal_views.insert(pane.to_owned(), v.clone());
        Some(v)
    }

    /// Drops the views of terminals not on screen: each one attached keeps reading its terminal's
    /// output and redrawing the window, and Talaria accumulated them as terminals were opened. The
    /// host keeps the screen and scrollback, and a view attaching again gets them back.
    pub(super) fn drop_hidden_pane_views(&mut self, cx: &Context<Self>) {
        let keep: Vec<String> = self
            .model
            .read(cx)
            .shown_terminal()
            .and_then(|b| self.tree_for(b, cx))
            .map(|t| t.panes().iter().map(|p| p.to_string()).collect())
            .unwrap_or_default();
        self.terminal_views.retain(|k, _| keep.contains(k));
    }

    /// The pane that has (or should get) the keyboard on screen: `(terminal, pane)`.
    pub(super) fn shown_pane(&self, cx: &Context<Self>) -> Option<(String, String)> {
        let block = self.model.read(cx).shown_terminal()?.to_owned();
        let pane = self.tree_for(&block, cx)?.active()?.to_owned();
        Some((block, pane))
    }

    /// Splits the shown terminal's active pane; the new pane opens at about half its size.
    pub(super) fn split_shown(&mut self, dir: Dir, cx: &mut Context<Self>) {
        let Some((block, pane)) = self.shown_pane(cx) else {
            return;
        };
        let grid = self
            .terminal_views
            .get(&pane)
            .and_then(|v| v.read(cx).grid())
            .unwrap_or(talaria_terminal::wire::Size {
                cols: 80,
                rows: 24,
                cell_w: 8,
                cell_h: 16,
            });
        let size = match dir {
            Dir::Right => talaria_terminal::wire::Size {
                cols: (grid.cols / 2).max(2),
                ..grid
            },
            Dir::Down => talaria_terminal::wire::Size {
                rows: (grid.rows / 2).max(1),
                ..grid
            },
        };
        self.model
            .update(cx, |m, _| m.split_terminal(&block, dir, size));
    }

    /// Changes the shown terminal's pane layout (zoom, focus, dividers) and saves it.
    pub(super) fn with_shown_panes(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut PaneTree),
    ) {
        let Some(block) = self.model.read(cx).shown_terminal().map(str::to_owned) else {
            return;
        };
        self.model
            .update(cx, |m, cx| m.update_panes(&block, true, f, cx));
    }

    pub(super) fn focus_pane(&mut self, nav: Nav, cx: &mut Context<Self>) {
        self.with_shown_panes(cx, |t| {
            if let Some(n) = t.neighbor(nav) {
                t.activate(&n);
            }
        });
    }

    pub(super) fn cycle_pane(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.with_shown_panes(cx, |t| {
            if let Some(n) = t.cycle(forward) {
                t.activate(&n);
            }
        });
    }

    pub(super) fn grow_pane(&mut self, nav: Nav, cx: &mut Context<Self>) {
        self.with_shown_panes(cx, |t| {
            t.resize(nav, RESIZE_STEP);
        });
    }

    /// A Talaria terminal in the main pane or the dock: its name and folder, pane controls, End, and
    /// its panes.
    pub(super) fn terminal_pane(
        &mut self,
        block: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let tree = self.tree_for(block, cx)?;
        let panes: Vec<String> = tree.panes().iter().map(|p| p.to_string()).collect();
        let multi = panes.len() > 1;
        let active = tree.active().unwrap_or_default().to_owned();
        let body = match tree
            .zoomed
            .as_deref()
            .filter(|z| panes.iter().any(|p| p == z))
        {
            Some(z) => self.pane_leaf(block, z, false, true, cx)?,
            None => {
                let root = tree.root.as_ref()?;
                self.pane_node(block, root, Vec::new(), &active, multi, cx)?
            }
        };
        let header = self.terminal_header(block, &tree, &panes, &active, cx);
        let b2 = block.to_owned();
        Some(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(header)
                .child(
                    div()
                        .id(SharedString::from(format!("panes-{block}")))
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .child(body)
                        // A divider let go anywhere over the panes saves where it ended up.
                        .on_drop(cx.listener(move |this, d: &PaneDivider, _, cx| {
                            if d.block == b2 {
                                this.model.read(cx).save_panes();
                            }
                        })),
                )
                .into_any_element(),
        )
    }

    fn terminal_header(
        &mut self,
        block: &str,
        tree: &PaneTree,
        panes: &[String],
        active: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let m = self.model.read(cx);
        let known = m.rex.get(block).cloned();
        let name = known
            .as_ref()
            .map(talaria_core::terminals::display_name)
            .unwrap_or_else(|| "Terminal".into());
        let folder = m
            .rex
            .terminals
            .list
            .iter()
            .find(|t| t.block_id == block)
            .and_then(|t| t.cwd.clone())
            .unwrap_or_default();
        let home = std::env::var("HOME").unwrap_or_default();
        let folder = match folder.strip_prefix(home.trim_end_matches('/')) {
            Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => {
                format!("~{rest}")
            }
            _ => folder,
        };
        let pane_error = m.rex.pane_error.clone();
        let n = panes.len();
        let zoomed = tree.zoomed.is_some() && n > 1;
        let where_ = zoomed.then(|| {
            let i = panes.iter().position(|p| p == active).map_or(1, |i| i + 1);
            format!("Pane {i} of {n}, zoomed")
        });
        let confirming = self.confirm_end.as_deref() == Some(block);
        let (b2, model) = (block.to_owned(), self.model.clone());
        let end = div()
            .id("term-end")
            .cursor_pointer()
            .px_2()
            .py(px(2.))
            .rounded_md()
            .text_xs()
            .text_color(if confirming { THEME.error } else { THEME.muted })
            .hover(|d| d.bg(THEME.panel))
            .child(match (confirming, n) {
                (true, n) if n > 1 => format!("Click again to end all {n} panes"),
                (true, _) => "Click again to end it".to_owned(),
                _ => "End".to_owned(),
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.confirm_end.as_deref() == Some(b2.as_str()) {
                    this.confirm_end = None;
                    model.read(cx).dispatch(Action::CloseTerminal(b2.clone()));
                } else {
                    this.confirm_end = Some(b2.clone());
                    // The confirmation expires.
                    let b3 = b2.clone();
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_secs(4))
                            .await;
                        let _ = this.update(cx, |t, cx| {
                            if t.confirm_end.as_deref() == Some(b3.as_str()) {
                                t.confirm_end = None;
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }
                cx.notify();
            }));
        let button = |id: &'static str, glyph: &'static str, label: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .size(px(22.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded_md()
                .hover(|d| d.bg(THEME.panel))
                .child(icon(glyph, 13., THEME.muted))
                .tooltip(tip(label))
        };
        div()
            .h(px(34.))
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(THEME.border)
            .child(div().text_sm().text_color(THEME.text).child(name))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(THEME.muted)
                    .font_family(MONO)
                    .child(folder),
            )
            .when_some(pane_error, |d, e| {
                d.child(
                    div()
                        .flex_shrink()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(THEME.error)
                        .child(e),
                )
            })
            .when_some(where_, |d, w| {
                d.child(div().flex_none().text_xs().text_color(THEME.muted).child(w))
            })
            .child(
                button("pane-split-right", "columns-2", "Split right (⌘D)")
                    .on_click(cx.listener(|this, _, _, cx| this.split_shown(Dir::Right, cx))),
            )
            .child(
                button("pane-split-down", "rows-2", "Split down (⌘⇧D)")
                    .on_click(cx.listener(|this, _, _, cx| this.split_shown(Dir::Down, cx))),
            )
            .when(n > 1, |d| {
                let (glyph, label) = if zoomed {
                    ("minimize-2", "Show every pane (⌘⇧↩)")
                } else {
                    ("maximize-2", "Zoom this pane (⌘⇧↩)")
                };
                d.child(button("pane-zoom", glyph, label).on_click(
                    cx.listener(|this, _, _, cx| this.with_shown_panes(cx, PaneTree::toggle_zoom)),
                ))
            })
            .child(end)
            .into_any_element()
    }

    fn pane_node(
        &mut self,
        block: &str,
        node: &Node,
        path: Path,
        active: &str,
        multi: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (dir, ratio, a, b) = match node {
            Node::Pane { id } => {
                return self.pane_leaf(block, id, multi, id == active, cx);
            }
            Node::Split { dir, ratio, a, b } => (*dir, *ratio, a, b),
        };
        let mut pa = path.clone();
        pa.push(false);
        let mut pb = path.clone();
        pb.push(true);
        let ea = self.pane_node(block, a, pa, active, multi, cx)?;
        let eb = self.pane_node(block, b, pb, active, multi, cx)?;
        let row = dir == Dir::Right;
        let divider = div()
            .id(SharedString::from(format!("divider-{block}-{path:?}")))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .map(|d| {
                if row {
                    d.w(px(5.))
                        .h_full()
                        .cursor(gpui::CursorStyle::ResizeLeftRight)
                        .child(div().w(px(1.)).h_full().bg(THEME.border))
                } else {
                    d.h(px(5.))
                        .w_full()
                        .cursor(gpui::CursorStyle::ResizeUpDown)
                        .child(div().h(px(1.)).w_full().bg(THEME.border))
                }
            })
            .on_drag(
                PaneDivider {
                    block: block.to_owned(),
                    path: path.clone(),
                },
                |_, _, _, cx| cx.new(|_| DragGhost),
            );
        let side = |e: AnyElement| div().min_w_0().min_h_0().flex().child(e);
        let (b2, p2) = (block.to_owned(), path);
        Some(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .when(!row, |d| d.flex_col())
                .child(side(ea).flex_shrink().flex_basis(gpui::relative(ratio)))
                .child(divider)
                .child(side(eb).flex_1())
                .on_drag_move(cx.listener(
                    move |this, ev: &gpui::DragMoveEvent<PaneDivider>, _, cx| {
                        let d = ev.drag(cx).clone();
                        if d.block != b2 || d.path != p2 {
                            return;
                        }
                        let (at, from, len) = if row {
                            (
                                ev.event.position.x,
                                ev.bounds.origin.x,
                                ev.bounds.size.width,
                            )
                        } else {
                            (
                                ev.event.position.y,
                                ev.bounds.origin.y,
                                ev.bounds.size.height,
                            )
                        };
                        let len = f32::from(len);
                        if len < 1. {
                            return;
                        }
                        let r = f32::from(at - from) / len;
                        let p = p2.clone();
                        this.model.update(cx, |m, cx| {
                            m.update_panes(&b2, false, |t| t.set_ratio(&p, r), cx)
                        });
                    },
                ))
                .into_any_element(),
        )
    }

    fn pane_leaf(
        &mut self,
        block: &str,
        pane: &str,
        multi: bool,
        active: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.pane_view(pane, cx)?;
        let (b2, p2) = (block.to_owned(), pane.to_owned());
        let (b3, p3, v3) = (block.to_owned(), pane.to_owned(), view.clone());
        let dragging = cx.has_active_drag();
        Some(
            div()
                .id(SharedString::from(format!("pane-{pane}")))
                .flex_1()
                .min_w_0()
                .min_h_0()
                .relative()
                .flex()
                .flex_col()
                .child(view)
                // Without the keyboard among several: dimmed a little, as Ghostty does.
                .when(multi && !active, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .bg(gpui::Rgba {
                                a: 0.35,
                                ..THEME.bg
                            }),
                    )
                })
                // Files from Finder: an overlay only while something is dragged, so it never covers
                // the terminal otherwise. An overlay rather than a border: a border would change the
                // size the terminal fits to, and resize it mid-drag.
                .when(dragging, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("pane-drop-{pane}")))
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .drag_over::<gpui::ExternalPaths>(|s, _, _, _| {
                                s.bg(gpui::Rgba {
                                    a: 0.06,
                                    ..THEME.text
                                })
                                .border_2()
                                .border_color(THEME.muted)
                            })
                            .on_drop(cx.listener(
                                move |this, paths: &gpui::ExternalPaths, window, cx| {
                                    this.drop_paths(&b3, &p3, &v3, paths, window, cx)
                                },
                            )),
                    )
                })
                .when(!active, |d| {
                    d.capture_any_mouse_down(cx.listener(move |this, _, _, cx| {
                        let p = p2.clone();
                        this.model.update(cx, |m, cx| {
                            m.update_panes(&b2, true, |t| t.activate(&p), cx)
                        });
                    }))
                })
                .into_any_element(),
        )
    }

    /// Files dropped on a pane: their escaped paths are pasted into its program, as Terminal.app
    /// does, and the pane becomes the active one with the keyboard. Option quotes each path instead.
    /// Paths are terminal input: never logged; a notice names only how many were left out.
    fn drop_paths(
        &mut self,
        block: &str,
        pane: &str,
        view: &Entity<TerminalView>,
        paths: &gpui::ExternalPaths,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        use talaria_terminal::drop::{drop_text, Quoting};
        let quoting = if window.modifiers().alt {
            Quoting::Single
        } else {
            Quoting::Backslash
        };
        let d = drop_text(paths.paths(), quoting);
        if !d.text.is_empty() {
            let p = pane.to_owned();
            self.model.update(cx, |m, cx| {
                m.update_panes(block, true, |t| t.activate(&p), cx)
            });
            // A demo window never takes focus (it would take the user's typing).
            if std::env::var_os("TALARIA_DEMO").is_none() {
                window.focus(&view.read(cx).focus);
            }
            view.update(cx, |v, cx| v.paste_text(&d.text, cx));
        }
        if d.skipped > 0 {
            let text = match d.skipped {
                1 => "1 file was not added: its name has control characters.".to_owned(),
                n => format!("{n} files were not added: their names have control characters."),
            };
            self.show_toast(text, None, cx);
        }
    }
}
