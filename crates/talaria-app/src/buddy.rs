//! The ESP Buddy's settings file, pictures and hooks (ADR 0017). A failure shows on its settings screen
//! only.

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use talaria_buddy::Client;
use talaria_core::buddy::{hooks, valid_url, Config, View};
use talaria_ui::BuddyAction;
use tokio::sync::mpsc::UnboundedSender;

use crate::backend::{state_dir, UiUpdate};

type Ui = UnboundedSender<UiUpdate>;

fn config_path() -> PathBuf {
    state_dir().join("buddy.json")
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The program Claude Code's hooks run, beside this one.
fn hook_program() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name("talaria-hook"))
}

fn update(ui: &Ui, f: impl FnOnce(&mut View) + Send + 'static) {
    let _ = ui.send(UiUpdate::Buddy(Box::new(f)));
}

pub fn start(ui: &Ui) {
    let text = std::fs::read_to_string(config_path()).unwrap_or_default();
    let config = Config::parse(&text);
    let url = config.url.clone();
    let state = home().map(|h| {
        if let Some(p) = hook_program() {
            hooks::keep_current(&h, &p);
        }
        hooks::state(&h)
    });
    update(ui, move |b| {
        b.config = Arc::new(config);
        b.hooks = state.unwrap_or_default();
    });
    if let Some(url) = url {
        tokio::spawn(refresh(url, ui.clone()));
    }
}

pub fn handle(action: BuddyAction, ui: &Ui) {
    match action {
        BuddyAction::Save(c) => {
            let path = config_path();
            let tmp = path.with_extension("tmp");
            let saved = std::fs::write(&tmp, c.to_json()).and_then(|()| std::fs::rename(tmp, path));
            if let Err(e) = saved {
                tracing::warn!("could not save the buddy's settings: {e}");
            }
        }
        BuddyAction::Connect(typed) => {
            let Some(url) = valid_url(&typed) else {
                update(ui, |b| {
                    b.note = Some("That is not an address like http://espbuddy.local.".into())
                });
                return;
            };
            update(ui, |b| (b.busy, b.note) = (true, None));
            let ui = ui.clone();
            tokio::spawn(async move {
                let found = Client::new(&url).characters().await;
                let ok = found.is_ok();
                let u = url.clone();
                update(&ui, move |b| {
                    b.busy = false;
                    match found {
                        Ok(list) => {
                            let c = Arc::make_mut(&mut b.config);
                            (c.url, c.paused, c.characters) = (Some(u), false, list);
                        }
                        Err(e) => b.note = Some(e.to_string()),
                    }
                });
                if ok {
                    refresh(url, ui).await;
                }
            });
        }
        BuddyAction::Refresh => {
            let ui2 = ui.clone();
            update(ui, move |b| {
                if let Some(url) = b.config.url.clone() {
                    tokio::spawn(refresh(url, ui2));
                }
            });
        }
        BuddyAction::Hooks(on) => {
            let (Some(home), Some(program)) = (home(), hook_program()) else {
                return;
            };
            let r = if on && !program.exists() {
                Err(std::io::ErrorKind::NotFound.into())
            } else if on {
                hooks::install(&home, &program)
            } else {
                hooks::remove(&home)
            };
            let state = hooks::state(&home);
            update(ui, move |b| {
                b.hooks = state;
                b.note = r
                    .err()
                    .map(|e| format!("Could not change Claude Code's hooks: {e}"));
            });
        }
    }
}

/// Reads the characters again and fetches the pictures not saved yet, one at a time: the device draws
/// each when asked. Gives up quietly at the first failure.
async fn refresh(url: String, ui: Ui) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    pictures(&url, &ui).await;
    BUSY.store(false, Ordering::SeqCst);
}

/// The largest picture Talaria will look at, and the largest side, before making an icon from it.
const MAX_PICTURE: usize = 1024 * 1024;
const MAX_SIDE: u32 = 2048;

/// A small square icon from a character's picture, or None for anything odd. The picture comes from a
/// device on the network, so it is checked before decoding (size, PNG header, dimensions), decoded with
/// limits, and a panic in the decoder is caught: a bad picture only means no icon (ADR 0017 amendment).
pub fn face_icon(png: &[u8]) -> Option<Vec<u8>> {
    if png.len() > MAX_PICTURE
        || png.len() < 24
        || !png.starts_with(b"\x89PNG\r\n\x1a\n")
        || &png[12..16] != b"IHDR"
    {
        return None;
    }
    let side = |i: usize| u32::from_be_bytes([png[i], png[i + 1], png[i + 2], png[i + 3]]);
    let (w, h) = (side(16), side(20));
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    std::panic::catch_unwind(|| {
        use image::ImageDecoder;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_SIDE);
        limits.max_image_height = Some(MAX_SIDE);
        limits.max_alloc = Some(64 * 1024 * 1024);
        let mut decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(png)).ok()?;
        decoder.set_limits(limits).ok()?;
        let img = image::DynamicImage::from_decoder(decoder).ok()?;
        let small = img.thumbnail(
            talaria_core::buddy::FACE_SIZE,
            talaria_core::buddy::FACE_SIZE,
        );
        let mut out = std::io::Cursor::new(Vec::new());
        small.write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(out.into_inner())
    })
    .ok()
    .flatten()
}

/// Makes (once) the small icon beside a saved picture. Off the async threads; None on any failure.
async fn make_face(picture: PathBuf) -> Option<PathBuf> {
    let face = picture.with_extension("face.png");
    if face.exists() {
        return Some(face);
    }
    tokio::task::spawn_blocking(move || {
        let png = std::fs::read(&picture).ok()?;
        let icon = face_icon(&png)?;
        let tmp = face.with_extension("tmp");
        std::fs::write(&tmp, icon).ok()?;
        std::fs::rename(&tmp, &face).ok()?;
        Some(face)
    })
    .await
    .ok()
    .flatten()
}

async fn pictures(url: &str, ui: &Ui) {
    let dir = state_dir().join("buddy");
    let client = Client::new(url);
    let saved = |id: &str, etag: &str| dir.join(format!("{id}-{etag}.png"));
    let Ok(list) = client.characters().await else {
        // Away: the last known characters, with the pictures and icons there are.
        let (tx, rx) = tokio::sync::oneshot::channel();
        let d = dir.clone();
        update(ui, move |b| {
            let mut found = Vec::new();
            for c in &b.config.characters {
                let p = d.join(format!("{}-{}.png", c.id, c.etag));
                if p.exists() {
                    b.pictures.insert(c.id.clone(), p.clone());
                    found.push((c.id.clone(), p));
                }
            }
            let _ = tx.send(found);
        });
        for (id, p) in rx.await.unwrap_or_default() {
            if let Some(face) = make_face(p).await {
                update(ui, move |b| drop(b.faces.insert(id, face)));
            }
        }
        return;
    };
    let (l, u) = (list.clone(), url.to_owned());
    update(ui, move |b| {
        if b.config.url.as_deref() == Some(&*u) && b.config.characters != l {
            Arc::make_mut(&mut b.config).characters = l;
        }
    });
    let _ = std::fs::create_dir_all(&dir);
    for c in list {
        let path = saved(&c.id, &c.etag);
        if !path.exists() {
            let Ok(png) = client.picture(&c.id).await else {
                return;
            };
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, png)
                .and_then(|()| std::fs::rename(tmp, &path))
                .is_err()
            {
                return;
            }
        }
        let face = make_face(path.clone()).await;
        update(ui, move |b| {
            if let Some(f) = face {
                b.faces.insert(c.id.clone(), f);
            }
            b.pictures.insert(c.id, path);
        });
    }
}

#[cfg(test)]
mod face_tests {
    use super::face_icon;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([200, 80, 40, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_picture_becomes_a_small_icon_and_anything_odd_none() {
        let icon = face_icon(&png(240, 240)).expect("an icon");
        let back = image::load_from_memory(&icon).unwrap();
        assert_eq!((back.width(), back.height()), (64, 64));
        let tall = image::load_from_memory(&face_icon(&png(100, 200)).unwrap()).unwrap();
        assert!(tall.width() <= 64 && tall.height() == 64);
        assert!(face_icon(b"not a png at all, just some text here").is_none());
        let mut lying = png(10, 10);
        lying[16..20].copy_from_slice(&100_000u32.to_be_bytes()); // claims to be huge
        assert!(face_icon(&lying).is_none());
        let mut broken = png(50, 50);
        let n = broken.len();
        broken.truncate(n / 2);
        assert!(face_icon(&broken).is_none());
        assert!(face_icon(&vec![0u8; 2 * 1024 * 1024]).is_none());
    }
}
