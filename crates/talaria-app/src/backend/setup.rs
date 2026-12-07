//! Get started (ADR 0018): what this Mac has, Hermes's Claude subscription plugin, and Talaria's helper
//! for agents.

use std::{
    collections::HashMap,
    process::Stdio,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

use talaria_core::onboarding::{self as ob, Claude, Cli};
use talaria_gateway::supervisor::Supervisor;

use super::{Ui, UiUpdate};

/// The setup running for each profile (removed to cancel it; a later one has another number).
static RUNNING: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn running(profile: &str, run: u64) -> bool {
    RUNNING
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|r| r.get(profile) == Some(&run))
}

fn shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| s.starts_with('/'))
        .unwrap_or_else(|| "/bin/zsh".into())
}

fn home() -> std::path::PathBuf {
    std::env::var_os("HOME").map(Into::into).unwrap_or_default()
}

/// Where the `claude` command is.
async fn claude_path(home: &std::path::Path, sh: &str) -> Option<std::path::PathBuf> {
    let (home, sh) = (home.to_owned(), sh.to_owned());
    tokio::task::spawn_blocking(move || {
        talaria_core::code_editors::resolve("claude", &home, &sh).ok()
    })
    .await
    .ok()
    .flatten()
}

/// Runs `claude <args>` through the login shell (an npm install of it needs node on the PATH) without
/// what would point it at something other than the subscription. `args` are Talaria's own, quoted by the caller.
async fn claude(sh: &str, path: &std::path::Path, args: &str) -> Option<std::process::Output> {
    let line = format!(
        "exec env -u {} {} {args}",
        ob::OTHER_LOGINS.join(" -u "),
        talaria_core::project_tools::quote(path.to_str()?)
    );
    let out = tokio::process::Command::new(sh)
        .args(["-l", "-c", &line])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    tokio::time::timeout(Duration::from_secs(20), out)
        .await
        .ok()?
        .ok()
}

/// The answer holds the account's address and organisation: read for its state, never kept or logged.
async fn cli(home: &std::path::Path, sh: &str) -> Cli {
    let Some(path) = claude_path(home, sh).await else {
        return Cli::Missing;
    };
    match claude(sh, &path, "auth status").await {
        Some(o) => ob::cli_from(&String::from_utf8_lossy(&o.stdout)),
        None => Cli::SignedOut,
    }
}

async fn plugin(sup: &Supervisor) -> Option<bool> {
    super::manage_call(
        sup,
        "model.options",
        serde_json::json!({ "include_unconfigured": true }),
    )
    .await
    .ok()
    .map(|v| ob::has_provider(&v))
}

fn set(ui: &Ui, f: impl FnOnce(&mut Claude) + Send + 'static) {
    let _ = ui.send(UiUpdate::new(move |s| f(&mut s.manage.claude)));
}

/// Whether the `talaria` command is installed.
pub(super) fn check_command(ui: &Ui) {
    let linked = talaria_status::install::installed(&talaria_status::install::default_bin_dir());
    let _ = ui.send(UiUpdate::new(move |s| {
        s.manage.cli_installed = Some(linked)
    }));
}

/// Looks at everything Get started lists.
pub(super) async fn check(sup: &Supervisor, ui: &Ui) {
    if !ui.profile.contains('@') {
        let (c, p) = tokio::join!(async { cli(&home(), &shell()).await }, plugin(sup));
        set(ui, move |s| {
            s.cli = Some(c);
            s.plugin = p.or(s.plugin);
        });
    }
    check_command(ui);
    super::load_models(sup, ui).await;
    let list = super::manage_call(sup, "mcp.servers.list", serde_json::json!({})).await;
    if let Ok(m) = list.and_then(|l| talaria_core::manage::mcp_from(&l, None)) {
        let _ = ui.send(UiUpdate::new(move |s| {
            s.manage.mcp = talaria_core::manage::Load::Ready(m)
        }));
    }
}

pub(super) fn cancel(ui: &Ui) {
    if let Some(r) = RUNNING.lock().unwrap().as_mut() {
        r.remove(&ui.profile);
    }
    set(ui, |s| s.running = None);
}

/// Sets the Claude subscription up from wherever it is now: Claude Code, its sign-in, Hermes's plugin,
/// then the default model. Installing Claude Code and signing in happen in a terminal the user sees.
pub(super) async fn claude_subscription(sup: &Supervisor, ui: &Ui) {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    {
        let mut r = RUNNING.lock().unwrap();
        let r = r.get_or_insert_with(HashMap::new);
        if r.contains_key(&ui.profile) {
            return;
        }
        r.insert(ui.profile.clone(), id);
    }
    let r = run(sup, ui, id).await;
    if !running(&ui.profile, id) {
        return; // cancelled, and perhaps started again
    }
    cancel(ui);
    set(ui, move |s| s.note = r.err());
    check(sup, ui).await;
    {
        // Back from the terminal, with the checklist up to date.
        let _ = ui.send(UiUpdate::new(|s| {
            s.show_panel(Some(talaria_core::manage::Panel::Setup))
        }));
    }
}

async fn run(sup: &Supervisor, ui: &Ui, id: u64) -> Result<(), String> {
    let say = |t: &'static str| {
        set(ui, move |s| {
            s.note = None;
            s.running = Some(t.into())
        })
    };
    say("Looking for Claude Code…");
    let deadline = Instant::now() + Duration::from_secs(15 * 60);
    let mut asked = None;
    loop {
        let now = cli(&home(), &shell()).await;
        if !running(&ui.profile, id) {
            return Err("Cancelled.".into());
        }
        if now == Cli::SignedIn {
            break;
        }
        if now == Cli::Elsewhere {
            return Err("Claude Code is set to use another service, such as Bedrock. Remove that from its settings (~/.claude/settings.json), then try again.".into());
        }
        if Instant::now() > deadline {
            return Err(
                "Claude Code was not signed in within 15 minutes. Try again when you are ready."
                    .into(),
            );
        }
        if asked != Some(now) {
            asked = Some(now);
            let (label, command) = if now == Cli::Missing {
                say("Installing Claude Code in the terminal…");
                ("Install Claude Code", ob::CLAUDE_INSTALLER.to_owned())
            } else {
                say("Sign in to Claude in your browser…");
                let path = claude_path(&home(), &shell())
                    .await
                    .ok_or("Claude Code was not found.")?;
                let path = talaria_core::project_tools::quote(&path.to_string_lossy());
                ("Sign in to Claude", format!("{path} auth login"))
            };
            let tx = ui.tx.clone();
            tokio::task::spawn_blocking(move || {
                super::open_embedded(&tx, &home().to_string_lossy(), label, Some(&command))
            });
        }
        tokio::time::sleep(Duration::from_secs(4)).await;
    }
    if plugin(sup).await != Some(true) {
        say("Adding the plugin to Hermes…");
        let v = super::rest(ui, sup)?
            .send_within(
                "POST",
                "/api/dashboard/agent-plugins/install",
                Some(&ob::install_body()),
                Duration::from_secs(300),
            )
            .await
            .map_err(|e| e.to_string())?;
        talaria_core::artifacts::plugin_answer(&v)
            .map_err(|e| format!("Hermes did not add the plugin: {e}."))?;
    }
    if !running(&ui.profile, id) {
        return Err("Cancelled.".into());
    }
    say("Making it the default for new sessions…");
    super::set_default_model(
        sup,
        ui,
        ob::CLAUDE_PROVIDER.into(),
        ob::CLAUDE_MODEL.into(),
        false,
    )
    .await?;
    let _ = ui.send(UiUpdate::new(|s| s.models.set_up(ob::CLAUDE_PROVIDER)));
    super::persist(ui);
    Ok(())
}

/// Adds Talaria's helper (`talaria mcp`) to this profile's Hermes, and to Claude Code when it is here.
pub(super) async fn add_helper(sup: &Supervisor, ui: &Ui) {
    const KEY: &str = "helper";
    super::busy(ui, KEY, true);
    let r = async {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe = exe.to_str().ok_or("Talaria's path is not plain text.")?;
        let body = serde_json::json!({ "name": "talaria", "command": exe, "args": ["mcp"] });
        match super::rest(ui, sup)?
            .send("POST", "/api/mcp/servers", Some(&body))
            .await
        {
            Ok(_) | Err(talaria_gateway::rest::RestError::Status(409, _)) => {}
            Err(e) => return Err(e.to_string()),
        }
        if let Some(path) = claude_path(&home(), &shell()).await {
            let exe = talaria_core::project_tools::quote(exe);
            // Already added is an error there, and fine here.
            claude(
                &shell(),
                &path,
                &format!("mcp add --scope user talaria -- {exe} mcp"),
            )
            .await;
        }
        Ok::<(), String>(())
    }
    .await;
    super::busy(ui, KEY, false);
    super::note(ui, KEY, r.err());
    check(sup, ui).await;
}

/// Turns Talaria's helper on by itself (ADR 0018 amendment): the first time a bundled Talaria connects
/// to a profile on this Mac it adds the helper to that profile's Hermes, and once to Claude Code. Each is
/// done once (`ob::HelperAdded`), so a helper the user removed stays removed. Failures are quiet: Get
/// started still offers Turn on.
pub(super) async fn default_helper(sup: &Supervisor, ui: &Ui) {
    static CLAUDE_TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if !ob::bundled(&exe) || ui.profile.contains('@') {
        return;
    }
    let Some(exe) = exe.to_str().map(str::to_owned) else {
        return;
    };
    let path = super::state_dir().join(ob::HELPER_FILE);
    let text = std::fs::read_to_string(&path).ok();
    let readable = text
        .as_deref()
        .is_none_or(|t| serde_json::from_str::<serde_json::Value>(t).is_ok());
    let mut added = ob::HelperAdded::parse(text.as_deref());
    let mut changed = false;
    if added.wants(&ui.profile, readable) {
        let list = super::manage_call(sup, "mcp.servers.list", serde_json::json!({})).await;
        let Ok(servers) = list.and_then(|l| talaria_core::manage::mcp_from(&l, None)) else {
            return; // not connected yet: the next connection tries again
        };
        let there = servers.iter().any(|s| s.summary.name == "talaria");
        let ok = there || {
            let body = serde_json::json!({ "name": "talaria", "command": exe, "args": ["mcp"] });
            match super::rest(ui, sup) {
                Ok(rest) => matches!(
                    rest.send("POST", "/api/mcp/servers", Some(&body)).await,
                    Ok(_) | Err(talaria_gateway::rest::RestError::Status(409, _))
                ),
                Err(_) => false,
            }
        };
        if ok {
            added.profiles.insert(ui.profile.clone());
            changed = true;
            tracing::info!("Talaria's helper is on for this profile");
        } else {
            tracing::warn!("could not add Talaria's helper to Hermes");
        }
    }
    if !added.claude {
        if let Some(claude_bin) = claude_path(&home(), &shell()).await {
            // Several profiles connect at once: one adds it to Claude Code, once a run.
            let first = !CLAUDE_TRIED.swap(true, Ordering::AcqRel);
            if first {
                let q = talaria_core::project_tools::quote(&exe);
                // Already there is an error, and fine: either way it is added from now on.
                let _ = claude(
                    &shell(),
                    &claude_bin,
                    &format!("mcp add --scope user talaria -- {q} mcp"),
                )
                .await;
                added.claude = true;
                changed = true;
            }
        }
    }
    if changed {
        // Read again before writing: another profile may have added itself meanwhile.
        let now = std::fs::read_to_string(&path).ok();
        let mut merged = ob::HelperAdded::parse(now.as_deref());
        merged.profiles.extend(added.profiles);
        merged.claude |= added.claude;
        let text = serde_json::to_string_pretty(&merged).unwrap_or_default();
        if std::fs::create_dir_all(super::state_dir()).is_err()
            || std::fs::write(&path, text).is_err()
        {
            tracing::warn!("could not save what Talaria's helper was added to");
        }
        check(sup, ui).await;
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// Claude Code appears, then is signed in, as while the user works through the terminal.
    #[tokio::test]
    async fn notices_claude_code_being_installed_and_signed_in() {
        let dir = std::env::temp_dir().join(format!("talaria-setup-{}", std::process::id()));
        let bin = dir.join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = |path: &std::path::Path, text: &str| {
            std::fs::write(path, format!("#!/bin/sh\n{text}\n")).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        // A login shell that knows nothing installed on this Mac.
        let sh = dir.join("sh");
        script(
            &sh,
            "export ANTHROPIC_API_KEY=k PATH=/usr/bin:/bin; exec /bin/sh -c \"$3\"",
        );
        let sh = sh.to_str().unwrap();
        let elsewhere = ["/opt/homebrew/bin/claude", "/usr/local/bin/claude"];
        if !elsewhere.iter().any(|p| std::path::Path::new(p).exists()) {
            assert_eq!(cli(&dir, sh).await, Cli::Missing);
            let claude = bin.join("claude");
            script(
                &claude,
                r#"echo '{"loggedIn": false, "authMethod": "none"}'; exit 1"#,
            );
            assert_eq!(cli(&dir, sh).await, Cli::SignedOut);
            script(
                &claude,
                r#"m=claude.ai; [ -n "$ANTHROPIC_API_KEY" ] && m=api_key; echo "{\"loggedIn\": true, \"authMethod\": \"$m\"}""#,
            );
            assert_eq!(cli(&dir, sh).await, Cli::SignedIn, "keys are left out");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
