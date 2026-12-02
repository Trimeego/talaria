use gpui::{rgb, Rgba};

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
}

pub const THEME: Theme = Theme {
    bg: Rgba {
        r: 0.043,
        g: 0.106,
        b: 0.227,
        a: 1.0,
    },
    sidebar: Rgba {
        r: 0.035,
        g: 0.086,
        b: 0.188,
        a: 1.0,
    },
    panel: Rgba {
        r: 0.075,
        g: 0.153,
        b: 0.290,
        a: 1.0,
    },
    border: Rgba {
        r: 0.130,
        g: 0.220,
        b: 0.380,
        a: 1.0,
    },
    separator: Rgba {
        r: 0.130,
        g: 0.220,
        b: 0.380,
        a: 0.45,
    },
    text: Rgba {
        r: 0.910,
        g: 0.929,
        b: 0.961,
        a: 1.0,
    },
    muted: Rgba {
        r: 0.560,
        g: 0.620,
        b: 0.720,
        a: 1.0,
    },
    accent: Rgba {
        r: 1.0,
        g: 0.478,
        b: 0.102,
        a: 1.0,
    },
    code_bg: Rgba {
        r: 0.027,
        g: 0.067,
        b: 0.149,
        a: 1.0,
    },
    user_bg: Rgba {
        r: 0.098,
        g: 0.190,
        b: 0.345,
        a: 1.0,
    },
    error: Rgba {
        r: 0.95,
        g: 0.36,
        b: 0.36,
        a: 1.0,
    },
    ok: Rgba {
        r: 0.35,
        g: 0.78,
        b: 0.52,
        a: 1.0,
    },
    working: Rgba {
        r: 0.36,
        g: 0.78,
        b: 1.0,
        a: 1.0,
    },
    link: Rgba {
        r: 0.55,
        g: 0.72,
        b: 1.0,
        a: 1.0,
    },
    focus: Rgba {
        r: 0.38,
        g: 0.62,
        b: 1.0,
        a: 1.0,
    },
    selection: Rgba {
        r: 0.38,
        g: 0.62,
        b: 1.0,
        a: 0.35,
    },
};

#[allow(dead_code)]
pub fn hex(v: u32) -> Rgba {
    rgb(v)
}

pub const MONO: &str = "Menlo";
