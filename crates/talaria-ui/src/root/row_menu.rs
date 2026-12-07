//! The ⋯ menus of sidebar rows (sessions and projects): a short list that opens under the row, in
//! sections, so adding an action later is one more item in a section, or one more section. Views
//! only dispatch actions.

use gpui::{div, prelude::*, px, App, ClickEvent, Context, SharedString, Window};
use talaria_core::app::SessionRow;

use super::{sidebar_view::CardMark, Root};
use crate::{theme::THEME, Action};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One action in a menu.
pub(super) struct Item {
    id: String,
    label: String,
    danger: bool,
    note: bool,
    /// A disclosure: `Some(open)` draws a chevron after the label.
    chevron: Option<bool>,
    /// Indented under the disclosure above it.
    sub: bool,
    on_click: OnClick,
}

impl Item {
    pub(super) fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            danger: false,
            note: false,
            chevron: None,
            sub: false,
            on_click: Box::new(on_click),
        }
    }

    /// A line of muted text in place of an action (a note, or "Looking…").
    pub(super) fn note(id: impl Into<String>, label: impl Into<String>) -> Self {
        let mut i = Self::new(id, label, |_, _, _| {});
        i.note = true;
        i
    }

    /// A row that shows or hides the items under it (a project tool's actions).
    pub(super) fn disclosure(mut self, open: bool) -> Self {
        self.chevron = Some(open);
        self
    }

    /// Indented, under a disclosure.
    pub(super) fn sub(mut self) -> Self {
        self.sub = true;
        self
    }

    /// Drawn in the error colour (Delete, Remove).
    pub(super) fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

/// A section: an optional heading over its items. Empty sections are left out.
pub(super) struct Section {
    pub heading: Option<String>,
    pub items: Vec<Item>,
    /// Drawn under the items (the project's appearance pickers).
    pub extra: Option<gpui::AnyElement>,
}

impl Section {
    pub(super) fn new(heading: Option<&str>, items: Vec<Item>) -> Self {
        Self {
            heading: heading.map(str::to_owned),
            items,
            extra: None,
        }
    }
}

/// The menu, under its row, indented to the row's text.
pub(super) fn panel(indent: f32, sections: Vec<Section>) -> gpui::Div {
    let sections: Vec<Section> = sections
        .into_iter()
        .filter(|s| !s.items.is_empty() || s.extra.is_some())
        .collect();
    let count = sections.len();
    div()
        .ml(px(8. + indent))
        .mr_2()
        .mb_1()
        .py_1()
        .rounded_md()
        .bg(THEME.panel)
        .border_1()
        .border_color(THEME.border)
        .flex()
        .flex_col()
        .children(sections.into_iter().enumerate().map(move |(n, s)| {
            div()
                .flex()
                .flex_col()
                .py_1()
                .when(n + 1 < count, |d| {
                    d.border_b_1().border_color(THEME.separator)
                })
                .when_some(s.heading, |d, h| {
                    d.child(
                        div()
                            .px_3()
                            .pb_1()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(h.to_uppercase()),
                    )
                })
                .children(s.items.into_iter().map(|i| {
                    let on_click = i.on_click;
                    let pad = if i.sub { px(24.) } else { px(12.) };
                    if i.note {
                        return div()
                            .id(SharedString::from(i.id))
                            .pl(pad)
                            .pr_3()
                            .py(px(3.))
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(i.label);
                    }
                    div()
                        .id(SharedString::from(i.id))
                        .cursor_pointer()
                        .pl(pad)
                        .pr_3()
                        .py(px(3.))
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_sm()
                        .text_color(if i.danger { THEME.error } else { THEME.text })
                        .hover(|d| d.bg(THEME.bg))
                        .child(i.label)
                        .when_some(i.chevron, |d, open| {
                            d.child(crate::icons::icon(
                                if open {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                },
                                12.,
                                THEME.muted,
                            ))
                        })
                        .on_click(move |ev, window, cx| {
                            cx.stop_propagation();
                            on_click(ev, window, cx)
                        })
                }))
                .children(s.extra.map(|e| div().px_3().py_1().child(e)))
        }))
}

impl Root {
    /// A session's menu: Rename, the card it is on (Dismiss, or Keep on card), then Pin, Archive and
    /// Delete for a listed session. Delete asks twice; the second click expires.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn session_menu(
        &self,
        id: &str,
        title: &str,
        indent: f32,
        row: Option<&SessionRow>,
        card: Option<CardMark>,
        place: Option<&talaria_core::row_order::Place>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        // A session can be listed twice (Recents and its project): the key tells the rows apart.
        let key = format!("{indent}-{id}");
        let id = id.to_owned();
        let name = if title.is_empty() {
            "Untitled".to_owned()
        } else {
            title.to_owned()
        };
        let close = |this: &mut Root| this.session_menu_open = None;
        let mut sections = Vec::new();
        // Rename comes first, in the row itself.
        let (rkey, rid, rtitle) = (key.clone(), id.clone(), title.to_owned());
        sections.push(Section::new(
            None,
            vec![Item::new(
                format!("sm-ren-{key}"),
                "Rename",
                cx.listener(move |this, _, window, cx| {
                    this.start_row_rename(
                        rkey.clone(),
                        super::RowName::Session {
                            id: rid.clone(),
                            title: rtitle.clone(),
                        },
                        &rtitle,
                        window,
                        cx,
                    );
                }),
            )],
        ));
        sections.extend(self.move_section(place, &format!("sm-{key}"), cx));
        if let Some(card) = card {
            let dismissed = card == CardMark::Dismissed;
            let (sid, name) = (id.clone(), name.clone());
            sections.push(Section::new(
                Some("Project card"),
                vec![Item::new(
                    format!("sm-card-{key}"),
                    if dismissed {
                        "Keep on card"
                    } else {
                        "Dismiss from card"
                    },
                    cx.listener(move |this, _, _, cx| {
                        close(this);
                        let ids = vec![sid.clone()];
                        if dismissed {
                            this.model.read(cx).dispatch(Action::KeepOnCard {
                                session_ids: ids,
                                artifact_ids: Vec::new(),
                            });
                        } else {
                            this.model.read(cx).dispatch(Action::DismissFromCard {
                                session_id: sid.clone(),
                            });
                            this.show_toast(
                                format!("Took “{name}” off the card"),
                                Some(Action::KeepOnCard {
                                    session_ids: ids,
                                    artifact_ids: Vec::new(),
                                }),
                                cx,
                            );
                        }
                        cx.notify();
                    }),
                )],
            ));
        }
        if let Some(row) = row {
            let pinned = row.pinned;
            let (s1, s2, s3) = (id.clone(), id.clone(), id.clone());
            let archived = name.clone();
            let confirming = self.confirm_delete.as_deref() == Some(id.as_str());
            sections.push(Section::new(
                None,
                vec![
                    Item::new(
                        format!("sm-pin-{key}"),
                        if pinned { "Unpin" } else { "Pin" },
                        cx.listener(move |this, _, _, cx| {
                            close(this);
                            this.model.read(cx).dispatch(Action::Pin {
                                session_id: s1.clone(),
                                pinned: !pinned,
                            });
                            cx.notify();
                        }),
                    ),
                    Item::new(
                        format!("sm-arch-{key}"),
                        "Archive",
                        cx.listener(move |this, _, _, cx| {
                            close(this);
                            this.model.read(cx).dispatch(Action::Archive {
                                session_id: s2.clone(),
                            });
                            this.show_toast(
                                format!("Archived “{archived}”"),
                                Some(Action::Unarchive {
                                    session_id: s2.clone(),
                                }),
                                cx,
                            );
                            cx.notify();
                        }),
                    ),
                ],
            ));
            let agent = talaria_core::buddy::session_key(&self.model.read(cx).state.profile, &id);
            sections.extend(self.character_section(&agent, cx));
            sections.push(Section::new(
                None,
                vec![Item::new(
                    format!("sm-del-{key}"),
                    if confirming {
                        "Click again to delete for good"
                    } else {
                        "Delete…"
                    },
                    cx.listener(move |this, _, _, cx| {
                        if this.confirm_delete.as_deref() == Some(s3.as_str()) {
                            this.confirm_delete = None;
                            close(this);
                            this.model.update(cx, |m, cx| {
                                let agent = talaria_core::buddy::session_key(&m.state.profile, &s3);
                                if m.buddy.config.assigned.contains_key(&agent) {
                                    m.assign_character(&agent, None, cx);
                                }
                                m.dispatch(Action::Delete {
                                    session_id: s3.clone(),
                                });
                            });
                        } else {
                            this.confirm_delete = Some(s3.clone());
                            // The second click is only good for a few seconds.
                            let expiring = s3.clone();
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_secs(4))
                                    .await;
                                let _ = this.update(cx, |t, cx| {
                                    if t.confirm_delete.as_deref() == Some(expiring.as_str()) {
                                        t.confirm_delete = None;
                                        cx.notify();
                                    }
                                });
                            })
                            .detach();
                        }
                        cx.notify();
                    }),
                )
                .danger()],
            ));
        }
        panel(indent, sections)
    }

    /// Move up / Move down for a row inside a project (only the ways it can go). None outside
    /// projects, and for a row alone in its lane.
    pub(super) fn move_section(
        &self,
        place: Option<&talaria_core::row_order::Place>,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Option<Section> {
        let place = place?;
        let items: Vec<Item> = [(true, "Move up"), (false, "Move down")]
            .into_iter()
            .filter(|(up, _)| place.can_move(*up))
            .map(|(up, label)| {
                let p = place.clone();
                Item::new(
                    format!("{id}-mv-{up}"),
                    label,
                    cx.listener(move |this, _, _, cx| {
                        let Some(order) = talaria_core::row_order::moved(&p.arranged, &p.key, up)
                        else {
                            return;
                        };
                        // The menu stays open under the row, so a row can be moved several places.
                        this.model.read(cx).dispatch(Action::SetRowOrder {
                            lane: p.lane.clone(),
                            order,
                        });
                        cx.notify();
                    }),
                )
            })
            .collect();
        (!items.is_empty()).then(|| Section::new(None, items))
    }

    pub(super) fn toggle_session_menu(&mut self, key: &str, cx: &mut Context<Self>) {
        self.session_menu_open = if self.session_menu_open.as_deref() == Some(key) {
            None
        } else {
            Some(key.to_owned())
        };
        self.confirm_delete = None;
        self.buddy_pick = None;
        cx.notify();
    }
}
