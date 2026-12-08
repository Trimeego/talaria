//! A project tool's dashboard (ADR 0021): a header naming the tool, its project and its server (the
//! page cannot pass itself off as Talaria), then the tool's MCP App in the locked-down web view. Each
//! open dashboard is one `DashboardPane` with its own web view and bridge, shown in the main window's
//! pane (hidden while any of Talaria's overlays is open) or in a window of its own
//! (`open_dashboard_window`, ADR 0021 amendment 2026-12-08). The page's messages go through
//! `talaria_core::mcp_app::PageBridge`; Talaria asks the user before an app's first call and before
//! every call of a tool that may destroy something. Nothing a page sends or receives is logged.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{canvas, div, prelude::*, px, App, Context, Entity, EventEmitter, FontWeight, Window};
use serde_json::{json, Map, Value};
use talaria_core::mcp_app::{
    self as ma, code, Ask, Facts, HostFacts, Outcome, PageBridge, RpcError, Shown, Status,
};

use super::{artifact_view::header_button, sidebar_view::tip, Root};
use crate::icons::icon;
use crate::theme::THEME;
use crate::web_view::{self, Content, WebPane};
use crate::{Action, Model};

/// A call waiting for the user's answer.
#[derive(Clone)]
pub(crate) struct AppAsk {
    pub key: String,
    pub id: Value,
    pub tool: String,
    pub label: String,
    pub arguments: Map<String, Value>,
    pub ask: Ask,
    pub destructive: bool,
    /// The server's name and version, and the key the user's yes is saved under.
    pub server: String,
    pub approval: String,
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

fn button(
    id: &'static str,
    label: String,
    primary: bool,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .cursor_pointer()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(if danger {
            THEME.error
        } else if primary {
            THEME.focus
        } else {
            THEME.panel
        })
        .text_color(if primary || danger {
            THEME.bg
        } else {
            THEME.text
        })
        .hover(|d| d.opacity(0.85))
        .child(label)
}

/// The user's language as BCP 47 ("en-US"), from the environment; English when unknown.
/// Talaria's colours and fonts as MCP Apps style variables, from the theme on screen (tint and
/// light or dark), so a dashboard can look like the window around it.
fn host_styles() -> Map<String, Value> {
    fn css(c: gpui::Rgba) -> String {
        let b = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        if c.a >= 0.999 {
            format!("#{:02x}{:02x}{:02x}", b(c.r), b(c.g), b(c.b))
        } else {
            format!("rgba({}, {}, {}, {:.3})", b(c.r), b(c.g), b(c.b), c.a)
        }
    }
    let t = &*THEME;
    [
        ("--color-background-primary", css(t.bg)),
        ("--color-background-secondary", css(t.panel)),
        ("--color-background-tertiary", css(t.code_bg)),
        ("--color-text-primary", css(t.text)),
        ("--color-text-secondary", css(t.muted)),
        ("--color-text-tertiary", css(t.muted)),
        ("--color-text-danger", css(t.error)),
        ("--color-text-success", css(t.ok)),
        ("--color-text-info", css(t.link)),
        ("--color-text-warning", css(t.working)),
        ("--color-border-primary", css(t.border)),
        ("--color-border-secondary", css(t.separator)),
        ("--color-ring-primary", css(t.focus)),
        (
            "--font-sans",
            "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Helvetica Neue\", sans-serif"
                .into(),
        ),
        (
            "--font-mono",
            "ui-monospace, \"SF Mono\", Menlo, monospace".into(),
        ),
        ("--border-radius-sm", "6px".into()),
        ("--border-radius-md", "8px".into()),
        ("--border-radius-lg", "10px".into()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), Value::String(v)))
    .collect()
}

fn locale() -> String {
    std::env::var("LANG")
        .ok()
        .and_then(|l| l.split('.').next().map(|s| s.replace('_', "-")))
        .filter(|l| {
            !l.is_empty() && l != "C" && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        .unwrap_or_else(|| "en-US".into())
}

/// The Mac's time zone (IANA), from `/etc/localtime`.
fn time_zone() -> String {
    std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|p| {
            let s = p.to_string_lossy().into_owned();
            s.split_once("zoneinfo/").map(|(_, z)| z.to_owned())
        })
        .unwrap_or_else(|| "UTC".into())
}

/// " ×12" after a tool called several times in a row.
fn times(n: u32) -> String {
    if n > 1 {
        format!(" ×{n}")
    } else {
        String::new()
    }
}

/// "12 s ago", "3 min ago", "2 h ago".
fn ago(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    match s {
        0..=59 => format!("{s} s ago"),
        60..=3599 => format!("{} min ago", s / 60),
        _ => format!("{} h ago", s / 3600),
    }
}

/// What a dashboard asks of the place it is shown in.
pub(crate) enum DashboardEvent {
    /// Close it (the user, or the page tearing down): its row goes and its server idles out.
    Close,
    /// Move it into a window of its own.
    PopOut,
    /// Move it from its window back to the main window's pane.
    BackToMain,
    /// It opened a session with a draft, in the main window: bring that window forward.
    Drafted,
}

/// Each pane's number, so its pages' keys are its own (`ma::page_key`).
static PANES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// One open dashboard: its web view, the bridge of the page loaded in it, and Talaria's question
/// about a call, if one is up.
pub(crate) struct DashboardPane {
    model: Entity<Model>,
    pub shown: Shown,
    serial: u64,
    web: Rc<RefCell<WebPane>>,
    bridge: Option<(String, PageBridge)>,
    ask: Option<AppAsk>,
    activity: bool,
    /// A short note in the header (a file that would not open), until it times out.
    note: Option<String>,
    /// In a window of its own (else in the main window's pane).
    windowed: bool,
    /// Set by the main window each frame: this is the dashboard in its pane, and whether one of its
    /// overlays covers the pane. A window's dashboard is always on screen and never covered.
    pub on_screen: bool,
    pub covered: bool,
    demo_done: bool,
    _observe: gpui::Subscription,
}

impl EventEmitter<DashboardEvent> for DashboardPane {}

impl DashboardPane {
    pub(crate) fn new(
        model: Entity<Model>,
        shown: Shown,
        windowed: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let web = Rc::new(RefCell::new(WebPane::for_mcp_app()));
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        web.borrow_mut().set_inbox(tx);
        cx.spawn(async move |this, cx| {
            while let Some((key, message)) = rx.recv().await {
                if this
                    .update(cx, |p, cx| p.page_message(key, message, cx))
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
        // Answers and server changes arrive in the model: a window of its own redraws for them.
        let observe = cx.observe(&model, |_, _, cx| cx.notify());
        Self {
            model,
            shown,
            serial: PANES.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            web,
            bridge: None,
            ask: None,
            activity: false,
            note: None,
            windowed,
            on_screen: windowed,
            covered: false,
            demo_done: false,
            _observe: observe,
        }
    }

    /// Whether the web view has something to show this frame (else it is hidden).
    pub(crate) fn web_wanted(&self, cx: &App) -> bool {
        let ready = self.model.read(cx).apps.ready(&self.shown.root).is_some();
        ready && self.on_screen && !self.covered && self.ask.is_none() && !self.activity
    }

    pub(crate) fn hide_web(&self) {
        self.web.borrow_mut().hide();
    }

    /// Takes the page away and drops the answers still on their way to it.
    pub(crate) fn shut(&mut self, cx: &mut Context<Self>) {
        self.web.borrow_mut().close();
        self.bridge = None;
        self.ask = None;
        let tag = ma::pane_tag(self.serial);
        self.model.update(cx, |m, _| {
            m.apps.take_answers(&tag);
        });
    }

    /// The key the server's current page goes by in this pane.
    fn key_of(&self, ready: &ma::Ready) -> String {
        ma::page_key(&ready.key(&self.shown.root), self.serial)
    }

    /// Sends a message to the page loaded as `key` (dropped when another page is loaded now).
    fn send(&self, key: &str, message: &Value) {
        let web = self.web.borrow();
        if web.loaded_key() == Some(key) {
            web.eval(&ma::deliver_script(message));
        }
    }

    /// The bridge of the page loaded as `key`; a new page starts a new one.
    fn bridge_for(&mut self, key: &str) -> &mut PageBridge {
        if self.bridge.as_ref().is_none_or(|(k, _)| k != key) {
            self.bridge = Some((key.to_owned(), PageBridge::default()));
            self.ask = None;
        }
        &mut self.bridge.as_mut().unwrap().1
    }

    fn show_note(&mut self, note: String, cx: &mut Context<Self>) {
        self.note = Some(note.clone());
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(6))
                .await;
            let _ = this.update(cx, |p, cx| {
                if p.note.as_deref() == Some(note.as_str()) {
                    p.note = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// A message from the page. Talaria decides what it is about: this pane's dashboard, only while
    /// it is on screen and that page is the one loaded.
    fn page_message(&mut self, key: String, text: String, cx: &mut Context<Self>) {
        if !self.on_screen {
            // Kept loaded behind a session: its requests are refused, so its promises settle.
            if let Some(v) = ma::off_screen(&text) {
                self.send(&key, &v);
            }
            return;
        }
        let m = self.model.read(cx);
        let Some(ready) = m.apps.ready(&self.shown.root).cloned() else {
            return;
        };
        if self.key_of(&ready) != key || self.web.borrow().loaded_key() != Some(&key) {
            return;
        }
        let approval = ready.server.approval_key();
        let allowed = m.state.app_approvals.contains(&approval);
        let root = self.shown.root.to_string_lossy().into_owned();
        let dark = !crate::theme::is_light();
        let outcome = self.bridge_for(&key).decide(
            &text,
            &Facts {
                tools: &ready.tools,
                app_uri: &ready.app_uri,
                allowed,
                now: now(),
            },
        );
        let dispatch = |this: &Self, id: Value, method: &str, params: Value, cx: &Context<Self>| {
            this.model.read(cx).dispatch(Action::AppCall {
                root: root.clone(),
                key: key.clone(),
                id,
                method: method.to_owned(),
                params,
            });
        };
        match outcome {
            Outcome::Reply(v) => self.send(&key, &v),
            Outcome::Initialize { id } => {
                let result = ma::initialize_result(&HostFacts {
                    version: env!("CARGO_PKG_VERSION").to_owned(),
                    dark,
                    locale: locale(),
                    time_zone: time_zone(),
                    tool: ready.app_tool().map(|t| t.raw.clone()),
                    styles: host_styles(),
                });
                self.bridge_for(&key).look = Some((dark, host_styles()));
                self.send(&key, &ma::reply(&id, Ok(result)));
            }
            Outcome::Initialized => {
                let mut out = vec![ma::tool_input()];
                out.extend(self.bridge_for(&key).take_held());
                for v in out {
                    self.send(&key, &v);
                }
            }
            Outcome::Call {
                id,
                tool,
                arguments,
                ask,
            } => {
                if ask == Ask::No {
                    let params = json!({ "name": tool, "arguments": arguments });
                    dispatch(self, id, "tools/call", params, cx);
                    return;
                }
                let t = ready.tools.iter().find(|t| t.name == tool);
                let a = AppAsk {
                    key: key.clone(),
                    id,
                    label: t.map_or(tool.clone(), |t| t.label().to_owned()),
                    destructive: t.is_some_and(|t| t.destructive),
                    tool,
                    arguments,
                    ask,
                    server: format!("{} {}", ready.server.name, ready.server.version)
                        .trim()
                        .to_owned(),
                    approval,
                };
                // Demo windows only: `TALARIA_DEMO_APP_YES=1` says yes for the user, `=0` no (synthetic
                // clicks do not reach the window).
                let demo_answer = std::env::var_os("TALARIA_DEMO")
                    .and(std::env::var("TALARIA_DEMO_APP_YES").ok());
                if let Some(yes) = demo_answer {
                    self.ask = Some(a);
                    self.answer_ask(yes != "0", cx);
                    return;
                }
                self.ask = Some(a);
                cx.notify();
            }
            Outcome::Read { id, uri } => {
                dispatch(self, id, "resources/read", json!({ "uri": uri }), cx)
            }
            Outcome::OpenLink { id, url } => {
                dispatch(self, id, "ui/open-link", json!({ "url": url }), cx)
            }
            Outcome::OpenFile { id, path } => {
                // As a ⌘-click in a terminal opens a file (the chosen editor for text, Preview for a
                // PDF, else the Finder), but only a file inside the tool's root, and no line.
                let root = std::path::PathBuf::from(&root);
                let editor = self.model.read(cx).editor.program.clone();
                let task = cx.background_executor().spawn(async move {
                    use talaria_core::terminal_links::{self as links, Target};
                    let Some(path) = ma::file_in_root(&path, &root) else {
                        let e =
                            RpcError::new(code::INVALID_PARAMS, "only files in the project open");
                        return (Err(e), None);
                    };
                    let kind = links::kind_of(&path);
                    match links::open(&Target::File { path, kind }, editor.as_deref()) {
                        Ok(()) => (Ok(json!({})), None),
                        Err(note) => (
                            Err(RpcError::new(code::SERVER, "the file could not be opened")),
                            Some(note),
                        ),
                    }
                });
                cx.spawn(async move |this, cx| {
                    let (result, note) = task.await;
                    let _ = this.update(cx, |p, cx| {
                        p.send(&key, &ma::reply(&id, result));
                        if let Some(note) = note {
                            p.show_note(note, cx);
                        }
                    });
                })
                .detach();
            }
            Outcome::Message { id, text } => {
                // Answered at once: the text waits, unsent, in a new session in the tool's folder
                // (inside the project), which takes the main window.
                self.send(&key, &ma::reply(&id, Ok(json!({}))));
                self.model.read(cx).dispatch(Action::NewSessionWithDraft {
                    text,
                    cwd: Some(root.clone()),
                });
                if self.windowed {
                    cx.emit(DashboardEvent::Drafted);
                }
            }
            Outcome::Teardown => cx.emit(DashboardEvent::Close),
            Outcome::Ignore => {}
        }
    }

    /// The user answered about a call.
    fn answer_ask(&mut self, yes: bool, cx: &mut Context<Self>) {
        let Some(ask) = self.ask.take() else {
            return;
        };
        if self.bridge.as_ref().is_none_or(|(k, _)| *k != ask.key) {
            return;
        }
        if yes && ask.ask == Ask::Allow {
            // Saved for the profile; taken at once so the page's next calls do not ask again.
            let key = ask.approval.clone();
            self.model.update(cx, |m, _| {
                m.state.app_approvals.insert(key.clone());
                m.dispatch(Action::AllowApp { key, allowed: true });
            });
            if ask.destructive {
                // Allowing the app does not confirm a destructive call: ask about that too.
                self.ask = Some(AppAsk {
                    ask: Ask::Confirm,
                    ..ask
                });
                cx.notify();
                return;
            }
        }
        let bridge = self.bridge_for(&ask.key);
        let error = match bridge.answered(yes, ask.ask, now()) {
            Ok(()) if yes => None,
            Ok(()) => Some(RpcError::new(code::DECLINED, "the user said no")),
            Err(why) => Some(RpcError::new(code::BUSY, why)),
        };
        match error {
            Some(e) => self.send(&ask.key, &ma::reply(&ask.id, Err(e))),
            None => self.model.read(cx).dispatch(Action::AppCall {
                root: self.shown.root.to_string_lossy().into_owned(),
                key: ask.key,
                id: ask.id,
                method: "tools/call".into(),
                params: json!({ "name": ask.tool, "arguments": ask.arguments }),
            }),
        }
        cx.notify();
    }

    /// Answers the backend brought back for this pane go to its page (an old page's are dropped).
    pub(crate) fn deliver_answers(&mut self, cx: &mut Context<Self>) {
        let tag = ma::pane_tag(self.serial);
        let answers = self.model.update(cx, |m, _| m.apps.take_answers(&tag));
        for a in answers {
            if let Some((k, b)) = self.bridge.as_mut() {
                if *k == a.key && a.slot {
                    b.finished();
                }
            }
            self.send(&a.key, &ma::reply(&a.id, a.result));
        }
    }

    /// Asks the page to wind down, then closes the dashboard (without waiting long for it).
    fn close_dashboard(&mut self, cx: &mut Context<Self>) {
        if let Some((key, b)) = self.bridge.as_ref() {
            if b.ready {
                self.send(key, &ma::teardown_request("closed"));
            }
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            let _ = this.update(cx, |_, cx| cx.emit(DashboardEvent::Close));
        })
        .detach();
    }

    fn pane(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        self.deliver_answers(cx);
        let shown = self.shown.clone();
        let model = self.model.clone();
        let (status, allowed, calls) = {
            let m = model.read(cx);
            let status = m.apps.apps.get(&shown.root).cloned();
            let allowed = match &status {
                Some(Status::Ready(r)) => m.state.app_approvals.contains(&r.server.approval_key()),
                _ => false,
            };
            let calls = m
                .apps
                .activity
                .get(&shown.root)
                .map_or(0, |a| a.iter().map(|c| c.count as usize).sum());
            (status, allowed, calls)
        };
        // Commands a page cannot do, a terminal inside the tool (`"role": "attach"`, such as a shell
        // or a process screen), are header buttons, so the dashboard is the one place to run the
        // tool. Each runs in a titled terminal at the root, as from the menu.
        let terminals: Vec<(String, String, String)> = {
            use talaria_core::project_tools as pt;
            let m = model.read(cx);
            let tools = &m.tools;
            tools
                .tool_at(&shown.root)
                .and_then(|t| tools.pinned(&t.id).map(|p| (t, p)))
                .map(|(tool, program)| {
                    pt::ordered(&tool.actions)
                        .into_iter()
                        .filter(|a| a.role == pt::Role::Attach && !a.background)
                        .filter(|a| tools.offers(tool, a, &shown.root))
                        .filter_map(|a| {
                            let command = pt::command_line(program, &a.argv)?;
                            Some((
                                a.label.clone(),
                                pt::terminal_label(&a.label, &shown.project),
                                command,
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let dark = !crate::theme::is_light();
        // A change of light or dark reaches a page that is ready (held until it is).
        if let Some(Status::Ready(r)) = &status {
            let key = self.key_of(r);
            if let Some(msg) = self.bridge_for(&key).theme(dark, &host_styles()) {
                self.send(&key, &msg);
            }
        }
        let declined = self.bridge.as_ref().is_some_and(|(_, b)| b.declined) && !allowed;
        // `TALARIA_DEMO_APP_ACTIVITY=1` opens Activity once, for screenshots.
        if std::env::var_os("TALARIA_DEMO").is_some()
            && std::env::var_os("TALARIA_DEMO_APP_ACTIVITY").is_some()
            && !self.demo_done
            && calls > 3
        {
            self.demo_done = true;
            self.activity = true;
        }
        let mut sub = vec![shown.project.clone()];
        if let Some(Status::Ready(r)) = &status {
            sub.push(
                format!("{} {}", r.server.name, r.server.version)
                    .trim()
                    .to_owned(),
            );
            if allowed {
                sub.push("allowed".into());
            }
        }
        let windowed = self.windowed;
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(THEME.border)
            .child(icon("gauge", 16., THEME.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_color(THEME.text)
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(format!("{} · dashboard", shown.tool)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(THEME.muted)
                            .truncate()
                            .child(sub.join(" · ")),
                    ),
            )
            .when_some(self.note.clone(), |d, note| {
                d.child(
                    div()
                        .max_w(px(260.))
                        .truncate()
                        .text_xs()
                        .text_color(THEME.error)
                        .child(note),
                )
            })
            .when(declined, |d| {
                d.child(
                    div()
                        .id("app-declined")
                        .cursor_pointer()
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .border_1()
                        .border_color(THEME.border)
                        .text_xs()
                        .text_color(THEME.muted)
                        .hover(|d| d.bg(THEME.panel))
                        .child("Not allowed · Ask again")
                        .tooltip(tip(
                            "The dashboard asks again the next time it uses its tool",
                        ))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some((_, b)) = this.bridge.as_mut() {
                                b.declined = false;
                            }
                            cx.notify();
                        })),
                )
            })
            .children(
                terminals
                    .into_iter()
                    .enumerate()
                    .map(|(i, (text, label, command))| {
                        let cwd = shown.root.to_string_lossy().into_owned();
                        div()
                            .id(("app-terminal", i))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap_1()
                            .px_2()
                            .py_0p5()
                            .rounded_md()
                            .border_1()
                            .border_color(THEME.border)
                            .text_xs()
                            .text_color(THEME.text)
                            .hover(|d| d.bg(THEME.panel))
                            .child(icon("terminal", 12., THEME.muted))
                            .child(text)
                            .tooltip(tip(if windowed {
                                "Opens in a terminal in the main window"
                            } else {
                                "Opens in a terminal"
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.read(cx).dispatch(Action::RunInTerminal {
                                    cwd: cwd.clone(),
                                    label: label.clone(),
                                    command: command.clone(),
                                });
                                cx.notify();
                            }))
                    }),
            )
            .child(
                header_button("app-activity", "history", self.activity)
                    .tooltip(tip("Activity"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.activity = !this.activity;
                        cx.notify();
                    })),
            )
            .child(if windowed {
                header_button("app-window", "panel-left", false)
                    .tooltip(tip("Back to the main window"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(DashboardEvent::BackToMain)))
            } else {
                header_button("app-window", "external-link", false)
                    .tooltip(tip("Open in a window of its own"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(DashboardEvent::PopOut)))
            })
            .child(
                header_button("app-close", "x", false)
                    .tooltip(tip("Close the dashboard"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_dashboard(cx))),
            );

        let body: gpui::AnyElement = match status {
            None | Some(Status::Starting) => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(THEME.muted)
                .child("Starting the dashboard…")
                .into_any_element(),
            Some(Status::Failed(msg)) => div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(div().text_color(THEME.error).max_w(px(520.)).child(msg))
                .child(
                    div()
                        .text_sm()
                        .text_color(THEME.muted)
                        .child("The tool's actions in the project menu still work."),
                )
                .child(
                    button("app-retry", "Retry".into(), false, false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.bridge = None;
                            let root = this.shown.root.clone();
                            this.model.update(cx, |m, cx| m.retry_app(&root, cx));
                        },
                    )),
                )
                .into_any_element(),
            Some(Status::Ready(r)) => {
                let pane = self.web.clone();
                let visible =
                    self.on_screen && !self.covered && self.ask.is_none() && !self.activity;
                let key = self.key_of(&r);
                let page = r.page.clone();
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        if !visible {
                            pane.borrow_mut().hide();
                            // A demo's check still reads the hidden page (a question is up).
                            if super::artifact_view::demo_check(&pane, window) {
                                window.on_next_frame(|w, _| w.refresh());
                            }
                            return;
                        }
                        let content = Content::Html {
                            key: &key,
                            html: &page,
                        };
                        let state = pane.borrow_mut().show(window, bounds, &content, dark);
                        if super::artifact_view::demo_check(&pane, window)
                            || state == web_view::State::Preparing
                        {
                            window.on_next_frame(|w, _| w.refresh());
                        }
                    },
                )
                .flex_1()
                .size_full()
                .into_any_element()
            }
        };
        let ask = self.ask_sheet(cx);
        let activity = self.activity_sheet(&shown, allowed, calls, cx);
        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            .bg(THEME.bg)
            .text_color(THEME.text)
            .child(header)
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .when_some(ask, |d, s| d.child(s))
            .when_some(activity, |d, s| d.child(s))
            .into_any_element()
    }

    /// Talaria's own question about a call: allow the app (once per server version), or run a tool
    /// that may destroy something (every time). It names the tool only, never the page's arguments.
    fn ask_sheet(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let a = self.ask.clone()?;
        let line = |t: String| div().text_sm().text_color(THEME.text).child(t);
        let (title, body, yes, danger) = match a.ask {
            Ask::Allow => (
                format!("Allow the {} dashboard?", a.server),
                vec![
                    format!(
                        "The page asks to use its tool “{}”. If you allow it, this version of the \
                         dashboard can call its own server's tools while it is open.",
                        a.label
                    ),
                    "Talaria still asks before any tool that may destroy something, and lists every \
                     call under Activity."
                        .to_owned(),
                ],
                "Allow".to_owned(),
                false,
            ),
            _ => (
                format!("Run “{}”?", a.label),
                vec![format!(
                    "The dashboard asks to run “{}”, which its server marks as one that may destroy \
                     something. Talaria asks every time.",
                    a.label
                )],
                format!("Run {}", a.label),
                true,
            ),
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::Hsla::from(THEME.bg).opacity(0.6))
                .child(
                    div()
                        .id("app-ask")
                        .occlude()
                        .w(px(440.))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(THEME.border)
                        .bg(THEME.bg)
                        .shadow_lg()
                        .child(
                            div()
                                .text_color(THEME.text)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .children(body.into_iter().map(line))
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .pt_1()
                                .child(
                                    button("app-ask-no", "Not now".into(), false, false).on_click(
                                        cx.listener(|this, _, _, cx| this.answer_ask(false, cx)),
                                    ),
                                )
                                .child(button("app-ask-yes", yes, !danger, danger).on_click(
                                    cx.listener(|this, _, _, cx| this.answer_ask(true, cx)),
                                )),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Every call the dashboard made (tool and when, never arguments or results), newest first, and a
    /// way to stop allowing the app.
    fn activity_sheet(
        &mut self,
        shown: &Shown,
        allowed: bool,
        calls: usize,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !self.activity {
            return None;
        }
        let m = self.model.read(cx);
        let t = now();
        let rows: Vec<gpui::AnyElement> = m
            .apps
            .activity
            .get(&shown.root)
            .map(|list| {
                list.iter()
                    .rev()
                    .take(60)
                    .map(|c| {
                        div()
                            .flex()
                            .gap_2()
                            .text_xs()
                            .child(
                                div()
                                    .w(px(80.))
                                    .flex_none()
                                    .text_color(THEME.muted)
                                    .child(ago(t - c.at)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(if c.failed { THEME.error } else { THEME.text })
                                    .child(if c.failed {
                                        format!("{} (failed){}", c.tool, times(c.count))
                                    } else {
                                        format!("{}{}", c.tool, times(c.count))
                                    }),
                            )
                            .into_any_element()
                    })
                    .collect()
            })
            .unwrap_or_default();
        let approval = m.apps.ready(&shown.root).map(|r| r.server.approval_key());
        Some(
            div()
                .absolute()
                .top(px(44.))
                .right(px(12.))
                .w(px(320.))
                .max_h(px(420.))
                .p_3()
                .flex()
                .flex_col()
                .gap_1()
                .rounded_lg()
                .border_1()
                .border_color(THEME.border)
                .bg(THEME.bg)
                .shadow_lg()
                .occlude()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(THEME.text)
                        .child(format!("Calls from this dashboard ({calls})")),
                )
                .when(rows.is_empty(), |d| {
                    d.child(div().text_xs().text_color(THEME.muted).child("None yet."))
                })
                .child(
                    div()
                        .id("app-activity-list")
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .overflow_y_scroll()
                        .max_h(px(300.))
                        .children(rows),
                )
                .when_some(approval.filter(|_| allowed), |d, key| {
                    d.child(
                        div()
                            .id("app-revoke")
                            .pt_2()
                            .cursor_pointer()
                            .text_xs()
                            .text_color(THEME.link)
                            .child("Stop allowing this dashboard")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let key = key.clone();
                                this.model.update(cx, |m, _| {
                                    m.state.app_approvals.remove(&key);
                                    m.dispatch(Action::AllowApp {
                                        key,
                                        allowed: false,
                                    });
                                });
                                this.activity = false;
                                cx.notify();
                            })),
                    )
                })
                .into_any_element(),
        )
    }
}

impl Render for DashboardPane {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pane(cx)
    }
}

/// A dashboard in a window of its own (ADR 0021 amendment 2026-12-08), beside the main window.
pub struct DashboardWindow {
    model: Entity<Model>,
    root: std::path::PathBuf,
    pane: Entity<DashboardPane>,
    /// Holds the window's keys, so ⌘W closes this window (not the main one).
    focus: gpui::FocusHandle,
    _event: gpui::Subscription,
}

impl Render for DashboardWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_action(|_: &crate::actions::CloseWindow, window, _| window.remove_window())
            .child(self.pane.clone())
    }
}

/// Brings the main window forward.
pub(crate) fn activate_main(cx: &mut App) {
    for h in cx.windows() {
        if let Some(h) = h.downcast::<Root>() {
            let _ = h.update(cx, |_, window, _| window.activate_window());
            return;
        }
    }
}

/// Brings forward the window showing `root`'s dashboard; false when there is none.
pub(crate) fn activate_dashboard_window(cx: &mut App, root: &std::path::Path) -> bool {
    for h in cx.windows() {
        let Some(h) = h.downcast::<DashboardWindow>() else {
            continue;
        };
        if h.read(cx).is_ok_and(|w| w.root == root) {
            return h
                .update(cx, |_, window, _| window.activate_window())
                .is_ok();
        }
    }
    false
}

/// Closes the window showing `root`'s dashboard, if there is one (its dashboard was closed or moved
/// back to the main window already, so its release changes nothing).
pub(crate) fn close_dashboard_window(cx: &mut App, root: &std::path::Path) {
    for h in cx.windows() {
        let Some(h) = h.downcast::<DashboardWindow>() else {
            continue;
        };
        if h.read(cx).is_ok_and(|w| w.root == root) {
            let _ = h.update(cx, |_, window, _| window.remove_window());
        }
    }
}

/// Opens a listed dashboard in a window of its own (or brings its window forward). Closing the
/// window closes the dashboard; Back to the main window moves it into the main window's pane.
pub(crate) fn open_dashboard_window(cx: &mut App, model: Entity<Model>, shown: Shown) {
    if activate_dashboard_window(cx, &shown.root) {
        return;
    }
    let demo = std::env::var_os("TALARIA_DEMO").is_some();
    let mut bounds = gpui::Bounds::centered(None, gpui::size(px(1000.), px(720.)), cx);
    // Down and right of the middle, so it does not sit square on the main window.
    bounds.origin.x += px(60.);
    bounds.origin.y += px(40.);
    let title = format!("{} · {}", shown.tool, shown.project);
    let opened = cx.open_window(
        gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            focus: !demo,
            // A demo window (for screenshots) never takes the user's keys, like the main one.
            kind: if demo {
                gpui::WindowKind::PopUp
            } else {
                gpui::WindowKind::Normal
            },
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        },
        |window, cx| {
            cx.new(|cx| {
                let root = shown.root.clone();
                let pane = cx.new(|cx| DashboardPane::new(model.clone(), shown, true, cx));
                let event = cx.subscribe_in(
                    &pane,
                    window,
                    |this: &mut DashboardWindow, _, ev: &DashboardEvent, window, cx| {
                        let root = this.root.clone();
                        match ev {
                            DashboardEvent::Close => {
                                this.model.update(cx, |m, cx| m.close_dashboard(&root, cx));
                                window.remove_window();
                            }
                            DashboardEvent::BackToMain => {
                                this.model.update(cx, |m, cx| m.back_to_main_app(&root, cx));
                                window.remove_window();
                                activate_main(cx);
                            }
                            DashboardEvent::Drafted => activate_main(cx),
                            DashboardEvent::PopOut => {}
                        }
                    },
                );
                // Closed with its window's own button: the dashboard closes (unless it went back
                // to the main window, or was closed already).
                cx.on_release(|this: &mut DashboardWindow, cx| {
                    let root = this.root.clone();
                    this.model.update(cx, |m, cx| {
                        if m.dashboards.get(&root).is_some_and(|o| o.windowed) {
                            m.close_dashboard(&root, cx);
                        }
                    });
                })
                .detach();
                let focus = cx.focus_handle();
                if !demo {
                    window.focus(&focus);
                }
                DashboardWindow {
                    model,
                    root,
                    pane,
                    focus,
                    _event: event,
                }
            })
        },
    );
    if opened.is_ok() && !demo {
        cx.activate(true);
    }
}

impl Root {
    /// Keeps one pane per dashboard listed for the main window (made when listed, shut when closed
    /// or moved to a window), tells each whether it is on screen and covered by an overlay, and
    /// hands each the answers for its page.
    pub(super) fn sync_dashboards(&mut self, cx: &mut Context<Self>) {
        let (wanted, on): (Vec<Shown>, Option<std::path::PathBuf>) = {
            let m = self.model.read(cx);
            (
                m.dashboards
                    .list
                    .iter()
                    .filter(|o| !o.windowed)
                    .map(|o| o.shown.clone())
                    .collect(),
                m.shown_app().map(|a| a.root.clone()),
            )
        };
        let mut i = 0;
        while i < self.dash_panes.len() {
            let root = self.dash_panes[i].0.read(cx).shown.root.clone();
            if wanted.iter().any(|w| w.root == root) {
                i += 1;
                continue;
            }
            let (pane, _) = self.dash_panes.remove(i);
            pane.update(cx, |p, cx| p.shut(cx));
        }
        for w in wanted {
            if self
                .dash_panes
                .iter()
                .any(|(p, _)| p.read(cx).shown.root == w.root)
            {
                continue;
            }
            let model = self.model.clone();
            let pane = cx.new(|cx| DashboardPane::new(model, w, false, cx));
            let sub = cx.subscribe(&pane, Self::dashboard_event);
            self.dash_panes.push((pane, sub));
        }
        self.demo_dashboards(cx);
        let covered = self.overlay_open();
        for (pane, _) in &self.dash_panes {
            pane.update(cx, |p, cx| {
                p.on_screen = on.as_deref() == Some(p.shown.root.as_path());
                p.covered = covered;
                p.deliver_answers(cx);
                if !p.web_wanted(cx) {
                    p.hide_web();
                }
            });
        }
    }

    /// A dashboard opened this run, as a row under its project (on its card and inside it): click it
    /// to go back to it, wherever it is; on hover, move it into or out of a window of its own, or
    /// close it. `place` keeps the two rows' ids apart.
    pub(super) fn dashboard_lines(
        &self,
        project_id: &str,
        place: &'static str,
        indent: f32,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let m = self.model.read(cx);
        let listed: Vec<ma::Opened> = m.dashboards.of_project(project_id).cloned().collect();
        let on = m.shown_app().map(|a| a.root.clone());
        listed
            .into_iter()
            .map(|o| {
                let m = self.model.read(cx);
                let root = o.shown.root.clone();
                let state = m.apps.summaries.get(&root).copied();
                let status = match m.apps.apps.get(&root) {
                    Some(Status::Failed(_)) => Some("stopped"),
                    Some(Status::Starting) | None => Some("starting"),
                    Some(Status::Ready(_)) => None,
                };
                let mut sub: Vec<String> = Vec::new();
                if o.windowed {
                    sub.push("in its own window".into());
                }
                if let Some(s) = status {
                    sub.push(s.into());
                } else if let Some(s) = state.filter(|s| *s != ma::Summary::Ok) {
                    sub.push(s.words().into());
                }
                let shown = on.as_deref() == Some(root.as_path());
                let key = format!("{place}-{project_id}-{}", root.display());
                let (r1, r2, r3) = (root.clone(), root.clone(), root.clone());
                let windowed = o.windowed;
                let show = o.shown.clone();
                let ring = state.map(|s| match s {
                    ma::Summary::Ok => THEME.muted,
                    ma::Summary::Working => THEME.working,
                    ma::Summary::Attention => THEME.accent,
                    ma::Summary::Failed => THEME.error,
                });
                let hover = div()
                    .absolute()
                    .top(px(4.))
                    .right_2()
                    .flex()
                    .gap_1()
                    .invisible()
                    .group_hover("dash-row", |s| s.visible())
                    .child(
                        div()
                            .id(gpui::SharedString::from(format!("dash-win-{key}")))
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .bg(THEME.panel)
                            .child(icon(
                                if windowed {
                                    "panel-left"
                                } else {
                                    "external-link"
                                },
                                12.,
                                THEME.muted,
                            ))
                            .tooltip(tip(if windowed {
                                "Back to the main window"
                            } else {
                                "Open in a window of its own"
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let model = this.model.clone();
                                if windowed {
                                    model.update(cx, |m, cx| m.back_to_main_app(&r1, cx));
                                    let root = r1.clone();
                                    cx.defer(move |cx| close_dashboard_window(cx, &root));
                                } else if let Some(shown) =
                                    model.update(cx, |m, cx| m.pop_out_app(&r1, cx))
                                {
                                    cx.defer(move |cx| open_dashboard_window(cx, model, shown));
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id(gpui::SharedString::from(format!("dash-x-{key}")))
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .bg(THEME.panel)
                            .child(icon("x", 12., THEME.muted))
                            .tooltip(tip("Close the dashboard"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.model.update(cx, |m, cx| m.close_dashboard(&r2, cx));
                                let root = r2.clone();
                                cx.defer(move |cx| close_dashboard_window(cx, &root));
                                cx.notify();
                            })),
                    );
                div()
                    .id(gpui::SharedString::from(format!("dash-{key}")))
                    .group("dash-row")
                    .relative()
                    .cursor_pointer()
                    .map(|d| {
                        super::sidebar_view::mark_selected(d, self.on_screen(shown, false, cx))
                    })
                    .pl(px(12. + indent))
                    .pr_3()
                    .py(px(5.))
                    .border_b_1()
                    .border_color(THEME.separator)
                    .flex()
                    .gap_2()
                    .items_start()
                    .child(div().mt(px(3.)).child(icon("gauge", 12., THEME.muted)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .text_color(THEME.text)
                                            .child(format!("{} dashboard", o.shown.tool)),
                                    )
                                    .when_some(ring, |d, c| {
                                        d.child(
                                            div()
                                                .flex_none()
                                                .size(px(8.))
                                                .rounded_full()
                                                .border_2()
                                                .border_color(c),
                                        )
                                    }),
                            )
                            .when(!sub.is_empty(), |d| {
                                d.child(
                                    div()
                                        .truncate()
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(sub.join(" · ")),
                                )
                            }),
                    )
                    .child(hover)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if windowed {
                            let (model, show, root) =
                                (this.model.clone(), show.clone(), r3.clone());
                            cx.defer(move |cx| {
                                if !activate_dashboard_window(cx, &root) {
                                    open_dashboard_window(cx, model, show);
                                }
                            });
                        } else {
                            let show = show.clone();
                            this.model.update(cx, |m, cx| m.show_app(show, cx));
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect()
    }

    /// Demo windows only, once the demo's dashboard is listed: `TALARIA_DEMO_APP_WINDOW=1` moves it
    /// into a window of its own, `TALARIA_DEMO_APP_BEHIND=<session id>` selects that session so the
    /// dashboard waits behind it as a row (synthetic clicks do not reach the window).
    fn demo_dashboards(&mut self, cx: &mut Context<Self>) {
        thread_local! {
            static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        if DONE.with(|d| d.get()) || std::env::var_os("TALARIA_DEMO").is_none() {
            return;
        }
        let Some(root) = self
            .model
            .read(cx)
            .dashboards
            .list
            .first()
            .map(|o| o.shown.root.clone())
        else {
            return;
        };
        DONE.with(|d| d.set(true));
        // `=<s>` waits that long first (the page loaded in the main pane), and
        // `TALARIA_DEMO_APP_BACK=<s>` brings it back that long after.
        let secs = |name: &str| {
            std::env::var(name)
                .ok()
                .map(|v| v.parse::<u64>().unwrap_or(0))
        };
        if let Some(wait) = secs("TALARIA_DEMO_APP_WINDOW") {
            let back = secs("TALARIA_DEMO_APP_BACK");
            let model = self.model.clone();
            cx.spawn(async move |_, cx| {
                let pause = |s: u64| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(s))
                };
                pause(wait).await;
                let r = root.clone();
                let _ = cx.update(|cx| {
                    if let Some(shown) = model.update(cx, |m, cx| m.pop_out_app(&r, cx)) {
                        open_dashboard_window(cx, model.clone(), shown);
                    }
                });
                if let Some(b) = back {
                    pause(b).await;
                    let _ = cx.update(|cx| {
                        model.update(cx, |m, cx| m.back_to_main_app(&root, cx));
                        close_dashboard_window(cx, &root);
                    });
                }
            })
            .detach();
        }
        if let Ok(id) = std::env::var("TALARIA_DEMO_APP_BEHIND") {
            self.model.read(cx).dispatch(Action::Select(id));
        }
    }

    fn dashboard_event(
        &mut self,
        pane: Entity<DashboardPane>,
        ev: &DashboardEvent,
        cx: &mut Context<Self>,
    ) {
        let root = pane.read(cx).shown.root.clone();
        match ev {
            DashboardEvent::Close => self.model.update(cx, |m, cx| m.close_dashboard(&root, cx)),
            DashboardEvent::PopOut => {
                let model = self.model.clone();
                if let Some(shown) = model.update(cx, |m, cx| m.pop_out_app(&root, cx)) {
                    cx.defer(move |cx| open_dashboard_window(cx, model, shown));
                }
            }
            DashboardEvent::BackToMain | DashboardEvent::Drafted => {}
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn times_read_plainly() {
        assert_eq!(super::ago(5.0), "5 s ago");
        assert_eq!(super::ago(125.0), "2 min ago");
        assert_eq!(super::ago(7300.0), "2 h ago");
    }
}
