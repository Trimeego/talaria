//! A terminal's default colours for the app's light or dark palette, applied alike in the host (so a
//! program asking for the background or the colour scheme gets the truth) and in the app (which draws).
//! Dark keeps libghostty's own 256-colour palette; light swaps the 16 basic colours for ones that read
//! on white (a "white" or "yellow" made for dark screens is near invisible there).

use libghostty_vt::{color::Rgb, Terminal};

/// Text and background, as 0xRRGGBB: the app's `THEME.text` and `THEME.bg` of each palette.
pub const DARK_FG: u32 = 0xe8edf5;
pub const DARK_BG: u32 = 0x0b1b3a;
pub const LIGHT_FG: u32 = 0x172033;
pub const LIGHT_BG: u32 = 0xfafbfd;

/// The 16 basic colours on a light background: black, red, green, yellow, blue, magenta, cyan,
/// white, then their bright forms.
pub const LIGHT_ANSI: [u32; 16] = [
    0x24292f, 0xcf222e, 0x116329, 0x7a4e00, 0x0969da, 0x8250df, 0x1b7c83, 0x6e7781, 0x57606a,
    0xa40e26, 0x1a7f37, 0x8a5a00, 0x0550ae, 0x6639ba, 0x0e6b74, 0x8c959f,
];

fn rgb(v: u32) -> Rgb {
    Rgb {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// Sets `term`'s default text, background and palette for the light or dark app palette.
pub fn apply(term: &mut Terminal<'_>, light: bool) {
    apply_with(term, light, None);
}

/// As `apply`, with the app's own text and background colours (0xRRGGBB) when it sent them: its
/// palette may be a tint other than the original.
pub fn apply_with(term: &mut Terminal<'_>, light: bool, colors: Option<(u32, u32)>) {
    let (fg, bg) = colors.unwrap_or(if light {
        (LIGHT_FG, LIGHT_BG)
    } else {
        (DARK_FG, DARK_BG)
    });
    let _ = term.set_default_fg_color(Some(rgb(fg)));
    let _ = term.set_default_bg_color(Some(rgb(bg)));
    if light {
        // Start from libghostty's palette (none set yet) and replace the basic 16.
        let _ = term.set_default_color_palette(None);
        if let Ok(mut p) = term.default_color_palette() {
            for (slot, v) in p.0.iter_mut().zip(LIGHT_ANSI) {
                *slot = rgb(v);
            }
            let _ = term.set_default_color_palette(Some(p));
        }
    } else {
        let _ = term.set_default_color_palette(None);
    }
}
