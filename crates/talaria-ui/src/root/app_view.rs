//! A project tool's dashboard in the main pane (ADR 0021): a header naming the tool, its project and
//! its server (the page cannot pass itself off as Talaria), then the tool's MCP App in the locked-down
//! web view, which hides while any of Talaria's overlays is open. The page's messages go through
//! `talaria_core::mcp_app::PageBridge`; Talaria asks the user before an app's first call and before
//! every call of a tool that may destroy something. Nothing a page sends or receives is logged.

use gpui::{canvas, div, prelude::*, px, Context, FontWeight};
use serde_json::{json, Map, Value};
use talaria_core::mcp_app::{
    self as ma, code, Ask, Facts, HostFacts, Outcome, PageBridge, RpcError, Shown, Status,
};

use super::{artifact_view::header_button, sidebar_view::tip, Root};
use crate::icons::icon;
use crate::theme::THEME;
use crate::web_view::{self, Content};
use crate::Action;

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

impl Root {
    /// Whether the dashboard's web view has something to show this frame (else it is hidden).
    pub(super) fn app_web_wanted(&self, cx: &Context<Self>) -> bool {
        let m = self.model.read(cx);
        let ready = m
            .shown_app()
            .is_some_and(|s| m.apps.ready(&s.root).is_some());
        ready && !self.overlay_open()
    }

    /// Sends a message to the page loaded as `key` (dropped when another page is loaded now).
    fn app_send(&self, key: &str, message: &Value) {
        let web = self.app_web.borrow();
        if web.loaded_key() == Some(key) {
            web.eval(&ma::deliver_script(message));
        }
    }

    /// The bridge of the page loaded as `key`; a new page starts a new one.
    fn app_bridge_for(&mut self, key: &str) -> &mut PageBridge {
        if self.app_bridge.as_ref().is_none_or(|(k, _)| k != key) {
            self.app_bridge = Some((key.to_owned(), PageBridge::default()));
            self.app_ask = None;
        }
        &mut self.app_bridge.as_mut().unwrap().1
    }

    /// A message from the dashboard's page. Talaria decides what it is about: the dashboard on screen,
    /// and only while that page is the one loaded.
    pub(super) fn app_page_message(&mut self, key: String, text: String, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let Some(shown) = m.shown_app().cloned() else {
            // Kept loaded behind a session: its requests are refused, so its promises settle.
            if let Some(v) = ma::off_screen(&text) {
                self.app_send(&key, &v);
            }
            return;
        };
        let Some(ready) = m.apps.ready(&shown.root).cloned() else {
            return;
        };
        if ready.key(&shown.root) != key || self.app_web.borrow().loaded_key() != Some(&key) {
            return;
        }
        let approval = ready.server.approval_key();
        let allowed = m.state.app_approvals.contains(&approval);
        let root = shown.root.to_string_lossy().into_owned();
        let dark = !crate::theme::is_light();
        let outcome = self.app_bridge_for(&key).decide(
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
            Outcome::Reply(v) => self.app_send(&key, &v),
            Outcome::Initialize { id } => {
                let result = ma::initialize_result(&HostFacts {
                    version: env!("CARGO_PKG_VERSION").to_owned(),
                    dark,
                    locale: locale(),
                    time_zone: time_zone(),
                    tool: ready.app_tool().map(|t| t.raw.clone()),
                    styles: host_styles(),
                });
                self.app_bridge_for(&key).look = Some((dark, host_styles()));
                self.app_send(&key, &ma::reply(&id, Ok(result)));
            }
            Outcome::Initialized => {
                let mut out = vec![ma::tool_input()];
                out.extend(self.app_bridge_for(&key).take_held());
                for v in out {
                    self.app_send(&key, &v);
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
                    self.app_ask = Some(a);
                    self.answer_app_ask(yes != "0", cx);
                    return;
                }
                self.app_ask = Some(a);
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
                    let _ = this.update(cx, |this, cx| {
                        this.app_send(&key, &ma::reply(&id, result));
                        if let Some(note) = note {
                            this.show_toast(note, None, cx);
                        }
                    });
                })
                .detach();
            }
            Outcome::Message { id, text } => {
                // Answered at once: the text waits, unsent, in a new session in the tool's folder
                // (inside the project), which takes the screen.
                self.app_send(&key, &ma::reply(&id, Ok(json!({}))));
                self.model.read(cx).dispatch(Action::NewSessionWithDraft {
                    text,
                    cwd: Some(root.clone()),
                });
            }
            Outcome::Teardown => self.model.update(cx, |m, cx| m.close_app(cx)),
            Outcome::Ignore => {}
        }
    }

    /// The user answered about a call.
    fn answer_app_ask(&mut self, yes: bool, cx: &mut Context<Self>) {
        let Some(ask) = self.app_ask.take() else {
            return;
        };
        let Some(shown) = self.model.read(cx).shown_app().cloned() else {
            return;
        };
        if self.app_bridge.as_ref().is_none_or(|(k, _)| *k != ask.key) {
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
                self.app_ask = Some(AppAsk {
                    ask: Ask::Confirm,
                    ..ask
                });
                cx.notify();
                return;
            }
        }
        let bridge = self.app_bridge_for(&ask.key);
        let error = match bridge.answered(yes, ask.ask, now()) {
            Ok(()) if yes => None,
            Ok(()) => Some(RpcError::new(code::DECLINED, "the user said no")),
            Err(why) => Some(RpcError::new(code::BUSY, why)),
        };
        match error {
            Some(e) => self.app_send(&ask.key, &ma::reply(&ask.id, Err(e))),
            None => self.model.read(cx).dispatch(Action::AppCall {
                root: shown.root.to_string_lossy().into_owned(),
                key: ask.key,
                id: ask.id,
                method: "tools/call".into(),
                params: json!({ "name": ask.tool, "arguments": ask.arguments }),
            }),
        }
        cx.notify();
    }

    /// Answers the backend brought back go to their pages (an old page's are dropped).
    fn deliver_app_answers(&mut self, cx: &mut Context<Self>) {
        let answers = self
            .model
            .update(cx, |m, _| std::mem::take(&mut m.apps.answers));
        for a in answers {
            if let Some((k, b)) = self.app_bridge.as_mut() {
                if *k == a.key && a.slot {
                    b.finished();
                }
            }
            self.app_send(&a.key, &ma::reply(&a.id, a.result));
        }
    }

    /// Asks the page to wind down, then closes the dashboard (without waiting long for it).
    fn close_dashboard(&mut self, cx: &mut Context<Self>) {
        if let Some((key, b)) = self.app_bridge.as_ref() {
            if b.ready {
                self.app_send(key, &ma::teardown_request("closed"));
            }
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.model.update(cx, |m, cx| m.close_app(cx));
            });
        })
        .detach();
    }

    pub(super) fn app_pane(&mut self, shown: Shown, cx: &mut Context<Self>) -> gpui::AnyElement {
        self.deliver_app_answers(cx);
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
            let key = r.key(&shown.root);
            if let Some(msg) = self.app_bridge_for(&key).theme(dark, &host_styles()) {
                self.app_send(&key, &msg);
            }
        }
        let declined = self.app_bridge.as_ref().is_some_and(|(_, b)| b.declined) && !allowed;
        // `TALARIA_DEMO_APP_ACTIVITY=1` opens Activity once, for screenshots.
        if std::env::var_os("TALARIA_DEMO").is_some()
            && std::env::var_os("TALARIA_DEMO_APP_ACTIVITY").is_some()
            && !self.demo_artifact_done
            && calls > 3
        {
            self.demo_artifact_done = true;
            self.app_activity = true;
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
                            if let Some((_, b)) = this.app_bridge.as_mut() {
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
                            .tooltip(tip("Opens in a terminal"))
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
                header_button("app-activity", "history", self.app_activity)
                    .tooltip(tip("Activity"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app_activity = !this.app_activity;
                        cx.notify();
                    })),
            )
            .child(
                header_button("app-close", "x", false)
                    .tooltip(tip("Close"))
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
                            this.app_bridge = None;
                            this.model.update(cx, |m, cx| m.retry_app(cx));
                        },
                    )),
                )
                .into_any_element(),
            Some(Status::Ready(r)) => {
                let pane = self.app_web.clone();
                let visible = !self.overlay_open();
                let key = r.key(&shown.root);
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
        let ask = self.app_ask_sheet(cx);
        let activity = self.app_activity_sheet(&shown, allowed, calls, cx);
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .when_some(ask, |d, s| d.child(s))
            .when_some(activity, |d, s| d.child(s))
            .into_any_element()
    }

    /// Talaria's own question about a call: allow the app (once per server version), or run a tool
    /// that may destroy something (every time). It names the tool only, never the page's arguments.
    fn app_ask_sheet(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let a = self.app_ask.clone()?;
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
                                        cx.listener(|this, _, _, cx| {
                                            this.answer_app_ask(false, cx)
                                        }),
                                    ),
                                )
                                .child(button("app-ask-yes", yes, !danger, danger).on_click(
                                    cx.listener(|this, _, _, cx| this.answer_app_ask(true, cx)),
                                )),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Every call the dashboard made (tool and when, never arguments or results), newest first, and a
    /// way to stop allowing the app.
    fn app_activity_sheet(
        &mut self,
        shown: &Shown,
        allowed: bool,
        calls: usize,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !self.app_activity {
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
                                this.app_activity = false;
                                cx.notify();
                            })),
                    )
                })
                .into_any_element(),
        )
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
