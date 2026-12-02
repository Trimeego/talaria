//! The app's colours: a dark and a light palette, one of them current. Views read `THEME.<colour>`
//! while they draw, so switching the palette (`set_light`) and redrawing changes every view. The
//! window follows macOS's appearance unless the user locked Light or Dark (`ViewPrefs.appearance`).

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::Rgba;

/// Syntax colours for code blocks, as 0xRRGGBB.
pub struct Syntax {
    pub keyword: u32,
    pub string: u32,
    pub comment: u32,
    pub number: u32,
    pub function: u32,
    pub ty: u32,
    pub property: u32,
    pub operator: u32,
}

pub struct Theme {
    pub bg: Rgba,
    pub sidebar: Rgba,
    pub panel: Rgba,
    pub border: Rgba,
    /// The hairline between list rows: the border colour, barely there.
    pub separator: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    /// Reserved: this session or card needs the user. Nothing else uses it.
    pub accent: Rgba,
    pub code_bg: Rgba,
    pub user_bg: Rgba,
    pub error: Rgba,
    pub ok: Rgba,
    /// Something is happening and needs nothing from the user.
    pub working: Rgba,
    pub link: Rgba,
    pub focus: Rgba,
    pub selection: Rgba,
    pub syntax: Syntax,
}

const fn hex(v: u32) -> Rgba {
    hexa(v, 1.0)
}

const fn hexa(v: u32, a: f32) -> Rgba {
    Rgba {
        r: ((v >> 16) & 0xff) as f32 / 255.0,
        g: ((v >> 8) & 0xff) as f32 / 255.0,
        b: (v & 0xff) as f32 / 255.0,
        a,
    }
}

/// Night blue, the original palette.
pub const DARK: Theme = Theme {
    bg: hex(0x0b1b3a),
    sidebar: hex(0x091630),
    panel: hex(0x13274a),
    border: hex(0x213861),
    separator: hexa(0x213861, 0.45),
    text: hex(0xe8edf5),
    muted: hex(0x8f9eb8),
    accent: hex(0xff7a1a),
    code_bg: hex(0x071126),
    user_bg: hex(0x193058),
    error: hex(0xf25c5c),
    ok: hex(0x59c785),
    working: hex(0x5cc7ff),
    link: hex(0x8cb8ff),
    focus: hex(0x619eff),
    selection: hexa(0x619eff, 0.35),
    syntax: Syntax {
        keyword: 0xc4a7e7,
        string: 0x7fc8c0,
        comment: 0x6e7da0,
        number: 0xd6c27a,
        function: 0x9db7e8,
        ty: 0xe0a8c4,
        property: 0xb7c4e6,
        operator: 0x93a0bd,
    },
};

/// Paper white with the same blues, the accent and status colours darkened to read on white.
pub const LIGHT: Theme = Theme {
    bg: hex(0xfafbfd),
    sidebar: hex(0xf0f3f8),
    panel: hex(0xe6ecf5),
    border: hex(0xd0d9e7),
    separator: hexa(0xd0d9e7, 0.7),
    text: hex(0x172033),
    muted: hex(0x5b6880),
    accent: hex(0xc9570a),
    code_bg: hex(0xf1f4f9),
    user_bg: hex(0xdde6f6),
    error: hex(0xc23434),
    ok: hex(0x1d8049),
    working: hex(0x1769c2),
    link: hex(0x1d5bc2),
    focus: hex(0x3a78e0),
    selection: hexa(0x3a78e0, 0.25),
    syntax: Syntax {
        keyword: 0x8a3fb0,
        string: 0x1b7a70,
        comment: 0x7a869c,
        number: 0x966500,
        function: 0x2c5cb0,
        ty: 0xae2f68,
        property: 0x3c5285,
        operator: 0x5a6680,
    },
};

static LIGHT_ON: AtomicBool = AtomicBool::new(false);

/// The current palette. Deref gives its colours: `THEME.text`.
pub struct Current;

impl std::ops::Deref for Current {
    type Target = Theme;
    fn deref(&self) -> &Theme {
        if LIGHT_ON.load(Ordering::Relaxed) {
            &LIGHT
        } else {
            &DARK
        }
    }
}

pub static THEME: Current = Current;

/// Makes the light (or dark) palette current; true when that changed something.
pub fn set_light(light: bool) -> bool {
    LIGHT_ON.swap(light, Ordering::Relaxed) != light
}

/// Whether the light palette is current.
pub fn is_light() -> bool {
    LIGHT_ON.load(Ordering::Relaxed)
}

pub const MONO: &str = "Menlo";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_palette_is_the_original_and_switching_reports_a_change() {
        // The values the app shipped with, to the third decimal.
        let close = |a: f32, b: f32| (a - b).abs() < 0.003;
        assert!(close(DARK.bg.r, 0.043) && close(DARK.bg.g, 0.106) && close(DARK.bg.b, 0.227));
        assert!(close(DARK.accent.g, 0.478));
        assert!(set_light(true));
        assert!(!set_light(true));
        assert!(close(THEME.bg.r, LIGHT.bg.r));
        assert!(set_light(false));
        assert!(close(THEME.bg.r, DARK.bg.r));
    }
}
