//! Settings → Voice (ADR 0023), and the strip along the window's bottom while a conversation is on.
//! What was said shows here and nowhere else.

use gpui::{div, prelude::*, px, Context, FontWeight, MouseButton, SharedString};
use talaria_core::voice::{
    settings::{Details, Model, Phase, Tier, View},
    words::Said,
};

use super::{
    manage_view::{link, muted},
    settings_view::{choice, choices, group},
    Root,
};
use crate::{theme::THEME, Action, VoiceAction};

/// The talk keys, as the text names them (`macos::talk_key`).
pub const TALK_KEYS: &str = "⌃⇧Space";

fn tier(t: Tier) -> &'static str {
    match t {
        Tier::Basic => "Basic",
        Tier::Enhanced => "Enhanced",
        Tier::Premium => "Premium",
        Tier::Personal => "Your own voice",
    }
}

/// What a practice try would do in a conversation.
fn meaning(s: Said) -> &'static str {
    match s {
        Said::Allow => "Allows what was just asked.",
        Said::Deny => "Refuses what was just asked.",
        Said::Send => "Sends the message read back to you.",
        Said::Stop => "Stops the agent.",
        Said::Wait => "Waits.",
        Said::Status => "Tells you what is going on.",
        Said::More => "Goes on with what you interrupted.",
        Said::Repeat => "Says it again.",
        Said::Quiet => "Keeps quiet until you ask.",
        Said::Backchannel => "Does nothing: a plain yes never allows anything.",
        Said::Nothing | Said::NotYou => "Does nothing.",
        Said::Other => "A message: it is read back before it is sent.",
    }
}

impl Root {
    fn voice_act(
        &self,
        a: VoiceAction,
    ) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        let model = self.model.clone();
        move |_, _, cx| model.read(cx).dispatch(Action::Voice(a.clone()))
    }

    /// A button that works while it is held.
    fn hold_button(
        &self,
        id: &'static str,
        label: &'static str,
        on: bool,
        act: fn(bool) -> VoiceAction,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let up = move |this: &mut Self, cx: &mut Context<Self>| {
            if std::mem::take(&mut this.voice_held) {
                this.model.read(cx).dispatch(Action::Voice(act(false)));
            }
        };
        div()
            .id(id)
            .flex_none()
            .cursor_pointer()
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(if on { THEME.ok } else { THEME.link })
            .text_sm()
            .text_color(if on { THEME.ok } else { THEME.link })
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.voice_held = true;
                    this.model.read(cx).dispatch(Action::Voice(act(true)));
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| up(this, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| up(this, cx)),
            )
    }

    pub(super) fn voice_view(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let v = self.model.read(cx).voice.clone();
        let on = v.config.enabled;
        let mut switch = group("Talk with your agents")
            .child(muted(format!(
                "Hold {TALK_KEYS} in any app, wait for the two notes and speak. Talaria answers aloud, tells you \
                 when an agent finishes or needs you, and passes on what you say. Speech is turned into text on \
                 this Mac: the sound is never saved and never leaves it."
            )))
            .child(
                choices()
                    .child(choice("voice-off".into(), "Off", !on).on_click(self.voice_act(VoiceAction::Enable(false))))
                    .child(choice("voice-on".into(), "On", on).on_click(self.voice_act(VoiceAction::Enable(true)))),
            );
        let wrong = v.broken.clone().or_else(|| {
            v.shortcut_taken.then(|| {
                format!("Another app uses {TALK_KEYS}, so it cannot start a conversation.")
            })
        });
        switch = switch.children(wrong.map(|w| div().text_sm().text_color(THEME.error).child(w)));
        match v.model {
            _ if !on => {}
            Model::Fetching => {
                switch = switch.child(muted(
                    "Getting Apple's speech recognition for your language…",
                ))
            }
            Model::Failed => {
                switch = switch.child(
                    div().text_sm().text_color(THEME.error).child(
                        "Apple's speech recognition could not be downloaded. Check the connection, then turn \
                         voice off and on.",
                    ),
                )
            }
            Model::Unsupported => {
                switch = switch.child(
                    div()
                        .text_sm()
                        .text_color(THEME.error)
                        .child("This Mac has no on-device speech recognition for your language."),
                )
            }
            Model::Unknown | Model::Ready => {}
        }
        let mut page = div().flex().flex_col().gap_3().child(switch);
        if !on || v.broken.is_some() {
            return page.into_any_element();
        }
        page = page.child(self.voice_list(&v));
        let mut aloud = choices();
        for d in Details::ALL {
            aloud = aloud.child(
                choice(
                    format!("voice-aloud-{d:?}"),
                    d.label(),
                    v.config.details == d,
                )
                .on_click(self.voice_act(VoiceAction::Details(d))),
            );
        }
        page = page.child(
            group("Read details aloud")
                .child(muted(
                    "Replies, questions and commands. Otherwise Talaria names only the session and what it needs. \
                     Commands can be allowed by voice only when they are read aloud.",
                ))
                .child(aloud)
                .when(v.config.details == Details::Headphones, |d| {
                    d.child(muted(match v.private {
                        true => "Headphones are in use now.",
                        false => {
                            "No headphones are in use now, as far as macOS says. With headphones in a dock or \
                             a USB adapter, choose Always."
                        }
                    }))
                }),
        );
        page.child(self.voice_practice(&v, cx)).into_any_element()
    }

    fn voice_list(&self, v: &View) -> gpui::Div {
        let mut list = group("Voice");
        if v.voice_missing() {
            list =
                list.child(div().text_sm().text_color(THEME.error).child(
                    "The voice you chose is no longer on this Mac; the best one left speaks.",
                ));
        }
        let speaks = v.voice().map(|x| x.id.clone());
        // With good voices here, the basic ones only make the list long.
        let shown = v
            .voices
            .iter()
            .filter(|x| v.only_basic() || x.tier > Tier::Basic || speaks.as_deref() == Some(&x.id));
        for x in shown {
            let mine = speaks.as_deref() == Some(x.id.as_str());
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .id(SharedString::from(format!("voice-{}", x.id)))
                            .cursor_pointer()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .child(div().w(px(14.)).flex_none().when(mine, |d| {
                                d.child(crate::icons::icon("check", 12., THEME.ok))
                            }))
                            .child(
                                div()
                                    .text_sm()
                                    .when(mine, |d| d.font_weight(FontWeight::MEDIUM))
                                    .child(x.short().to_owned()),
                            )
                            .child(muted(format!("{} · {}", tier(x.tier), x.language)))
                            .on_click(self.voice_act(VoiceAction::Use(Some(x.id.clone())))),
                    )
                    .child(
                        link(format!("voice-hear-{}", x.id), "Hear it", THEME.link)
                            .on_click(self.voice_act(VoiceAction::Hear(x.id.clone()))),
                    ),
            );
        }
        if v.config.voice.is_some() {
            list = list.child(
                link(
                    "voice-best",
                    "Always use the best one installed",
                    THEME.link,
                )
                .on_click(self.voice_act(VoiceAction::Use(None))),
            );
        }
        list.child(muted(match v.only_basic() {
            true => {
                "This Mac has only basic voices, which sound like a machine. Download a better one, free from Apple: \
                 System Settings → Accessibility → Read & Speak, ⓘ beside System voice, then one marked Premium \
                 or Enhanced. It shows up here by itself."
            }
            false => {
                "More voices: System Settings → Accessibility → Read & Speak, ⓘ beside System voice. They show up \
                 here by themselves."
            }
        }))
    }

    fn voice_practice(&self, v: &View, cx: &mut Context<Self>) -> gpui::Div {
        let live = v.practice.is_some();
        let label = match (live, v.phase) {
            (true, Phase::Listening) => "Listening…",
            (true, Phase::Preparing) => "Getting ready…",
            _ => "Hold and speak",
        };
        let mut g = group("Practice")
            .child(muted(
                "Try \"run it\", \"no\", \"send it\", \"stop\", \"what's happening\" or any message. Nothing is \
                 done with it here.",
            ))
            .child(div().flex().child(self.hold_button(
                "voice-practice",
                label,
                live && v.phase == Phase::Listening,
                VoiceAction::Practice,
                cx,
            )));
        if let Some(Some(p)) = &v.practice {
            g = g
                .child(div().text_sm().child(format!("“{}”", p.text.trim())))
                .child(muted(match (p.said, p.sure) {
                    (Said::Allow, false) => {
                        "Understood, but not clearly enough to allow anything. Try a little louder or closer."
                    }
                    (s, _) => meaning(s),
                }));
        }
        g.when(v.phase == Phase::Off || live, |g| {
            g.children(v.note.clone().map(muted))
        })
    }

    /// The conversation, while one is on (or what ended it).
    pub(super) fn voice_strip(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let m = self.model.read(cx);
        let v = &m.voice;
        // Over, for a reason the user has not seen: Settings → Voice shows it in its place.
        let over = v.phase == Phase::Off;
        let told = m.state.manage.panel == Some(talaria_core::manage::Panel::Voice);
        if v.practice.is_some() || (over && (v.note.is_none() || told)) {
            return None;
        }
        let v = v.clone();
        let (state, color) = match v.phase {
            Phase::Listening => ("Listening", THEME.ok),
            Phase::Preparing => ("Getting ready", THEME.muted),
            Phase::Understanding => ("Understanding", THEME.muted),
            Phase::Speaking => ("Speaking", THEME.link),
            Phase::Quiet | Phase::Off => ("Voice", THEME.muted),
        };
        let words = match (&v.draft, &v.note) {
            (Some((to, text)), _) => Some(format!("To {to}: {text}")),
            (None, Some(n)) => Some(n.clone()),
            (None, None) => v.line.clone(),
        };
        let label = match v.phase {
            Phase::Listening => "Listening…",
            _ => "Hold to talk",
        };
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .py_2()
                .border_t_1()
                .border_color(THEME.border)
                .bg(THEME.panel)
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_sm()
                        .text_color(color)
                        .child(crate::icons::icon("mic", 13., color))
                        .child(state),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        // What went wrong is read whole; a spoken line is heard anyway.
                        .when(!over, |d| d.truncate())
                        .children(words),
                )
                .when(v.draft.is_some() && !over, |d| {
                    d.child(
                        link("voice-send", "Send", THEME.link)
                            .on_click(self.voice_act(VoiceAction::Send(true))),
                    )
                    .child(
                        link("voice-drop", "Don't send", THEME.muted)
                            .on_click(self.voice_act(VoiceAction::Send(false))),
                    )
                })
                .child(self.hold_button(
                    "voice-hold",
                    label,
                    v.phase == Phase::Listening,
                    VoiceAction::Hold,
                    cx,
                ))
                .child(
                    link(
                        "voice-end",
                        if over { "Dismiss" } else { "End" },
                        THEME.muted,
                    )
                    .on_click(self.voice_act(VoiceAction::End)),
                )
                .into_any_element(),
        )
    }
}
