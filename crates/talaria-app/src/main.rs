//! Talaria: wires the gateway supervisor (tokio, on its own threads) to the gpui window.

mod backend;
mod buddy;
mod control;
mod demo;
mod install;
#[cfg(target_os = "macos")]
mod macos;
mod mcp_app;
mod peers;
mod phone;
#[cfg(target_os = "macos")]
mod updater;
mod voice;

use gpui::{App, AppContext, Application};
use talaria_core::window_place::Place;
use talaria_ui::{open_main_window, Model};
use tokio::sync::mpsc::unbounded_channel;

fn main() {
    // `talaria status ...` is a command-line client of the running app, not a second app.
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The terminal host (ADR 0011): started by the app in a session of its own, it owns the terminals'
    // PTYs so they outlive the app. It comes before the one-Talaria check: it is not a second app.
    if args.first().map(String::as_str) == Some("terminal-host") {
        // `--socket <path>`: where a host macOS launched from a copy of the app serves (ADR 0011
        // amendment); macOS passes no environment, so the app names it.
        let path = match args.get(1..3) {
            Some([flag, p]) if flag == "--socket" => match talaria_terminal::hosts::valid_socket(p)
            {
                Some(p) => p,
                None => std::process::exit(2),
            },
            _ => talaria_terminal::client::default_socket_path(),
        };
        if let Err(e) = talaria_terminal::host::run(&path, Some(talaria_terminal::host::IDLE_EXIT))
        {
            eprintln!("terminal host: {e}");
            std::process::exit(1);
        }
        return;
    }
    // Which terminal host this build opens new terminals in (ADR 0011 amendment).
    if let Ok(exe) = std::env::current_exe() {
        talaria_terminal::hosts::init(&exe);
    }
    if let Some(code) = talaria_status::cli::run(&args) {
        std::process::exit(i32::from(code));
    }
    // One Talaria per user: a second one would add a second menu-bar item, badge and set of
    // notifications, and could not take the hotkey. The status socket answering means one is running.
    if std::env::var_os("TALARIA_DEMO").is_none()
        && std::os::unix::net::UnixStream::connect(talaria_status::default_socket_path()).is_ok()
    {
        eprintln!("Talaria is already running; bringing it forward.");
        let _ = std::process::Command::new("/usr/bin/open")
            .args(["-b", "dev.trimeego.talaria"])
            .status();
        return;
    }
    init_log();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let (actions_tx, actions_rx) = unbounded_channel();
    let (ui_tx, mut ui_rx) = unbounded_channel::<backend::UiUpdate>();
    let _guard = rt.enter();
    let status = std::sync::Arc::new(talaria_status::Hub::new());
    {
        let hub = status.clone();
        rt.spawn(async move {
            if let Err(e) = talaria_status::serve(hub, &talaria_status::default_socket_path()).await
            {
                eprintln!("status socket: {e}");
            }
        });
    }
    let (ctl_tx, mut ctl_rx) = unbounded_channel::<talaria_status::control::Call>();
    rt.spawn(async move {
        let path = talaria_status::control::default_control_path();
        let patience = talaria_status::control::APP_PATIENCE;
        if let Err(e) = talaria_status::control::serve_control(&path, ctl_tx, patience).await {
            eprintln!("control socket: {e}");
        }
    });
    // The ESP Buddy's own task (ADR 0017): asleep until one is registered, and nothing waits for it.
    let (scene_tx, scene_rx) = tokio::sync::watch::channel(talaria_buddy::Scene::default());
    if std::env::var_os("TALARIA_DEMO").is_none() {
        let ui = ui_tx.clone();
        rt.spawn(talaria_buddy::run(scene_rx, move |link| {
            let _ = ui.send(backend::UiUpdate::Buddy(Box::new(move |b| b.link = link)));
        }));
    }
    // Talaria on the phone (ADR 0019). A demo serves its made-up state when asked to.
    let (phone_tx, mut phone_rx) = unbounded_channel::<phone::Call>();
    if std::env::var_os("TALARIA_DEMO").is_none()
        || std::env::var_os("TALARIA_DEMO_PHONE").is_some()
    {
        phone::start(ui_tx.clone(), phone_tx);
    }
    // Talaria on the SSH remotes (ADR 0020): followed once Hermes there is reached.
    if std::env::var_os("TALARIA_DEMO").is_none() {
        peers::start(ui_tx.clone());
    }
    // Project tools' state dots (ADR 0021 amendment): this Mac's, whatever the profile.
    rt.spawn(mcp_app::poll_summaries(ui_tx.clone()));
    if std::env::var_os("TALARIA_DEMO").is_some() {
        // Canned sessions, no gateway: for looking at the interface.
        let demo_ui = ui_tx.clone();
        demo::run(ui_tx);
        rt.spawn(async move {
            let mut rx: tokio::sync::mpsc::UnboundedReceiver<talaria_ui::Dispatch> = actions_rx;
            while let Some(d) = rx.recv().await {
                let Some(a) = mcp_app::handle(d.action, &demo_ui) else {
                    continue;
                };
                if let Some(a) = demo::answer_artifact(a, &demo_ui) {
                    demo::answer_phone(a);
                }
            }
        });
    } else {
        rt.spawn(backend::run(actions_rx, ui_tx));
    }

    Application::new()
        .with_assets(talaria_ui::Assets)
        .run(move |cx: &mut App| {
            talaria_ui::init(cx);
            // Quitting exits without dropping running tasks: stop an install's step here.
            cx.on_app_quit(|_| {
                install::stop_running();
                mcp_app::stop_all();
                async {}
            })
            .detach();
            let model = cx.new(|_| Model::new(actions_tx));
            // A demo or a window of a set size neither follows nor changes the user's own.
            let own = std::env::var_os("TALARIA_DEMO").is_none()
                && std::env::var_os("TALARIA_WINDOW").is_none();
            let file = (own || std::env::var_os("TALARIA_DEMO_PLACE").is_some())
                .then(|| backend::state_dir().join("window.json"));
            let last = file.as_deref().and_then(Place::load);
            let save = file.map(|file| {
                move |p: Place| {
                    if let Err(e) = p.save(&file) {
                        tracing::warn!("window place not saved: {e}");
                    }
                }
            });
            open_main_window(cx, model.clone(), last, save);
            cx.observe(&model, move |m, cx| {
                phone::changed();
                voice::changed();
                let m = m.read(cx);
                let scene = talaria_buddy::Scene {
                    signals: m.buddy_signals(),
                    config: m.buddy.config.clone(),
                    introduce: m.buddy.introduce.clone(),
                    trial: m.buddy.trial.clone(),
                };
                scene_tx.send_if_modified(|old| {
                    let changed = *old != scene;
                    if changed {
                        *old = scene;
                    }
                    changed
                });
            })
            .detach();
            #[cfg(target_os = "macos")]
            {
                let (mac_tx, mut mac_rx) = unbounded_channel();
                macos::init(mac_tx);
                if std::env::var_os("TALARIA_DEMO").is_none() && updater::start() {
                    cx.on_action(|_: &talaria_ui::CheckForUpdates, _| updater::check());
                    model.update(cx, |m, _| m.beta_updates = Some(updater::beta()));
                    let m = model.clone();
                    cx.on_action(move |a: &talaria_ui::SetBetaUpdates, cx| {
                        updater::set_beta(a.on);
                        m.update(cx, |m, cx| {
                            m.beta_updates = Some(updater::beta());
                            cx.notify();
                        });
                    });
                }
                // `TALARIA_DEMO_UPDATES=stable|beta`: the Updates setting, as a release shows it.
                if std::env::var_os("TALARIA_DEMO").is_some() {
                    let channel = std::env::var("TALARIA_DEMO_UPDATES").ok();
                    model.update(cx, |m, _| m.beta_updates = channel.map(|c| c == "beta"));
                }
                let model = model.clone();
                let model2 = model.clone();
                cx.spawn(async move |cx| {
                    while let Some(ev) = mac_rx.recv().await {
                        let r = model.update(cx, |m, cx| {
                            match ev {
                                macos::MacEvent::Open {
                                    profile,
                                    session_id,
                                } => {
                                    if let Some(p) = profile.filter(|p| *p != m.state.profile) {
                                        m.switch_profile(&p, cx);
                                    }
                                    if let Some(id) = session_id {
                                        m.dispatch(talaria_ui::Action::Select(id));
                                    }
                                }
                                macos::MacEvent::NewSession => {
                                    m.dispatch(talaria_ui::Action::NewSession {
                                        cwd: m.new_session_cwd(),
                                    })
                                }
                                macos::MacEvent::Talk(down) => return voice::key(down),
                                macos::MacEvent::QuickEntry => {
                                    return talaria_ui::open_quick_entry(cx, model2.clone());
                                }
                                macos::MacEvent::Terminal(block)
                                    if talaria_rex::is_embedded(&block) =>
                                {
                                    m.show_terminal(&block, cx);
                                }
                                macos::MacEvent::Terminal(block) => {
                                    // Rex comes forward, not Talaria.
                                    if let Some(t) = m.rex.get(&block).cloned() {
                                        m.rex.mark_seen(&block);
                                        m.dispatch(talaria_ui::Action::FocusTerminal(t));
                                        cx.notify();
                                    }
                                    return;
                                }
                            }
                            cx.activate(true);
                        });
                        if r.is_err() {
                            break;
                        }
                    }
                })
                .detach();
            }
            {
                let model = model.clone();
                cx.spawn(async move |cx| {
                    while let Some(call) = ctl_rx.recv().await {
                        let reply = model.update(cx, |m, cx| control::handle(m, call.request, cx));
                        match reply {
                            Ok(control::Reply::Now(v)) => {
                                let _ = call.reply.send(v);
                            }
                            Ok(control::Reply::Later(rx)) => {
                                tokio::spawn(async move {
                                    if let Ok(v) = rx.await {
                                        let _ = call.reply.send(v);
                                    }
                                });
                            }
                            Err(_) => break,
                        }
                    }
                })
                .detach();
            }
            {
                let model = model.clone();
                cx.spawn(async move |cx| {
                    while let Some(call) = phone_rx.recv().await {
                        if model.update(cx, |m, cx| call(m, cx)).is_err() {
                            break;
                        }
                    }
                })
                .detach();
            }
            // Talking with agents (ADR 0023): nothing runs until it is switched on.
            if std::env::var_os("TALARIA_DEMO").is_none() {
                voice::start(&model, cx);
            }
            let mut seen = talaria_core::attention::Seen::default();
            let mut terminals_seen = talaria_core::attention::TerminalsSeen::default();
            let mut replies_seen = talaria_core::attention::RepliesSeen::default();
            let mut tool_alerts = talaria_core::attention::ToolAlerts::default();
            cx.spawn(async move |cx| {
                while let Some(update) = ui_rx.recv().await {
                    let done = model
                        .update(cx, |m, cx| match update {
                            backend::UiUpdate::State { profile, apply } => {
                                m.update_profile(&profile, cx, apply);
                                if let Some(s) = m.profile_state(&profile) {
                                    let items: Vec<_> = s
                                        .status_items()
                                        .into_iter()
                                        .map(|(session_id, title, a)| talaria_status::Item {
                                            session_id,
                                            title,
                                            state: a.into(),
                                        })
                                        .collect();
                                    status.publish(&profile, &items);
                                }
                            }
                            backend::UiUpdate::Profiles(machine, list) => {
                                m.set_profiles(machine, list, cx)
                            }
                            backend::UiUpdate::View(v) => {
                                m.view = v;
                                cx.notify();
                            }
                            backend::UiUpdate::TerminalNames(n) => {
                                m.rex.names = n;
                                cx.notify();
                            }
                            backend::UiUpdate::Panes(p) => {
                                m.panes = p;
                                m.sync_panes();
                                cx.notify();
                            }
                            backend::UiUpdate::ModelIcons(icons) => {
                                m.model_icons = icons;
                                cx.notify();
                            }
                            backend::UiUpdate::Editor(editor) => {
                                m.editor = editor;
                                cx.notify();
                            }
                            backend::UiUpdate::EditorNote(note) => {
                                m.editor.busy = false;
                                m.editor.note = Some(note);
                                cx.notify();
                            }
                            backend::UiUpdate::Tools(apply) => {
                                apply(&mut m.tools);
                                cx.notify();
                            }
                            backend::UiUpdate::Buddy(apply) => {
                                let before = m.buddy.config.clone();
                                apply(&mut m.buddy);
                                if m.buddy.config != before {
                                    m.set_buddy(cx, |_| {});
                                }
                                cx.notify();
                            }
                            backend::UiUpdate::Phone(apply) => {
                                apply(&mut m.phone);
                                cx.notify();
                            }
                            backend::UiUpdate::Voice(apply) => {
                                apply(&mut m.voice);
                                cx.notify();
                            }
                            backend::UiUpdate::Apps(apply) => {
                                apply(&mut m.apps);
                                cx.notify();
                            }
                            backend::UiUpdate::ShowApp(shown) => m.show_app(shown, cx),
                            backend::UiUpdate::Approvals(tx) => {
                                // The servers are this Mac's: a yes in any of its profiles counts.
                                let all = m
                                    .all_states()
                                    .filter(|s| {
                                        talaria_core::machines::split(&s.profile).1.is_none()
                                    })
                                    .flat_map(|s| s.app_approvals.iter().cloned())
                                    .collect();
                                let _ = tx.send(all);
                            }
                            backend::UiUpdate::Peers(apply) => {
                                apply(&mut m.peers);
                                m.sync_panes();
                                cx.notify();
                            }
                            backend::UiUpdate::Machines(hosts, suggestions) => {
                                m.set_machines(hosts, suggestions, cx)
                            }
                            backend::UiUpdate::Show(name) => m.switch_profile(&name, cx),
                            backend::UiUpdate::ShowTerminal(block) => m.show_terminal(&block, cx),
                            backend::UiUpdate::Rex(apply) => {
                                apply(&mut m.rex);
                                m.sync_panes();
                                m.see_shown_terminal();
                                // For screenshots: show the first of Talaria's own terminals on launch.
                                if m.terminal.is_none()
                                    && std::env::var_os("TALARIA_SHOW_TERMINAL").is_some()
                                {
                                    let first = m
                                        .rex
                                        .terminals
                                        .list
                                        .iter()
                                        .find(|t| talaria_rex::is_embedded(&t.block_id));
                                    if let Some(b) = first.map(|t| t.block_id.clone()) {
                                        // `TALARIA_PANES=split|deck`: docked beside the demo's conversation.
                                        use talaria_core::projects::PaneLayout;
                                        match std::env::var("TALARIA_PANES").as_deref() {
                                            Ok("split") => m.view.panes = PaneLayout::Split,
                                            Ok("deck") => m.view.panes = PaneLayout::Deck,
                                            _ => {}
                                        }
                                        m.show_terminal(&b, cx);
                                    }
                                }
                                let items: Vec<_> = terminal_items(m)
                                    .into_iter()
                                    .map(|t| talaria_status::Item {
                                        session_id: t.block_id,
                                        title: t.label,
                                        state: terminal_state(t.activity),
                                    })
                                    .collect();
                                status.publish(talaria_status::TERMINALS, &items);
                                cx.notify();
                            }
                        })
                        .and_then(|()| {
                            // Badge, menu bar and notifications follow every change.
                            model.update(cx, |m, cx| {
                                let waiting = talaria_core::attention::waiting(m.all_states());
                                let fresh = seen.new_since(&waiting);
                                let terminals = terminal_items(m);
                                let fresh_terminals = terminals_seen.new_since(&terminals);
                                let busy = talaria_core::attention::busy(m.all_states());
                                let fresh_replies = replies_seen.new_since(&busy);
                                let now_s = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map_or(0.0, |d| d.as_secs_f64());
                                let fresh_tools: Vec<_> = tool_alerts
                                    .new_since(&m.apps.summaries, now_s)
                                    .into_iter()
                                    .filter_map(|root| {
                                        let state = *m.apps.summaries.get(&root)?;
                                        Some((tool_project(m, &root), state))
                                    })
                                    .collect();
                                #[cfg(target_os = "macos")]
                                {
                                    let signins: Vec<String> = m
                                        .signins
                                        .requests
                                        .open
                                        .iter()
                                        .map(|r| r.label.clone())
                                        .collect();
                                    macos::update(&waiting, &busy, &terminals, &signins);
                                    // Only when the window is not in front: otherwise the card is right there.
                                    if cx.active_window().is_none() {
                                        if !fresh.is_empty() {
                                            macos::notify(&fresh);
                                        }
                                        macos::notify_terminals(&fresh_terminals);
                                        macos::notify_unseen(&fresh_replies);
                                        macos::notify_tools(&fresh_tools);
                                    }
                                }
                                let _ = (
                                    fresh,
                                    fresh_terminals,
                                    fresh_replies,
                                    fresh_tools,
                                    terminals,
                                    cx,
                                );
                            })
                        });
                    if done.is_err() {
                        break; // the app is closing
                    }
                }
            })
            .detach();
        });
}

/// The name of the project a tool root belongs to (the profile on screen, when it is on this
/// Mac), for a banner; else a plain word.
fn tool_project(m: &talaria_ui::Model, root: &std::path::Path) -> String {
    let local = talaria_core::machines::split(&m.state.profile).1.is_none();
    let projects = m.state.projects.as_deref().filter(|_| local).unwrap_or(&[]);
    projects
        .iter()
        .find(|p| {
            let folders: Vec<String> = p.path.iter().chain(p.folders.iter()).cloned().collect();
            m.tools
                .for_folders(&folders)
                .is_some_and(|(_, r)| r == root)
        })
        .map_or_else(|| "A project".to_owned(), |p| p.name.clone())
}

/// This Mac's terminals for the badge, menu, notifications and status socket, named by the projects
/// of the profile on screen when it is on this Mac.
fn terminal_items(m: &talaria_ui::Model) -> Vec<talaria_core::attention::TerminalItem> {
    let local = talaria_core::machines::split(&m.state.profile).1.is_none();
    let projects = match (&m.state.projects, local) {
        (Some(p), true) => p.as_slice(),
        _ => &[],
    };
    talaria_core::attention::terminals(&m.rex, projects, &m.state.profile)
}

fn terminal_state(a: talaria_core::terminals::TerminalActivity) -> talaria_status::State {
    use talaria_core::terminals::TerminalActivity as A;
    match a {
        A::NeedsYou(_) => talaria_status::State::NeedsInput,
        A::Working => talaria_status::State::Working,
        A::Failed => talaria_status::State::Error,
        A::Finished | A::Idle => talaria_status::State::Idle,
    }
}

/// Talaria's log: `~/Library/Logs/Talaria/talaria.log`, owner-only, started afresh once it passes
/// 5 MB. `RUST_LOG` sets the level (default: info). Log lines never carry tickets, prompts or
/// transcript text; keep it that way.
fn init_log() {
    use std::os::unix::fs::OpenOptionsExt;
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let dir = std::path::PathBuf::from(home).join("Library/Logs/Talaria");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("talaria.log");
    let big = std::fs::metadata(&path).is_ok_and(|m| m.len() > 5 * 1024 * 1024);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(!big)
        .write(true)
        .truncate(big)
        .mode(0o600)
        .open(&path);
    let Ok(file) = file else {
        return;
    };
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_writer(std::sync::Mutex::new(file))
        .try_init();
}
