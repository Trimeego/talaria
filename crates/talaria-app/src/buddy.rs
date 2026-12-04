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

async fn pictures(url: &str, ui: &Ui) {
    let dir = state_dir().join("buddy");
    let client = Client::new(url);
    let saved = |id: &str, etag: &str| dir.join(format!("{id}-{etag}.png"));
    let Ok(list) = client.characters().await else {
        // Away: the last known characters, with the pictures there are.
        update(ui, move |b| {
            for c in &b.config.characters {
                let p = dir.join(format!("{}-{}.png", c.id, c.etag));
                if p.exists() {
                    b.pictures.insert(c.id.clone(), p);
                }
            }
        });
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
        update(ui, move |b| drop(b.pictures.insert(c.id, path)));
    }
}
