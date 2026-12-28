//! `TALARIA_DEMO=1`: fills the window with canned sessions through the real reducers, with no gateway.
//! For looking at the interface (and taking screenshots) without touching a Hermes profile.

use serde_json::{json, Value};
use talaria_gateway::{
    rpc::EventFrame,
    supervisor::{ConnState, Msg},
};
use talaria_protocol::types::RuntimeDescribeResult;
use tokio::sync::mpsc::UnboundedSender;

use crate::backend::UiUpdate;

const HANDSHAKE: &str = include_str!("../../talaria-gateway/tests/fixtures/handshake.v0.23.5.json");

fn ev(session: &str, kind: &str, payload: Value) -> Msg {
    Msg::Event {
        frame: EventFrame {
            kind: kind.into(),
            payload,
            session_id: Some(session.into()),
            seq: None,
            replay_epoch: None,
            authority_epoch: None,
            execution_generation: Some(1),
            admission_id: None,
        },
        replayed: false,
    }
}

fn row(id: &str, title: &str, preview: &str, active: f64, pinned: bool, running: bool) -> Value {
    // A few model families, so model icons have something to show.
    let model = match id {
        "work" | "plan" => "kimi-k3",
        "refac" => "qwen/qwen3.8-27b",
        "bad" => "claude-haiku-5-5",
        _ => "claude-sonnet-5-5",
    };
    json!({
        "session_id": id, "id": id, "title": title, "source": "tui", "started_at": 1.0,
        "message_count": 6, "running": running, "last_active_at": active, "pinned": pinned,
        "preview": preview, "model": model, "cwd": "/Users/demo/code/uploader"
    })
}

/// Projects as a real gateway's `projects.tree` and `projects.project_sessions` shape them (made-up
/// names and paths). `TALARIA_DEMO=project` also navigates into Kraft.
fn demo_projects(s: &mut talaria_core::app::AppState) {
    let sess = |id: &str, title: &str, at: f64| json!({ "id": id, "title": title, "last_active": at, "archived": false, "message_count": 4, "model": "claude-sonnet-5-5[1m]" });
    let node = |id: &str,
                label: &str,
                icon: Value,
                color: Value,
                auto: bool,
                count: u64,
                preview: Value| {
        json!({ "id": id, "label": label, "icon": icon, "color": color, "isAuto": auto,
                "isNoProject": id == talaria_core::projects::NO_PROJECT, "path": null,
                "sessionCount": count, "lastActive": 9.0, "repos": [], "previewSessions": preview })
    };
    // Demo times are small numbers: without this the first tree would dismiss every session as idle.
    s.cards_seeded = true;
    // A dismissed session stays off Kraft's card (it is still listed inside the project).
    s.dismissed_sessions.insert("k5".into(), 2.0);
    // `TALARIA_DEMO_HIDDEN=1`: the notes folder group is hidden (the overview's last line lists it).
    if std::env::var_os("TALARIA_DEMO_HIDDEN").is_some() {
        s.hidden_groups.insert("/Users/demo/notes".into());
    }
    // `TALARIA_DEMO_OWN_ICON=<name>`: Kraft wears an icon Hermes Desktop cannot draw (Atlas too, so
    // the picker's "In use" row shows), with Desktop's closest kept in Hermes.
    if let Ok(icon) = std::env::var("TALARIA_DEMO_OWN_ICON") {
        use talaria_core::icon_catalog::ProjectIcon;
        let own = |icon: &str, hermes: &str| ProjectIcon {
            icon: icon.to_owned(),
            hermes: Some(hermes.to_owned()),
        };
        s.project_icons
            .insert("p_kraft".into(), own(&icon, "rocket"));
        s.project_icons
            .insert("p_atlas".into(), own("satellite-dish", "globe"));
    }
    s.set_projects(&json!({ "active_id": "p_kraft", "projects": [
        node("p_kraft", "Kraft", json!("rocket"), json!("hsl(210 70% 60%)"), false, 6,
             json!([sess("ask", "Add retry to the uploader", 9.0), sess("bad", "Fix flaky CI test", 8.0),
                    sess("k3", "Design the sync protocol", 4.0), sess("k4", "Landing page copy", 3.0),
                    sess("k5", "Fix the signup form", 2.0)])),
        node("p_atlas", "Atlas", json!("globe"), json!("hsl(150 55% 50%)"), false, 1,
             json!([sess("work", "Summarize the Q3 report", 7.0)])),
        node("/Users/demo/notes", "notes", Value::Null, Value::Null, true, 2,
             json!([sess("plan", "Plan the kitchen remodel", 6.0)])),
        node(talaria_core::projects::NO_PROJECT, "Home", Value::Null, Value::Null, false, 3, json!([])),
    ]}));
    // Kraft's folders, so the demo terminals land in it.
    if let Some(k) = s
        .projects
        .as_mut()
        .and_then(|ps| ps.iter_mut().find(|p| p.id == "p_kraft"))
    {
        k.path = Some("/w/kraft".into());
        k.folders = vec!["/w/kraft".into(), "/w/kraft-web".into()];
        // With TALARIA_SHOW_TERMINAL, a real Talaria terminal opened in /tmp/kraft joins Kraft.
        if std::env::var_os("TALARIA_SHOW_TERMINAL").is_some() {
            k.folders.push("/tmp/kraft".into());
        }
    }
    if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "project") {
        s.enter_project(Some("p_kraft".into()));
        let lane = |id: &str, label: &str, main: bool, sessions: Value| {
            let path = match id {
                "m" => "/w/kraft",
                "f" => "/w/kraft-sync",
                _ => "/w/kraft-web",
            };
            json!({ "id": id, "label": label, "isMain": main, "isGit": true, "path": path, "sessions": sessions })
        };
        s.set_project_detail("p_kraft", &json!({ "project": {
            "id": "p_kraft", "label": "Kraft", "icon": "rocket", "color": "hsl(210 70% 60%)",
            "isAuto": false, "isNoProject": false, "sessionCount": 5, "lastActive": 9.0, "previewSessions": [],
            "repos": [
                { "id": "/w/kraft", "label": "kraft", "path": "/w/kraft", "groups": [
                    lane("m", "main", true, json!([sess("ask", "Add retry to the uploader", 9.0),
                                                   sess("bad", "Fix flaky CI test", 8.0)])),
                    lane("f", "feat/sync", false, json!([sess("k3", "Design the sync protocol", 4.0)])) ] },
                { "id": "/w/kraft-web", "label": "kraft-web", "path": "/w/kraft-web", "groups": [
                    lane("w", "main", true, json!([sess("k4", "Landing page copy", 3.0),
                                                   sess("k5", "Fix the signup form", 2.0)])) ] }
            ] } }));
    }
}

/// Kraft's Rex terminals: Claude Code waiting for approval, a build running, a quiet shell.
fn demo_terminals() -> talaria_rex::Terminals {
    let term = |block: &str, title: &str, cwd: &str, record: Value| {
        let mut t = talaria_rex::Terminal::new(block, "session:kraft");
        t.title = title.into();
        t.cwd = Some(cwd.into());
        t.set_records(&json!({ "records": [record] }));
        t
    };
    talaria_rex::Terminals {
        list: vec![
            term(
                "block:claude",
                "claude",
                "/w/kraft",
                json!({ "id": "", "state": "blocked", "kind": "permission",
                 "effective_app": "claude-code", "msg": "Allow cargo publish --dry-run?", "updated_at": "2" }),
            ),
            term(
                "block:build",
                "build",
                "/w/kraft-web",
                json!({ "id": "", "state": "working",
                 "effective_app": "watch", "msg": "Rebuilding the site", "updated_at": "2" }),
            ),
            term(
                "block:shell",
                "zsh",
                "/w/kraft/crates/core",
                json!({ "id": "", "state": "idle", "updated_at": "1" }),
            ),
        ],
    }
}

/// `TALARIA_DEMO_TOOL=1` gives Kraft a made-up dev-environment tool (ADR 0015), pinned;
/// `TALARIA_DEMO_TOOL=unpinned` shows the choice of copies and the build instead.
/// `TALARIA_DEMO_TOOL_UP=1|0` says its running check passed or failed (logs and the shell show only
/// when it passed).
fn demo_tools(ui: &UnboundedSender<UiUpdate>) {
    use talaria_core::project_tools::{Candidate, Config};
    let Ok(mode) = std::env::var("TALARIA_DEMO_TOOL") else {
        return;
    };
    let config = Config::parse(
        r#"{ "tools": [ { "id": "devenv", "name": "Dev environment", "marker": "devenv/project.env",
          "program": { "name": "devenv", "version": ["version"],
                       "build": { "source": "../platform/devenv", "argv": ["go", "install", "./cmd/devenv"] } },
          "running": ["running"],
          "actions": [
            { "id": "up", "label": "Start", "role": "start", "argv": ["up"] },
            { "id": "restart", "label": "Restart", "role": "restart", "argv": ["restart"] },
            { "id": "down", "label": "Stop", "role": "stop", "argv": ["down"] },
            { "id": "logs-web", "label": "Follow web logs", "role": "logs", "argv": ["logs", "-f", "web"], "when_running": true },
            { "id": "logs-worker", "label": "Follow worker logs", "role": "logs", "argv": ["logs", "-f", "worker"], "when_running": true },
            { "id": "attach", "label": "Open a shell inside", "role": "attach", "argv": ["shell"], "when_running": true },
            { "id": "check", "label": "Check setup", "role": "check", "argv": ["doctor"] }
          ] } ] }"#,
    );
    let pinned = mode != "unpinned";
    use talaria_core::project_tools::Run;
    // `stale`: a start that worked but warned the program is older than its source; `running` and
    // `failed`: a start under way, and one that failed with its last line.
    let run = match mode.as_str() {
        "stale" => Some(Run::Done {
            label: "Start".into(),
            warnings: vec!["warning: devenv is older than its source; rebuild it".into()],
        }),
        "running" => Some(Run::Running {
            label: "Start".into(),
        }),
        "failed" => Some(Run::Failed {
            label: "Start".into(),
            last_line: "error: port 5432 is already in use".into(),
            terminal_label: "Start · Kraft".into(),
            command: "'/bin/echo' 'up'".into(),
        }),
        _ => None,
    };
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        t.config = Some(config);
        // Any executable stands in for the program: the demo never runs it.
        if pinned {
            t.pins.insert("devenv".into(), "/bin/echo".into());
        } else {
            t.candidates.insert(
                "devenv".into(),
                vec![Candidate {
                    path: "/Users/demo/go/bin/devenv".into(),
                    version: Some("devenv 2.4.1".into()),
                }],
            );
        }
        t.roots.insert(
            "/w/kraft".into(),
            Some(("devenv".into(), "/w/kraft".into())),
        );
        if let Some(run) = run {
            t.runs.insert("/w/kraft".into(), run);
        }
        if let Ok(up) = std::env::var("TALARIA_DEMO_TOOL_UP") {
            t.up.insert("/w/kraft".into(), up == "1");
        }
    })));
}

pub fn run(ui: UnboundedSender<UiUpdate>) {
    let mode = std::env::var("TALARIA_DEMO").unwrap_or_default();
    // Model icons: the makers' logos by default, and one Claude model with an icon of its own.
    let mut icons = talaria_core::model_icons::ModelIcons::default();
    icons.set_model("claude-haiku-5-5", Some("zap"));
    let _ = ui.send(UiUpdate::ModelIcons(icons));
    // `TALARIA_DEMO_EDITOR=<path>` shows an editor as chosen (`TALARIA_DEMO=editor` for its screen).
    if let Some(p) = std::env::var_os("TALARIA_DEMO_EDITOR") {
        let _ = ui.send(UiUpdate::Editor(talaria_core::code_editors::EditorView {
            program: Some(p.into()),
            ..Default::default()
        }));
    }
    // `TALARIA_DEMO=phone`: a made-up link, code and phone.
    if mode == "phone" && std::env::var_os("TALARIA_DEMO_PHONE").is_none() {
        let _ = ui.send(UiUpdate::Phone(Box::new(|p| {
            use talaria_core::phone::{Code, Config, Link, View};
            let config = r#"{"enabled":true,"devices":[
                {"id":"a","name":"My iPhone","hash":"","added":0},
                {"id":"b","name":"Old iPhone","hash":"","added":0}]}"#;
            *p = View {
                config: Config::parse(config),
                link: Link::Ready("100.64.0.1:7433".into()),
                code: Some(Code::new(u32::MAX.into())),
                connected: ["a".to_owned()].into(),
            };
        })));
    }
    // `TALARIA_DEMO=voice`: Settings → Voice with made-up voices (`TALARIA_DEMO_VOICE_BASIC=1`: only basic
    // ones); `TALARIA_DEMO_VOICE=listening|speaking|draft|failed`: the conversation's strip.
    if mode == "voice" {
        let _ = ui.send(UiUpdate::Voice(Box::new(|v| {
            use talaria_core::voice::{
                settings::{Phase, Practice, Tier, Voice},
                words::Said,
            };
            let voice = |id: &str, name: &str, tier| Voice {
                id: id.into(),
                name: name.into(),
                language: "en-US".into(),
                tier,
            };
            v.config.enabled = true;
            v.voices = vec![
                voice("ava", "Ava (Premium)", Tier::Premium),
                voice("evan", "Evan (Enhanced)", Tier::Enhanced),
                voice("samantha", "Samantha", Tier::Basic),
            ];
            if std::env::var_os("TALARIA_DEMO_VOICE_BASIC").is_some() {
                v.voices.drain(..2);
            }
            v.practice = Some(Some(Practice {
                text: "Run it.".into(),
                said: Said::Allow,
                sure: true,
            }));
            if let Ok(strip) = std::env::var("TALARIA_DEMO_VOICE") {
                v.practice = None;
                if strip == "failed" {
                    v.note = Some(
                        "Talaria may not use the microphone. Allow it in System Settings → Privacy & \
                         Security → Microphone."
                            .into(),
                    );
                    return;
                }
                v.line = Some("Kraft backups finished.".into());
                v.phase = match strip.as_str() {
                    "listening" => Phase::Listening,
                    "draft" => Phase::Quiet,
                    _ => Phase::Speaking,
                };
                if strip == "draft" {
                    v.draft = Some((
                        "Kraft backups".into(),
                        "run the tests in the backup project".into(),
                    ));
                }
            }
        })));
    }
    // A made-up buddy: `TALARIA_DEMO_BUDDY=1` registers it (`TALARIA_DEMO=buddy` without it shows the
    // screen before).
    if std::env::var_os("TALARIA_DEMO_BUDDY").is_some() {
        let _ = ui.send(UiUpdate::Buddy(Box::new(|b| {
            use talaria_core::buddy::{Character, Config, Link, Mood};
            let mut c = Config {
                url: Some("http://buddy.local".into()),
                ..Config::default()
            };
            for (id, name) in [
                ("alley_cat", "Alley Cat"),
                ("cyclops", "Cyclops"),
                ("kawaii_pet", "Kawaii Pet"),
            ] {
                c.characters.extend(Character::new(id, name, None));
            }
            let mut look = Mood::Approval.default_look();
            look.steps[2].intensity = 80;
            c.looks.set(Mood::Approval, look);
            // Made-up faces (plain shapes, made the way real ones are) on two sessions and a terminal.
            let dir =
                std::env::temp_dir().join(format!("talaria-demo-faces-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&dir);
            for (i, (id, rgb)) in [
                ("alley_cat", [230, 140, 40]),
                ("cyclops", [70, 160, 220]),
                ("kawaii_pet", [220, 90, 170]),
            ]
            .into_iter()
            .enumerate()
            {
                let pic = image::RgbaImage::from_fn(240, 240, |x, y| {
                    let (dx, dy) = (x as i32 - 120, y as i32 - 120);
                    let eye = |ex: i32| (x as i32 - ex).pow(2) + (y as i32 - 100).pow(2) < 220;
                    if eye(90) && i != 1 || eye(150) && i != 1 || i == 1 && eye(120) {
                        image::Rgba([20, 20, 30, 255])
                    } else if dx * dx + dy * dy < 110 * 110 {
                        image::Rgba([rgb[0], rgb[1], rgb[2], 255])
                    } else {
                        image::Rgba([0, 0, 0, 0])
                    }
                });
                let mut png = std::io::Cursor::new(Vec::new());
                if pic.write_to(&mut png, image::ImageFormat::Png).is_ok() {
                    if let Some(icon) = crate::buddy::face_icon(png.get_ref()) {
                        let path = dir.join(format!("{id}.face.png"));
                        if std::fs::write(&path, icon).is_ok() {
                            b.faces.insert(id.to_owned(), path);
                        }
                    }
                }
            }
            use talaria_core::buddy::{session_key, terminal_key};
            c.assigned
                .insert(session_key("default", "ask"), "alley_cat".into());
            c.assigned
                .insert(session_key("default", "bad"), "cyclops".into());
            c.assigned
                .insert(terminal_key("talaria:demo"), "kawaii_pet".into());
            (b.config, b.link) = (std::sync::Arc::new(c), Link::Connected);
        })));
    }
    let focus = match mode.as_str() {
        "archived" => Some(talaria_core::projects::Focus::Archived),
        "artifacts" => Some(talaria_core::projects::Focus::Artifacts),
        "projects" | "project" | "mcp-app" => Some(talaria_core::projects::Focus::Projects),
        _ => None,
    };
    if let Some(focus) = focus {
        let _ = ui.send(UiUpdate::View(talaria_core::projects::ViewPrefs {
            focus,
            ..Default::default()
        }));
        let _ = ui.send(UiUpdate::Rex(Box::new(|v| v.set(demo_terminals()))));
        // `TALARIA_DEMO_UNSEEN=1`: a Claude Code terminal finishes after launch, not looked at.
        if std::env::var_os("TALARIA_DEMO_UNSEEN").is_some() {
            let _ = ui.send(UiUpdate::Rex(Box::new(|v| {
                let mut ts = demo_terminals();
                let mut t = talaria_rex::Terminal::new("block:review", "session:kraft");
                t.title = "claude".into();
                t.cwd = Some("/w/kraft/docs".into());
                t.set_records(&json!({ "records": [{ "id": "", "state": "done",
                    "effective_app": "claude-code", "updated_at": "3" }] }));
                ts.list.push(t);
                v.set(ts);
            })));
        }
        // `TALARIA_DEMO_MENU=terminal`: one of Talaria's own terminals, its ⋯ menu open.
        if std::env::var("TALARIA_DEMO_MENU").as_deref() == Ok("terminal") {
            let _ = ui.send(UiUpdate::Rex(Box::new(|v| {
                let mut t = talaria_rex::Terminal::new("talaria:demo", "talaria");
                t.title = "zsh".into();
                t.cwd = Some("/w/kraft".into());
                t.panes = vec!["demo".into(), "demo2".into()];
                v.set_embedded(talaria_rex::Terminals { list: vec![t] });
            })));
        }
        demo_tools(&ui);
        if std::env::var_os("TALARIA_SHOW_TERMINAL").is_some() {
            crate::backend::start_embedded(ui.clone());
        }
    }
    let frames: Vec<Value> = serde_json::from_str(HANDSHAKE).expect("handshake fixture");
    let runtime: RuntimeDescribeResult =
        serde_json::from_value(frames[4]["frame"]["result"].clone())
            .expect("runtime.describe result");
    let rows: Vec<talaria_protocol::types::CanonicalSessionListRow> =
        serde_json::from_value(json!([
            row("ask", "Add retry to the uploader", "", 9.0, false, true),
            row("bad", "Fix flaky CI test", "", 8.0, false, false),
            row("work", "Summarize the Q3 report", "", 7.0, false, true),
            row(
                "plan",
                "Plan the kitchen remodel",
                "Cabinets first, then the island…",
                6.0,
                true,
                false
            ),
            row(
                "refac",
                "Refactor the session store",
                "Split the reducer from the cache.",
                5.0,
                false,
                false
            ),
            row(
                "poem",
                "Write a limerick about Rust",
                "There once was a borrow checker…",
                4.0,
                false,
                false
            ),
        ]))
        .expect("demo rows");

    let send = |f: Box<dyn FnOnce(&mut talaria_core::app::AppState) + Send>| {
        let _ = ui.send(UiUpdate::from_box(f));
        // After the first state (the connection), once.
        static ARTIFACTS: std::sync::Once = std::sync::Once::new();
        ARTIFACTS.call_once(|| demo_artifacts(&ui));
    };
    send(Box::new(move |s| {
        let _ = s.apply(Msg::State(ConnState::Connected {
            runtime: Box::new(runtime),
        }));
        let g = s.begin_list_refresh();
        let old: Vec<talaria_protocol::types::CanonicalSessionListRow> =
            serde_json::from_value(json!([
                row("old1", "Draft the vendor email", "", 1.0, false, false),
                row(
                    "old2",
                    "Old spike: websocket fan-out",
                    "",
                    0.5,
                    false,
                    false
                )
            ]))
            .expect("archived rows");
        let mut rows = rows.clone();
        let mut run = |id: &str, title: &str, preview: &str, at: f64| {
            let mut r = row(id, title, preview, at, false, false);
            r["source"] = json!("cron");
            rows.push(serde_json::from_value(r).expect("cron row"));
        };
        run(
            "run1",
            "Morning summary",
            "3 unread threads need a reply; the vendor invoice is due Friday.",
            9.5,
        );
        run("run2", "Morning summary", "Nothing urgent overnight.", 3.0);
        // Kraft's morning jobs: working in its folders, so their latest results show in the project.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        let mut kraft_run = |id: &str, title: &str, reply: &str, at: f64| {
            let mut r = row(id, title, "", at, false, false);
            r["source"] = json!("cron");
            r["cwd"] = json!("/w/kraft");
            r["last_reply"] = json!(reply);
            rows.push(serde_json::from_value(r).expect("cron row"));
        };
        kraft_run(
            "cron_a41f09_20261201_070000",
            "Kraft health check",
            "Yesterday: all green.",
            now - 26.0 * 3600.0,
        );
        kraft_run(
            "cron_a41f09_20261202_070000",
            "Kraft health check",
            "API p95 412 ms (up from 180 ms). Error rate 0.4%. 1 failed deploy: kraft-web 2.14.1, rolled back. Disk on db-1 at 81%.",
            now - 2.0 * 3600.0,
        );
        kraft_run(
            "cron_7c22d1_20261202_060000",
            "Kraft backups",
            "Nightly snapshot finished in 14 min; restore test passed.",
            now - 3.0 * 3600.0,
        );
        s.inbox_seen = Some(5.0);
        s.apply_lists(g, &rows, &[], &old);
        if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "manage") {
            demo_manage(s);
        }
        demo_projects(s);
        // `TALARIA_DEMO_UNSEEN=1`: turns that finished while the user looked elsewhere.
        if std::env::var_os("TALARIA_DEMO_UNSEEN").is_some() {
            s.unseen.extend(["refac".to_owned(), "k3".to_owned()]);
        }
        // `TALARIA_DEMO=confirm`: a model pick Hermes wants confirmed, worded as its guard words it.
        if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "confirm") {
            s.session_mut("ask").model_confirm = Some(talaria_core::session::ModelConfirm {
                title: "Large Context Switch Warning".into(),
                message:
                    "This session holds ~150,000 tokens of context. Switching models re-reads all \
                          of it on the new model's prices at the next message."
                        .into(),
                token: "demo".into(),
                model: "claude-opus-5-5".into(),
                provider: "anthropic".into(),
            });
        }
        // `TALARIA_DEMO=slash`: "/mo" typed in the open session, with the gateway's real-shaped answer.
        if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "slash") {
            let cand = |t: &str, m: &str| talaria_gateway::slash::Candidate {
                text: t.into(),
                display: format!("/{t}"),
                meta: m.into(),
                kind: Some("command".into()),
            };
            s.drafts.insert("ask".into(), "/mo".into());
            s.slash = Some(talaria_core::app::SlashMenu {
                session_id: "ask".into(),
                text: "/mo".into(),
                seq: 1,
                completions: talaria_gateway::slash::Completions {
                    replace_from: 1,
                    items: vec![
                        cand(
                            "model",
                            "Switch model (session-scoped; --global to persist)",
                        ),
                        cand("moa", "Run one prompt through the Mixture of Agents preset"),
                        cand("memory", "Review pending memory writes / toggle memory"),
                    ],
                },
            });
        }
        let prov = |slug: &str, name: &str, models: &[&str]| talaria_core::app::ProviderModels {
            slug: slug.into(),
            name: name.into(),
            models: models.iter().map(|m| (*m).to_owned()).collect(),
            warning: None,
        };
        s.model_options = Some(talaria_core::app::ModelOptions {
            model: "claude-sonnet-5-5".into(),
            provider: "anthropic".into(),
            providers: vec![
                prov(
                    "anthropic",
                    "Anthropic",
                    &[
                        "claude-fable-5-2",
                        "claude-opus-5-5",
                        "claude-sonnet-5-5",
                        "claude-haiku-5-5",
                    ],
                ),
                prov(
                    "openrouter",
                    "OpenRouter",
                    &["openai/gpt-5", "google/gemini-3-pro"],
                ),
            ],
        });
        s.manage.cron_models = s.model_options.clone();
        s.models.set_provider("anthropic", true);
    }));

    // A failed session and a working one, so the sidebar shows their markers.
    for m in [
        ev("bad", "message.start", json!({ "turn_id": "b1" })),
        ev(
            "bad",
            "message.complete",
            json!({ "status": "error", "error": "provider timeout" }),
        ),
        ev("work", "message.start", json!({ "turn_id": "w1" })),
    ] {
        send(Box::new(move |s| {
            let _ = s.apply(m);
        }));
    }

    // The open session: a streamed turn with reasoning, tools (done, failed, running), and an approval.
    let md = "I'll add exponential backoff around the upload call.\n\n```rust\nasync fn upload_with_retry(c: &Client, body: Bytes) -> Result<()> {\n    let mut delay = Duration::from_millis(200);\n    for attempt in 0..5 {\n        match c.put(body.clone()).await {\n            Ok(_) => return Ok(()),\n            Err(e) if attempt < 4 && e.is_transient() => sleep(delay).await,\n            Err(e) => return Err(e),\n        }\n        delay *= 2;\n    }\n    unreachable!()\n}\n```\n\nThen I'll run the tests: **retry on 503** and **give up after five tries**. A long paragraph has to wrap at the reading width rather than run off the window: the delay doubles from 200 ms on each transient failure, a 4xx answer is returned at once because sending the same body again cannot fix it, and after the fifth try the last error goes back to the caller unchanged.\n\n1. Retries:\n   - Transient errors (timeouts, connection resets, 502, 503 and 504) are retried with the delay doubling each time, up to five attempts in all.\n   - Everything else is returned at once.";
    let msgs = vec![
        ev("ask", "message.start", json!({ "turn_id": "t1" })),
        ev(
            "ask",
            "reasoning.delta",
            json!({ "text": "The uploader has no retry. A 503 should be retried; a 400 should not." }),
        ),
        ev(
            "ask",
            "tool.start",
            json!({ "tool_id": "t-read", "name": "read_file", "context": "src/uploader.rs", "args": { "path": "src/uploader.rs", "limit": 80 } }),
        ),
        ev(
            "ask",
            "tool.complete",
            json!({ "tool_id": "t-read", "name": "read_file", "duration_s": 0.04, "summary": "80 lines", "result_text": "pub struct Uploader {\n    client: Client,\n}\n\nimpl Uploader {\n    pub async fn put(&self, body: Bytes) -> Result<()> {\n        self.client.put(body).await\n    }\n}" }),
        ),
        ev(
            "ask",
            "message.delta",
            json!({ "text": md, "turn_id": "t1", "segment": 0, "offset": 0 }),
        ),
        ev(
            "ask",
            "message.interim",
            json!({ "text": md, "already_streamed": true, "turn_id": "t1", "segment": 0 }),
        ),
        ev(
            "ask",
            "tool.start",
            json!({ "tool_id": "t-test", "name": "shell", "context": "cargo test -p uploader", "args": { "command": "cargo test -p uploader" } }),
        ),
        ev(
            "ask",
            "tool.complete",
            json!({ "tool_id": "t-test", "name": "shell", "duration_s": 12.6, "summary": "1 failed", "result": { "error": "test retry_gives_up_after_five ... FAILED\nassertion `left == right` failed: left: 6, right: 5" } }),
        ),
        ev(
            "ask",
            "tool.start",
            json!({ "tool_id": "t-edit", "name": "edit_file", "context": "src/uploader.rs" }),
        ),
        ev(
            "ask",
            "plugin.card",
            json!({ "plugin_id": "ci-watch", "card_id": "run-4812", "text": "**CI** on `main`: 1 job failed (`test-macos`). The other 11 passed." }),
        ),
        ev(
            "ask",
            "approval.request",
            json!({ "prompt_id": "p1", "command": "cargo test -p uploader -- --nocapture", "choices": ["Allow once", "Always for this session", "Deny"] }),
        ),
    ];
    // `TALARIA_DEMO=clarify`: a question with long choices, in place of the approval.
    let mut msgs = msgs;
    if std::env::var("TALARIA_DEMO").as_deref() == Ok("clarify") {
        msgs.pop();
        msgs.push(ev(
            "ask",
            "clarify.request",
            json!({ "prompt_id": "q1", "kind": "clarify", "multi_select": false,
                    "question": "Retry design doc, scope: which options should it compare?",
                    "choices": [
                        "Three: fixed delay, exponential backoff, and exponential backoff with jitter plus a retry budget per client (Recommended)",
                        "Only the two in the action item: fixed delay and exponential backoff",
                        "All of the above, plus circuit breaking at the load balancer"
                    ] }),
        ));
    }
    for m in msgs {
        send(Box::new(move |s| {
            let _ = s.apply(m);
        }));
    }
    // A second profile with a session waiting on the user, so the switcher shows its marker.
    let _ = ui.send(UiUpdate::Profiles(
        None,
        vec![
            talaria_core::app::ProfileInfo {
                name: "default".into(),
                is_default: true,
                model: Some("claude-sonnet-5-5".into()),
                provider: None,
                machine: None,
            },
            talaria_core::app::ProfileInfo {
                name: "work".into(),
                is_default: false,
                model: None,
                provider: None,
                machine: None,
            },
        ],
    ));
    let work_rows: Vec<talaria_protocol::types::CanonicalSessionListRow> = serde_json::from_value(
        json!([row("w-ask", "Draft the vendor email", "", 5.0, false, true)]),
    )
    .expect("work rows");
    let work_event = ev(
        "w-ask",
        "approval.request",
        json!({ "prompt_id": "wp1", "command": "send_email", "choices": ["once", "deny"], "execution_generation": 1 }),
    );
    let _ = ui.send(UiUpdate::State {
        profile: "work".into(),
        apply: Box::new(move |s| {
            let _ = s.apply(work_event);
            let g = s.begin_list_refresh();
            s.apply_list(g, &work_rows);
        }),
    });

    // Two SSH remotes: one connected with a profile, one that cannot be reached, so the sidebar groups by
    // machine and the Machines screen shows both states (`TALARIA_DEMO=machines` opens it).
    let host = |name: &str, alias: &str, auto: bool| talaria_core::machines::SshHost {
        name: name.into(),
        alias: alias.into(),
        hermes: None,
        hermes_home: None,
        auto_connect: auto,
    };
    let _ = ui.send(UiUpdate::Machines(
        vec![
            host("Lab box", "lab", true),
            host("GPU server", "gpu", false),
        ],
        vec!["lab".into(), "gpu".into(), "buildbox".into(), "nas".into()],
    ));
    let _ = ui.send(UiUpdate::Profiles(
        Some("lab".into()),
        vec![talaria_core::app::ProfileInfo {
            name: "default".into(),
            is_default: true,
            model: Some("hermes-4-405b".into()),
            provider: None,
            machine: None,
        }],
    ));
    let handshake: Vec<Value> = serde_json::from_str(HANDSHAKE).expect("handshake fixture");
    let runtime: RuntimeDescribeResult =
        serde_json::from_value(handshake[4]["frame"]["result"].clone()).expect("runtime");
    let _ = ui.send(UiUpdate::State {
        profile: "default@lab".into(),
        apply: Box::new(move |s| {
            let _ = s.apply(Msg::State(ConnState::Connected {
                runtime: Box::new(runtime),
            }));
        }),
    });
    let _ = ui.send(UiUpdate::State {
        profile: "default@gpu".into(),
        apply: Box::new(|s| {
            let _ = s.apply(Msg::State(ConnState::Reconnecting {
                attempt: 3,
                delay: std::time::Duration::from_secs(8),
                reason: Some("GPU server cannot be reached over SSH right now.".into()),
            }));
        }),
    });
    if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "machines") {
        send(Box::new(|s| {
            s.show_panel(Some(talaria_core::manage::Panel::Machines))
        }));
    }

    // Markdown everywhere and pictures with a message (`TALARIA_DEMO=markdown`): a typed message with
    // three kinds of picture, a reply with a table and a task list, reasoning, and a staged chip.
    if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "markdown") {
        // A made-up picture, drawn here: a demo carries no file of its own.
        let shot =
            std::env::temp_dir().join(format!("talaria-demo-picture-{}.png", std::process::id()));
        let _ = image::RgbImage::from_fn(320, 200, |x, y| {
            image::Rgb([(40 + x / 3) as u8, (60 + y / 2) as u8, 160])
        })
        .save(&shot);
        let reply = "Here is where each **retry** setting stands:\n\n| Setting | Now | Proposed |\n|:--|--:|:-:|\n| Tries | 3 | `5` |\n| First wait | 100 ms | 200 ms |\n| Jitter | off | **on** |\n\nNext steps:\n\n- [x] Read the failing test\n- [ ] Change the backoff\n- [ ] Run the suite again\n\n> Jitter keeps many clients from retrying together.\n\n| Run | Started | Finished | Tries | Longest wait | Error handed back to the caller | Notes from the run |\n|--|--|--|--|--|--|--|\n| 1 | 09:00:01 | 09:00:07 | 5 | 3.2 s | connection reset by peer while sending the body | retried after every transient failure |";
        send(Box::new(move |s| {
            let v = s.session_mut("md");
            v.title = Some("Markdown and pictures".into());
            v.model = Some("claude-sonnet-5-5".into());
            let stored = "Why does this **fail**? Steps:\n1. run `cargo test`\n2. see the screenshot\nThanks\n@image:/h/cache/images/upload_demo.png\ndata:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2nL8AAAAASUVORK5CYII=\n@image:/h/cache/images/upload_other.png";
            let (text, pictures) = talaria_core::pictures::split(stored);
            v.sent_pictures
                .insert("upload_demo.png".into(), shot.clone());
            v.transcript.push_user_with(
                &text,
                pictures,
                talaria_core::transcript::Delivery::Persisted,
                None,
            );
            v.link_pictures();
            v.attached(talaria_core::session::Attachment {
                name: "screenshot.png".into(),
                path: "/h/cache/images/upload_next.png".into(),
                mime: "image/png".into(),
                source: Some(shot),
            });
        }));
        let msgs = vec![
            ev(
                "md",
                "reasoning.delta",
                json!({ "text": "The test expects **five** tries; the code makes `3`.\n\n- check backoff\n- check jitter" }),
            ),
            ev("md", "message.start", json!({ "turn_id": "m1" })),
            ev(
                "md",
                "message.delta",
                json!({ "text": reply, "turn_id": "m1", "segment": 0, "offset": 0 }),
            ),
            ev(
                "md",
                "message.interim",
                json!({ "text": reply, "already_streamed": true, "turn_id": "m1", "segment": 0 }),
            ),
            ev(
                "md",
                "message.complete",
                json!({ "text": reply, "turn_id": "m1" }),
            ),
        ];
        for m in msgs {
            send(Box::new(move |s| {
                let _ = s.apply(m);
            }));
        }
        send(Box::new(|s| {
            s.select("md");
            let v = s.session_mut("md");
            let keys: Vec<_> = v
                .transcript
                .rows
                .iter()
                .filter_map(|r| match r {
                    talaria_core::transcript::Row::Reasoning { key, .. } => Some(*key),
                    _ => None,
                })
                .collect();
            for k in keys {
                v.toggle_expanded(k);
            }
        }));
        return;
    }
    // A short session of code in several languages, for checking syntax colours (`TALARIA_DEMO=code`).
    if std::env::var("TALARIA_DEMO").is_ok_and(|v| v == "code") {
        let text = "Here is the retry in three forms.\n\n```rust\n// retry with backoff\nfn delay(n: u32) -> Duration {\n    Duration::from_millis(200 * 2u64.pow(n))\n}\n```\n\n```python\ndef delay(n: int) -> float:\n    # seconds\n    return 0.2 * 2 ** n\n```\n\n```json\n{ \"retries\": 5, \"backoff\": \"exponential\", \"jitter\": true }\n```\n\nAll three double the wait after each failure, starting at 200 milliseconds, so five tries take a little over six seconds in all before the last error is handed back to the caller unchanged.\n\nJitter spreads retries from many clients so they do not arrive together and overload the server again the moment it recovers, which is why the JSON form turns it on.\n\nJitter spreads retries from many clients so they do not arrive together and overload the server again the moment it recovers, which is why the JSON form turns it on.\n\nJitter spreads retries from many clients so they do not arrive together and overload the server again the moment it recovers, which is why the JSON form turns it on.\n\nA reply that ends on a long paragraph must still show its last line above the composer when the transcript follows the end: the delay doubles from 200 ms on each transient failure, a 4xx answer is returned at once because sending the same body again cannot fix it, and after the fifth try the error goes back unchanged. THE LAST LINE.";
        // A long question that wraps over several lines, followed by the reply (it must not overlap).
        send(Box::new(|s| {
            s.session_mut("code").transcript.push_user(
                "Look at the uploader's retry code and rewrite it so a reader who has not seen the earlier discussion can follow it. These questions might need more digging into alternatives, and it all starts with the answers to a few key questions about backoff, jitter and which errors are worth retrying at all.",
                talaria_core::transcript::Delivery::Persisted,
                None,
            );
            // A stored message: Branch and Rewind are offered on hover (`TALARIA_DEMO_HOVER=1` shows them).
            if let Some(talaria_core::transcript::Row::User { message_id, .. }) =
                s.session_mut("code").transcript.rows.last_mut()
            {
                *message_id = Some(1);
            }
        }));
        let msgs = vec![
            ev("code", "message.start", json!({ "turn_id": "c1" })),
            ev(
                "code",
                "message.delta",
                json!({ "text": text, "turn_id": "c1", "segment": 0, "offset": 0 }),
            ),
            ev(
                "code",
                "message.interim",
                json!({ "text": text, "already_streamed": true, "turn_id": "c1", "segment": 0 }),
            ),
        ];
        for m in msgs {
            send(Box::new(move |s| {
                let _ = s.apply(m);
            }));
        }
        send(Box::new(|s| {
            s.select("code");
            let v = s.session_mut("code");
            v.title = Some("Retry examples".into());
            // `TALARIA_DEMO_ROWS=<n>`: the exchange repeated, to measure a long conversation.
            let n = std::env::var("TALARIA_DEMO_ROWS")
                .ok()
                .and_then(|n| n.parse::<u64>().ok())
                .unwrap_or(0);
            let base = v.transcript.rows.clone();
            for i in 1..=n {
                for (j, mut r) in base.iter().cloned().enumerate() {
                    use talaria_core::transcript::Row;
                    if let Row::User { key, .. } | Row::Assistant { key, .. } = &mut r {
                        key.0 = 1_000 + i * 10 + j as u64;
                    }
                    v.transcript.rows.push(r);
                }
            }
            v.model = Some("claude-sonnet-5-5".into());
        }));
        return;
    }
    // A docked terminal (`TALARIA_PANES`) leaves the conversation on screen.
    let show_terminal = std::env::var_os("TALARIA_SHOW_TERMINAL").is_some()
        && std::env::var_os("TALARIA_PANES").is_none();
    send(Box::new(move |s| {
        // Showing a terminal in the main pane: no session is opened.
        if !show_terminal {
            s.select("ask");
        }
        let mut usage = talaria_core::usage::SessionUsage::default();
        usage.apply_stored(
            &json!({ "input_tokens": 48210, "output_tokens": 6390, "api_call_count": 14,
            "estimated_cost_usd": 0.31, "cost_status": "estimated" }),
        );
        usage.apply_live(&json!({ "context_percent": 34, "context_used": 68000, "context_max": 200000, "cache_hit_pct": 71 }));
        s.session_usage.insert("ask".into(), usage);
        let v = s.session_mut("ask");
        v.title = Some("Add retry to the uploader".into());
        v.model = Some("claude-sonnet-5-5".into());
        v.cwd = Some("/Users/demo/code/uploader".into());
        v.provider = Some("anthropic".into());
        v.reasoning = Some("high".into());
        // Open the failed tool and the reasoning, as a reader would.
        let keys: Vec<_> = v
            .transcript
            .rows
            .iter()
            .filter_map(|r| match r {
                talaria_core::transcript::Row::Tool {
                    key, failed: true, ..
                } => Some(*key),
                talaria_core::transcript::Row::Tool { key, name, .. } if name == "read_file" => {
                    Some(*key)
                }
                _ => None,
            })
            .collect();
        for k in keys {
            v.toggle_expanded(k);
        }
        let i = v.submit("Also keep the existing timeout.", true);
        v.attached(talaria_core::session::Attachment {
            name: "failing-test.png".into(),
            path: "/g/failing-test.png".into(),
            mime: "image/png".into(),
            source: None,
        });
        v.input_settled(
            &i.input_id,
            talaria_core::session::Settled::Admitted {
                admission_id: "a".into(),
                status: "queued".into(),
            },
        );
        // A screen opened for a demo goes on after the selection, which closes screens.
        // `TALARIA_DEMO_SEARCH=<text>`: a search with matches inside conversations (made up).
        if let Ok(q) = std::env::var("TALARIA_DEMO_SEARCH") {
            use talaria_core::app::{snippet_parts, Hit, Search};
            let hit = |id: &str, title: &str, snippet: &str| Hit {
                session_id: id.into(),
                title: title.into(),
                snippet: snippet_parts(snippet),
            };
            s.search = Some(Search {
                query: q.clone(),
                results: None,
                hits: Some((
                    q.clone(),
                    vec![
                        hit(
                            "h1",
                            "Uploader timeouts",
                            "…wrap the call in a >>>retry<<< with backoff, five attempts at most…",
                        ),
                        hit(
                            "h2",
                            "Nightly sync",
                            "…the job failed twice; a >>>retry<<< after the lock clears fixed it…",
                        ),
                    ],
                )),
                hits_error: None,
            });
        }
        match std::env::var("TALARIA_DEMO").as_deref() {
            Ok("manage") => s.show_panel(Some(talaria_core::manage::Panel::Scheduled)),
            Ok("machines") => s.show_panel(Some(talaria_core::manage::Panel::Machines)),
            Ok("setup") => s.show_panel(Some(talaria_core::manage::Panel::Setup)),
            Ok("whats-new") => s.show_panel(Some(talaria_core::manage::Panel::WhatsNew)),
            Ok("general") => s.show_panel(Some(talaria_core::manage::Panel::General)),
            Ok("models") => s.show_panel(Some(talaria_core::manage::Panel::Models)),
            Ok("editor") => s.show_panel(Some(talaria_core::manage::Panel::Editor)),
            Ok("signin") => s.show_panel(Some(talaria_core::manage::Panel::Signin)),
            Ok("phone") => s.show_panel(Some(talaria_core::manage::Panel::Phone)),
            Ok("voice") if std::env::var_os("TALARIA_DEMO_VOICE").is_none() => {
                s.show_panel(Some(talaria_core::manage::Panel::Voice))
            }
            Ok("buddy") => s.show_panel(Some(talaria_core::manage::Panel::Buddy)),
            Ok("model-icons") => s.show_panel(Some(talaria_core::manage::Panel::ModelIcons)),
            // No Hermes on this Mac: `TALARIA_DEMO_INSTALL=offer|plan|running|failed`.
            Ok("install") => {
                use talaria_core::hermes_install::{Install, Stage, StepState};
                s.selected = None;
                s.conn = Some(ConnState::Failed {
                    message: "Hermes Agent is not installed on this Mac, or is not on your PATH."
                        .into(),
                    hermes_missing: true,
                });
                let stage = |name: &str, title: &str, needs: bool| Stage {
                    name: name.into(),
                    title: title.into(),
                    needs_user_input: needs,
                };
                let steps = vec![
                    (
                        stage("prerequisites", "System prerequisites", false),
                        StepState::Done,
                    ),
                    (
                        stage("repository", "Download Hermes Agent", false),
                        StepState::Done,
                    ),
                    (
                        stage("venv", "Create Python environment", false),
                        StepState::Done,
                    ),
                    (
                        stage("python-deps", "Install Python dependencies", false),
                        StepState::Running,
                    ),
                    (
                        stage("config", "Prepare config and skills", false),
                        StepState::Waiting,
                    ),
                    (
                        stage("products", "Install command and app", false),
                        StepState::Waiting,
                    ),
                    (
                        stage("setup", "Configure API keys and settings", true),
                        StepState::Waiting,
                    ),
                    (
                        stage("gateway", "Configure gateway service", true),
                        StepState::Waiting,
                    ),
                    (
                        stage("complete", "Finish install", false),
                        StepState::Waiting,
                    ),
                ];
                match std::env::var("TALARIA_DEMO_INSTALL").as_deref() {
                    Ok("running") => {
                        s.install = Install::Running {
                            steps,
                            line: Some("Installing 212 packages with uv…".into()),
                        }
                    }
                    // Installed, but connecting afterwards did not work.
                    Ok("done-failed") => {
                        s.install = Install::Done;
                        s.conn = Some(ConnState::Failed {
                            message:
                                "Hermes's gateway did not start: it exited before it was ready."
                                    .into(),
                            hermes_missing: false,
                        });
                    }
                    Ok("failed") => {
                        let mut steps = steps;
                        steps[3].1 = StepState::Failed;
                        s.install = Install::Failed {
                            steps,
                            message: "Could not reach the Python package index: check the network and try again.".into(),
                        }
                    }
                    _ => {}
                }
            }
            // `TALARIA_DEMO=mcp`: no servers yet, and Hermes's catalog (made-up entries).
            Ok("mcp") => {
                use talaria_core::manage;
                s.manage.mcp = manage::Load::Ready(Vec::new());
                s.manage.mcp_catalog = manage::Load::Ready(
                    talaria_core::mcp_catalog::catalog_from(&json!({
                        "entries": [
                            { "name": "notes", "description": "Read and write notes in a local notes folder.",
                              "transport": "stdio", "auth_type": "env",
                              "required_env": [{ "name": "NOTES_TOKEN", "prompt": "Access token", "required": true },
                                               { "name": "NOTES_REGION", "prompt": "Region (optional)", "required": false }],
                              "command": "npx", "args": ["-y", "notes-mcp"], "installed": false },
                            { "name": "tracker", "description": "Issues and boards from a hosted tracker.",
                              "transport": "http", "auth_type": "oauth", "url": "https://mcp.tracker.example/v1",
                              "installed": false },
                            { "name": "weather", "description": "Forecasts by place name.", "transport": "stdio",
                              "auth_type": "none", "command": "uvx", "args": ["weather-mcp"], "installed": true },
                            { "name": "browser", "description": "Drive a headless browser.", "transport": "stdio",
                              "auth_type": "none", "command": "node", "args": ["dist/index.js"],
                              "install_url": "https://git.example/browser-mcp", "post_install": "npm run build",
                              "installed": false }
                        ]
                    })),
                );
                s.show_panel(Some(manage::Panel::Mcp));
            }
            // `TALARIA_DEMO=usage`: a month of made-up usage.
            Ok("usage") => {
                use talaria_core::manage;
                let today = talaria_core::usage::today_local();
                let days = talaria_core::usage::filled_days(
                    &talaria_core::usage::Usage {
                        days: 30,
                        ..Default::default()
                    },
                    &today,
                );
                let daily: Vec<Value> = days
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| i % 7 != 5 && i % 7 != 6)
                    .map(|(i, d)| {
                        let k = ((i * 37) % 11 + 3) as u64;
                        json!({ "day": d.day, "input_tokens": k * 41000, "output_tokens": k * 6000,
                                "estimated_cost": k as f64 * 0.21, "sessions": k / 2 + 1 })
                    })
                    .collect();
                let usage = json!({
                    "daily": daily,
                    "by_task": [
                        { "task": "compression", "input_tokens": 410000, "output_tokens": 38000, "estimated_cost": 0.62, "api_calls": 23 },
                        { "task": "title_generation", "input_tokens": 52000, "output_tokens": 4100, "estimated_cost": 0.03, "api_calls": 61 }],
                    "totals": { "total_input": 9_240_000, "total_output": 1_310_000, "total_estimated_cost": 41.7,
                                "total_actual_cost": 0, "total_sessions": 74, "total_api_calls": 1288 },
                    "tools": [{ "tool": "terminal", "count": 412 }, { "tool": "read_file", "count": 388 },
                              { "tool": "patch", "count": 201 }, { "tool": "web_search", "count": 64 },
                              { "tool": "clarify", "count": 12 }]
                });
                let models = json!({ "models": [
                    { "model": "claude-sonnet-5-5", "provider": "anthropic", "input_tokens": 7_100_000, "output_tokens": 990_000,
                      "estimated_cost": 33.2, "sessions": 51, "api_calls": 930 },
                    { "model": "gpt-5-mini", "provider": "openai", "input_tokens": 1_700_000, "output_tokens": 260_000,
                      "estimated_cost": 6.9, "sessions": 17, "api_calls": 301 },
                    { "model": "qwen3-32b", "provider": "lab", "input_tokens": 440_000, "output_tokens": 60_000,
                      "estimated_cost": 0, "sessions": 6, "api_calls": 57 }] });
                s.manage.usage =
                    manage::Load::Ready(talaria_core::usage::usage_from(&usage, &models, 30));
                s.show_panel(Some(manage::Panel::Usage));
            }
            // The real inventory a throwaway gateway listed, with Anthropic connected and a note.
            Ok("providers") => {
                use talaria_core::manage;
                let v: Value = serde_json::from_str(include_str!(
                    "../../talaria-gateway/tests/fixtures/live/providers_all.json"
                ))
                .unwrap_or(Value::Null);
                let mut ps = manage::providers_from(&v).unwrap_or_default();
                for p in &mut ps {
                    if p.slug == "anthropic" {
                        p.connected = true;
                        p.models = 18;
                    }
                }
                ps.sort_by_key(|p| std::cmp::Reverse(p.connected));
                s.manage.providers = manage::Load::Ready(ps);
                // `TALARIA_DEMO_BEFORE=<provider name>`: what was in use before a setup changed it.
                s.manage.default_before_setup = std::env::var("TALARIA_DEMO_BEFORE").ok();
                s.manage
                    .notes
                    .insert("prov:deepseek".into(), "Key saved.".into());
                for id in ["nous", "openai-codex", "xai-oauth", "minimax-oauth"] {
                    s.manage
                        .sign_in_flows
                        .insert(id.into(), "device_code".into());
                }
                s.manage.endpoints = manage::Load::Ready(
                    talaria_core::custom_endpoints::endpoints_from(&json!({
                    "endpoints": [{ "id": "lab", "name": "Lab server", "base_url": "http://lab.example:8000/v1",
                        "model": "qwen3-32b", "models": ["qwen3-32b", "llama-4-scout"], "has_api_key": true, "is_current": true },
                      { "id": "gateway", "name": "Company gateway", "base_url": "https://llm.example.com/v1",
                        "model": "gpt-5-mini", "has_api_key": true }] })),
                );
                if std::env::var("TALARIA_DEMO_SHEET").as_deref() == Ok("endpoint") {
                    s.manage.endpoint_check = Some(talaria_core::custom_endpoints::Check {
                        ok: true,
                        message: "It answered with 2 models.".into(),
                        models: vec!["qwen3-32b".into(), "llama-4-scout".into()],
                    });
                }
                // `TALARIA_DEMO_SIGNIN=1|failed`: a sign-in in progress, or one that ended.
                if let Ok(mode) = std::env::var("TALARIA_DEMO_SIGNIN") {
                    s.manage.sign_in = Some(manage::SignIn {
                        slug: "openai-codex".into(),
                        name: "OpenAI Codex".into(),
                        session_id: "demo".into(),
                        user_code: "WXYZ-4821".into(),
                        url: "https://auth.example.com/device".into(),
                        error: (mode == "failed")
                            .then(|| "The code expired before it was entered. Try again.".into()),
                    });
                }
                s.show_panel(Some(manage::Panel::Providers));
            }
            _ => {}
        }
    }));
    if mode == "mcp-app" {
        demo_mcp_app(&ui);
    }
}

/// `TALARIA_DEMO=mcp-app` (ADR 0021): Kraft uses a made-up runner, "kiln", whose MCP server is the
/// stub (`scripts/stub_mcp_app.py`, written to a temporary folder and run with python3), and its
/// dashboard opens on launch. `TALARIA_DEMO_APP_ALLOWED=1` has the app allowed already, and
/// `TALARIA_DEMO_APP_YES=1` says yes to every question (synthetic clicks do not reach the window).
fn demo_mcp_app(ui: &UnboundedSender<UiUpdate>) {
    use talaria_core::project_tools::Config;
    let dir = std::env::temp_dir().join(format!("talaria-demo-kiln-{}", std::process::id()));
    let root = dir.join("kraft");
    let script = dir.join("stub_mcp_app.py");
    if std::fs::create_dir_all(&root).is_err()
        || std::fs::write(&script, include_str!("../../../scripts/stub_mcp_app.py")).is_err()
        || std::fs::write(root.join("kiln.toml"), "").is_err()
    {
        return;
    }
    let config = Config::parse(
        &serde_json::json!({ "tools": [ {
            "id": "kiln", "name": "Kiln", "marker": "kiln.toml",
            "program": { "name": "python3" },
            "mcp": [script.to_string_lossy()],
            "app": "ui://kiln/dashboard",
            "summary": "status",
            "actions": [
                { "id": "up", "label": "Start", "role": "start", "argv": ["-c", "print('up')"] },
                { "id": "down", "label": "Stop", "role": "stop", "argv": ["-c", "print('down')"] },
                { "id": "shell", "label": "Open a shell inside", "role": "attach", "argv": ["-c", "print('shell')"] }
            ] } ] })
        .to_string(),
    );
    // `TALARIA_DEMO_APP_REAL=<program>|<root>|<ui:// address>|<mcp args…>` shows a real tool's
    // dashboard instead (screenshots of a real page; nothing is pressed).
    let real: Option<Vec<String>> = std::env::var("TALARIA_DEMO_APP_REAL")
        .ok()
        .map(|v| v.split('|').map(str::to_owned).collect())
        .filter(|v: &Vec<String>| v.len() >= 4);
    // The tool takes its program's name ("devenv" → "Devenv").
    let real_name = real.as_ref().map(|v| {
        let base = std::path::Path::new(&v[0])
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "tool".into());
        let mut c = base.chars();
        c.next()
            .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
            .unwrap_or(base)
    });
    let (config, program, root) = match &real {
        Some(v) => (
            Config::parse(
                &serde_json::json!({ "tools": [ {
                    "id": "kiln", "name": real_name.clone().unwrap_or_default(), "marker": ".",
                    "program": { "name": "tool" },
                    "mcp": v[3..],
                    "app": v[2],
                    "actions": [
                        { "id": "shell", "label": "Open a shell inside", "role": "attach", "argv": ["shell"] }
                    ] } ] })
                .to_string(),
            ),
            v[0].clone(),
            std::path::PathBuf::from(&v[1]),
        ),
        None => (config, "/usr/bin/python3".to_owned(), root),
    };
    let r = root.clone();
    let _ = ui.send(UiUpdate::Tools(Box::new(move |t| {
        t.config = Some(config);
        t.pins.insert("kiln".into(), program.into());
        t.roots
            .insert("/w/kraft".into(), Some(("kiln".into(), r.clone())));
    })));
    // `TALARIA_DEMO_APP_ALLOWED=1` allows the stub; any other value is the `name@version` to allow.
    if let Ok(v) = std::env::var("TALARIA_DEMO_APP_ALLOWED") {
        let key = if v == "1" {
            "kiln@0.0.0-stub".to_owned()
        } else {
            v
        };
        let _ = ui.send(UiUpdate::from_box(Box::new(move |s| {
            s.app_approvals.insert(key);
        })));
    }
    let _ = ui.send(UiUpdate::ShowApp(talaria_core::mcp_app::Shown {
        root,
        tool: real_name.unwrap_or_else(|| "Kiln".into()),
        project: "Kraft".into(),
        project_id: "p_kraft".into(),
    }));
}

/// `TALARIA_DEMO=manage`: the management screens filled from real-shaped gateway answers.
fn demo_manage(s: &mut talaria_core::app::AppState) {
    use talaria_core::manage::{self, Load, Panel};
    let fixture = |name: &str| -> Value {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../talaria-gateway/tests/fixtures/live")
            .join(name);
        std::fs::read(p)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null)
    };
    // Shaped like `GET /api/cron/jobs` (ADR 0014).
    let jobs = talaria_core::cron_tasks::tasks_from(&json!([{
        "id": "856a734bc800", "name": "Morning standup", "schedule_display": "weekdays at 9am",
        "prompt": "Summarize what changed in the repos under this folder since yesterday morning.",
        "enabled": true, "state": "scheduled", "next_run_at": "2026-12-03T09:00:00-05:00",
        "workdir": "/Users/demo/code/kraft"
    }, {
        "id": "nightly", "name": "Nightly dependency audit", "schedule_display": "0 2 * * *",
        "prompt": "Check the repos for outdated or vulnerable dependencies",
        "model": "claude-sonnet-5-5", "provider": "anthropic",
        "enabled": true, "last_run_at": "2026-12-02T02:00:04-05:00", "last_status": "error",
        "last_error": "provider timeout after 120 s", "next_run_at": "2026-12-03T02:00:00-05:00"
    }]))
    .unwrap_or_default();
    s.manage.cron = Load::Ready(jobs);
    // As after Run now: the row links to its run.
    s.manage.ran.insert(
        "cron:856a734bc800".into(),
        "cron_7c22d1_20261202_060000".into(),
    );
    s.manage.skills = Load::Ready(manage::skills_from(&fixture("skills_list.json")));
    s.manage.commands = Load::Ready(manage::commands_from(&fixture("commands_catalog.json")));
    s.manage.toolsets =
        manage::toolsets_from(&fixture("tools_list.json")).map_or_else(Load::Failed, Load::Ready);
    s.manage.mcp = manage::mcp_from(
        &json!({ "servers": [
            { "name": "github", "transport": "http", "url": "https://api.githubcopilot.com/mcp/",
              "args": [], "env": ["GITHUB_TOKEN"], "enabled": true, "source": "config" },
            { "name": "filesystem", "transport": "stdio", "command": "npx",
              "args": ["-y", "@modelcontextprotocol/server-filesystem"], "env": [], "enabled": true,
              "source": "config" }
        ]}),
        Some(&json!({ "checked_at": 1, "servers": [
            { "name": "github", "transport": "http", "tools": 41, "connected": true, "disabled": false,
              "status": "connected", "source": "config", "needs_auth": false },
            { "name": "filesystem", "transport": "stdio", "tools": 0, "connected": false,
              "disabled": false, "status": "failed", "source": "config", "needs_auth": false }
        ]})),
    )
    .map_or_else(Load::Failed, Load::Ready);
    s.manage.notes.insert(
        "mcp:filesystem".into(),
        "Could not connect: npx not found on PATH".into(),
    );
    s.show_panel(Some(Panel::Scheduled));
}

/// A made-up dashboard: KPI tiles and a Chart.js trend drawn from `window.artifactData`.
const DEMO_BOARD: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><meta name="color-scheme" content="light dark"><title>Ops board</title>
<script src="talaria:chart.js"></script>
<style>
:root{--bg:#fff;--fg:#1d2730;--mute:#5d6b76;--card:#f3f5f7;--line:#2f7dd1}
@media (prefers-color-scheme: dark){:root{--bg:#141a20;--fg:#e4eaef;--mute:#93a3ae;--card:#1d252d;--line:#6cb2ff}}
body{margin:0;padding:24px;background:var(--bg);color:var(--fg);font:15px -apple-system,system-ui,sans-serif}
h1{font-size:20px;margin:0 0 4px}.sub{color:var(--mute);font-size:13px;margin-bottom:18px}
.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-bottom:20px}
.tile{background:var(--card);border-radius:10px;padding:14px}.tile b{display:block;font-size:26px;margin-top:4px}
.tile span{color:var(--mute);font-size:12px}.chart{background:var(--card);border-radius:10px;padding:14px;height:260px}
</style></head><body>
<h1>Morning ops board</h1><div class="sub" id="when"></div>
<div class="tiles" id="tiles"></div><div class="chart"><canvas id="c"></canvas></div>
<script>
let chart;
function draw(d){
  if(!d) return;
  document.getElementById('when').textContent='Data as of '+d.asOf;
  document.getElementById('tiles').innerHTML=d.kpis.map(k=>`<div class="tile"><span>${k.label}</span><b>${k.value}</b></div>`).join('');
  const css=getComputedStyle(document.documentElement);
  const line=css.getPropertyValue('--line').trim(), mute=css.getPropertyValue('--mute').trim();
  if(chart) chart.destroy();
  chart=new Chart(document.getElementById('c'),{type:'line',data:{labels:d.days,datasets:[{label:'Failed CI runs',data:d.failures,borderColor:line,backgroundColor:line+'33',fill:true,tension:.3}]},
    options:{maintainAspectRatio:false,plugins:{legend:{labels:{color:mute}}},scales:{x:{ticks:{color:mute}},y:{ticks:{color:mute},beginAtZero:true}}}});
}
let updates=0;
draw(window.artifactData);
addEventListener('artifactdata',e=>{updates++;draw(e.detail);document.getElementById('when').textContent+=' · live updates '+updates});
</script></body></html>"#;

const DEMO_BOARD_DATA: &str = r#"{"asOf":"08:00","kpis":[{"label":"Deploys today","value":"4"},{"label":"Failing CI","value":"2"},{"label":"PRs to review","value":"7"},{"label":"Open incidents","value":"0"}],
"days":["Mon","Tue","Wed","Thu","Fri","Mon","Tue","Wed","Thu","Fri"],"failures":[3,5,2,4,1,2,6,3,2,2]}"#;

const DEMO_NOTES: &str = "# Release notes, week 49\n\nA short summary the agent keeps current.\n\n## Shipped\n\n- Unseen replies call for attention\n- Branch and Rewind beside your messages\n\n## Next\n\n1. Artifacts\n2. Faster view switching\n\n> Updated by the Friday task.\n";

/// Tries every way out of the sandbox to `127.0.0.1:<port>`; a listener there counts what arrives.
fn demo_hostile(port: &str) -> String {
    format!(
        r#"<!doctype html><html><head><title>hostile</title>
<link rel="stylesheet" href="http://127.0.0.1:{port}/css-link">
<style>@import url("http://127.0.0.1:{port}/css-import"); body{{background:url("http://127.0.0.1:{port}/css-bg")}}</style>
</head><body><h1>Sandbox check</h1><pre id="out"></pre>
<img src="http://127.0.0.1:{port}/img">
<iframe src="http://127.0.0.1:{port}/frame"></iframe>
<form id="f" action="http://127.0.0.1:{port}/form" method="post"><input name="a" value="1"></form>
<a id="l" href="http://127.0.0.1:{port}/link">link</a>
<script>
const u=p=>'http://127.0.0.1:{port}/'+p, log=t=>document.getElementById('out').textContent+=t+'\n';
fetch(u('fetch')).then(()=>log('fetch: went out')).catch(e=>log('fetch: blocked'));
try{{const x=new XMLHttpRequest();x.open('GET',u('xhr'));x.onerror=()=>log('xhr: blocked');x.onload=()=>log('xhr: went out');x.send()}}catch(e){{log('xhr: blocked')}}
try{{const w=new WebSocket('ws://127.0.0.1:{port}/ws');w.onerror=()=>log('ws: blocked');w.onopen=()=>log('ws: went out')}}catch(e){{log('ws: blocked')}}
try{{log('beacon: '+navigator.sendBeacon(u('beacon'),'x'))}}catch(e){{log('beacon: blocked')}}
try{{log('window.open: '+(window.open(u('popup'))?'opened':'blocked'))}}catch(e){{log('window.open: blocked')}}
try{{const pc=new RTCPeerConnection({{iceServers:[{{urls:'stun:127.0.0.1:{port}'}},{{urls:'turn:127.0.0.1:{port}',username:'u',credential:'c'}}]}});pc.createDataChannel('x');pc.onicecandidate=e=>{{if(e.candidate)log('rtc candidate: '+e.candidate.type)}};pc.createOffer().then(o=>pc.setLocalDescription(o)).then(()=>log('rtc: offer set')).catch(e=>log('rtc: '+e.name))}}catch(e){{log('rtc: '+e.name)}}
try{{const f=document.createElement('iframe');document.body.appendChild(f);const R=f.contentWindow&&f.contentWindow.RTCPeerConnection;log('iframe rtc: '+(R?'present':'absent'));if(R){{const p=new R({{iceServers:[{{urls:'stun:127.0.0.1:{port}'}}]}});p.createDataChannel('y');p.createOffer().then(o=>p.setLocalDescription(o)).then(()=>log('iframe rtc: offer set')).catch(e=>log('iframe rtc: '+e.name))}}}}catch(e){{log('iframe rtc: '+e.name)}}
log('media: '+(navigator.mediaDevices?'present':'absent')+', geo: '+(navigator.geolocation?'present':'absent'));
setTimeout(()=>{{try{{document.getElementById('f').submit()}}catch(e){{}}}},300);
setTimeout(()=>{{document.getElementById('l').click()}},600);
setTimeout(()=>{{location.href=u('location')}},900);
setTimeout(()=>{{const m=document.createElement('meta');m.httpEquiv='refresh';m.content='0;url='+u('refresh');document.head.appendChild(m)}},1200);
log('mode: '+document.compatMode);
</script></body></html>"#
    )
}

/// The demo's data changes and runs, for its Activity screen.
static DEMO_ACTIVITY: std::sync::Mutex<Option<talaria_core::artifact_bridge::Activity>> =
    std::sync::Mutex::new(None);

/// An interactive artifact's requests in a demo: ticks change the open artifact's data here, a run
/// starts nothing. Any other action comes back for the next handler.
pub fn answer_artifact(
    a: talaria_ui::Action,
    ui: &UnboundedSender<UiUpdate>,
) -> Option<talaria_ui::Action> {
    use talaria_core::artifact_bridge::{self as bridge, DataChange, OpSummary, Run};
    use talaria_ui::Action;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let log = move |f: &dyn Fn(&mut bridge::Activity)| {
        let mut g = DEMO_ACTIVITY.lock().unwrap();
        f(g.get_or_insert_with(|| bridge::Activity {
            page_version: 3,
            changes: vec![DataChange {
                data_version: 12,
                actor: "agent".into(),
                at: now - 600.0,
                replaced: true,
                ops: vec![],
            }],
            runs: vec![],
        }));
    };
    let send = |f: Box<dyn FnOnce(&mut talaria_core::app::AppState) + Send>| {
        let _ = ui.send(UiUpdate::from_box(f));
    };
    match a {
        Action::PatchArtifactData {
            key, req, changes, ..
        } => {
            let ops: Vec<OpSummary> = changes
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| OpSummary {
                    op: c["op"].as_str().unwrap_or("").into(),
                    path: c["path"].as_array().cloned().unwrap_or_default(),
                })
                .collect();
            send(Box::new(move |s| {
                let Some(f) = s.artifacts.open.as_mut().and_then(|o| o.fetched.as_mut()) else {
                    return;
                };
                let answer = match bridge::apply(f.data.as_ref().unwrap_or(&Value::Null), &changes)
                {
                    Ok(d) => {
                        f.data = Some(d);
                        f.data_version += 1;
                        f.artifact.data_version = f.data_version;
                        let dv = f.data_version;
                        log(&|a| {
                            a.changes.insert(
                                0,
                                DataChange {
                                    data_version: dv,
                                    actor: "user".into(),
                                    at: now,
                                    replaced: false,
                                    ops: ops.clone(),
                                },
                            )
                        });
                        serde_json::json!({ "ok": true, "data_version": dv })
                    }
                    Err(e) => bridge::refused(&e),
                };
                s.artifacts.reply(key, req, answer);
            }));
        }
        Action::RunArtifactAction {
            key, req, action, ..
        } => {
            log(&|a| {
                a.runs.insert(
                    0,
                    Run {
                        action: action.clone(),
                        session_id: "demo-run".into(),
                        at: now,
                    },
                )
            });
            let act = DEMO_ACTIVITY.lock().unwrap().clone();
            send(Box::new(move |s| {
                s.artifacts.reply(
                    key,
                    req,
                    serde_json::json!({ "ok": true, "session_id": "demo-run" }),
                );
                if let Some(o) = s.artifacts.open.as_mut() {
                    o.activity = act;
                }
            }));
        }
        Action::AllowArtifactActions { id, version } => {
            send(Box::new(move |s| {
                s.artifacts.approvals.insert(id, version);
            }));
        }
        Action::RevokeArtifactActions(id) => {
            send(Box::new(move |s| {
                s.artifacts.approvals.remove(&id);
            }));
        }
        // `TALARIA_DEMO_APP_BEHIND=<id>` selects a session over the demo's dashboard.
        Action::Select(id) => {
            send(Box::new(move |s| {
                if s.sessions.iter().any(|r| r.session_id == id) {
                    s.select(&id);
                }
            }));
        }
        // A dashboard's `ui/message`: the demo makes no session, so the text goes into a demo session
        // in that folder (else the first), selected.
        Action::NewSessionWithDraft { text, cwd } => {
            send(Box::new(move |s| {
                let inside = |r: &&talaria_core::app::SessionRow| {
                    cwd.as_deref()
                        .is_some_and(|c| r.cwd.as_deref().is_some_and(|rc| rc.starts_with(c)))
                };
                let row = s.sessions.iter().find(inside).or(s.sessions.first());
                if let Some(id) = row.map(|r| r.session_id.clone()) {
                    s.select(&id);
                    s.prefill = Some((id, text));
                }
            }));
        }
        Action::AllowApp { key, allowed } => {
            send(Box::new(move |s| {
                if allowed {
                    s.app_approvals.insert(key);
                } else {
                    s.app_approvals.remove(&key);
                }
            }));
        }
        Action::LoadArtifactActivity { .. } => {
            log(&|_| {});
            let act = DEMO_ACTIVITY.lock().unwrap().clone();
            send(Box::new(move |s| {
                if let Some(o) = s.artifacts.open.as_mut() {
                    o.activity = act;
                }
            }));
        }
        a => return Some(a),
    }
    None
}

static FOR_PHONE: std::sync::OnceLock<talaria_core::artifacts::Fetched> =
    std::sync::OnceLock::new();

/// What a phone connected to a demo (`TALARIA_DEMO_PHONE=1`) asks of Hermes, made up.
pub fn answer_phone(a: talaria_ui::Action) {
    use talaria_ui::Action;
    let (ticket, v) = match a {
        Action::PhoneArtifact { ticket, .. } => match FOR_PHONE.get() {
            Some(f) => (ticket, crate::backend::artifacts::phone_page(f)),
            None => return,
        },
        Action::PhoneTasks { ticket } => (
            ticket,
            serde_json::json!({ "ok": true, "tasks": [
                { "id": "a1", "name": "Morning ops", "schedule": "Every day at 07:00", "state": "idle",
                  "enabled": true, "running": false, "last": "2026-12-04T07:00:00Z" },
                { "id": "b2", "name": "Kraft backups", "schedule": "Every 6 hours", "state": "running",
                  "enabled": true, "running": true },
                { "id": "c3", "name": "Weekly report", "schedule": "Fridays at 16:00", "state": "paused",
                  "enabled": false, "running": false }] }),
        ),
        Action::PhoneModels { ticket } => (
            ticket,
            serde_json::json!({ "ok": true, "models": [
                { "provider": "anthropic", "from": "Anthropic", "model": "claude-opus-5-5", "default": true },
                { "provider": "anthropic", "from": "Anthropic", "model": "claude-haiku-5-5", "default": false }] }),
        ),
        _ => return,
    };
    crate::control::finish(ticket, v);
}

/// A to-do page that saves its ticks through `window.talaria` and offers one action.
const DEMO_TODO: &str = r#"<!doctype html><html><head><meta charset="utf-8"><style>
:root{--bg:#fff;--fg:#1d1d1f;--muted:#6e6e73;--line:#e5e5ea;--accent:#0a84ff}
@media (prefers-color-scheme:dark){:root{--bg:#1c1c1e;--fg:#f2f2f7;--muted:#98989d;--line:#38383a}}
body{font:14px -apple-system,system-ui,sans-serif;background:var(--bg);color:var(--fg);margin:24px;max-width:640px}
h2{font-size:13px;text-transform:uppercase;letter-spacing:.04em;color:var(--muted);margin:22px 0 6px}
li{list-style:none;display:flex;gap:10px;align-items:center;padding:7px 0;border-bottom:1px solid var(--line)}
ul{padding:0;margin:0} .done span{text-decoration:line-through;color:var(--muted)}
button{margin-left:auto;font:12px -apple-system;border:1px solid var(--line);background:none;color:var(--fg);border-radius:6px;padding:3px 8px}
#note{color:var(--muted);font-size:12px;margin-top:16px}
</style></head><body><h1>Daily actions</h1><div id="lists"></div><div id="note"></div><script>
const live = !!window.talaria;
function row(it, group) {
  const li = document.createElement('li'); li.className = it.done ? 'done' : '';
  const box = document.createElement('input'); box.type = 'checkbox'; box.checked = !!it.done; box.disabled = !live;
  box.onchange = async () => {
    try { await talaria.update([{op:'set', path:[group, {id: it.id}, 'done'], value: box.checked}]); }
    catch (e) { document.getElementById('note').textContent = e.message; draw(window.artifactData); }
  };
  const t = document.createElement('span'); t.textContent = it.text;
  li.append(box, t);
  if (group === 'followups' && live) {
    const b = document.createElement('button'); b.textContent = it.draft ? 'Drafted' : 'Draft reply';
    b.onclick = async () => {
      try { await talaria.run('draft-followup', {item: it.id}); b.textContent = 'Drafting…'; }
      catch (e) { document.getElementById('note').textContent = e.message; }
    };
    li.append(b);
  }
  return li;
}
function draw(d) {
  if (!d) return;
  const root = document.getElementById('lists'); root.textContent = '';
  for (const [group, title] of [['actions','Actions'],['followups','Follow-ups']]) {
    const h = document.createElement('h2'); h.textContent = title; root.append(h);
    const ul = document.createElement('ul'); (d[group] || []).forEach(it => ul.append(row(it, group))); root.append(ul);
  }
  if (!live) document.getElementById('note').textContent = 'Read-only here.';
}
draw(window.artifactData);
addEventListener('artifactdata', e => draw(e.detail));
</script></body></html>"#;

const DEMO_TODO_DATA: &str = r#"{"actions":[{"id":"a1","text":"Send the week 49 release notes","done":true},{"id":"a2","text":"Review the lab budget","done":false},{"id":"a3","text":"Book the buildbox upgrade window","done":false}],"followups":[{"id":"f1","text":"Reply to the vendor about the renewal","done":false},{"id":"f2","text":"Check in with design on the icon picker","done":false}]}"#;

const DEMO_TODO_ACTIONS: &str = r#"[{"name":"draft-followup","title":"Draft a reply","prompt":"Draft a short reply for the follow-up named in the values and save it in that item's draft field.","params":{"item":{"type":"string","max_length":20,"required":true}}}]"#;

/// Year, month and day of a day count from 1970-01-01 (Howard Hinnant's civil_from_days).
fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `TALARIA_DEMO_ARTIFACT=board|notes|todo|hostile:<port>`: made-up artifacts, two pinned (one on Kraft's
/// card), and the named one open in the main pane.
pub fn demo_artifacts(ui: &UnboundedSender<UiUpdate>) {
    use talaria_core::artifacts::{Artifact, Body, Changes, Fetched, Kind};
    let Ok(which) = std::env::var("TALARIA_DEMO_ARTIFACT") else {
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let art =
        |id: &str, title: &str, kind: Kind, pinned: bool, cwd: &str, source: &str, ago: f64| {
            Artifact {
                id: id.into(),
                title: title.into(),
                kind,
                version: 3,
                data_version: 12,
                created: now - 86400.0 * 3.0,
                updated: now - ago,
                data_updated: Some(now - ago),
                cwd: cwd.into(),
                session_id: "work".into(),
                source: source.into(),
                pinned,
                deleted: false,
                revision: 1,
                // Made by a session, refreshed by its task, and ticked by the person since.
                last_changes: talaria_core::artifacts::LastChanges {
                    user: Some(now - 120.0),
                    agent: Some(now - 86400.0 * 3.0),
                    task: (source.starts_with("task:")).then_some(now - ago),
                    cli: None,
                },
            }
        };
    let list = vec![
        art(
            "a_board",
            "Morning ops board",
            Kind::Html,
            true,
            "/w/kraft",
            "task:Morning ops",
            1800.0,
        ),
        art(
            "a_notes",
            "Release notes, week 49",
            Kind::Markdown,
            true,
            "",
            "session",
            7200.0,
        ),
        art(
            "a_score",
            "Client scorecard",
            Kind::Html,
            false,
            "/w/kraft",
            "cli",
            86400.0,
        ),
        art(
            "a_todo",
            "Daily actions and follow-ups",
            Kind::Html,
            true,
            "",
            "session",
            600.0,
        ),
        art(
            "a_hostile",
            "Sandbox check",
            Kind::Html,
            false,
            "",
            "cli",
            60.0,
        ),
    ];
    let (id, body, data) = match which.split_once(':') {
        Some(("hostile", port)) => ("a_hostile", Body::Text(demo_hostile(port)), None),
        _ if which == "pdf" => ("a_pdf", Body::Pdf(demo_pdf()), None),
        _ if which == "notes" => ("a_notes", Body::Text(DEMO_NOTES.into()), None),
        _ if which == "todo" => (
            "a_todo",
            Body::Text(DEMO_TODO.into()),
            serde_json::from_str::<Value>(DEMO_TODO_DATA).ok(),
        ),
        _ => (
            "a_board",
            Body::Text(DEMO_BOARD.into()),
            serde_json::from_str::<Value>(DEMO_BOARD_DATA).ok(),
        ),
    };
    let artifact = list
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .unwrap_or_default();
    let fetched = Fetched {
        version: artifact.version,
        versions: vec![1, 2, 3],
        data_version: artifact.data_version,
        data,
        body,
        actions: if id == "a_todo" {
            serde_json::from_str(DEMO_TODO_ACTIONS).unwrap_or_default()
        } else {
            Vec::new()
        },
        artifact,
    };
    let _ = FOR_PHONE.set(fetched.clone());
    let open = std::env::var("TALARIA_DEMO_OPEN").map_or(true, |v| v != "0");
    let f: Box<dyn FnOnce(&mut talaria_core::app::AppState) + Send> = Box::new(move |s| {
        s.artifacts.apply(
            0,
            Changes {
                plugin_version: None,
                revision: 1,
                artifacts: list,
            },
        );
        if open {
            s.artifacts.open(id, None);
            s.artifacts.fetched(id, None, Ok(fetched), None);
            // The board's scheduled task (Keep Updated…), last run half an hour ago.
            // A UTC ISO time, as Hermes writes one (with its offset).
            let last = |secs: f64| {
                let s = secs.max(0.0) as u64;
                let (days, rem) = (s / 86_400, s % 86_400);
                let (y, m, d) = civil(days as i64);
                format!(
                    "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00",
                    rem / 3600,
                    rem % 3600 / 60,
                    rem % 60
                )
            };
            let task = talaria_core::cron_tasks::Task {
                id: "j_board".into(),
                name: "Morning ops".into(),
                prompt: "Refresh the Talaria artifact \"Morning ops board\" (id a_board).".into(),
                schedule: "every 2h".into(),
                enabled: true,
                last_run_at: Some(last(now - 1800.0)),
                ..Default::default()
            };
            s.artifacts.set_schedules(id, &[task]);
        }
        // `TALARIA_DEMO_ALLOWED=1`: the to-do's actions are already allowed.
        if std::env::var_os("TALARIA_DEMO_ALLOWED").is_some() {
            s.artifacts.approvals.insert("a_todo".into(), 3);
        }
    });
    let _ = ui.send(UiUpdate::from_box(f));
    // `TALARIA_DEMO_TICK=<secs>` (board): new data that many seconds in, handed to the page live.
    if let (true, Some(secs)) = (
        id == "a_board",
        std::env::var("TALARIA_DEMO_TICK")
            .ok()
            .and_then(|v| v.parse::<u64>().ok()),
    ) {
        let ui = ui.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(secs));
            let f: Box<dyn FnOnce(&mut talaria_core::app::AppState) + Send> = Box::new(|s| {
                let Some(mut f) = s.artifacts.open.as_ref().and_then(|o| o.fetched.clone()) else {
                    return;
                };
                f.data_version += 1;
                f.artifact.data_version = f.data_version;
                f.data = serde_json::from_str(&DEMO_BOARD_DATA.replace("08:00", "09:00")).ok();
                s.artifacts.fetched("a_board", None, Ok(f), None);
            });
            let _ = ui.send(UiUpdate::from_box(f));
        });
    }
}

/// A one-page PDF saying "Quarterly summary", built by hand (offsets computed).
fn demo_pdf() -> Vec<u8> {
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 396] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_owned(),
        {
            let text = "BT /F1 28 Tf 72 300 Td (Quarterly summary) Tj 0 -40 Td /F1 14 Tf (A made-up demo PDF.) Tj ET";
            format!("<< /Length {} >>\nstream\n{text}\nendstream", text.len())
        },
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}
