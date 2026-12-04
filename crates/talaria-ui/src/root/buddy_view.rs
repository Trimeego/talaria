//! ESP Buddy (ADR 0017): its settings screen, with the table of expressions, and the Character section
//! of the sidebar's ⋯ menus. Without a registered buddy only the settings screen exists.

use gpui::{div, img, prelude::*, px, Context, FontWeight, SharedString};
use talaria_core::buddy::{HookState, Link, Look, Mood, Step, MAX_STEPS, STATES};

use super::{
    manage_view::{field, link, muted, row_box},
    row_menu::{Item, Section},
    Root,
};
use crate::{theme::THEME, Action, BuddyAction};

const GESTURES: [&str; 11] = [
    "nod",
    "shake",
    "bounce",
    "wink",
    "blink",
    "startle",
    "glance_left",
    "glance_right",
    "eyeroll",
    "sigh",
    "glitch",
];

/// The next time up or down, in steps that suit its size.
fn nudge(s: u32, up: bool) -> u32 {
    let by = match (s, up) {
        (0..=9, true) | (0..=10, false) => 1,
        (10..=59, true) | (11..=60, false) => 5,
        (60..=299, true) | (61..=300, false) => 15,
        _ => 60,
    };
    if up {
        s + by
    } else {
        s.saturating_sub(by).max(1)
    }
}

fn time(s: u32) -> String {
    match (s / 60, s % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m} min {s} s"),
    }
}

fn amount(percent: u8) -> String {
    format!("{:.2}", f32::from(percent) / 100.)
}

/// A row in a few words: "surprised 0.70, then curious 0.70 after 3 s".
fn summary(look: &Look) -> String {
    let mut s = if look.state.is_empty() {
        String::new()
    } else {
        format!("{} {}", look.state, amount(look.intensity))
    };
    for (n, t) in look.steps.iter().enumerate() {
        s.push_str(if n == 0 { ", then " } else { ", " });
        s.push_str(&format!(
            "{} {} after {}",
            t.state,
            amount(t.intensity),
            time(t.after_s)
        ));
    }
    if let Some(g) = &look.gesture {
        if !s.is_empty() {
            s.push_str(", ");
        }
        s.push_str(&g.replace('_', " "));
    }
    if look.hold_s > 0 {
        s.push_str(&format!(" (for {})", time(look.hold_s)));
    }
    s
}

impl Root {
    pub(super) fn buddy_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let b = self.model.read(cx).buddy.clone();
        let mut page = div().flex().flex_col().gap_3().child(muted(
            "An ESP Buddy is a small display that shows how your agents are doing. Give a session or a terminal \
             a character from its ⋯ menu in the sidebar, and the face follows its work.",
        ));
        page = match &b.config.url {
            None => page.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .bg(THEME.panel)
                    .child(field("Address", self.buddy_url.clone()))
                    .child(if b.busy {
                        muted("Looking for it…").into_any_element()
                    } else {
                        link("buddy-connect", "Connect", THEME.link)
                            .on_click(cx.listener(|this, _, _, cx| this.connect_buddy(cx)))
                            .into_any_element()
                    }),
            ),
            Some(url) => {
                let (status, color) = match b.link {
                    _ if b.config.paused => ("Paused", THEME.muted),
                    Link::Off => ("Ready", THEME.muted),
                    Link::Connected => ("Connected", THEME.ok),
                    Link::Unreachable => ("Not reachable now", THEME.muted),
                };
                let paused = b.config.paused;
                let removing = self.confirm_remove.as_deref() == Some("buddy");
                page.child(
                    row_box()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .flex_1()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(url.trim_start_matches("http://").to_owned()),
                                )
                                .when(!paused, |d| {
                                    d.child(link("buddy-test", "Test face", THEME.link).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.try_row(Mood::DoneLong, cx)
                                        }),
                                    ))
                                })
                                .child(
                                    link(
                                        "buddy-pause",
                                        if paused { "Resume" } else { "Pause" },
                                        THEME.link,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.model.update(cx, |m, cx| {
                                                m.set_buddy(cx, |c| c.paused = !paused)
                                            })
                                        },
                                    )),
                                )
                                .child(
                                    link(
                                        "buddy-remove",
                                        if removing {
                                            "Click again to remove"
                                        } else {
                                            "Remove"
                                        },
                                        if removing { THEME.error } else { THEME.muted },
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.confirm_then("buddy".into(), cx, |this, cx| {
                                                this.model.update(cx, |m, cx| {
                                                    m.set_buddy(cx, |c| c.url = None)
                                                })
                                            })
                                        },
                                    )),
                                ),
                        )
                        .child(div().text_xs().text_color(color).child(status)),
                )
            }
        };
        if let Some(n) = &b.note {
            page = page.child(div().text_sm().text_color(THEME.error).child(n.clone()));
        }
        // Still there to turn off once the buddy is removed.
        if b.registered() || b.hooks == HookState::Installed {
            let (text, action) = match b.hooks {
                HookState::Missing => ("Turn on", Some(true)),
                HookState::Installed => ("Turn off", Some(false)),
                HookState::NotOurs => ("", None),
            };
            page = page
                .child(
                    row_box()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Expressions from Claude Code"),
                                )
                                .when_some(action, |d, on| {
                                    d.child(link("buddy-hooks", text, THEME.link).on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.model.read(cx).dispatch(Action::Buddy(
                                                BuddyAction::Hooks(on),
                                            ))
                                        }),
                                    ))
                                }),
                        )
                        .child(muted(match b.hooks {
                            HookState::NotOurs => {
                                "~/.claude/skills/talaria-buddy holds files Talaria did not write, so it is left alone."
                            }
                            HookState::Installed => {
                                "On. Claude Code's next sessions say which kind of work they are doing: names of tools only."
                            }
                            HookState::Missing => {
                                "Claude Code can say which kind of work it is doing (reading, writing, running), with \
                                 hooks in ~/.claude/skills/talaria-buddy. Without them, a terminal shows working, \
                                 waiting or done."
                            }
                        })),
                );
        }
        if b.registered() {
            page = page.child(self.buddy_table(cx));
        }
        page.into_any_element()
    }

    pub(super) fn connect_buddy(&mut self, cx: &mut Context<Self>) {
        let t = self.buddy_url.read(cx).text().trim().to_owned();
        let t = if t.is_empty() {
            "espbuddy.local".to_owned()
        } else {
            t
        };
        self.model
            .read(cx)
            .dispatch(Action::Buddy(BuddyAction::Connect(t)));
    }

    fn try_row(&mut self, mood: Mood, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            let look = m.buddy.config.looks.get(mood);
            m.try_face(mood, &look, cx)
        })
    }

    fn edit_look(&mut self, mood: Mood, cx: &mut Context<Self>, f: impl FnOnce(&mut Look)) {
        self.model.update(cx, |m, cx| {
            let mut look = m.buddy.config.looks.get(mood);
            f(&mut look);
            // A change the device could not show (steps out of order) is not made.
            m.set_buddy(cx, |c| {
                c.looks.set(mood, look);
            })
        });
        cx.notify();
    }

    fn buddy_table(&self, cx: &mut Context<Self>) -> gpui::Div {
        let looks = self.model.read(cx).buddy.config.looks.clone();
        let any = Mood::ALL.iter().any(|m| looks.changed(*m));
        div()
            .mt_2()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Expressions"),
                    )
                    .when(any, |d| {
                        let sure = self.confirm_remove.as_deref() == Some("buddy-looks");
                        d.child(
                            link(
                                "buddy-reset-all",
                                if sure {
                                    "Click again to reset all"
                                } else {
                                    "Reset all"
                                },
                                if sure { THEME.error } else { THEME.muted },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_then("buddy-looks".into(), cx, |this, cx| {
                                    this.model.update(cx, |m, cx| {
                                        m.set_buddy(cx, |c| c.looks.reset(None))
                                    })
                                })
                            })),
                        )
                    }),
            )
            .children(Mood::ALL.into_iter().map(|mood| {
                let look = looks.get(mood);
                let open = self.buddy_edit.is_some_and(|(m, _)| m == mood);
                row_box()
                    .child(
                        div()
                            .id(SharedString::from(format!("buddy-row-{mood:?}")))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().w(px(220.)).flex_none().text_sm().child(mood.label()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_sm()
                                    .text_color(if looks.changed(mood) {
                                        THEME.text
                                    } else {
                                        THEME.muted
                                    })
                                    .child(summary(&look)),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.buddy_edit = (!open).then_some((mood, None));
                                cx.notify();
                            })),
                    )
                    .when(open, |d| {
                        d.child(self.look_editor(mood, look, looks.changed(mood), cx))
                    })
            }))
    }

    /// One row opened: its expression and each timed step, with − and + for the numbers.
    fn look_editor(
        &self,
        mood: Mood,
        look: Look,
        changed: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        type Change = fn(&mut Look, usize, bool);
        // `part`: 0 is the first expression, then the steps.
        let stepper = |id: &str, part: usize, text: String, f: Change, cx: &mut Context<Self>| {
            let button = |sign: &'static str, up: bool, cx: &mut Context<Self>| {
                link(format!("buddy-{id}-{part}-{up}"), sign, THEME.link)
                    .px_1()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_look(mood, cx, |l| f(l, part, up))
                    }))
            };
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(button("−", false, cx))
                .child(div().min_w(px(44.)).flex().justify_center().child(text))
                .child(button("+", true, cx))
        };
        let strength: Change = |l, part, up| {
            let i = match part {
                0 => &mut l.intensity,
                n => &mut l.steps[n - 1].intensity,
            };
            *i = if up {
                (*i + 5).min(100)
            } else {
                i.saturating_sub(5)
            };
        };
        let after: Change = |l, part, up| {
            let s = &mut l.steps[part - 1].after_s;
            *s = nudge(*s, up);
        };
        let hold: Change = |l, _, up| l.hold_s = nudge(l.hold_s, up);

        let mut parts = vec![(look.state.clone(), look.intensity, None)];
        parts.extend(
            look.steps
                .iter()
                .map(|s| (s.state.clone(), s.intensity, Some(s.after_s))),
        );
        let picking = self.buddy_edit.and_then(|(_, p)| p);
        let mut body = div().mt_2().flex().flex_col().gap_2().text_sm();
        for (part, (state, intensity, at)) in parts.into_iter().enumerate() {
            if state.is_empty() {
                continue; // a gesture only
            }
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(150.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .text_color(THEME.muted)
                            .map(|d| match at {
                                None => d.child("At first"),
                                Some(s) => {
                                    d.child("After")
                                        .child(stepper("at", part, time(s), after, cx))
                                }
                            }),
                    )
                    .child(
                        link(
                            format!("buddy-state-{part}"),
                            format!("{state} ▾"),
                            THEME.text,
                        )
                        .w(px(110.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let open = picking == Some(part);
                            this.buddy_edit = Some((mood, (!open).then_some(part)));
                            cx.notify();
                        })),
                    )
                    .child(stepper("by", part, amount(intensity), strength, cx))
                    .when(part > 0, |d| {
                        d.child(
                            link(format!("buddy-drop-{part}"), "Remove", THEME.muted).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.buddy_edit = Some((mood, None));
                                    this.edit_look(mood, cx, |l| drop(l.steps.remove(part - 1)))
                                }),
                            ),
                        )
                    }),
            );
            if picking == Some(part) {
                body = body.child(div().flex().flex_wrap().gap_1().children(STATES.map(|s| {
                    link(
                        format!("buddy-pick-{s}"),
                        s,
                        if s == state { THEME.text } else { THEME.link },
                    )
                    .px_1()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.buddy_edit = Some((mood, None));
                        this.edit_look(mood, cx, |l| match part {
                            0 => l.state = s.into(),
                            n => l.steps[n - 1].state = s.into(),
                        })
                    }))
                })));
            }
        }
        let gesture = look.gesture.clone();
        body.child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .when(look.hold_s > 0, |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .text_color(THEME.muted)
                            .child("For")
                            .child(stepper("hold", 0, time(look.hold_s), hold, cx)),
                    )
                })
                .child(
                    link(
                        "buddy-gesture",
                        format!(
                            "Gesture: {}",
                            gesture.as_deref().unwrap_or("none").replace('_', " ")
                        ),
                        THEME.text,
                    )
                    // Each click takes the next one.
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let at = gesture
                            .as_deref()
                            .and_then(|g| GESTURES.iter().position(|x| *x == g));
                        let next = at.map_or(Some(0), |n| Some(n + 1));
                        let next = next.and_then(|n| GESTURES.get(n)).map(|g| (*g).to_owned());
                        this.edit_look(mood, cx, |l| l.gesture = next)
                    })),
                )
                .when(
                    look.steps.len() < MAX_STEPS && !look.state.is_empty(),
                    |d| {
                        d.child(
                            link("buddy-add", "Add a step", THEME.link).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.edit_look(mood, cx, |l| {
                                        let last = l.steps.last().cloned().unwrap_or(Step {
                                            after_s: 0,
                                            state: l.state.clone(),
                                            intensity: l.intensity,
                                        });
                                        l.steps.push(Step {
                                            after_s: last.after_s + 30,
                                            intensity: (last.intensity + 10).min(100),
                                            ..last
                                        })
                                    })
                                },
                            )),
                        )
                    },
                )
                .child(div().flex_1())
                .child(
                    link("buddy-try", "Try", THEME.link)
                        .on_click(cx.listener(move |this, _, _, cx| this.try_row(mood, cx))),
                )
                .when(changed, |d| {
                    d.child(
                        link("buddy-reset", "Reset", THEME.muted).on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.buddy_edit = Some((mood, None));
                                this.model.update(cx, |m, cx| {
                                    m.set_buddy(cx, |c| c.looks.reset(Some(mood)))
                                });
                            },
                        )),
                    )
                }),
        )
    }

    /// The Character section of an agent's ⋯ menu. None without a buddy: the menu is as it was.
    pub(super) fn character_section(&self, key: &str, cx: &mut Context<Self>) -> Option<Section> {
        let b = &self.model.read(cx).buddy;
        if !b.registered() {
            return None;
        }
        let now = b.config.assigned.get(key).cloned();
        let name = |id: &str| {
            let c = b.config.characters.iter().find(|c| c.id == id);
            c.map_or_else(|| id.to_owned(), |c| c.name.clone())
        };
        let open = self.buddy_pick.as_deref() == Some(key);
        let label = match &now {
            Some(id) => format!("Character: {}…", name(id)),
            None => "Character…".to_owned(),
        };
        let choices: Vec<(Option<String>, String, Option<std::path::PathBuf>)> = now
            .iter()
            .map(|_| (None, "None".to_owned(), None))
            .chain(b.config.characters.iter().map(|c| {
                (
                    Some(c.id.clone()),
                    c.name.clone(),
                    b.pictures.get(&c.id).cloned(),
                )
            }))
            .collect();
        let k = key.to_owned();
        let mut section = Section::new(
            None,
            vec![Item::new(
                format!("buddy-menu-{key}"),
                label,
                cx.listener(move |this, _, _, cx| {
                    this.buddy_pick = (!open).then(|| k.clone());
                    if !open {
                        this.model
                            .read(cx)
                            .dispatch(Action::Buddy(BuddyAction::Refresh));
                    }
                    cx.notify();
                }),
            )],
        );
        if open {
            let grid = div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(choices.into_iter().map(|(id, name, picture)| {
                    let (k, chosen) = (key.to_owned(), id.is_some() && id == now);
                    div()
                        .id(SharedString::from(format!(
                            "buddy-char-{key}-{}",
                            id.as_deref().unwrap_or("")
                        )))
                        .w(px(64.))
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .when(chosen, |d| d.bg(THEME.bg))
                        .hover(|d| d.bg(THEME.bg))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .map(|d| match picture {
                            Some(p) => d.child(img(p).size(px(48.)).rounded_md()),
                            None => d.child(
                                div()
                                    .size(px(48.))
                                    .rounded_md()
                                    .border_1()
                                    .border_color(THEME.border),
                            ),
                        })
                        .child(div().w_full().text_xs().truncate().child(name))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.buddy_pick = None;
                            this.session_menu_open = None;
                            this.model
                                .update(cx, |m, cx| m.assign_character(&k, id.as_deref(), cx));
                            cx.notify();
                        }))
                }));
            section.extra = Some(grid.into_any_element());
        }
        Some(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_go_up_and_back_down_the_same_way() {
        let mut up = vec![1];
        while *up.last().unwrap() < 600 {
            up.push(nudge(*up.last().unwrap(), true));
        }
        for w in up.windows(2) {
            assert_eq!(nudge(w[1], false), w[0]);
        }
        assert_eq!(nudge(1, false), 1);
    }

    #[test]
    fn a_row_reads_in_words() {
        assert_eq!(
            summary(&Mood::Question.default_look()),
            "confused 0.60, then confused 0.75 after 30 s, angry 0.35 after 2 min"
        );
        assert_eq!(summary(&Mood::Stumble.default_look()), "shake");
        assert_eq!(
            summary(&Mood::Doubt.default_look()),
            "skeptical 0.60 (for 4 s)"
        );
    }
}
