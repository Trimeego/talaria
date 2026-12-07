//! The app's colours: a dark and a light palette, one of them current. Views read `THEME.<colour>`
//! while they draw, so switching the palette (`set_light`) and redrawing changes every view. The
//! window follows macOS's appearance unless the user locked Light or Dark (`ViewPrefs.appearance`).

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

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
    /// The sidebar row on screen (the selected session, the shown terminal or artifact): a light
    /// tint of `focus`, with a `focus` bar on its left edge. Hover stays `panel`, so the two differ.
    pub selected_row: Rgba,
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
    selected_row: hexa(0x619eff, 0.20),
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
    selected_row: hexa(0x3a78e0, 0.14),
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

/// Charcoal: neutral greys, the status colours as in night blue.
pub const CHARCOAL_DARK: Theme = Theme {
    bg: hex(0x1e1f22),
    sidebar: hex(0x18191b),
    panel: hex(0x2a2c30),
    border: hex(0x3a3d42),
    separator: hexa(0x3a3d42, 0.45),
    text: hex(0xe6e7e9),
    muted: hex(0x9a9ea6),
    code_bg: hex(0x151618),
    user_bg: hex(0x313439),
    ..DARK
};

/// Charcoal in the light: warm-neutral greys.
pub const CHARCOAL_LIGHT: Theme = Theme {
    bg: hex(0xfafafa),
    sidebar: hex(0xf0f0f1),
    panel: hex(0xe7e7e9),
    border: hex(0xd4d4d8),
    separator: hexa(0xd4d4d8, 0.7),
    text: hex(0x1f2023),
    muted: hex(0x62656c),
    code_bg: hex(0xf3f3f4),
    user_bg: hex(0xe3e3e6),
    ..LIGHT
};

/// Midnight black: near black, a little lift for panels so they still read as panels.
pub const MIDNIGHT_DARK: Theme = Theme {
    bg: hex(0x0a0a0c),
    sidebar: hex(0x050506),
    panel: hex(0x16161a),
    border: hex(0x26262c),
    separator: hexa(0x26262c, 0.5),
    text: hex(0xececf1),
    muted: hex(0x8e8e99),
    code_bg: hex(0x000000),
    user_bg: hex(0x1d1d23),
    ..DARK
};

/// Midnight in the light: plain white and near-black text.
pub const MIDNIGHT_LIGHT: Theme = Theme {
    bg: hex(0xffffff),
    sidebar: hex(0xf6f6f7),
    panel: hex(0xeeeef0),
    border: hex(0xdadade),
    separator: hexa(0xdadade, 0.7),
    text: hex(0x0a0a0c),
    muted: hex(0x5f5f6b),
    code_bg: hex(0xf5f5f6),
    user_bg: hex(0xebebee),
    ..LIGHT
};

/// By tint (`projects::Tint::index`), then dark and light.
static PALETTES: [[&Theme; 2]; 3] = [
    [&DARK, &LIGHT],
    [&CHARCOAL_DARK, &CHARCOAL_LIGHT],
    [&MIDNIGHT_DARK, &MIDNIGHT_LIGHT],
];

static LIGHT_ON: AtomicBool = AtomicBool::new(false);
static TINT: AtomicU8 = AtomicU8::new(0);

/// The current palette. Deref gives its colours: `THEME.text`.
pub struct Current;

impl std::ops::Deref for Current {
    type Target = Theme;
    fn deref(&self) -> &Theme {
        let tint = (TINT.load(Ordering::Relaxed) as usize).min(PALETTES.len() - 1);
        PALETTES[tint][usize::from(LIGHT_ON.load(Ordering::Relaxed))]
    }
}

pub static THEME: Current = Current;

/// Makes the light (or dark) palette current; true when that changed something.
pub fn set_light(light: bool) -> bool {
    LIGHT_ON.swap(light, Ordering::Relaxed) != light
}

/// Makes a tint current (`projects::Tint::index`); true when that changed something.
pub fn set_tint(tint: u8) -> bool {
    TINT.swap(tint, Ordering::Relaxed) != tint
}

/// The current tint's index.
pub fn tint() -> u8 {
    TINT.load(Ordering::Relaxed)
}

/// A colour as 0xRRGGBB, for Talaria's terminals.
pub fn rgb_hex(c: Rgba) -> u32 {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (ch(c.r) << 16) | (ch(c.g) << 8) | ch(c.b)
}

/// Whether the light palette is current.
pub fn is_light() -> bool {
    LIGHT_ON.load(Ordering::Relaxed)
}

/// The current palette's text and background as 0xRRGGBB, for Talaria's terminals.
pub fn terminal_colors() -> (u32, u32) {
    (rgb_hex(THEME.text), rgb_hex(THEME.bg))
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
        // A tint changes both forms; back to the original, the original colours.
        assert!(set_tint(2));
        assert_eq!(rgb_hex(THEME.bg), 0x0a0a0c);
        assert!(set_light(true));
        assert_eq!(rgb_hex(THEME.bg), 0xffffff);
        assert!(set_tint(0) && set_light(false));
        assert_eq!(rgb_hex(THEME.bg), 0x0b1b3a);
    }
}
