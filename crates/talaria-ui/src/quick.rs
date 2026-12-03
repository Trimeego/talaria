//! The quick-entry panel: a global hotkey opens it over whatever is in front; Enter starts a new
//! session with what was typed, Esc closes it.

use std::cell::RefCell;

use gpui::{
    div, prelude::*, px, App, Bounds, Context, Entity, Subscription, Window, WindowBounds,
    WindowHandle, WindowKind, WindowOptions,
};

use crate::{
    composer::{Composer, ComposerEvent},
    theme::THEME,
    Action, Model,
};

pub struct QuickEntry {
    composer: Entity<Composer>,
    _sub: Subscription,
}

thread_local! {
    static OPEN: RefCell<Option<WindowHandle<QuickEntry>>> = const { RefCell::new(None) };
}

/// Opens the panel, or brings it back if it is already open.
pub fn open_quick_entry(cx: &mut App, model: Entity<Model>) {
    if let Some(h) = OPEN.with(|o| *o.borrow()) {
        if h.update(cx, |q, window, cx| {
            window.activate_window();
            q.composer.read(cx).focus(window);
        })
        .is_ok()
        {
            cx.activate(true);
            return;
        }
    }
    let size = gpui::size(px(560.), px(120.));
    let mut bounds = Bounds::centered(None, size, cx);
    // Upper third of the screen, where Spotlight-style panels sit.
    bounds.origin.y = px(180.);
    let handle = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::PopUp,
            focus: true,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        },
        |window, cx| {
            cx.new(|cx| {
                let composer = cx.new(|cx| {
                    Composer::new(cx, "Ask Hermes. Enter starts a new session; Esc closes.")
                });
                let sub = cx.subscribe_in(
                    &composer,
                    window,
                    move |_, _, ev: &ComposerEvent, window, cx| match ev {
                        ComposerEvent::Submit(text) => {
                            let m = model.read(cx);
                            m.dispatch(Action::QuickEntry {
                                text: text.clone(),
                                cwd: m.new_session_cwd(),
                            });
                            window.remove_window();
                        }
                        ComposerEvent::Interrupt => window.remove_window(),
                        _ => {}
                    },
                );
                composer.read(cx).focus(window);
                QuickEntry {
                    composer,
                    _sub: sub,
                }
            })
        },
    );
    if let Ok(h) = handle {
        OPEN.with(|o| *o.borrow_mut() = Some(h));
        cx.activate(true);
    }
}

impl Render for QuickEntry {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .bg(THEME.panel)
            .text_color(THEME.text)
            .child(div().text_xs().text_color(THEME.muted).child("New session"))
            .child(self.composer.clone())
    }
}
