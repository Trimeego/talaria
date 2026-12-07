//! Artifacts (ADR 0016): the talaria-artifacts plugin's list, the artifact in the main pane, and a
//! saved copy of each pinned one (0600, per profile) so it opens while its Hermes is away.
//! Never logs titles, content or data.

use std::{
    collections::HashMap,
    io::Write,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};

use talaria_core::artifacts::{Fetched, OpenChange, Plugin};
use talaria_gateway::{artifacts as gw, supervisor::Supervisor};

use super::{persist, state_dir, Ui, UiUpdate};

/// The saved copy's version and data version per (profile, artifact), as last written this run.
type Copies = HashMap<(String, String), (i64, i64)>;
static CACHED: Mutex<Option<Copies>> = Mutex::new(None);

fn plain(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "@._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn cache_dir(profile: &str) -> std::path::PathBuf {
    state_dir().join("artifacts").join(plain(profile))
}

fn cache_path(profile: &str, id: &str) -> std::path::PathBuf {
    cache_dir(profile).join(format!("{}.json", plain(id)))
}

fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    if let Some(dir) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    std::fs::rename(tmp, path)
}

fn encode(f: &Fetched) -> serde_json::Value {
    use base64::Engine;
    let mut v = serde_json::json!({
        "artifact": f.artifact, "version": f.version, "versions": f.versions,
        "data_version": f.data_version, "data": f.data,
    });
    match &f.body {
        gw::Body::Text(t) => v["content"] = t.clone().into(),
        gw::Body::Pdf(b) => {
            v["content_b64"] = base64::engine::general_purpose::STANDARD.encode(b).into()
        }
    }
    v
}

fn save_copy(profile: &str, f: &Fetched) {
    let path = cache_path(profile, &f.artifact.id);
    match serde_json::to_vec(&encode(f)) {
        Ok(bytes) if write_private(&path, &bytes).is_ok() => {
            CACHED
                .lock()
                .unwrap()
                .get_or_insert_with(HashMap::new)
                .insert(
                    (profile.to_owned(), f.artifact.id.clone()),
                    (f.version, f.data_version),
                );
        }
        _ => tracing::warn!("could not save an artifact's copy"),
    }
}

fn read_copy(profile: &str, id: &str) -> Option<Fetched> {
    let bytes = std::fs::read(cache_path(profile, id)).ok()?;
    gw::parse_fetched(serde_json::from_slice(&bytes).ok()?).ok()
}

/// Keeps a copy of each pinned artifact current, and drops copies of ones no longer pinned.
async fn keep_copies(sup: &Supervisor, profile: &str, pinned: Vec<(String, i64, i64)>) {
    if let Ok(dir) = std::fs::read_dir(cache_dir(profile)) {
        for e in dir.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name.trim_end_matches(".json");
            if !pinned.iter().any(|(p, ..)| plain(p) == id) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    for (id, version, data_version) in pinned {
        let have = CACHED
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|m| m.get(&(profile.to_owned(), id.clone())).copied());
        if have == Some((version, data_version)) {
            continue;
        }
        if let Ok(f) = gw::get(sup, &id, None).await {
            save_copy(profile, &f);
        }
    }
}

/// Profiles whose plugin Talaria has tried to update this run (once each: a failure is shown, not
/// retried every poll).
static UPDATE_TRIED: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);

const PLUGIN_TIMEOUT: Duration = Duration::from_secs(300);

/// Installs and enables the plugin through Hermes's dashboard API, which works for remotes too.
/// Hermes's security scan runs as for any install.
pub(super) async fn install_plugin(sup: &Supervisor, ui: &Ui) {
    let body = talaria_core::artifacts::install_body();
    plugin_call(
        sup,
        ui,
        "/api/dashboard/agent-plugins/install",
        body,
        "install",
    )
    .await;
    refresh(sup, ui).await;
}

/// Brings an older plugin up to the version this Talaria bundles, through Hermes's own update (which
/// re-fetches from where it was installed, scans the code and reloads the gateway).
async fn update_plugin(sup: &Supervisor, ui: &Ui) {
    let path = format!("/api/dashboard/agent-plugins/{}/update", gw::PLUGIN);
    plugin_call(sup, ui, &path, serde_json::json!({}), "update").await;
    Box::pin(refresh(sup, ui)).await;
}

async fn plugin_call(
    sup: &Supervisor,
    ui: &Ui,
    path: &str,
    body: serde_json::Value,
    what: &'static str,
) {
    let _ = ui.send(UiUpdate::new(|s| {
        s.artifacts.plugin_busy = true;
        s.artifacts.plugin_note = None;
    }));
    let r = match super::rest(ui, sup) {
        Ok(rest) => rest
            .send_within("POST", path, Some(&body), PLUGIN_TIMEOUT)
            .await
            .map_err(|e| e.to_string())
            .and_then(|v| talaria_core::artifacts::plugin_answer(&v)),
        Err(e) => Err(e),
    };
    if r.is_err() {
        // Hermes's message is shown in the window, not logged.
        tracing::warn!(what, "artifacts plugin: Hermes refused or failed");
    }
    let _ = ui.send(UiUpdate::new(move |s| {
        s.artifacts.plugin_busy = false;
        s.artifacts.plugin_note = r
            .err()
            .map(|e| format!("Could not {what} the artifacts plugin: {e}."));
    }));
}

/// Reads what changed since the last read. False when the plugin is not there (poll less often).
pub(super) async fn refresh(sup: &Supervisor, ui: &Ui) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let _ = ui.send(UiUpdate::new(move |s| {
        let since = if s.artifacts.plugin == Plugin::Ready {
            s.artifacts.revision
        } else {
            0
        };
        let _ = tx.send(since);
    }));
    let Ok(since) = rx.await else { return false };
    match gw::list(sup, since).await {
        Ok(changes) => {
            if talaria_core::artifacts::outdated(changes.plugin_version.as_deref()) {
                let first = UPDATE_TRIED
                    .lock()
                    .unwrap()
                    .get_or_insert_with(Default::default)
                    .insert(ui.profile.clone());
                if first {
                    Box::pin(update_plugin(sup, ui)).await;
                    return true;
                }
            }
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = ui.send(UiUpdate::new(move |s| {
                let pins = |s: &talaria_core::app::AppState| -> Vec<(String, i64, i64, String)> {
                    s.artifacts
                        .pinned()
                        .map(|a| (a.id.clone(), a.version, a.data_version, a.title.clone()))
                        .collect()
                };
                let before = pins(s);
                let change = s.artifacts.apply(since, changes);
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0.0, |d| d.as_secs_f64());
                let seeded = s.seed_artifact_cards(now);
                if change == OpenChange::Gone {
                    s.artifacts.open = None;
                }
                let after = pins(s);
                let open = s.artifacts.open.as_ref().map(|o| (o.id.clone(), o.version));
                let pinned = after
                    .iter()
                    .map(|(i, v, d, _)| (i.clone(), *v, *d))
                    .collect();
                let _ = tx.send((change, open, before != after || seeded, pinned));
            }));
            if let Ok((change, open, pins_changed, pinned)) = rx.await {
                if pins_changed {
                    persist(ui);
                }
                if let (OpenChange::Refetch, Some((id, version))) = (change, open) {
                    fetch(sup, ui, &id, version).await;
                }
                keep_copies(sup, &ui.profile, pinned).await;
            }
            true
        }
        Err(gw::ArtifactError::NotInstalled) => {
            let _ = ui.send(UiUpdate::new(|s| s.artifacts.plugin = Plugin::Missing));
            false
        }
        // Not connected (or the gateway hiccuped): keep what is known.
        Err(gw::ArtifactError::Call(_)) => false,
        Err(e) => {
            let msg = e.to_string();
            let _ = ui.send(UiUpdate::new(move |s| {
                s.artifacts.plugin = Plugin::Failed(msg)
            }));
            false
        }
    }
}

/// Re-reads artifacts while the connection lives: every 30 s with the plugin, else every 2 minutes
/// (so installing it shows up on its own).
pub(super) fn poll(sup: Weak<Supervisor>, ui: Ui) {
    tokio::spawn(async move {
        loop {
            let present = match sup.upgrade() {
                Some(s) => refresh(&s, &ui).await,
                None => return,
            };
            tokio::time::sleep(Duration::from_secs(if present { 30 } else { 120 })).await;
        }
    });
}

/// Fetches an artifact for the main pane; the saved copy stands in when Hermes cannot be reached.
pub(super) async fn fetch(sup: &Supervisor, ui: &Ui, id: &str, version: Option<i64>) {
    let got = gw::get(sup, id, version).await;
    let profile = ui.profile.clone();
    let offline = match &got {
        Ok(f) => {
            if f.artifact.pinned && version.is_none() {
                save_copy(&profile, f);
            }
            None
        }
        Err(_) if version.is_none() => read_copy(&profile, id),
        Err(_) => None,
    };
    let id = id.to_owned();
    let got = got.map_err(|e| e.to_string());
    let _ = ui.send(UiUpdate::new({
        let id = id.clone();
        move |s| s.artifacts.fetched(&id, version, got, offline)
    }));
    // Which scheduled tasks keep it current, for its header (a failure says nothing).
    if let Ok(tasks) = super::rest_call(ui, sup, "GET", "/api/cron/jobs", None)
        .await
        .and_then(|v| talaria_core::cron_tasks::tasks_from(&v))
    {
        let _ = ui.send(UiUpdate::new(move |s| {
            s.artifacts.set_schedules(&id, &tasks)
        }));
    }
}

/// An artifact's newest version for a phone, its page already wrapped for the web view that shows it.
pub(super) async fn for_phone(sup: &Supervisor, id: &str) -> serde_json::Value {
    match gw::get(sup, id, None).await {
        Ok(f) => phone_page(&f),
        Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
    }
}

pub fn phone_page(f: &gw::Fetched) -> serde_json::Value {
    use base64::Engine;
    let mut v = serde_json::json!({
        "ok": true, "kind": f.artifact.kind, "title": f.artifact.title,
        "at": f.artifact.changed(),
    });
    match &f.body {
        gw::Body::Pdf(b) => v["pdf"] = base64::engine::general_purpose::STANDARD.encode(b).into(),
        gw::Body::Text(t) if f.artifact.kind == gw::Kind::Html => {
            let data = f.data.as_ref().map(|d| d.to_string());
            let libs = talaria_ui::web_view::libraries();
            v["page"] = talaria_core::artifact_page::prepare(t, data.as_deref(), &libs).into();
        }
        gw::Body::Text(t) => v["text"] = t.as_str().into(),
    }
    v
}

pub(super) async fn set_pinned(sup: &Supervisor, ui: &Ui, id: &str, pinned: bool) {
    match gw::set_pinned(sup, id, pinned).await {
        Ok(a) => {
            let _ = ui.send(UiUpdate::new(move |s| s.artifacts.replace(a)));
            persist(ui);
            refresh(sup, ui).await;
        }
        Err(e) => error(ui, e),
    }
}

pub(super) async fn rename(sup: &Supervisor, ui: &Ui, id: &str, title: &str) {
    match gw::rename(sup, id, title).await {
        Ok(a) => {
            let _ = ui.send(UiUpdate::new(move |s| s.artifacts.replace(a)));
            persist(ui);
        }
        Err(e) => error(ui, e),
    }
}

pub(super) async fn delete(sup: &Supervisor, ui: &Ui, id: &str) {
    match gw::delete(sup, id).await {
        Ok(()) => {
            let gone = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| s.artifacts.remove(&gone)));
            let _ = std::fs::remove_file(cache_path(&ui.profile, id));
            persist(ui);
        }
        Err(e) => error(ui, e),
    }
}

fn error(ui: &Ui, e: gw::ArtifactError) {
    let msg = e.to_string();
    let _ = ui.send(UiUpdate::new(move |s| {
        if let Some(o) = s.artifacts.open.as_mut() {
            o.error = Some(msg);
        } else {
            s.artifacts.plugin = Plugin::Failed(msg);
        }
    }));
}

/// Writes the artifact to a private temporary file and opens it with the Mac's default app (a
/// browser for HTML): out of Talaria's sandbox, as the user asked.
pub(super) async fn open_in_browser(sup: &Supervisor, ui: &Ui, id: &str) {
    let f = match gw::get(sup, id, None).await {
        Ok(f) => f,
        Err(e) => match read_copy(&ui.profile, id) {
            Some(f) => f,
            None => return error(ui, e),
        },
    };
    let (bytes, ext) = match (&f.body, f.artifact.kind) {
        (gw::Body::Pdf(b), _) => (b.clone(), "pdf"),
        (gw::Body::Text(t), gw::Kind::Markdown) => (t.clone().into_bytes(), "md"),
        (gw::Body::Text(t), _) => {
            let data = f.data.as_ref().map(|d| d.to_string());
            let libs = talaria_ui::web_view::libraries();
            let page = talaria_core::artifact_page::standalone(t, data.as_deref(), &libs);
            (page.into_bytes(), "html")
        }
    };
    let path = std::env::temp_dir().join("talaria-artifacts").join(format!(
        "{}-v{}.{ext}",
        plain(id),
        f.version
    ));
    if write_private(&path, &bytes).is_err() {
        return error(
            ui,
            gw::ArtifactError::Refused("could not write a copy to open".into()),
        );
    }
    let _ = tokio::process::Command::new("/usr/bin/open")
        .arg(&path)
        .status()
        .await;
}

/// The poll's handle: a weak link, so a removed connection ends it.
pub(super) fn weak(sup: &Arc<Supervisor>) -> Weak<Supervisor> {
    Arc::downgrade(sup)
}

/// Saves what the page changed in its data (the user's own change) and answers the page.
pub(super) async fn patch_data(
    sup: &Supervisor,
    ui: &Ui,
    id: &str,
    key: String,
    req: u64,
    changes: serde_json::Value,
) {
    use talaria_core::artifact_bridge::refused;
    let answer = match gw::patch_data(sup, id, &changes).await {
        Ok((a, dv, data)) => {
            let _ = ui.send(UiUpdate::new(move |s| s.artifacts.data_saved(a, dv, data)));
            serde_json::json!({ "ok": true, "data_version": dv })
        }
        Err(gw::ArtifactError::NotInstalled) => refused(
            "This profile's artifacts plugin is too old to save changes from the page; Talaria updates it on its own.",
        ),
        Err(gw::ArtifactError::Call(_)) => {
            refused("Talaria cannot reach this profile's Hermes, so the change was not saved.")
        }
        Err(e) => refused(&e.to_string()),
    };
    let _ = ui.send(UiUpdate::new(move |s| s.artifacts.reply(key, req, answer)));
}

/// When each artifact's runs started this session, by (profile, artifact): the hourly cap.
/// Per (profile, artifact): when its runs started, and its last run's session.
type Runs = HashMap<(String, String), (Vec<f64>, Option<String>)>;
static RUNS: Mutex<Option<Runs>> = Mutex::new(None);

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// Whether another run may start: the cap, and not while the last run's session is still working.
/// Returns the last run's session id for the caller to check.
pub(super) fn run_gate(profile: &str, id: &str) -> Result<Option<String>, String> {
    let runs = RUNS.lock().unwrap();
    let Some((started, last)) = runs
        .as_ref()
        .and_then(|m| m.get(&(profile.to_owned(), id.to_owned())))
    else {
        return Ok(None);
    };
    talaria_core::artifact_bridge::run_allowed(started, now())?;
    Ok(last.clone())
}

pub(super) fn note_run(profile: &str, id: &str, session: Option<String>) {
    let mut runs = RUNS.lock().unwrap();
    let e = runs
        .get_or_insert_with(HashMap::new)
        .entry((profile.to_owned(), id.to_owned()))
        .or_default();
    e.0.retain(|t| now() - t < 3600.0);
    e.0.push(now());
    if session.is_some() {
        e.1 = session;
    }
}

/// Reads the shown page version's activity for its Activity screen.
pub(super) async fn load_activity(sup: &Supervisor, ui: &Ui, id: &str, version: i64) {
    match gw::activity(sup, id, version).await {
        Ok(act) => {
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| {
                if let Some(o) = s.artifacts.open.as_mut().filter(|o| o.id == id) {
                    o.activity = Some(act);
                }
            }));
        }
        Err(gw::ArtifactError::NotInstalled) => {
            let id = id.to_owned();
            let _ = ui.send(UiUpdate::new(move |s| {
                if let Some(o) = s.artifacts.open.as_mut().filter(|o| o.id == id) {
                    o.activity = Some(talaria_core::artifact_bridge::Activity {
                        page_version: version,
                        ..Default::default()
                    });
                }
            }));
        }
        Err(e) => error(ui, e),
    }
}
