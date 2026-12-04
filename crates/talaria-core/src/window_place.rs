//! Where the window was when Talaria last ran: `window.json`, its own file, so moving a window never
//! touches the rest of the user's state.

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// The display's UUID, which stays the same when it is unplugged and comes back.
    pub display: String,
    /// The top left corner, from the display's own top left.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// The rest is then the size it goes back to.
    #[serde(default)]
    pub fullscreen: bool,
}

/// How much of the title bar must be on the display, so the window can be taken hold of.
const GRIP: f32 = 120.;

impl Place {
    /// Whether the window can go back there, on a display of this size.
    pub fn fits(&self, width: f32, height: f32) -> bool {
        // Written so that a NaN fails.
        self.w >= 300.
            && self.h >= 200.
            && self.w <= width
            && self.h <= height
            && self.x + self.w >= GRIP
            && self.x <= width - GRIP
            && self.y >= 0.
            && self.y <= height - 60.
    }

    /// None when there is no file or it makes no sense.
    pub fn load(path: &Path) -> Option<Place> {
        serde_json::from_slice(&fs::read(path).ok()?).ok()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            path,
            serde_json::to_vec(self).map_err(std::io::Error::other)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, w: f32, h: f32) -> Place {
        Place {
            display: "d".into(),
            x,
            y,
            w,
            h,
            fullscreen: false,
        }
    }

    #[test]
    fn goes_back_only_where_it_can_be_seen_and_moved() {
        let ok = |p: Place| p.fits(1440., 900.);
        assert!(ok(at(100., 80., 1100., 760.)));
        assert!(ok(at(0., 0., 1440., 900.)), "the whole display");
        assert!(ok(at(-900., 80., 1100., 760.)), "partly off the left");
        assert!(!ok(at(-1050., 80., 1100., 760.)), "nearly all off the left");
        assert!(!ok(at(1400., 80., 1100., 760.)), "off the right");
        assert!(!ok(at(100., 880., 1100., 760.)), "below the bottom");
        assert!(!ok(at(100., 80., 2200., 760.)), "from a larger resolution");
        assert!(!ok(at(f32::NAN, 80., 1100., 760.)));
        assert!(!ok(at(0., 0., 0., 0.)));
    }

    #[test]
    fn is_kept_in_its_file_and_a_bad_file_is_no_place() {
        let dir = std::env::temp_dir().join(format!("talaria-place-{}", std::process::id()));
        let path = dir.join("window.json");
        assert_eq!(Place::load(&path), None);
        let p = at(10., 20., 1000., 700.);
        p.save(&path).unwrap();
        assert_eq!(Place::load(&path), Some(p));
        fs::write(&path, "{").unwrap();
        assert_eq!(Place::load(&path), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
