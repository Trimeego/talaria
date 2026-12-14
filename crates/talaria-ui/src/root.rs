//! The main window: sidebar, transcript and composer.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    div, prelude::*, px, App, Bounds, Context, Entity, FontWeight, IntoElement, ParentElement,
    ScrollHandle, SharedString, Styled, Subscription, Window, WindowBounds, WindowOptions,
};
use talaria_core::{
    markdown::{self, Block},
    session::{Activity, SessionView},
    transcript::{Delivery, Row, ToolState},
    window_place::Place,
};
use talaria_gateway::{prompt::PromptKind, supervisor::ConnState};

use crate::{
    composer::{Composer, ComposerEvent},
    theme::{MONO, THEME},
    Action, Model,
};

/// The open "New branch lane" form of a project.
struct LaneForm {
    project: talaria_core::projects::ProjectSummary,
    /// The repo the worktree is made from (its folder).
    repo: String,
    busy: bool,
    error: Option<String>,
}

/// A branch lane Talaria made, shown until Hermes lists it (a session with nothing sent is not listed).
#[derive(Clone)]
struct NewLane {
    project_id: String,
    repo: String,
    path: String,
    label: String,
}

/// A short message with an optional undo, shown for a few seconds.
#[derive(Clone)]
struct Toast {
    id: u64,
    text: String,
    undo: Option<Action>,
}

mod app_view;
mod artifact_bridge_view;
mod artifact_view;
mod buddy_view;
mod cron_sheet;
mod endpoint_sheet;
mod phone_view;

/// A masked field per setting a catalog MCP server asks for, by setting name.
type McpFields = Vec<(String, Entity<Composer>)>;
mod install_view;
mod manage_view;
mod models_view;
mod palette_view;
mod panes_view;
mod row_menu;
mod row_window;
mod select_text;
mod settings_view;
mod setup_view;
mod sidebar_view;
pub(crate) use sidebar_view::tip;
mod signin_view;
mod splash_view;
mod voice_view;
mod whats_new_view;

/// A field to focus at the next render (focusing needs the window, which actions do not have).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Composer,
    Search,
    Palette,
}

pub struct Root {
    model: Entity<Model>,
    /// The web view for HTML and PDF artifacts, laid over the artifact pane (ADR 0016).
    web: std::rc::Rc<std::cell::RefCell<crate::web_view::WebPane>>,
    /// The prepared page (or PDF bytes) for the shown artifact version, made once per version.
    web_page: Option<(String, std::rc::Rc<str>)>,
    web_pdf: Option<(String, std::rc::Rc<[u8]>)>,
    /// The data version the page has.
    web_data: Option<String>,
    /// The artifact header's ⋯ menu is open; its Delete was clicked once.
    artifact_menu: bool,
    confirm_artifact_delete: bool,
    /// A page asked to run an action the user has not allowed yet: the sheet asking them.
    artifact_ask: Option<artifact_bridge_view::AskRun>,
    /// The open artifact's Activity screen is shown.
    artifact_activity: bool,
    /// The dashboards in the main window's pane (ADR 0021 amendment 2026-12-08), one per root listed
    /// in `Model.dashboards` and not in a window of its own; each keeps its page loaded while
    /// another pane is shown, so going back to it is instant.
    dash_panes: Vec<(Entity<app_view::DashboardPane>, gpui::Subscription)>,
    /// The page version whose activity was asked for (once per version).
    activity_asked: Option<String>,
    artifact_scroll: gpui::ScrollHandle,
    artifact_col_w: Option<f32>,
    demo_artifact_done: bool,
    /// The artifact whose title the rename field is editing (it shares the session's field).
    artifact_renaming: Option<String>,
    /// A redraw is due in a second for a running tool's timer.
    tool_tick: bool,
    /// The first launch has shown the window; the splash never comes back after that.
    splash_done: bool,
    /// When the window opened, so the splash gives up after [`splash_view::SPLASH_MAX`].
    opened: std::time::Instant,
    /// About Talaria is open.
    about: bool,
    /// The reading column's width, from the transcript's width in the last frame.
    col_w: Option<gpui::Pixels>,
    /// The management screens' scroll area, and their reading column's width from it (as `col_w`).
    manage_scroll: gpui::ScrollHandle,
    /// The scheduled task and custom endpoint sheets' scrolling, so Tab can bring a field into view.
    cron_scroll: gpui::ScrollHandle,
    ep_scroll: gpui::ScrollHandle,
    manage_col_w: Option<gpui::Pixels>,
    /// Talaria's own terminals that have been shown, by block id; each stays attached while the app runs.
    terminal_views: std::collections::HashMap<String, Entity<crate::terminal_view::TerminalView>>,
    /// The terminal last given the keyboard, so a newly shown one takes it once.
    terminal_focused: Option<String>,
    /// A terminal pane has the keyboard (as of this frame's render): with a terminal docked, the
    /// sidebar marks its row strongly and the main pane's softly, or the other way round.
    keys_in_terminal: bool,
    /// The terminal whose End awaits a second click.
    confirm_end: Option<String>,
    composer: Entity<Composer>,
    /// One-line editor for renaming the open session.
    rename_box: Entity<Composer>,
    /// One-line search over sessions, at the top of the sidebar.
    search_box: Entity<Composer>,
    renaming: Option<String>,
    toast: Option<Toast>,
    /// A voice button is held down (its release counts wherever the mouse is by then).
    voice_held: bool,
    scroll: ScrollHandle,
    /// Follow new output only while the reader is at the bottom.
    stick: bool,
    /// Where each session's transcript was scrolled when the user left it (pixels from the top),
    /// when that was not the end: coming back returns there instead of jumping to the end.
    scroll_marks: std::collections::HashMap<String, f32>,
    /// A position to return to, held until the transcript is tall enough to reach it (a session
    /// coming back may still be loading its rows), with when it was asked for.
    pending_mark: Option<(f32, std::time::Instant)>,
    last_selected: Option<String>,
    /// The session whose draft the composer currently shows.
    draft_for: Option<String>,
    /// Session whose delete awaits a second click.
    confirm_delete: Option<String>,
    /// The session row whose ⋯ menu is open (`<indent>-<session id>`: a session can be listed twice).
    session_menu_open: Option<String>,
    /// Transcript text selection (`select_text`): the selection, the pieces being drawn this frame,
    /// those painted last frame (what the mouse maps to) and their order, the session it belongs
    /// to, and the focus the transcript takes so ⌘C copies it.
    text_sel: Option<select_text::TextSel>,
    sel_pieces: std::cell::RefCell<Vec<select_text::Piece>>,
    /// Pictures stored inline in messages, decoded once (`picture`); each holds its bytes so its
    /// key, the bytes' address, is never reused while listed.
    inline_pictures: RefCell<InlinePictures>,
    sel_shown: Vec<select_text::Piece>,
    sel_order: std::collections::HashMap<String, usize>,
    sel_session: Option<String>,
    transcript_focus: gpui::FocusHandle,
    /// Message whose rewind awaits a second click.
    confirm_rewind: Option<i64>,
    /// Session whose model/reasoning picker is open.
    picker_for: Option<String>,
    /// Slash completion: the request counter, the highlighted row, and text whose menu was dismissed.
    slash_seq: u64,
    slash_sel: usize,
    slash_dismissed: Option<String>,
    /// The new-scheduled-task form on the Scheduled tasks screen.
    cron_name: Entity<Composer>,
    machine_name: Entity<Composer>,
    machine_alias: Entity<Composer>,
    /// The ESP Buddy's address, the row of its table being edited (and whose expression is being
    /// picked: 0 the first, then the steps), and the agent whose character is being picked.
    buddy_url: Entity<Composer>,
    /// What each message of the open conversation measured (`row_window`), the session and width that
    /// holds for, and whether last frame left some out.
    row_heights: row_window::Heights,
    row_heights_for: (Option<String>, Option<gpui::Pixels>),
    rows_left_out: bool,
    /// ⌘A waits for a frame with every message in it.
    sel_all_waits: bool,
    /// A redraw for the working marks' fade is on its way.
    pulse_tick: bool,
    /// The section of Settings looked at last, and whether its list was beside it last frame.
    settings_last: Option<talaria_core::manage::Panel>,
    settings_side: bool,
    /// The tour's step, while it runs.
    tour: Option<usize>,
    /// The providers unfolded on Settings → Models.
    models_open: std::collections::HashSet<String>,
    /// The program typed on Settings → Editor.
    editor_box: Entity<Composer>,
    /// Settings → Sign-in helpers (ADR 0022): the add / edit form's fields, which helper it edits
    /// (`Some(None)` adds one), its note, a Remove waiting for its second click, and whether the
    /// file was read since the screen opened.
    signin_label: Entity<Composer>,
    signin_program: Entity<Composer>,
    signin_args: Entity<Composer>,
    signin_form: Option<Option<String>>,
    signin_note: Option<String>,
    signin_remove: Option<(String, std::time::Instant)>,
    signin_seen: bool,
    buddy_edit: Option<(talaria_core::buddy::Mood, Option<usize>)>,
    buddy_pick: Option<String>,
    machine_hermes: Entity<Composer>,
    machine_home: Entity<Composer>,
    machine_auto: bool,
    machine_note: Option<String>,
    cron_schedule: Entity<Composer>,
    cron_prompt: Entity<Composer>,
    cron_folder: Entity<Composer>,
    /// The slide-in panel for a new or changed scheduled task, when open.
    cron_sheet: Option<cron_sheet::CronSheet>,
    /// The custom-endpoint form, while it is open, and its fields.
    endpoint_sheet: Option<endpoint_sheet::EndpointSheet>,
    /// The catalog MCP server being added, and a masked field per setting it asks for.
    mcp_adding: Option<(String, McpFields)>,
    ep_name: Entity<Composer>,
    ep_url: Entity<Composer>,
    ep_key: Entity<Composer>,
    ep_model: Entity<Composer>,
    demo_sheet_done: bool,
    /// A management row ("cron:<id>", "mcp:<name>") whose Remove awaits a second click.
    confirm_remove: Option<String>,
    /// The Model icons screen's open picker: `f:<family>` or `m:<model>`.
    model_icon_pick: Option<String>,
    /// The command palette, when open, and its query box and highlighted row.
    palette: Option<palette_view::PaletteMode>,
    palette_box: Entity<Composer>,
    palette_sel: usize,
    focus_next: Option<Focus>,
    /// The open title-bar menu.
    title_menu: Option<sidebar_view::TitleMenu>,
    /// The project whose name and look editor is open, and the one being renamed.
    project_menu: Option<String>,
    /// The project whose menu shows its icon and colour pickers (Appearance…).
    project_appearance: Option<String>,
    /// The project whose menu shows its tool's actions (they stay behind the tool's row).
    project_tool: Option<String>,
    project_renaming: Option<talaria_core::projects::ProjectSummary>,
    project_name_box: Entity<Composer>,
    /// The sidebar row being renamed from its ⋯ menu: its menu key (a session listed twice shows
    /// one field) and what it names.
    row_renaming: Option<(String, RowName)>,
    row_name_box: Entity<Composer>,
    lane_form: Option<LaneForm>,
    /// The provider whose API key field is open on the Providers screen.
    provider_key_for: Option<String>,
    /// The install plan is open (after "Install Hermes…", before "Install now").
    install_plan: bool,
    /// A masked field: what is typed goes to Hermes on Save and is cleared at once.
    provider_key_box: Entity<Composer>,
    provider_filter_box: Entity<Composer>,
    /// Searches the icon catalog in a project's icon popover.
    project_icon_box: Entity<Composer>,
    /// The icon under the pointer in that popover, named under its grid.
    icon_hover: Option<String>,
    /// A menu or popover a click outside just closed (`menu:<id>`, `icon:<id>`), and when.
    outside_closed: Option<(String, std::time::Instant)>,
    lane_branch_box: Entity<Composer>,
    new_lanes: Vec<NewLane>,
    /// The lane (its folder) whose Remove worktree was clicked once.
    confirm_lane_remove: Option<String>,
    demo_lane_done: bool,
    appearance_sub: Option<gpui::Subscription>,
    /// What Talaria's terminal host was last told: light, and the text and background colours.
    host_light: Option<(bool, u32, u32)>,
    /// A project the user clicked Remove on once; a second click within a few seconds removes it.
    confirm_project_delete: Option<String>,
    /// Whether the Projects overview lists the hidden folder groups under its "hidden folders" line.
    hidden_open: bool,
    /// The project whose New terminal menu (Terminal, Claude Code) is open.
    terminal_menu: Option<String>,
    _subs: Vec<Subscription>,
}

/// The main window's place now, for next time.
fn place_of(window: &Window, cx: &App) -> Option<Place> {
    let state = window.window_bounds();
    let b = state.get_bounds();
    Some(Place {
        display: window.display(cx)?.uuid().ok()?.to_string(),
        x: b.origin.x.into(),
        y: b.origin.y.into(),
        w: b.size.width.into(),
        h: b.size.height.into(),
        fullscreen: matches!(state, WindowBounds::Fullscreen(_)),
    })
}

/// Calls `save` with the window's place once it has stopped moving, and on quit.
fn keep_place(window: &mut Window, cx: &mut Context<Root>, save: impl Fn(Place) + 'static) {
    let moved: Rc<RefCell<Option<Place>>> = Rc::default();
    let flush = {
        let moved = moved.clone();
        Rc::new(move || {
            if let Some(p) = moved.take() {
                save(p);
            }
        })
    };
    let on_quit = flush.clone();
    cx.on_app_quit(move |_, _| {
        on_quit();
        async {}
    })
    .detach();
    let mut timer = None;
    cx.observe_window_bounds(window, move |_, window, cx| {
        let Some(p) = place_of(window, cx) else {
            return;
        };
        moved.replace(Some(p));
        let flush = flush.clone();
        let wait = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(500));
        // Replacing the last timer cancels it.
        drop(timer.replace(cx.spawn(async move |_, _| {
            wait.await;
            flush();
        })));
    })
    .detach();
}

/// `last` is where the window was last time; `save` is told where it is now. Without a place it can
/// go back to, the window opens at its usual size in the middle of the primary display.
pub fn open_main_window(
    cx: &mut App,
    model: Entity<Model>,
    last: Option<Place>,
    save: Option<impl Fn(Place) + 'static>,
) {
    // `TALARIA_WINDOW=<w>x<h>` sizes the window, for checking layouts at other sizes.
    let (w, h) = std::env::var("TALARIA_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
        })
        .unwrap_or((1100., 760.));
    let back = last.and_then(|p| {
        let display = cx
            .displays()
            .into_iter()
            .find(|d| d.uuid().is_ok_and(|u| u.to_string() == p.display))?;
        let size = display.bounds().size;
        p.fits(size.width.into(), size.height.into())
            .then(|| (display.id(), p))
    });
    let (display_id, window_bounds) = match back {
        Some((id, p)) => {
            let b = Bounds::new(gpui::point(px(p.x), px(p.y)), gpui::size(px(p.w), px(p.h)));
            let state = if p.fullscreen {
                WindowBounds::Fullscreen(b)
            } else {
                WindowBounds::Windowed(b)
            };
            (Some(id), state)
        }
        None => (
            None,
            WindowBounds::Windowed(Bounds::centered(None, gpui::size(px(w), px(h)), cx)),
        ),
    };
    // A demo window (for screenshots) never takes the user's keys: a panel that does not activate
    // the app, above other windows (a hidden window stops drawing).
    let demo = std::env::var_os("TALARIA_DEMO").is_some();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(window_bounds),
            display_id,
            focus: !demo,
            kind: if demo {
                gpui::WindowKind::PopUp
            } else {
                gpui::WindowKind::Normal
            },
            // Talaria draws its own title bar (settings and layout at its right end).
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Talaria".into()),
                appears_transparent: true,
                traffic_light_position: Some(gpui::point(px(13.), px(12.))),
            }),
            ..Default::default()
        },
        |window, cx| {
            // What the window shows counts as seen only while it is in front.
            let active = window.is_window_active();
            model.update(cx, |m, cx| m.set_window_active(active, cx));
            let root = cx.new(|cx| {
                cx.observe_window_activation(window, |this: &mut Root, window, cx| {
                    let active = window.is_window_active();
                    this.model
                        .update(cx, |m, cx| m.set_window_active(active, cx));
                })
                .detach();
                if let Some(save) = save {
                    keep_place(window, cx, save);
                }
                Root::new(model, cx)
            });
            let focus = root.read(cx).composer.clone();
            window.focus(&gpui::Focusable::focus_handle(focus.read(cx), cx));
            root
        },
    )
    .expect("open the main window");
    if !demo {
        cx.activate(true);
    }
}

/// Presses Tab (`true`) or Shift-Tab (`false`) for each of `keys`, a frame apart: gpui sends an
/// action to what had the keyboard when it was asked, so each press waits for the one before it to
/// have moved the keyboard (demo only).
fn press_tabs(mut keys: Vec<bool>, window: &mut Window, cx: &mut App) {
    if keys.is_empty() {
        return;
    }
    if keys.remove(0) {
        window.dispatch_action(Box::new(crate::actions::Tab), cx);
    } else {
        window.dispatch_action(Box::new(crate::actions::TabPrev), cx);
    }
    window.on_next_frame(move |window, cx| press_tabs(keys, window, cx));
}

/// What a sidebar row's name field renames.
#[derive(Debug, Clone)]
enum RowName {
    /// A Hermes session, with the title it had (unchanged is not sent).
    Session { id: String, title: String },
    /// A terminal, with the name its program gives it (typing that back clears the user's name).
    Terminal { block: String, own: String },
}

impl Root {
    /// The forms with more than one field, each in its fields' order with the scrolling it sits in.
    /// A box belongs to at most one, and only the form the focused box is in matters, so a closed
    /// form listed here is harmless.
    fn forms(&self) -> Vec<(Vec<Entity<Composer>>, gpui::ScrollHandle)> {
        let mut forms = vec![
            (
                vec![
                    self.cron_name.clone(),
                    self.cron_schedule.clone(),
                    self.cron_prompt.clone(),
                    self.cron_folder.clone(),
                ],
                self.cron_scroll.clone(),
            ),
            (
                vec![
                    self.ep_name.clone(),
                    self.ep_url.clone(),
                    self.ep_key.clone(),
                    self.ep_model.clone(),
                ],
                self.ep_scroll.clone(),
            ),
            (
                vec![
                    self.signin_label.clone(),
                    self.signin_program.clone(),
                    self.signin_args.clone(),
                ],
                self.manage_scroll.clone(),
            ),
            (
                vec![
                    self.machine_name.clone(),
                    self.machine_alias.clone(),
                    self.machine_hermes.clone(),
                    self.machine_home.clone(),
                ],
                self.manage_scroll.clone(),
            ),
        ];
        if let Some((_, fields)) = &self.mcp_adding {
            forms.push((
                fields.iter().map(|(_, f)| f.clone()).collect(),
                self.manage_scroll.clone(),
            ));
        }
        forms
    }

    /// Tab (`back == false`) or Shift-Tab in a form's field: the keyboard goes to the next or the
    /// previous field (`talaria_core::forms::step`), and at either end stays put. Outside a form,
    /// or with a completion menu or an input method's composition open, the field handles the key.
    fn step_form(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        for (form, scroll) in self.forms() {
            let Some(at) = form.iter().position(|f| f.read(cx).is_focused(window)) else {
                continue;
            };
            let field = form[at].read(cx);
            if field.menu_open() || field.composing() {
                return;
            }
            if let Some(to) = talaria_core::forms::step(form.len(), at, back) {
                let field = form[to].read(cx);
                field.focus(window);
                // Bring the field, with its label above it, into view.
                let (f, view) = (field.drawn_bounds(), scroll.bounds());
                if view.size.height > px(0.) && f.size.height > px(0.) {
                    let offset = scroll.offset().y;
                    let top = f.top() - view.top() - offset;
                    let y = talaria_core::forms::reveal(
                        (
                            f32::from(top - px(28.)),
                            f32::from(top + f.size.height + px(8.)),
                        ),
                        f32::from(view.size.height),
                        f32::from(offset),
                        f32::from(scroll.max_offset().height),
                    );
                    scroll.set_offset(gpui::point(scroll.offset().x, px(y)));
                }
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
    }

    pub fn new(model: Entity<Model>, cx: &mut Context<Self>) -> Self {
        let composer =
            cx.new(|cx| Composer::new(cx, "Message Hermes. Enter sends; Shift+Enter adds a line."));
        let rename_box = cx.new(|cx| Composer::new(cx, "Session name"));
        let project_name_box = cx.new(|cx| Composer::new(cx, "Project name"));
        let row_name_box = cx.new(|cx| Composer::new(cx, "Name"));
        // `TALARIA_DEMO_RENAME=<session or terminal block id>` opens that row's name field, for
        // screenshots.
        let demo_rename = std::env::var("TALARIA_DEMO_RENAME").ok().map(|id| {
            row_name_box.update(cx, |c, cx| c.set_text("Build server", cx));
            let target = if id.contains(':') {
                RowName::Terminal {
                    block: id.clone(),
                    own: String::new(),
                }
            } else {
                RowName::Session {
                    id: id.clone(),
                    title: String::new(),
                }
            };
            (format!("demo:{id}"), target)
        });
        let lane_branch_box = cx.new(|cx| Composer::new(cx, "Branch, e.g. feature/retry"));
        let provider_key_box = cx.new(|cx| Composer::new(cx, "Paste the API key").secret());
        let provider_filter_box = cx.new(|cx| Composer::new(cx, "Name, e.g. openai"));
        let project_icon_box = cx.new(|cx| {
            let mut c = Composer::new(
                cx,
                &format!("Search {} icons and logos", {
                    let n = crate::icons::CATALOG.len();
                    if n >= 1000 {
                        format!("{},{:03}", n / 1000, n % 1000)
                    } else {
                        n.to_string()
                    }
                }),
            );
            if let Ok(q) = std::env::var("TALARIA_DEMO_ICON_SEARCH") {
                c.set_text(&q, cx);
            }
            c
        });
        let search_box = cx.new(|cx| Composer::new(cx, "Search sessions"));
        // `TALARIA_DEMO_SEARCH`: the box shows the demo's query.
        if let Ok(q) = std::env::var("TALARIA_DEMO_SEARCH") {
            search_box.update(cx, |c, cx| c.set_text(&q, cx));
        }
        let palette_box = cx.new(|cx| Composer::new(cx, "Type a command, a session or a screen"));
        let cron_name = cx.new(|cx| Composer::new(cx, "Morning summary"));
        let machine_name = cx.new(|cx| Composer::new(cx, "Lab box"));
        let editor_box = cx.new(|cx| Composer::new(cx, "code, zed, or a full path"));
        let signin_label = cx.new(|cx| Composer::new(cx, "Refresh cloud credentials"));
        let signin_program = cx.new(|cx| Composer::new(cx, "~/bin/renew or a full path"));
        let signin_args = cx.new(|cx| Composer::new(cx, "--all (optional)"));
        let buddy_url = cx.new(|cx| Composer::new(cx, "espbuddy.local"));
        let machine_alias = cx.new(|cx| Composer::new(cx, "lab, or me@lab.example.com"));
        let machine_hermes = cx.new(|cx| Composer::new(cx, "hermes (on the login PATH)"));
        let machine_home = cx.new(|cx| Composer::new(cx, "default (~/.hermes)"));
        let cron_schedule = cx.new(|cx| Composer::new(cx, "weekdays at 9am"));
        let cron_prompt = cx.new(|cx| {
            Composer::new(
                cx,
                "What the task should do. It runs in a fresh session and cannot ask questions, so say everything it needs.",
            )
            .multiline()
        });
        let cron_folder = cx.new(|cx| Composer::new(cx, "/Users/you/code/project (optional)"));
        let ep_name = cx.new(|cx| Composer::new(cx, "A name, e.g. Lab server"));
        let ep_url = cx.new(|cx| Composer::new(cx, "e.g. http://lab.example:8000/v1"));
        let ep_key = cx.new(|cx| Composer::new(cx, "Paste the API key").secret());
        let ep_model = cx.new(|cx| Composer::new(cx, "The model's id, e.g. qwen3-32b"));
        let mut subs = vec![cx.observe(&model, |this, model, cx| {
            // Get started, once, when Hermes first answers (before that, its install card shows).
            let m = model.read(cx);
            if !m.view.welcomed
                && matches!(m.state.conn, Some(ConnState::Connected { .. }))
                && std::env::var_os("TALARIA_DEMO").is_none()
            {
                model.update(cx, |m, cx| {
                    m.set_view(cx, |v| v.welcomed = true);
                    m.dispatch(Action::ShowPanel(Some(talaria_core::manage::Panel::Setup)));
                });
            }
            // Switching sessions: keep what was typed for the old one, show the new one's draft.
            let selected = model.read(cx).state.selected.clone();
            if selected != this.draft_for {
                let typed = this.composer.read(cx).text().to_owned();
                if let Some(old) = this.draft_for.take() {
                    model.read(cx).dispatch(Action::Draft {
                        session_id: old,
                        text: typed,
                    });
                }
                let next = selected
                    .as_ref()
                    .and_then(|id| model.read(cx).state.drafts.get(id).cloned())
                    .unwrap_or_default();
                this.composer.update(cx, |c, cx| c.set_text(&next, cx));
                this.draft_for = selected;
            }
            // A command (`/undo`) asked for text in the composer.
            let wanted = model.update(cx, |m, _| {
                let here = m.state.selected.clone();
                match &m.state.prefill {
                    Some((id, _)) if Some(id) == here.as_ref() => m.state.prefill.take(),
                    _ => None,
                }
            });
            if let Some((_, text)) = wanted {
                this.composer.update(cx, |c, cx| c.set_text(&text, cx));
                // The text is the user's to send: the box takes the keyboard (back from a dashboard's
                // web view, which kept it after the click that asked). Demo windows never take focus.
                if std::env::var_os("TALARIA_DEMO").is_none() {
                    this.focus_next = Some(Focus::Composer);
                }
            }
            // Something the user did did not happen (the backend says why).
            if let Some(note) = model.update(cx, |m, _| m.state.note.take()) {
                this.show_toast(note, None, cx);
            }
            this.sync_menu(cx);
            cx.notify();
        })];
        subs.push(
            cx.subscribe(&composer, |this, _composer, ev: &ComposerEvent, cx| {
                let selected = this.model.read(cx).state.selected.clone();
                let Some(session_id) = selected else { return };
                match ev {
                    ComposerEvent::Submit(text) => this.submit_composer(text.clone(), cx),
                    ComposerEvent::SubmitBack => {}
                    ComposerEvent::Changed(text) => this.on_composer_changed(text, cx),
                    ComposerEvent::MenuMove(d) => {
                        let n = this.menu_items(cx).len();
                        if n > 0 {
                            this.slash_sel = (this.slash_sel as i64 + i64::from(*d))
                                .rem_euclid(n as i64)
                                as usize;
                        }
                        cx.notify();
                    }
                    ComposerEvent::MenuAccept => this.accept_menu(None, cx),
                    ComposerEvent::MenuDismiss => {
                        this.slash_dismissed = Some(this.composer.read(cx).text().to_owned());
                        this.sync_menu(cx);
                        cx.notify();
                    }
                    ComposerEvent::Interrupt => {
                        let running = this
                            .model
                            .read(cx)
                            .state
                            .open
                            .get(&session_id)
                            .filter(|v| v.running)
                            .map(|v| v.execution_generation);
                        if let Some(execution_generation) = running {
                            this.model.read(cx).dispatch(Action::Interrupt {
                                session_id,
                                execution_generation,
                            });
                        }
                    }
                }
            }),
        );
        subs.push(
            cx.subscribe(&rename_box, |this, rename_box, ev: &ComposerEvent, cx| {
                if !matches!(ev, ComposerEvent::Submit(_)) {
                    return;
                }
                if let Some(id) = this.artifact_renaming.take() {
                    if let ComposerEvent::Submit(text) = ev {
                        let title = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        if !title.is_empty() {
                            this.model
                                .read(cx)
                                .dispatch(Action::RenameArtifact { id, title });
                        }
                    }
                    rename_box.update(cx, |c, cx| c.clear(cx));
                    cx.notify();
                    return;
                }
                let Some(session_id) = this.renaming.take() else {
                    return;
                };
                if let ComposerEvent::Submit(text) = ev {
                    let title = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !title.is_empty() {
                        this.model
                            .read(cx)
                            .dispatch(Action::Rename { session_id, title });
                    }
                }
                rename_box.update(cx, |c, cx| c.clear(cx));
                cx.notify();
            }),
        );
        subs.push(
            cx.subscribe(&provider_filter_box, |_, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Changed(_)) {
                    cx.notify();
                }
            }),
        );
        subs.push(cx.subscribe(
            &project_icon_box,
            |this, _, ev: &ComposerEvent, cx| match ev {
                ComposerEvent::Changed(_) => cx.notify(),
                ComposerEvent::Submit(_) => this.pick_first_icon(cx),
                // Esc clears the search first, then closes.
                ComposerEvent::Interrupt => {
                    if this.project_icon_box.read(cx).text().is_empty() {
                        this.project_appearance = None;
                    } else {
                        this.project_icon_box.update(cx, |c, cx| c.clear(cx));
                    }
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe(
            &provider_key_box,
            |this, _, ev: &ComposerEvent, cx| match ev {
                ComposerEvent::Submit(_) => this.save_provider_key(cx),
                ComposerEvent::Interrupt => {
                    this.provider_key_for = None;
                    this.provider_key_box.update(cx, |c, cx| c.clear(cx));
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(cx.subscribe(
            &lane_branch_box,
            |this, _, ev: &ComposerEvent, cx| match ev {
                // Enter starts a session in the new lane; Escape closes the form.
                ComposerEvent::Submit(_) => this.start_lane(false, cx),
                ComposerEvent::Interrupt => {
                    this.lane_form = None;
                    cx.notify();
                }
                _ => {}
            },
        ));
        subs.push(
            cx.subscribe(&row_name_box, |this, name_box, ev: &ComposerEvent, cx| {
                let typed = match ev {
                    ComposerEvent::Submit(text) => Some(text.clone()),
                    ComposerEvent::Interrupt => None,
                    _ => return,
                };
                if let (Some((_, target)), Some(typed)) = (this.row_renaming.take(), typed) {
                    match target {
                        RowName::Session { id, title } => {
                            let typed = typed.split_whitespace().collect::<Vec<_>>().join(" ");
                            if !typed.is_empty() && typed != title {
                                this.model.read(cx).dispatch(Action::Rename {
                                    session_id: id,
                                    title: typed,
                                });
                            }
                        }
                        // Nothing typed, or the program's own name: the terminal keeps following
                        // what the program calls itself.
                        RowName::Terminal { block, own } => {
                            let name =
                                talaria_core::terminals::clean_name(&typed).filter(|n| *n != own);
                            this.model
                                .update(cx, |m, cx| m.rename_terminal(&block, name, cx));
                        }
                    }
                }
                this.row_renaming = None;
                name_box.update(cx, |c, cx| c.clear(cx));
                cx.notify();
            }),
        );
        subs.push(cx.subscribe(
            &project_name_box,
            |this, name_box, ev: &ComposerEvent, cx| {
                let edit = match ev {
                    ComposerEvent::Submit(text) => {
                        Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
                    }
                    ComposerEvent::Interrupt => None,
                    _ => return,
                };
                if let (Some(project), Some(name)) = (this.project_renaming.take(), edit) {
                    if !name.is_empty() && name != project.name {
                        this.model.read(cx).dispatch(Action::EditProject {
                            project,
                            edit: talaria_core::projects::ProjectEdit {
                                name: Some(name),
                                ..Default::default()
                            },
                        });
                    }
                }
                this.project_renaming = None;
                name_box.update(cx, |c, cx| c.clear(cx));
                cx.notify();
            },
        ));
        subs.push(
            cx.subscribe(&search_box, |this, search_box, ev: &ComposerEvent, cx| {
                match ev {
                    ComposerEvent::Changed(text) => {
                        this.model.read(cx).dispatch(Action::Search {
                            query: text.clone(),
                        });
                    }
                    // Esc leaves the search; Enter opens the first result.
                    ComposerEvent::Interrupt => {
                        search_box.update(cx, |c, cx| c.clear(cx));
                        this.model.read(cx).dispatch(Action::Search {
                            query: String::new(),
                        });
                    }
                    ComposerEvent::Submit(_) => {
                        let first = this
                            .model
                            .read(cx)
                            .state
                            .sidebar_sections()
                            .into_iter()
                            .flat_map(|(_, rows)| rows)
                            .next()
                            .map(|(r, _)| r.session_id);
                        if let Some(id) = first {
                            this.model.read(cx).dispatch(Action::Select(id));
                        }
                    }
                    _ => {}
                }
            }),
        );
        subs.push(
            cx.subscribe(&palette_box, |this, _, ev: &ComposerEvent, cx| match ev {
                ComposerEvent::Changed(_) => {
                    this.palette_sel = 0;
                    cx.notify();
                }
                ComposerEvent::MenuMove(by) => this.palette_move(*by, cx),
                ComposerEvent::MenuAccept | ComposerEvent::Submit(_) => this.palette_accept(cx),
                ComposerEvent::MenuDismiss | ComposerEvent::Interrupt => this.close_palette(cx),
                ComposerEvent::SubmitBack => {}
            }),
        );
        for field in [
            &machine_name,
            &machine_alias,
            &machine_hermes,
            &machine_home,
        ] {
            subs.push(cx.subscribe(field, |this, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Submit(_)) {
                    this.add_machine(cx);
                }
            }));
        }
        for field in [&signin_label, &signin_program, &signin_args] {
            subs.push(cx.subscribe(field, |this, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Submit(_)) {
                    this.save_signin_form(cx);
                }
            }));
        }
        subs.push(
            cx.subscribe(&editor_box, |this, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Submit(_)) {
                    this.save_editor(cx);
                }
            }),
        );
        subs.push(cx.subscribe(&buddy_url, |this, _, ev: &ComposerEvent, cx| {
            if matches!(ev, ComposerEvent::Submit(_)) {
                this.connect_buddy(cx);
            }
        }));
        for field in [&ep_name, &ep_url, &ep_key, &ep_model] {
            subs.push(cx.subscribe(field, |this, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Submit(_)) {
                    this.save_endpoint(cx);
                }
            }));
        }
        for field in [&cron_name, &cron_schedule, &cron_folder] {
            subs.push(cx.subscribe(field, |this, _, ev: &ComposerEvent, cx| {
                if matches!(ev, ComposerEvent::Submit(_)) {
                    this.save_cron(cx);
                }
            }));
        }
        // Wake once the splash's wait is up, so it ends even if nothing else changes.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(splash_view::SPLASH_MAX)
                .await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
        // Requests from artifact pages (`window.talaria`) arrive on the main thread, from WebKit.
        let web: std::rc::Rc<std::cell::RefCell<crate::web_view::WebPane>> = Default::default();
        let (page_tx, mut page_rx) = tokio::sync::mpsc::unbounded_channel();
        web.borrow_mut().set_inbox(page_tx);
        cx.spawn(async move |this, cx| {
            while let Some((key, message)) = page_rx.recv().await {
                if this
                    .update(cx, |root, cx| root.page_message(key, message, cx))
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
        let demo = std::env::var("TALARIA_DEMO").ok();
        Self {
            model,
            // Demo modes skip it; `TALARIA_DEMO=splash` holds it and `about` opens About, for screenshots.
            splash_done: demo.as_deref().is_some_and(|d| d != "splash"),
            opened: std::time::Instant::now(),
            about: demo.as_deref() == Some("about"),
            col_w: None,
            manage_scroll: gpui::ScrollHandle::new(),
            cron_scroll: gpui::ScrollHandle::new(),
            ep_scroll: gpui::ScrollHandle::new(),
            manage_col_w: None,
            composer,
            rename_box,
            project_name_box,
            row_renaming: demo_rename,
            row_name_box,
            // `TALARIA_DEMO_MENU=project` opens the first demo project's editor, for screenshots;
            // `TALARIA_DEMO_MENU=folder` the demo folder group's.
            project_menu: match std::env::var("TALARIA_DEMO_MENU").as_deref() {
                Ok("project") => Some(demo_project()),
                Ok("folder") => Some("/Users/demo/notes".to_owned()),
                _ => None,
            },
            // `TALARIA_DEMO_MENU=project` with `TALARIA_DEMO_APPEARANCE=1` also opens Appearance.
            project_appearance: std::env::var_os("TALARIA_DEMO_APPEARANCE").map(|_| demo_project()),
            // `TALARIA_DEMO_TOOL_OPEN=1` shows the demo project's tool actions, for screenshots.
            project_tool: std::env::var_os("TALARIA_DEMO_TOOL_OPEN").map(|_| demo_project()),
            project_renaming: None,
            lane_form: None,
            provider_key_for: None,
            // `TALARIA_DEMO_INSTALL=plan` opens it, for screenshots.
            install_plan: std::env::var("TALARIA_DEMO_INSTALL").as_deref() == Ok("plan"),
            provider_key_box,
            provider_filter_box,
            project_icon_box,
            icon_hover: None,
            outside_closed: None,
            lane_branch_box,
            new_lanes: Vec::new(),
            confirm_lane_remove: None,
            demo_lane_done: false,
            appearance_sub: None,
            host_light: None,
            confirm_project_delete: None,
            // `TALARIA_DEMO_HIDDEN=1` lists the hidden folder groups, for screenshots.
            hidden_open: std::env::var_os("TALARIA_DEMO_HIDDEN").is_some(),
            terminal_menu: None,
            terminal_views: Default::default(),
            terminal_focused: None,
            keys_in_terminal: false,
            confirm_end: None,
            search_box,
            renaming: None,
            toast: None,
            voice_held: false,
            web,
            artifact_ask: None,
            artifact_activity: false,
            dash_panes: Vec::new(),
            activity_asked: None,
            web_page: None,
            web_pdf: None,
            web_data: None,
            artifact_menu: false,
            confirm_artifact_delete: false,
            artifact_scroll: gpui::ScrollHandle::new(),
            artifact_col_w: None,
            demo_artifact_done: false,
            artifact_renaming: None,
            tool_tick: false,
            scroll: ScrollHandle::new(),
            stick: true,
            scroll_marks: Default::default(),
            pending_mark: None,
            last_selected: None,
            draft_for: None,
            confirm_delete: None,
            session_menu_open: None,
            text_sel: None,
            sel_pieces: Default::default(),
            inline_pictures: Default::default(),
            sel_shown: Vec::new(),
            sel_order: Default::default(),
            sel_session: None,
            transcript_focus: cx.focus_handle(),
            confirm_rewind: None,
            slash_seq: 0,
            slash_sel: 0,
            slash_dismissed: None,
            cron_name,
            machine_name,
            machine_alias,
            buddy_url,
            editor_box,
            signin_label,
            signin_program,
            signin_args,
            signin_form: None,
            signin_note: None,
            signin_remove: None,
            signin_seen: false,
            row_heights: Default::default(),
            row_heights_for: (None, None),
            rows_left_out: false,
            sel_all_waits: false,
            pulse_tick: false,
            settings_last: None,
            settings_side: false,
            // `TALARIA_DEMO_TOUR=<step>` shows the tour.
            tour: std::env::var("TALARIA_DEMO_TOUR")
                .ok()
                .and_then(|n| n.parse().ok())
                .filter(|n| *n < talaria_core::guide::tour().len()),
            // `TALARIA_DEMO=models` shows one provider unfolded.
            models_open: (std::env::var("TALARIA_DEMO").as_deref() == Ok("models"))
                .then(|| "anthropic".to_owned())
                .into_iter()
                .collect(),
            // `TALARIA_DEMO=buddy` shows one row of the table open.
            buddy_edit: (std::env::var("TALARIA_DEMO").as_deref() == Ok("buddy"))
                .then_some((talaria_core::buddy::Mood::Approval, None)),
            buddy_pick: None,
            machine_hermes,
            machine_home,
            machine_auto: false,
            machine_note: None,
            cron_schedule,
            cron_prompt,
            cron_folder,
            cron_sheet: None,
            endpoint_sheet: None,
            mcp_adding: None,
            ep_name,
            ep_url,
            ep_key,
            ep_model,
            demo_sheet_done: false,
            confirm_remove: None,
            model_icon_pick: std::env::var("TALARIA_DEMO_PICK").ok(),
            // `TALARIA_DEMO=palette` opens it, for looking at it.
            palette: std::env::var("TALARIA_DEMO")
                .is_ok_and(|v| v == "palette")
                .then_some(palette_view::PaletteMode::All),
            palette_box,
            palette_sel: 0,
            focus_next: None,
            // `TALARIA_DEMO_MENU=layout|settings` opens a title-bar menu, for screenshots.
            title_menu: match std::env::var("TALARIA_DEMO_MENU").as_deref() {
                Ok("layout") => Some(sidebar_view::TitleMenu::Layout),
                Ok("settings") => Some(sidebar_view::TitleMenu::Settings),
                _ => None,
            },
            // `TALARIA_DEMO=picker` opens it on the demo session, for looking at it.
            picker_for: std::env::var("TALARIA_DEMO")
                .is_ok_and(|v| v == "picker")
                .then(|| "ask".to_owned()),
            _subs: subs,
        }
    }

    /// The completions to show now: the gateway's answer for this session, while the typed text still
    /// extends what it answered, unless the user dismissed the menu for this text.
    fn menu_items(&self, cx: &App) -> Vec<talaria_gateway::slash::Candidate> {
        let st = &self.model.read(cx).state;
        let Some(sel) = st.selected.as_deref() else {
            return Vec::new();
        };
        let Some(menu) = st.slash.as_ref().filter(|m| m.session_id == sel) else {
            return Vec::new();
        };
        let typed = self.composer.read(cx).text();
        if !talaria_gateway::slash::wants_completion(typed)
            || !typed.starts_with(&menu.text)
            || self.slash_dismissed.as_deref() == Some(typed)
        {
            return Vec::new();
        }
        menu.completions.items.iter().take(10).cloned().collect()
    }

    /// Tells the composer whether a menu is open, so it routes arrows, Tab, Enter and Esc to it.
    fn sync_menu(&mut self, cx: &mut Context<Self>) {
        let open = !self.menu_items(cx).is_empty();
        if self.composer.read(cx).menu_open() != open {
            self.composer.update(cx, |c, _| c.set_menu(open));
        }
    }

    fn on_composer_changed(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(session_id) = self.model.read(cx).state.selected.clone() else {
            return;
        };
        if self.slash_dismissed.as_deref() != Some(text) {
            self.slash_dismissed = None;
            if talaria_gateway::slash::wants_completion(text) {
                self.slash_seq += 1;
                self.slash_sel = 0;
                self.model.read(cx).dispatch(Action::Complete {
                    session_id,
                    text: text.to_owned(),
                    seq: self.slash_seq,
                });
            }
        }
        self.sync_menu(cx);
        cx.notify();
    }

    /// Accept a completion row (the highlighted one when `index` is None). If the text already is that
    /// command, Enter means send it.
    fn accept_menu(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let items = self.menu_items(cx);
        let Some(item) = items.get(
            index
                .unwrap_or(self.slash_sel)
                .min(items.len().saturating_sub(1)),
        ) else {
            return;
        };
        let typed = self.composer.read(cx).text().to_owned();
        let Some(menu) = self.model.read(cx).state.slash.clone() else {
            return;
        };
        let tail: String = typed.chars().skip(menu.completions.replace_from).collect();
        if tail == item.text && index.is_none() {
            return self.submit_composer(typed.trim().to_owned(), cx);
        }
        let next = talaria_gateway::slash::accept(&typed, &menu.completions, item);
        self.composer.update(cx, |c, cx| c.set_text(&next, cx));
        self.on_composer_changed(&next, cx);
    }

    /// Sends what the composer holds: a message, or a `/command`.
    fn submit_composer(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(session_id) = self.model.read(cx).state.selected.clone() else {
            return;
        };
        let queued = self
            .model
            .read(cx)
            .state
            .open
            .get(&session_id)
            .is_some_and(|v| v.running);
        let model = self.model.clone();
        let parsed = talaria_gateway::slash::parse(&text);
        match parsed {
            // The model picker is ours, so a bare /model opens it instead of asking the gateway.
            Some(p) if p.name == "model" && p.arg.is_empty() => {
                self.picker_for = Some(session_id.clone());
                model.read(cx).dispatch(Action::LoadModelOptions {
                    session_id: session_id.clone(),
                });
            }
            Some(p) if matches!(p.name.as_str(), "new" | "reset") && p.arg.is_empty() => {
                let m = model.read(cx);
                m.dispatch(Action::NewSession {
                    cwd: m.new_session_cwd(),
                });
            }
            // The gateway's /help text is written for chat apps; the Commands screen is ours.
            Some(p) if matches!(p.name.as_str(), "help" | "commands") && p.arg.is_empty() => {
                model.read(cx).dispatch(Action::ShowPanel(Some(
                    talaria_core::manage::Panel::Commands,
                )));
            }
            Some(_) => model.read(cx).dispatch(Action::Slash {
                session_id: session_id.clone(),
                text,
                queued,
            }),
            None => model.read(cx).dispatch(Action::Submit {
                session_id: session_id.clone(),
                text,
                queued,
            }),
        }
        self.composer.update(cx, |c, cx| c.clear(cx));
        self.slash_dismissed = None;
        self.sync_menu(cx);
        model.read(cx).dispatch(Action::Draft {
            session_id,
            text: String::new(),
        });
        cx.notify();
    }

    fn slash_menu_view(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let items = self.menu_items(cx);
        if items.is_empty() {
            return None;
        }
        let sel = self.slash_sel.min(items.len() - 1);
        let rows: Vec<_> = items
            .into_iter()
            .enumerate()
            .map(|(i, it)| {
                let on = i == sel;
                div()
                    .id(("slash", i))
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .flex()
                    .gap_3()
                    .items_baseline()
                    .when(on, |d| d.bg(THEME.user_bg))
                    .hover(|s| s.bg(THEME.user_bg))
                    .child(
                        div()
                            .flex_none()
                            .text_sm()
                            .font_weight(if on {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(THEME.text)
                            .child(it.display.clone()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .text_color(THEME.muted)
                            .child(it.meta.clone()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.accept_menu(Some(i), cx)))
            })
            .collect();
        Some(
            div()
                .id("slash-menu")
                .max_h(px(220.))
                .overflow_y_scroll()
                .p_1()
                .flex()
                .flex_col()
                .rounded_md()
                .bg(THEME.panel)
                .border_1()
                .border_color(THEME.border)
                .children(rows)
                .into_any_element(),
        )
    }

    /// Opens the name field on a sidebar row (from its ⋯ menu), holding `current`.
    fn start_row_rename(
        &mut self,
        menu_key: String,
        target: RowName,
        current: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.session_menu_open = None;
        self.confirm_delete = None;
        self.confirm_end = None;
        self.buddy_pick = None;
        self.row_renaming = Some((menu_key, target));
        self.row_name_box.update(cx, |c, cx| {
            c.set_text(current, cx);
            c.focus(window);
        });
        cx.notify();
    }

    /// The name field of the row being renamed, when `menu_key` is that row. A click in it stays
    /// in it (the row would open its session or terminal).
    fn row_name_field(&self, menu_key: &str) -> Option<gpui::AnyElement> {
        let renaming = self.row_renaming.as_ref()?;
        let demo = renaming
            .0
            .strip_prefix("demo:")
            .is_some_and(|id| menu_key.ends_with(&format!("-{id}")));
        (renaming.0 == menu_key || demo).then(|| {
            div()
                .id("row-name-field")
                .w_full()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(self.row_name_box.clone())
                .into_any_element()
        })
    }

    fn start_rename(
        &mut self,
        session_id: &str,
        title: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.renaming = Some(session_id.to_owned());
        let title = if title == "Untitled" { "" } else { title };
        self.rename_box.update(cx, |c, cx| {
            c.set_text(title, cx);
            c.focus(window);
        });
        cx.notify();
    }

    /// Makes the form's worktree (off the UI thread), then starts a session, or Claude Code when
    /// `claude`, in it. A worktree outside the project's folders is attached to the project, so its
    /// sessions and terminals group under the repo.
    fn start_lane(&mut self, claude: bool, cx: &mut Context<Self>) {
        let Some(form) = self.lane_form.as_mut() else {
            return;
        };
        if form.busy {
            return;
        }
        let branch = self.lane_branch_box.read(cx).text().trim().to_owned();
        if branch.is_empty() {
            form.error = Some("Name the branch.".into());
            cx.notify();
            return;
        }
        form.busy = true;
        form.error = None;
        let repo = form.repo.clone();
        let project = form.project.clone();
        cx.notify();
        let task = cx.background_executor().spawn({
            let (repo, branch) = (repo.clone(), branch.clone());
            async move { talaria_core::worktree::add(std::path::Path::new(&repo), &branch) }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                let path = match result {
                    Ok(p) => p.to_string_lossy().into_owned(),
                    Err(e) => {
                        if let Some(f) = this.lane_form.as_mut() {
                            f.busy = false;
                            f.error = Some(e);
                        }
                        cx.notify();
                        return;
                    }
                };
                this.lane_form = None;
                this.lane_branch_box.update(cx, |c, cx| c.clear(cx));
                let label = std::path::Path::new(&path)
                    .file_name()
                    .map_or(branch.clone(), |n| n.to_string_lossy().into_owned());
                this.new_lanes.push(NewLane {
                    project_id: project.id.clone(),
                    repo,
                    path: path.clone(),
                    label,
                });
                let m = this.model.read(cx);
                let inside = project
                    .folders
                    .iter()
                    .any(|f| talaria_rex::is_under(&path, f));
                if !inside && !project.is_auto {
                    m.dispatch(Action::AddProjectFolder {
                        id: project.id.clone(),
                        path: path.clone(),
                    });
                }
                if claude {
                    let reuse = this.rex_session_of(&project.id, cx);
                    let m = this.model.read(cx);
                    m.open_terminal(project, true, reuse, m.terminals_in_rex(), Some(path));
                } else {
                    m.dispatch(Action::NewSession { cwd: Some(path) });
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Removes a lane's worktree (refused with changes; the branch stays) and detaches its folder.
    fn remove_lane(&mut self, project_id: String, path: String, cx: &mut Context<Self>) {
        self.confirm_lane_remove = None;
        let task = cx.background_executor().spawn({
            let path = path.clone();
            async move { talaria_core::worktree::remove(std::path::Path::new(&path)) }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.new_lanes.retain(|l| l.path != path);
                        let m = this.model.read(cx);
                        let attached = m
                            .state
                            .projects
                            .iter()
                            .flatten()
                            .any(|p| p.id == project_id && p.folders.contains(&path));
                        if attached {
                            m.dispatch(Action::RemoveProjectFolder {
                                id: project_id,
                                path,
                            });
                        } else {
                            m.dispatch(Action::LoadProjects);
                        }
                        this.show_toast("Worktree removed; its branch stays.".into(), None, cx);
                    }
                    Err(e) => this.show_toast(e, None, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Picks the light or dark palette for this frame: the user's lock, else macOS's appearance
    /// (`TALARIA_APPEARANCE=light|dark` overrides both, for screenshots). Watches macOS's switch.
    fn apply_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.appearance_sub.is_none() {
            self.appearance_sub = Some(cx.observe_window_appearance(window, |_, window, cx| {
                cx.notify();
                window.refresh();
            }));
        }
        let system_light = matches!(
            window.appearance(),
            gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight
        );
        let light = match std::env::var("TALARIA_APPEARANCE").as_deref() {
            Ok("light") => true,
            Ok("dark") => false,
            _ => self.model.read(cx).view.appearance.is_light(system_light),
        };
        // `TALARIA_TINT=blue|charcoal|midnight` forces a tint, for screenshots.
        let tint = match std::env::var("TALARIA_TINT").as_deref() {
            Ok("charcoal") => talaria_core::projects::Tint::Charcoal,
            Ok("midnight") => talaria_core::projects::Tint::Midnight,
            Ok("blue") => talaria_core::projects::Tint::Blue,
            _ => self.model.read(cx).view.tint,
        };
        let tint_changed = crate::theme::set_tint(tint.index());
        if crate::theme::set_light(light) || tint_changed {
            // Views drawn from a cache this frame catch up on the next one.
            window.on_next_frame(|w, _| w.refresh());
        }
        // Talaria's terminal host answers programs that ask whether the screen is light or dark, or
        // what its colours are; it may still hold the last run's answer, so it hears on the first
        // frame too.
        let colors = (
            crate::theme::rgb_hex(THEME.text),
            crate::theme::rgb_hex(THEME.bg),
        );
        if self.host_light != Some((light, colors.0, colors.1)) {
            self.host_light = Some((light, colors.0, colors.1));
            std::thread::spawn(move || {
                talaria_terminal::hosts::set_appearance_all(light, Some(colors));
            });
        }
    }

    /// `TALARIA_DEMO_LANE=1` (with `TALARIA_DEMO=project`): once the project is open, its New branch
    /// lane form, with an error, and a lane Hermes does not list yet (`=pending`: the lane only).
    fn demo_lane(&mut self, cx: &mut Context<Self>) {
        // `TALARIA_DEMO_KEY=<slug>` (with `TALARIA_DEMO=providers`): that provider's key field open,
        // with a made-up key typed, to show the mask.
        if let (Ok(slug), None) = (std::env::var("TALARIA_DEMO_KEY"), &self.provider_key_for) {
            if !self.demo_lane_done {
                self.provider_key_for = Some(slug);
                self.provider_key_box
                    .update(cx, |c, cx| c.set_text("made-up-demo-key-1234", cx));
                if let Ok(f) = std::env::var("TALARIA_DEMO_FILTER") {
                    self.provider_filter_box
                        .update(cx, |c, cx| c.set_text(&f, cx));
                }
            }
        }
        if self.demo_lane_done || std::env::var_os("TALARIA_DEMO_LANE").is_none() {
            return;
        }
        let Some(d) = self.model.read(cx).state.project_detail.clone() else {
            return;
        };
        self.demo_lane_done = true;
        let Some(repo) = d.repos.first().and_then(|r| r.path.clone()) else {
            return;
        };
        self.new_lanes.push(NewLane {
            project_id: d.summary.id.clone(),
            repo: repo.clone(),
            path: format!("{repo}-feature-retry"),
            label: format!("{}-feature-retry", d.repos[0].label),
        });
        if std::env::var("TALARIA_DEMO_LANE").as_deref() == Ok("pending") {
            return;
        }
        self.lane_form = Some(LaneForm {
            project: d.summary,
            repo,
            busy: false,
            error: Some("main is already checked out in kraft.".into()),
        });
    }

    /// `TALARIA_DEMO_SHEET=new|presets|models|edit` (with `TALARIA_DEMO=manage`): the scheduled
    /// task panel open, for screenshots.
    fn demo_cron_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(mode) = std::env::var("TALARIA_DEMO_SHEET") else {
            return;
        };
        if self.demo_sheet_done || std::env::var_os("TALARIA_DEMO").is_none() {
            return;
        }
        // `mcp-add` (with `TALARIA_DEMO=mcp`): the add form of the first catalog entry with settings.
        if mode == "mcp-add" {
            let entry = match &self.model.read(cx).state.manage.mcp_catalog {
                talaria_core::manage::Load::Ready(l) => l
                    .iter()
                    .find(|e| !e.installed && !e.env.is_empty())
                    .cloned(),
                _ => return,
            };
            self.demo_sheet_done = true;
            if let Some(e) = entry {
                let fields = e
                    .env
                    .iter()
                    .map(|spec| {
                        let hint = spec.prompt.clone();
                        (
                            spec.name.clone(),
                            cx.new(|cx| Composer::new(cx, &hint).secret()),
                        )
                    })
                    .collect::<McpFields>();
                if let Some((_, first)) = fields.first() {
                    self.demo_form_focus(first.clone(), window);
                }
                self.mcp_adding = Some((e.name.clone(), fields));
            }
            return;
        }
        // `endpoint` / `endpoint-new` (with `TALARIA_DEMO=providers`): the custom endpoint form.
        if let Some(edit) = match mode.as_str() {
            "endpoint" => Some(true),
            "endpoint-new" => Some(false),
            _ => None,
        } {
            let first = match &self.model.read(cx).state.manage.endpoints {
                talaria_core::manage::Load::Ready(l) => l.first().cloned(),
                _ => return,
            };
            self.demo_sheet_done = true;
            self.open_endpoint_sheet(first.as_ref().filter(|_| edit), window, cx);
            self.demo_form_focus(self.ep_name.clone(), window);
            return;
        }
        let job = match &self.model.read(cx).state.manage.cron {
            talaria_core::manage::Load::Ready(jobs) => jobs.first().cloned(),
            _ => return,
        };
        self.demo_sheet_done = true;
        self.open_cron_sheet(job.as_ref().filter(|_| mode == "edit"), window, cx);
        match mode.as_str() {
            "presets" => self.cron_sheet_demo_picker(true, cx),
            "models" => {
                self.apply_cron_preset_demo(cx);
                self.cron_sheet_demo_picker(false, cx)
            }
            "new" => self.apply_cron_preset_demo(cx),
            _ => {}
        }
        // `TALARIA_DEMO_LONG_PROMPT=1`: a prompt taller than its box, the caret at its end.
        if std::env::var_os("TALARIA_DEMO_LONG_PROMPT").is_some() {
            let long: String = (1..=24)
                .map(|i| {
                    format!(
                        "{i}. Step {i} of the morning summary: check it and note what changed.\n"
                    )
                })
                .collect();
            self.cron_prompt
                .update(cx, |c, cx| c.set_text(long.trim_end(), cx));
        }
        self.demo_form_focus(self.cron_name.clone(), window);
    }

    /// `TALARIA_DEMO_FOCUS=<n>[,-<m>]`: the form's first field takes the keyboard, then Tab is
    /// pressed `n` times (and Shift-Tab `m` times) through the real key path (`Root::step_form`),
    /// for screenshots of where it lands.
    fn demo_form_focus(&self, first: Entity<Composer>, window: &mut Window) {
        let Ok(spec) = std::env::var("TALARIA_DEMO_FOCUS") else {
            return;
        };
        let keys: Vec<bool> = spec
            .split(',')
            .filter_map(|n| n.trim().parse::<i32>().ok())
            .flat_map(|n| std::iter::repeat_n(n > 0, n.unsigned_abs() as usize))
            .collect();
        // Two frames: the sheet is drawn once before its fields can take the keyboard and keys.
        window.on_next_frame(move |window, cx| {
            first.read(cx).focus(window);
            window.refresh();
            window.on_next_frame(move |window, cx| press_tabs(keys, window, cx));
        });
    }

    /// Shows a message for a few seconds; a newer one replaces it.
    /// While the shown session runs a tool, draws again each second so its timer counts up.
    fn tick_running_tools(&mut self, cx: &mut Context<Self>) {
        if self.tool_tick {
            return;
        }
        let running = self.model.read(cx).state.selected_view().is_some_and(|v| {
            v.transcript.rows.iter().any(|r| {
                matches!(
                    r,
                    Row::Tool {
                        state: ToolState::Running,
                        started: Some(_),
                        ..
                    }
                )
            })
        });
        if !running {
            return;
        }
        self.tool_tick = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(1))
                .await;
            let _ = this.update(cx, |t, cx| {
                t.tool_tick = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn show_toast(&mut self, text: String, undo: Option<Action>, cx: &mut Context<Self>) {
        let id = self.toast.as_ref().map_or(1, |t| t.id + 1);
        self.toast = Some(Toast { id, text, undo });
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(8))
                .await;
            let _ = this.update(cx, |t, cx| {
                if t.toast.as_ref().is_some_and(|x| x.id == id) {
                    t.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn toast_view(&self, t: Toast, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .absolute()
            .bottom_4()
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_center()
                    .px_4()
                    .py_2()
                    .rounded_lg()
                    .bg(THEME.user_bg)
                    .border_1()
                    .border_color(THEME.border)
                    .text_color(THEME.text)
                    .child(t.text.clone())
                    .when_some(t.undo.clone(), |d, undo| {
                        d.child(
                            div()
                                .id("toast-undo")
                                .cursor_pointer()
                                .underline()
                                .child("Undo")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.model.read(cx).dispatch(undo.clone());
                                    this.toast = None;
                                    cx.notify();
                                })),
                        )
                    }),
            )
    }

    /// Chips for images queued for the next message, and the button that adds one.
    fn attachment_row(
        &self,
        session_id: &str,
        attachments: &[talaria_core::session::Attachment],
        error: Option<String>,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let sid = session_id.to_owned();
        let model = self.model.clone();
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .items_center()
            .text_xs()
            .child(
                div()
                    .id("attach-image")
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_color(THEME.muted)
                    .hover(|d| d.text_color(THEME.text).bg(THEME.panel))
                    .child("＋ Attach image")
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_image(&sid, cx))),
            );
        for a in attachments {
            let (m, s, p) = (model.clone(), session_id.to_owned(), a.path.clone());
            row = row.child(
                div()
                    .id(SharedString::from(format!("att-{}", a.path)))
                    .flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(THEME.panel)
                    .text_color(THEME.text)
                    .when_some(a.source.clone(), |d, src| {
                        use gpui::StyledImage;
                        d.child(
                            gpui::img(src)
                                .size(px(28.))
                                .rounded_sm()
                                .object_fit(gpui::ObjectFit::Cover)
                                .with_fallback(|| div().into_any_element()),
                        )
                    })
                    .child(a.name.clone())
                    .child(
                        div()
                            .id(SharedString::from(format!("att-x-{}", a.path)))
                            .cursor_pointer()
                            .text_color(THEME.muted)
                            .hover(|d| d.text_color(THEME.text))
                            .child("✕")
                            .on_click(move |_, _, cx| {
                                m.read(cx).dispatch(Action::DetachImage {
                                    session_id: s.clone(),
                                    path: p.clone(),
                                })
                            }),
                    ),
            );
        }
        if let Some(e) = error {
            row = row.child(div().text_color(THEME.error).child(e));
        }
        row
    }

    /// Files dropped on the message box (`session::composer_drop`): images are attached; other files
    /// are named at the end of the message, for an agent on this Mac to read. A remote profile's
    /// agent cannot read this Mac's files, so there only images are taken.
    fn drop_on_composer(
        &mut self,
        session_id: &str,
        paths: &gpui::ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let d = talaria_core::session::composer_drop(paths.paths());
        for path in d.images {
            self.model.read(cx).dispatch(Action::AttachImage {
                session_id: session_id.to_owned(),
                path,
            });
        }
        let remote = talaria_core::machines::split(&self.model.read(cx).state.profile)
            .1
            .is_some();
        let mut notes = Vec::new();
        if !d.text.is_empty() {
            if remote {
                notes.push(
                    "Only images can be added here: this profile runs on another machine."
                        .to_owned(),
                );
            } else {
                self.composer
                    .update(cx, |c, cx| c.append(&format!("{} ", d.text), cx));
            }
        }
        if d.skipped > 0 {
            notes.push(match d.skipped {
                1 => "1 file was not added: its name has control characters.".to_owned(),
                n => format!("{n} files were not added: their names have control characters."),
            });
        }
        if std::env::var_os("TALARIA_DEMO").is_none() {
            self.composer.read(cx).focus(window);
        }
        if !notes.is_empty() {
            self.show_toast(notes.join(" "), None, cx);
        }
    }

    fn pick_image(&mut self, session_id: &str, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        let sid = session_id.to_owned();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                for p in paths {
                    let (sid, path) = (sid.clone(), p.to_string_lossy().into_owned());
                    let _ = this.update(cx, |t, cx| {
                        t.model.read(cx).dispatch(Action::AttachImage {
                            session_id: sid,
                            path,
                        })
                    });
                }
            }
        })
        .detach();
    }

    /// Asks where to save, then has the backend write the open session's transcript there.
    fn export(&mut self, format: &'static str, cx: &mut Context<Self>) {
        let Some(view) = self.model.read(cx).state.selected_view().cloned() else {
            return;
        };
        let dir = std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join("Downloads"))
            .unwrap_or_default();
        let slug: String = view
            .title
            .as_deref()
            .filter(|t| !t.is_empty())
            .unwrap_or("conversation")
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_lowercase();
        let name = format!("{slug}.{format}");
        let picked = cx.prompt_for_new_path(&dir, Some(&name));
        let session_id = view.session_id.clone();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = picked.await {
                let path = path.to_string_lossy().into_owned();
                let _ = this.update(cx, |t, cx| {
                    t.model.read(cx).dispatch(Action::Export {
                        session_id,
                        format: format.to_owned(),
                        path,
                    })
                });
            }
        })
        .detach();
    }

    fn new_in_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Start Here".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                if let Some(dir) = paths.first() {
                    let cwd = dir.to_string_lossy().into_owned();
                    let _ = this.update(cx, |t, cx| {
                        t.model
                            .read(cx)
                            .dispatch(Action::NewSession { cwd: Some(cwd) })
                    });
                }
            }
        })
        .detach();
    }

    /// Markdown blocks, every text selectable (`sel_text`). `lead` is copied before the first
    /// block's text (a list item's marker).
    fn blocks(&self, blocks: &[Block], prefix: &str, lead: &str) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(blocks.iter().enumerate().map(|(n, b)| {
                let id = format!("{prefix}-{n}");
                let lead = if n == 0 { lead } else { "" };
                let spans_piece = |spans: &[markdown::Span]| {
                    let (text, runs) = spans_runs(spans);
                    self.sel_text(format!("t{id}"), lead, text, runs)
                };
                match b {
                    Block::Paragraph(spans) => div().flex().flex_col().child(spans_piece(spans)),
                    Block::Heading { level, spans } => div()
                        .flex()
                        .flex_col()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(match level {
                            1 => 22.,
                            2 => 19.,
                            _ => 16.,
                        }))
                        .child(spans_piece(spans)),
                    Block::Code { text, lang } => {
                        let copy = text.clone();
                        let body = self.sel_text(
                            format!("t{id}"),
                            lead,
                            text.clone(),
                            code_runs(text, lang.as_deref()),
                        );
                        div().child(
                            div()
                                .id(SharedString::from(format!("code-{id}")))
                                .group("code")
                                .relative()
                                .rounded_md()
                                .bg(THEME.code_bg)
                                .child(
                                    div()
                                        .id(SharedString::from(format!("codescroll-{id}")))
                                        .px_3()
                                        .py_2()
                                        .font_family(MONO)
                                        .text_sm()
                                        // Long lines scroll sideways; nothing is cut off.
                                        .overflow_x_scroll()
                                        .child(body),
                                )
                                .child(
                                    copy_button(format!("copy-{id}"), "Copy", copy, "code")
                                        .absolute()
                                        .top_1()
                                        .right_1(),
                                ),
                        )
                    }
                    Block::Quote(inner) => div()
                        .flex()
                        .flex_col()
                        .pl_3()
                        .border_l_2()
                        .border_color(THEME.border)
                        .text_color(THEME.muted)
                        .child(self.blocks(inner, &id, "> ")),
                    Block::List { start, items } => {
                        div().flex().flex_col().gap_1().pl_4().children(
                            items.iter().enumerate().map(|(i, item)| {
                                // A task item's box is its marker.
                                let task = matches!(item.first(), Some(Block::Paragraph(s))
                                    if s.first().is_some_and(|f| f.text.starts_with(['☐', '☑'])));
                                let marker = match start {
                                    Some(s) => format!("{}.", s + i as u64),
                                    None if task => String::new(),
                                    None => "•".to_owned(),
                                };
                                // Not a flex row of marker and text: nested in another row, the
                                // inner text was measured at its narrowest and drawn a letter per
                                // line. The text is a plain block; the marker sits in its padding.
                                div()
                                    .relative()
                                    .pl(px(if task { 4. } else { 22. }))
                                    .child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .top_0()
                                            .text_color(THEME.muted)
                                            .child(marker.clone()),
                                    )
                                    // Each item its own prefix: with the list's, every item's
                                    // text had one key, so a selection in one painted (and
                                    // copied) the same columns of all of them.
                                    .child(self.blocks(
                                        item,
                                        &format!("{id}-i{i}"),
                                        &format!("{marker} "),
                                    ))
                            }),
                        )
                    }
                    Block::Rule => div().h(px(1.)).bg(THEME.border),
                    Block::Table { aligns, head, rows } => self.table(&id, aligns, head, rows),
                }
            }))
    }

    /// A Markdown table: columns as wide as their longest text within limits, cells wrap, and a table
    /// wider than the column scrolls sideways (nothing is cut off). Every cell is selectable text.
    fn table(
        &self,
        id: &str,
        aligns: &[markdown::Align],
        head: &[Vec<markdown::Span>],
        rows: &[Vec<Vec<markdown::Span>>],
    ) -> gpui::Div {
        let cols = head.len().max(rows.iter().map(Vec::len).max().unwrap_or(0));
        let chars = |c: &[markdown::Span]| c.iter().map(|s| s.text.chars().count()).sum::<usize>();
        let widths: Vec<gpui::Pixels> = (0..cols)
            .map(|c| {
                let longest = std::iter::once(head)
                    .chain(rows.iter().map(Vec::as_slice))
                    .filter_map(|r| r.get(c))
                    .map(|cell| chars(cell))
                    .max()
                    .unwrap_or(0);
                px((longest as f32 * 8.5 + 24.).clamp(48., 320.))
            })
            .collect();
        let line = |r: usize, cells: &[Vec<markdown::Span>], header: bool| {
            div()
                .flex()
                .flex_row()
                .when(header, |d| {
                    d.font_weight(FontWeight::BOLD).bg(THEME.code_bg)
                })
                .when(r > 0, |d| d.border_t_1().border_color(THEME.border))
                .children((0..cols).map(|c| {
                    let (text, runs) = cells.get(c).map(|s| spans_runs(s)).unwrap_or_default();
                    let cell = div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .w(widths[c])
                        .px_2()
                        .py_1()
                        .when(c > 0, |d| d.border_l_1().border_color(THEME.border));
                    let cell = match aligns.get(c) {
                        Some(markdown::Align::Right) => cell.text_right(),
                        Some(markdown::Align::Center) => cell.text_center(),
                        _ => cell,
                    };
                    cell.child(self.sel_text(format!("t{id}-r{r}-c{c}"), "", text, runs))
                }))
        };
        // As wide as its columns (plus the border), not the reading column.
        let total = widths.iter().fold(px(2.), |a, w| a + *w);
        div().child(
            div()
                .id(SharedString::from(format!("table-{id}")))
                .overflow_x_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .w(total)
                        .border_1()
                        .border_color(THEME.border)
                        .rounded_md()
                        .text_sm()
                        .child(line(0, head, true))
                        .children(
                            rows.iter()
                                .enumerate()
                                .map(|(r, cells)| line(r + 1, cells, false)),
                        ),
                ),
        )
    }

    /// A message's pictures as thumbnails in fixed boxes (so the row's height is known before they
    /// load); a file opens in its usual app on click. One that cannot be drawn shows its name.
    fn pictures(
        &self,
        key: &str,
        pictures: &[talaria_core::pictures::Picture],
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        use gpui::StyledImage;
        use talaria_core::pictures::Picture;
        let named = |name: String| {
            div()
                .px_2()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(THEME.border)
                .text_xs()
                .text_color(THEME.muted)
                .child(format!("Image · {name}"))
                .into_any_element()
        };
        let boxed = |id: String, img: gpui::Img| {
            div()
                .id(SharedString::from(id))
                .flex_none()
                .w(px(160.))
                .h(px(120.))
                .rounded_md()
                .overflow_hidden()
                .bg(THEME.code_bg)
                .child(
                    img.size_full()
                        .object_fit(gpui::ObjectFit::Contain)
                        .with_fallback(|| div().into_any_element()),
                )
        };
        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_2()
            .children(pictures.iter().enumerate().map(|(i, p)| match p {
                Picture::File(path) => {
                    let open = path.clone();
                    boxed(format!("pic-{key}-{i}"), gpui::img(path.clone()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| cx.open_with_system(&open)))
                        .into_any_element()
                }
                Picture::Inline(bytes) => match self.inline_picture(bytes) {
                    Some(image) => {
                        boxed(format!("pic-{key}-{i}"), gpui::img(image)).into_any_element()
                    }
                    None => named(p.name()),
                },
                Picture::Staged(_) | Picture::Omitted => named(p.name()),
            }))
    }

    /// The decoded image for bytes a stored message carried, made once.
    fn inline_picture(
        &self,
        bytes: &std::sync::Arc<talaria_core::pictures::Inline>,
    ) -> Option<std::sync::Arc<gpui::Image>> {
        let format = match bytes.mime.as_str() {
            "image/png" => gpui::ImageFormat::Png,
            "image/jpeg" | "image/jpg" => gpui::ImageFormat::Jpeg,
            "image/gif" => gpui::ImageFormat::Gif,
            "image/webp" => gpui::ImageFormat::Webp,
            _ => return None,
        };
        let key = std::sync::Arc::as_ptr(bytes) as usize;
        let mut cache = self.inline_pictures.borrow_mut();
        if let Some((_, image)) = cache.get(&key) {
            return Some(image.clone());
        }
        if cache.len() >= 64 {
            cache.clear();
        }
        let image = std::sync::Arc::new(gpui::Image::from_bytes(format, bytes.data.clone()));
        cache.insert(key, (bytes.clone(), image.clone()));
        Some(image)
    }

    fn row(&self, row: &Row, view: &SessionView, cx: &mut Context<Self>) -> gpui::AnyElement {
        match row {
            Row::User {
                key: user_key,
                text,
                delivery,
                input_id,
                message_id,
                pictures,
            } => {
                let message_id = *message_id;
                let status: Option<(String, gpui::Rgba)> = match delivery {
                    Delivery::Sending => Some(("Sending…".into(), THEME.muted)),
                    Delivery::Retrying => {
                        Some(("Reconnecting, will send again…".into(), THEME.working))
                    }
                    Delivery::Queued => {
                        Some(("Queued behind the running turn".into(), THEME.muted))
                    }
                    Delivery::Failed(m) => Some((format!("Not sent: {m}"), THEME.error)),
                    Delivery::Persisted => None,
                };
                let failed = matches!(delivery, Delivery::Failed(_));
                let steer_admission = match (delivery, input_id) {
                    (Delivery::Queued, Some(id)) => view.queued_admission(id).map(str::to_owned),
                    _ => None,
                };
                let model = self.model.clone();
                let session_id = view.session_id.clone();
                let input_id = input_id.clone();
                // A column aligned to the end, not a row: in a row the bubble's text is measured at
                // its unwrapped width, so a wrapped message gets one line of height and the next row
                // draws over the rest.
                // Branch and Rewind float beside the bubble on hover: row actions take no layout
                // space (a hidden line inside the bubble made it taller than its text). The whole row
                // is the hover group, so the pointer can travel to them.
                let hover_group = message_id.map(|mid| SharedString::from(format!("umsg-{mid}")));
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .when_some(hover_group.clone(), |d, g| d.group(g))
                    .child(
                        div()
                            .relative()
                            // Room is kept beside the bubble for its two hover buttons.
                            .max_w(self.col_w.map_or(px(620.), |w| (w - px(64.)).min(px(620.))))
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(THEME.user_bg)
                            .flex()
                            .flex_col()
                            .gap_1()
                            // Typed Markdown: every newline the user typed stays a line break.
                            .when(!text.trim().is_empty(), |d| {
                                d.child(self.blocks(
                                    &markdown::parse_typed(text),
                                    &format!("u{}", user_key.0),
                                    "",
                                ))
                            })
                            .when(!pictures.is_empty(), |d| {
                                d.child(self.pictures(&format!("u{}", user_key.0), pictures, cx))
                            })
                            .when_some(status, |d, (s, c)| {
                                d.child(div().text_xs().text_color(c).child(s))
                            })
                            .when_some(steer_admission, |d, admission_id| {
                                let (m, s) = (model.clone(), session_id.clone());
                                d.child(
                                    div()
                                        .id("steer-input")
                                        .cursor_pointer()
                                        .text_xs()
                                        .underline()
                                        .text_color(THEME.text)
                                        .child("Steer now: the agent reads this mid-turn")
                                        .on_click(move |_, _, cx| {
                                            m.read(cx).dispatch(Action::Steer {
                                                session_id: s.clone(),
                                                admission_id: admission_id.clone(),
                                            })
                                        }),
                                )
                            })
                            .when_some(message_id, |d, mid| {
                                let confirming = self.confirm_rewind == Some(mid);
                                let (mb, sb) = (self.model.clone(), view.session_id.clone());
                                let sr = view.session_id.clone();
                                let group = hover_group.clone().unwrap_or_default();
                                d.child(
                                    div()
                                        .absolute()
                                        .right_full()
                                        .bottom(px(4.))
                                        .mr_2()
                                        .flex()
                                        .gap_1()
                                        // `TALARIA_DEMO_HOVER=1`: shown, for screenshots.
                                        .when(
                                            !confirming
                                                && std::env::var_os("TALARIA_DEMO_HOVER").is_none(),
                                            |d| d.invisible().group_hover(group, |s| s.visible()),
                                        )
                                        .child(
                                            div()
                                                .id(("branch-from", mid as usize))
                                                .cursor_pointer()
                                                .size(px(22.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_md()
                                                .hover(|s| s.bg(THEME.panel))
                                                .tooltip(sidebar_view::tip("Branch from here"))
                                                .child(crate::icons::icon(
                                                    "git-branch",
                                                    13.,
                                                    THEME.muted,
                                                ))
                                                .on_click(move |_, _, cx| {
                                                    mb.read(cx).dispatch(Action::Branch {
                                                        session_id: sb.clone(),
                                                        through_message_id: Some(mid),
                                                    })
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id(("rewind-to", mid as usize))
                                                .cursor_pointer()
                                                .size(px(22.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_md()
                                                .hover(|s| s.bg(THEME.panel))
                                                .tooltip(sidebar_view::tip(if confirming {
                                                    "Click again: drops everything after"
                                                } else {
                                                    "Rewind to here"
                                                }))
                                                .child(crate::icons::icon(
                                                    "undo-2",
                                                    13.,
                                                    if confirming {
                                                        THEME.error
                                                    } else {
                                                        THEME.muted
                                                    },
                                                ))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if this.confirm_rewind == Some(mid) {
                                                        this.confirm_rewind = None;
                                                        this.model.read(cx).dispatch(
                                                            Action::Rewind {
                                                                session_id: sr.clone(),
                                                                message_id: mid,
                                                            },
                                                        );
                                                    } else {
                                                        this.confirm_rewind = Some(mid);
                                                        cx.spawn(async move |this, cx| {
                                                            cx.background_executor()
                                                                .timer(
                                                                    std::time::Duration::from_secs(
                                                                        4,
                                                                    ),
                                                                )
                                                                .await;
                                                            let _ = this.update(cx, |t, cx| {
                                                                if t.confirm_rewind == Some(mid) {
                                                                    t.confirm_rewind = None;
                                                                    cx.notify();
                                                                }
                                                            });
                                                        })
                                                        .detach();
                                                    }
                                                    cx.notify();
                                                })),
                                        ),
                                )
                            })
                            .when(failed && input_id.is_some(), |d| {
                                let input_id = input_id.clone().unwrap_or_default();
                                let (m1, s1, i1) =
                                    (model.clone(), session_id.clone(), input_id.clone());
                                d.child(
                                    div()
                                        .flex()
                                        .gap_3()
                                        .text_xs()
                                        .child(
                                            div()
                                                .id("retry-input")
                                                .cursor_pointer()
                                                .underline()
                                                .text_color(THEME.text)
                                                .child("Retry")
                                                .on_click(move |_, _, cx| {
                                                    m1.read(cx).dispatch(Action::RetryInput {
                                                        session_id: s1.clone(),
                                                        input_id: i1.clone(),
                                                    })
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id("discard-input")
                                                .cursor_pointer()
                                                .text_color(THEME.muted)
                                                .child("Discard")
                                                .on_click(move |_, _, cx| {
                                                    model.read(cx).dispatch(Action::DiscardInput {
                                                        session_id: session_id.clone(),
                                                        input_id: input_id.clone(),
                                                    })
                                                }),
                                        ),
                                )
                            }),
                    )
                    .into_any_element()
            }
            Row::Assistant { key, text, open } => div()
                .id(SharedString::from(format!("msg-{}", key.0)))
                .group("msg")
                .relative()
                .flex()
                .flex_col()
                .text_color(THEME.text)
                .child(self.blocks(&markdown::parse(text), &format!("a{}", key.0), ""))
                // A reply still streaming has nothing final to copy yet.
                .when(!*open, |d| {
                    d.child(
                        copy_button(
                            format!("copymsg-{}", key.0),
                            "Copy reply",
                            text.clone(),
                            "msg",
                        )
                        .absolute()
                        .top_0()
                        .right_0(),
                    )
                })
                .into_any_element(),
            Row::Reasoning { key, text, open } => {
                let shown = *open || view.expanded.contains(key);
                let key = *key;
                div()
                    .text_sm()
                    .text_color(THEME.muted)
                    .pl_3()
                    .border_l_2()
                    .border_color(THEME.border)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        self.toggle_header(
                            format!("reason-{}", key.0),
                            &view.session_id,
                            key,
                            if *open { "Thinking…" } else { "Reasoning" },
                            shown,
                        )
                        .when(*open, |d| d.text_color(THEME.working)),
                    )
                    .when(shown, |d| {
                        d.child(self.blocks(&markdown::parse(text), &format!("r{}", key.0), ""))
                    })
                    .into_any_element()
            }
            Row::Tool {
                key,
                name,
                context,
                state,
                percent,
                summary,
                args,
                output,
                duration_s,
                failed,
                diff,
                started,
                ..
            } => {
                let open = view.expanded.contains(key);
                // A running tool counts up, so a long wait does not look like a freeze.
                let running_for = (*state == ToolState::Running)
                    .then_some(*started)
                    .flatten()
                    .map(|t| format_elapsed(t.elapsed().as_secs()));
                let (icon, color) = match (*failed, *state) {
                    (true, _) => ("✗", THEME.error),
                    (false, ToolState::Running) => ("▸", THEME.working),
                    (false, ToolState::Done) => ("✓", THEME.ok),
                };
                let key = *key;
                let model = self.model.clone();
                let session_id = view.session_id.clone();
                let has_detail = args.is_some() || output.is_some() || diff.is_some();
                // An artifact tool that worked: a card opening what it made (ADR 0016).
                let made = (!*failed && talaria_core::artifacts::is_artifact_tool(name))
                    .then(|| {
                        output
                            .as_deref()
                            .and_then(talaria_core::artifacts::tool_result_artifact)
                    })
                    .flatten();
                let artifact_card = made.map(|(id, title)| {
                    let model = self.model.clone();
                    div()
                        .id(SharedString::from(format!("tool-art-{}", key.0)))
                        .cursor_pointer()
                        .mt_1()
                        .px_2()
                        .py_1p5()
                        .rounded_md()
                        .border_1()
                        .border_color(THEME.border)
                        .bg(THEME.bg)
                        .flex()
                        .items_center()
                        .gap_2()
                        .hover(|d| d.border_color(THEME.focus))
                        .child(crate::icons::icon("layout-dashboard", 14., THEME.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(THEME.text)
                                .child(title),
                        )
                        .child(div().text_xs().text_color(THEME.link).child("Open"))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            model.update(cx, |m, cx| m.show_artifact(&id, None, cx))
                        })
                });
                div()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(THEME.panel)
                    .when(*failed, |d| d.border_1().border_color(THEME.error))
                    .text_sm()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("tool-{}", key.0)))
                            .flex()
                            .gap_2()
                            .items_center()
                            .when(has_detail, |d| d.cursor_pointer())
                            .child(div().text_color(color).child(icon))
                            .child(div().font_family(MONO).child(name.clone()))
                            .when_some(context.clone(), |d, c| {
                                d.child(div().flex_1().truncate().text_color(THEME.muted).child(c))
                            })
                            .when(context.is_none(), |d| d.child(div().flex_1()))
                            .when_some(*percent, |d, p| {
                                d.child(div().text_color(THEME.muted).child(format!("{p}%")))
                            })
                            .when_some(running_for, |d, t| {
                                d.child(div().text_xs().text_color(THEME.working).child(t))
                            })
                            .when_some(duration_s.filter(|_| *state == ToolState::Done), |d, t| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(THEME.muted)
                                        .child(format_duration(t)),
                                )
                            })
                            .when(has_detail, |d| {
                                d.child(div().text_color(THEME.muted).child(if open {
                                    "▾"
                                } else {
                                    "▸"
                                }))
                            })
                            .on_click(move |_, _, cx| {
                                if has_detail {
                                    let (sid, key) = (session_id.clone(), key);
                                    model.update(cx, |m, cx| {
                                        m.update_state(cx, |st| {
                                            st.session_mut(&sid).toggle_expanded(key)
                                        })
                                    });
                                }
                            }),
                    )
                    .when_some(artifact_card, |d, c| d.child(c))
                    .when(*failed && !open, |d| {
                        d.child(
                            div().text_xs().text_color(THEME.error).child(
                                summary
                                    .clone()
                                    .unwrap_or_else(|| "This tool reported an error".into()),
                            ),
                        )
                    })
                    .when(!*failed && !open, |d| {
                        d.when_some(summary.clone(), |d, s| {
                            d.child(div().text_xs().text_color(THEME.muted).child(s))
                        })
                    })
                    .when(open, |d| {
                        d.when_some(args.clone(), |d, a| {
                            d.child(self.detail_block(format!("args-{}", key.0), "Arguments", a))
                        })
                        .when_some(output.clone(), |d, o| {
                            d.child(self.detail_block(format!("out-{}", key.0), "Output", o))
                        })
                        .when_some(diff.clone(), |d, o| {
                            d.child(self.detail_block(format!("diff-{}", key.0), "Changes", o))
                        })
                    })
                    .into_any_element()
            }
            Row::Notice { key, text, .. } => div()
                .flex()
                .flex_col()
                .text_sm()
                .text_color(THEME.muted)
                .child(self.sel_text(format!("n{}", key.0), "", text.clone(), Vec::new()))
                .into_any_element(),
            // A plugin's own words, set apart from Hermes's replies and labelled with the plugin.
            Row::Card {
                key,
                plugin_id,
                text,
                ..
            } => div()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(THEME.border)
                .bg(THEME.panel)
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(format!("From the {plugin_id} plugin")),
                )
                .child(self.blocks(&markdown::parse(text), &format!("c{}", key.0), ""))
                .into_any_element(),
            Row::Error { key, message, .. } => div()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(THEME.error)
                .text_color(THEME.error)
                .flex()
                .flex_col()
                .child(self.sel_text(format!("e{}", key.0), "", message.clone(), Vec::new()))
                .into_any_element(),
        }
    }

    /// Hermes's warning about a model pick (cost, data policy, a large context to re-read). Nothing
    /// is switched until the user says so; neither button is the default.
    fn model_confirm_card(
        &self,
        session_id: &str,
        c: talaria_core::session::ModelConfirm,
    ) -> gpui::AnyElement {
        let (yes_model, no_model) = (self.model.clone(), self.model.clone());
        let (sid, sid2) = (session_id.to_owned(), session_id.to_owned());
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(THEME.user_bg)
                .hover(|d| d.bg(THEME.border))
                .child(label)
        };
        let target = c.model.clone();
        div()
            .px_3()
            .py_3()
            .rounded_lg()
            .border_1()
            .border_color(THEME.accent)
            .bg(THEME.panel)
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(THEME.accent)
                    .child(format!("{}: switch to {target}?", c.title)),
            )
            .child(div().text_sm().child(c.message.clone()))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("model-confirm-yes", "Switch anyway").on_click(
                        move |_, _, cx| {
                            yes_model.read(cx).dispatch(Action::SetModel {
                                session_id: sid.clone(),
                                model: c.model.clone(),
                                provider: c.provider.clone(),
                                confirm: Some(c.token.clone()),
                            })
                        },
                    ))
                    .child(
                        button("model-confirm-no", "Keep the current model").on_click(
                            move |_, _, cx| {
                                no_model.read(cx).dispatch(Action::CancelModelConfirm {
                                    session_id: sid2.clone(),
                                })
                            },
                        ),
                    ),
            )
            .into_any_element()
    }

    fn prompts(&self, view: &SessionView) -> Vec<gpui::AnyElement> {
        let confirm = view
            .model_confirm
            .clone()
            .map(|c| self.model_confirm_card(&view.session_id, c));
        view.prompts
            .iter()
            .map(|p| {
                let busy = view.answering.contains(&p.prompt.prompt_id);
                let title = match p.kind {
                    PromptKind::Approval => "Approval needed",
                    PromptKind::Clarify => "Hermes is asking",
                };
                let body = p
                    .command
                    .clone()
                    .or_else(|| p.question.clone())
                    .or_else(|| p.description.clone());
                let model = self.model.clone();
                div()
                    .px_3()
                    .py_3()
                    .rounded_lg()
                    .border_1()
                    .border_color(THEME.accent)
                    .bg(THEME.panel)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(THEME.accent)
                            .child(title),
                    )
                    // A command reads as code; a question as prose. Both wrap.
                    .when_some(body, |d, b| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .when(p.kind == PromptKind::Approval, |d| {
                                    d.font_family(MONO).text_sm()
                                })
                                .child(b),
                        )
                    })
                    .child(
                        // A question's choices are a list, one per line (they can be long); an
                        // approval's few short ones sit in a row, wrapping when narrow.
                        div()
                            .flex()
                            .gap_2()
                            .map(|d| match p.kind {
                                PromptKind::Clarify => d.flex_col(),
                                PromptKind::Approval => d.flex_wrap(),
                            })
                            .children(p.choices.iter().enumerate().map(|(i, choice)| {
                                let (model, prompt, choice) =
                                    (model.clone(), p.prompt.clone(), choice.clone());
                                let kind = p.kind;
                                div()
                                    .id(SharedString::from(format!(
                                        "choice-{}-{i}",
                                        p.prompt.prompt_id
                                    )))
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(THEME.user_bg)
                                    .when(busy, |d| d.opacity(0.5))
                                    .when(!busy, |d| {
                                        d.cursor_pointer().hover(|d| d.bg(THEME.border))
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_start()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(choice.clone()),
                                            )
                                            // The shortcut that picks this choice.
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .text_color(THEME.muted)
                                                    .child(format!("⌘{}", i + 1)),
                                            ),
                                    )
                                    .on_click(move |_, _, cx| {
                                        if busy {
                                            return;
                                        }
                                        let a = match kind {
                                            PromptKind::Approval => Action::Approve {
                                                prompt: prompt.clone(),
                                                choice: choice.clone(),
                                            },
                                            PromptKind::Clarify => Action::Clarify {
                                                prompt: prompt.clone(),
                                                answer: choice.clone(),
                                            },
                                        };
                                        model.read(cx).dispatch(a);
                                    })
                            })),
                    )
                    .into_any_element()
            })
            .chain(confirm)
            .collect()
    }

    /// ⌘1, ⌘2, … pick the choice of the first open prompt; no choice is ever the default.
    fn on_shortcut(&mut self, ev: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        if self.about && ev.keystroke.key == "escape" {
            self.about = false;
            cx.notify();
            return;
        }
        if self.tour.is_some() && ev.keystroke.key == "escape" {
            self.tour_to(None, cx);
            return;
        }
        let m = &ev.keystroke.modifiers;
        if !m.platform || m.shift || m.alt {
            return;
        }
        let Some(n) = ev
            .keystroke
            .key
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=9).contains(n))
        else {
            return;
        };
        let model = self.model.read(cx);
        let Some(view) = model.state.selected_view() else {
            return;
        };
        let Some(p) = view
            .prompts
            .iter()
            .find(|p| !view.answering.contains(&p.prompt.prompt_id))
        else {
            return;
        };
        let Some(choice) = p.choices.get(n - 1) else {
            return;
        };
        let (prompt, choice) = (p.prompt.clone(), choice.clone());
        let action = match p.kind {
            PromptKind::Approval => Action::Approve { prompt, choice },
            PromptKind::Clarify => Action::Clarify {
                prompt,
                answer: choice,
            },
        };
        model.dispatch(action);
    }

    /// Model and reasoning for one session. Lives under the header so it cannot cover the transcript's
    /// prompts; closes on a pick. The gateway fences the change, and a pick mid-turn waits for the turn.
    fn picker(
        &self,
        view: &SessionView,
        options: Option<&talaria_core::app::ModelOptions>,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let sid = view.session_id.clone();
        let current_model = view.model.clone().unwrap_or_default();
        let current_provider = view.provider.clone().unwrap_or_default();
        let mut col = div()
            .id("model-picker")
            .max_h(px(300.))
            .overflow_y_scroll()
            .px_4()
            .py_2()
            .flex()
            .flex_col()
            .gap_1()
            .bg(THEME.panel)
            .border_b_1()
            .border_color(THEME.border);
        // Reasoning first: a handful of fixed levels.
        let mut levels = div().flex().flex_wrap().gap_1().items_center().child(
            div()
                .text_xs()
                .text_color(THEME.muted)
                .pr_2()
                .child("Reasoning"),
        );
        let mut levels_list: Vec<(Option<String>, String)> = vec![(None, "Profile default".into())];
        levels_list.extend(
            talaria_gateway::mutate::REASONING_LEVELS
                .iter()
                .map(|l| (Some((*l).to_owned()), (*l).to_owned())),
        );
        for (i, (effort, label)) in levels_list.into_iter().enumerate() {
            let on = view.reasoning == effort;
            let (model, sid, e) = (self.model.clone(), sid.clone(), effort.clone());
            levels = levels.child(
                div()
                    .id(("reasoning", i))
                    .cursor_pointer()
                    .px_2()
                    .rounded_md()
                    .text_xs()
                    .text_color(if on { THEME.text } else { THEME.muted })
                    .when(on, |d| d.bg(THEME.user_bg).font_weight(FontWeight::BOLD))
                    .hover(|s| s.bg(THEME.user_bg))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        model.read(cx).dispatch(Action::SetReasoning {
                            session_id: sid.clone(),
                            effort: e.clone(),
                        });
                        this.picker_for = None;
                        cx.notify();
                    })),
            );
        }
        col = col.child(levels);
        match options {
            None => {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child("Loading models…"),
                )
            }
            Some(o) if o.providers.is_empty() => {
                col = col.child(
                    div()
                        .text_xs()
                        .text_color(THEME.muted)
                        .child("No models chosen yet."),
                )
            }
            Some(o) => {
                for (pi, p) in o.providers.iter().enumerate() {
                    col = col.child(
                        div()
                            .pt_2()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(THEME.muted)
                            .child(match &p.warning {
                                Some(w) => format!("{}  ({w})", p.name),
                                None => p.name.clone(),
                            }),
                    );
                    let mut row = div().flex().flex_wrap().gap_1();
                    for (mi, m) in p.models.iter().enumerate() {
                        let on = *m == current_model
                            && (current_provider.is_empty() || current_provider == p.slug);
                        let (model, sid, name, slug) =
                            (self.model.clone(), sid.clone(), m.clone(), p.slug.clone());
                        row = row.child(
                            div()
                                .id(("model", pi * 1000 + mi))
                                .cursor_pointer()
                                .px_2()
                                .rounded_md()
                                .text_sm()
                                .text_color(if on { THEME.text } else { THEME.muted })
                                .when(on, |d| d.bg(THEME.user_bg).font_weight(FontWeight::BOLD))
                                .hover(|s| s.bg(THEME.user_bg))
                                .child(if on { format!("✓ {m}") } else { m.clone() })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    model.read(cx).dispatch(Action::SetModel {
                                        session_id: sid.clone(),
                                        model: name.clone(),
                                        provider: slug.clone(),
                                        confirm: None,
                                    });
                                    this.picker_for = None;
                                    cx.notify();
                                })),
                        );
                    }
                    col = col.child(row);
                }
            }
        }
        col.child(
            div()
                .id("picker-choose")
                .cursor_pointer()
                .pt_2()
                .text_xs()
                .text_color(THEME.link)
                .child("Choose models…")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.picker_for = None;
                    this.model
                        .read(cx)
                        .dispatch(Action::ShowPanel(Some(talaria_core::manage::Panel::Models)));
                    cx.notify();
                })),
        )
        .into_any_element()
    }

    /// The main area: the main pane alone, or with the terminal's place beside it or below it.
    fn main_area(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        use talaria_core::projects::PaneLayout;
        let panes = self.model.read(cx).view.panes;
        let conversation = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.main_pane(cx));
        if !panes.docks() {
            return conversation.into_any_element();
        }
        // The last terminal here ended: no dock, the conversation takes the window. Otherwise the
        // terminal, or (none yet, as just after switching layouts) its empty place.
        let block = self.model.read(cx).terminal.clone();
        let dock = match block.and_then(|b| self.terminal_pane(&b, cx)) {
            Some(d) => d,
            None if self.model.read(cx).dock_closed => return conversation.into_any_element(),
            None => div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .px_6()
                .text_sm()
                .text_color(THEME.muted)
                .child("No terminal here yet.")
                .child("Open one from a project (New terminal), or pick one of Talaria's terminals in the sidebar.")
                .into_any_element(),
        };
        let place = div()
            .flex_none()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .border_color(THEME.border)
            .child(dock);
        match panes {
            PaneLayout::Deck => div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(conversation)
                .child(place.h(gpui::relative(0.4)).border_t_1()),
            _ => div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .child(conversation)
                .child(place.w(gpui::relative(0.45)).border_l_1()),
        }
        .into_any_element()
    }

    fn main_pane(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        if let Some(panel) = self.model.read(cx).state.manage.panel {
            return self.manage_view(panel, cx);
        }
        // Settings → Sign-in helpers reads the file again next time it opens.
        self.signin_seen = false;
        let docks = self.model.read(cx).view.panes.docks();
        if let Some(block) = self
            .model
            .read(cx)
            .shown_terminal()
            .filter(|_| !docks)
            .map(str::to_owned)
        {
            if let Some(pane) = self.terminal_pane(&block, cx) {
                return pane;
            }
        }
        if let Some(shown) = self.model.read(cx).shown_app().cloned() {
            if let Some((pane, _)) = self
                .dash_panes
                .iter()
                .find(|(p, _)| p.read(cx).shown.root == shown.root)
            {
                return div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(pane.clone())
                    .into_any_element();
            }
        }
        if let Some(id) = self.model.read(cx).shown_artifact().map(str::to_owned) {
            return self.artifact_pane(&id, cx);
        }
        let model = self.model.clone();
        let state = &model.read(cx).state;
        let failed = match &state.conn {
            Some(ConnState::Failed { message, .. }) => Some(message.clone()),
            _ => None,
        };
        // No Hermes on this Mac (or an install under way): offer to install it.
        let missing = matches!(
            state.conn,
            Some(ConnState::Failed {
                hermes_missing: true,
                ..
            })
        );
        let connected = matches!(state.conn, Some(ConnState::Connected { .. }));
        let installing = state.install.is_running()
            || (state.install == talaria_core::hermes_install::Install::Done && !connected);
        if (missing || installing) && state.selected_view().is_none() {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(self.install_card(cx))
                .into_any_element();
        }
        let Some(view) = state.selected_view().cloned() else {
            return div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(THEME.muted)
                .child(
                    div()
                        .text_color(THEME.text)
                        .text_size(px(20.))
                        .child("Pick a session or start a new one"),
                )
                .when_some(failed, |d, m| {
                    d.child(div().text_color(THEME.error).max_w(px(560.)).child(m))
                        .child(
                            div()
                                .id("retry-conn")
                                .cursor_pointer()
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(THEME.panel)
                                .text_color(THEME.text)
                                .child("Retry")
                                .on_click({
                                    let model = model.clone();
                                    move |_, _, cx| model.read(cx).dispatch(Action::RetryConnection)
                                }),
                        )
                })
                .into_any_element();
        };
        let title = view
            .title
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Untitled".into());
        let activity = match view.activity() {
            Activity::Idle => ("", THEME.muted),
            Activity::Working => ("Working…", THEME.working),
            Activity::NeedsInput => ("Needs your input", THEME.accent),
            Activity::Error => ("Last turn failed", THEME.error),
        };
        let header_face = {
            let agent = talaria_core::buddy::session_key(&state.profile, &view.session_id);
            let b = &model.read(cx).buddy;
            b.face(&agent)
                .map(|f| face_badge("header-face", f, b.character_name(&agent)))
        };
        let renaming = self.renaming.as_deref() == Some(view.session_id.as_str());
        let picker_open = self.picker_for.as_deref() == Some(view.session_id.as_str());
        let cwd_text = view.cwd.as_deref().map(tidy_path);
        let has_context = view.model.is_some() || cwd_text.is_some();
        let chip_color = if picker_open { THEME.text } else { THEME.muted };
        let model_chip = view.model.clone().map(|m| {
            let label = match &view.reasoning {
                Some(e) => format!("{m}  ·  reasoning {e}"),
                None => m,
            };
            let sid = view.session_id.clone();
            div()
                .id("model-chip")
                .cursor_pointer()
                .flex()
                .gap_1()
                .text_xs()
                .text_color(chip_color)
                .child(label)
                .child("▾")
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.picker_for.as_deref() == Some(sid.as_str()) {
                        this.picker_for = None;
                    } else {
                        this.picker_for = Some(sid.clone());
                        this.model.read(cx).dispatch(Action::LoadModelOptions {
                            session_id: sid.clone(),
                        });
                    }
                    cx.notify();
                }))
        });
        // Tokens, cost and context so far, with the detail in a tooltip.
        let usage_chip = state.session_usage.get(&view.session_id).and_then(|u| {
            let line = u.line()?;
            let detail = u.detail();
            Some(
                div()
                    .id("usage-chip")
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(THEME.muted)
                    .child(format!("·  {line}"))
                    .tooltip(crate::root::sidebar_view::tip(detail)),
            )
        });
        let options = state.model_options.as_ref().map(|o| {
            state.models.filter(
                o,
                (
                    view.provider.as_deref().unwrap_or_default(),
                    view.model.as_deref().unwrap_or_default(),
                ),
            )
        });
        let banner = match &state.conn {
            Some(ConnState::Reconnecting { .. }) => Some((
                "Reconnecting to Hermes… messages you send wait and go out when it is back.",
                THEME.working,
                false,
            )),
            Some(ConnState::Failed { message, .. }) => Some((message.as_str(), THEME.error, true)),
            _ => None,
        };
        let banner = banner.map(|(t, c, retry)| (t.to_owned(), c, retry));
        let picker = picker_open.then(|| self.picker(&view, options.as_ref(), cx));
        let rows = self.transcript_rows(&view, cx);
        let prompts = self.prompts(&view);
        // The reading column: up to 780 wide, centred. Its width is given exactly, from the
        // transcript's width in the last frame: a `w_full` column clamped by `max_w` had its text
        // measured at the full pane width, so a wide window made the transcript too short and hid
        // its last lines. The first frame, before any width is known, uses the clamp.
        let avail = self.scroll.bounds().size.width - px(32.);
        // A width too small to read (a frame while the window is still being sized) is ignored, so
        // text is never wrapped a letter per line.
        let col_w = (avail > px(200.)).then(|| avail.min(px(780.)));
        if col_w != self.col_w {
            self.col_w = col_w;
            // Lay out again at the width just learned.
            let me = cx.entity();
            cx.defer(move |cx| me.update(cx, |_, cx| cx.notify()));
        }
        let column = move || {
            let d = div().mx_auto().flex().flex_col();
            match col_w {
                Some(w) => d.w(w),
                None => d.w_full().max_w(px(780.)),
            }
        };
        let slash_menu = self.slash_menu_view(cx);
        let toast = self.toast.clone();
        let attachments = view.attachments.clone();
        let attach_error = view.attach_error.clone();
        let attach_session = view.session_id.clone();
        let sid_for_title = view.session_id.clone();
        let title_for_rename = title.clone();
        let drop_session = attach_session.clone();
        div()
            .id("session-drop")
            .flex_1()
            .min_w_0()
            .h_full()
            .relative()
            .flex()
            .flex_col()
            // Files from Finder anywhere on the session: images go with the next message, other files
            // are named in it (ADR 0011 "Drops").
            .drag_over::<gpui::ExternalPaths>(|s, _, _, _| {
                s.bg(gpui::Rgba {
                    a: 0.06,
                    ..THEME.text
                })
            })
            .on_drop(
                cx.listener(move |this, paths: &gpui::ExternalPaths, window, cx| {
                    this.drop_on_composer(&drop_session, paths, window, cx)
                }),
            )
            .child(
                div()
                    .px_4()
                    .py_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .border_b_1()
                    .border_color(THEME.border)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .when(renaming, |d| {
                                d.child(div().w(px(420.)).child(self.rename_box.clone()))
                            })
                            .when(!renaming, |d| {
                                d.child(
                                    div()
                                        .id("title")
                                        .group("title")
                                        .cursor_pointer()
                                        .flex()
                                        .gap_2()
                                        .items_center()
                                        .children(header_face)
                                        .child(
                                            div()
                                                .truncate()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(THEME.text)
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .invisible()
                                                .group_hover("title", |s| s.visible())
                                                .text_xs()
                                                .text_color(THEME.muted)
                                                .child("Rename"),
                                        )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.start_rename(
                                                &sid_for_title,
                                                &title_for_rename,
                                                window,
                                                cx,
                                            )
                                        })),
                                )
                            })
                            .when(has_context, |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .items_center()
                                        .min_w_0()
                                        .when_some(model_chip, |d, c| d.child(c))
                                        .when_some(cwd_text.clone(), |d, c| {
                                            d.child(
                                                div()
                                                    .text_xs()
                                                    .truncate()
                                                    .text_color(THEME.muted)
                                                    .child(format!("·  {c}")),
                                            )
                                        })
                                        .when_some(usage_chip, |d, c| d.child(c)),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .items_center()
                            .when_some(view.status_text.clone(), |d, s| {
                                d.child(div().text_xs().text_color(THEME.muted).child(s))
                            })
                            .child(div().text_xs().text_color(activity.1).child(activity.0))
                            .child({
                                let (m, id) = (self.model.clone(), view.session_id.clone());
                                div()
                                    .id("branch-session")
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(THEME.muted)
                                    .hover(|s| s.text_color(THEME.text))
                                    .child("Branch")
                                    .on_click(move |_, _, cx| {
                                        m.read(cx).dispatch(Action::Branch {
                                            session_id: id.clone(),
                                            through_message_id: None,
                                        })
                                    })
                            })
                            .when(view.running, |d| {
                                let model = self.model.clone();
                                let id = view.session_id.clone();
                                let generation = view.execution_generation;
                                d.child(
                                    div()
                                        .id("interrupt")
                                        .cursor_pointer()
                                        .px_2()
                                        .rounded_md()
                                        .bg(THEME.panel)
                                        .text_color(THEME.text)
                                        .child("Stop")
                                        .on_click(move |_, _, cx| {
                                            model.read(cx).dispatch(Action::Interrupt {
                                                session_id: id.clone(),
                                                execution_generation: generation,
                                            })
                                        }),
                                )
                            }),
                    ),
            )
            .when_some(picker, |d, p| d.child(p))
            .when_some(banner, |d, (text, color, retry)| {
                let model = self.model.clone();
                d.child(
                    div()
                        .px_4()
                        .py_2()
                        .flex()
                        .gap_3()
                        .items_center()
                        .bg(THEME.panel)
                        .border_b_1()
                        .border_color(color)
                        .text_sm()
                        .text_color(color)
                        .child(div().flex_1().child(text))
                        .when(retry, |d| {
                            d.child(
                                div()
                                    .id("banner-retry")
                                    .cursor_pointer()
                                    .px_2()
                                    .rounded_md()
                                    .bg(THEME.user_bg)
                                    .text_color(THEME.text)
                                    .child("Retry")
                                    .on_click(move |_, _, cx| {
                                        model.read(cx).dispatch(Action::RetryConnection)
                                    }),
                            )
                        }),
                )
            })
            .child(
                div()
                    .id("transcript")
                    .key_context("Transcript")
                    .track_focus(&self.transcript_focus)
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, ev: &gpui::MouseDownEvent, window, cx| {
                            this.sel_mouse_down(ev, window, cx)
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _, cx| {
                        this.sel_mouse_move(ev, cx)
                    }))
                    .on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _, _, cx| this.sel_mouse_up(cx)),
                    )
                    .on_mouse_up_out(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _, _, cx| this.sel_mouse_up(cx)),
                    )
                    .on_action(cx.listener(|this, _: &crate::actions::Copy, _, cx| {
                        if let Some(t) = this.sel_copy_text() {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(t));
                        }
                    }))
                    .on_action(
                        cx.listener(|this, _: &crate::actions::SelectAll, _, cx| this.sel_all(cx)),
                    )
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .px_4()
                    .py_3()
                    .text_color(THEME.text)
                    .child(column().gap_3().children(rows)),
            )
            // Prompts live outside the scrolling transcript so they cannot be scrolled out of sight.
            .when(!prompts.is_empty(), |d| {
                d.child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .px_4()
                        .pt_3()
                        .child(column().gap_2().children(prompts)),
                )
            })
            .child({
                div().flex_none().flex().flex_col().px_4().py_3().child(
                    column()
                        .gap_2()
                        .child(self.attachment_row(&attach_session, &attachments, attach_error, cx))
                        .when_some(slash_menu, |d, m| d.child(m))
                        .child(self.composer.clone()),
                )
            })
            .when_some(toast, |d, t| d.child(self.toast_view(t, cx)))
            .into_any_element()
    }
}

/// Decoded inline pictures by the address of their bytes, each kept with the bytes it came from.
type InlinePictures = std::collections::HashMap<
    usize,
    (
        std::sync::Arc<talaria_core::pictures::Inline>,
        std::sync::Arc<gpui::Image>,
    ),
>;

/// `TALARIA_PERF=1` prints how often the window is drawn, each second it is.
fn perf_tick() {
    use std::{sync::Mutex, time::Instant};
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("TALARIA_PERF").is_some());
    static SEEN: Mutex<Option<(Instant, u32)>> = Mutex::new(None);
    if !*ON {
        return;
    }
    let mut seen = SEEN.lock().unwrap();
    let (since, n) = seen.get_or_insert_with(|| (Instant::now(), 0));
    *n += 1;
    let t = since.elapsed().as_secs_f32();
    if t >= 1. {
        eprintln!("draws/s {:.0}", *n as f32 / t);
        *seen = None;
    }
}

/// Whether the transcript should keep following new output: only when the reader is at (or within
/// 48 px of) the end, or there is nothing to scroll. gpui's offset runs from 0 at the top to `-max`
/// at the bottom, so `max + offset_y` is the distance from the end.
fn follows_end(max: f32, offset_y: f32) -> bool {
    max <= 0. || max + offset_y < 48.
}

/// Code with syntax colours when the fence names a language we have a grammar for, else plain.
fn code_runs(
    text: &str,
    lang: Option<&str>,
) -> Vec<(std::ops::Range<usize>, gpui::HighlightStyle)> {
    use talaria_core::highlight::{highlight_cached, Class};
    let runs = lang
        .and_then(|l| highlight_cached(l, text))
        .unwrap_or_else(|| std::sync::Arc::from(Vec::new()))
        .iter()
        .map(|s| {
            let k = &THEME.syntax;
            let color = match s.class {
                Class::Keyword => k.keyword,
                Class::String => k.string,
                Class::Comment => k.comment,
                Class::Number | Class::Constant => k.number,
                Class::Function => k.function,
                Class::Type => k.ty,
                Class::Property => k.property,
                Class::Operator => k.operator,
            };
            let h = gpui::HighlightStyle {
                color: Some(gpui::rgb(color).into()),
                font_style: (s.class == Class::Comment).then_some(gpui::FontStyle::Italic),
                ..Default::default()
            };
            (s.range.clone(), h)
        })
        .collect::<Vec<_>>();
    runs
}

/// A paragraph's text and its styled runs.
fn spans_runs(
    spans: &[markdown::Span],
) -> (String, Vec<(std::ops::Range<usize>, gpui::HighlightStyle)>) {
    use gpui::{HighlightStyle, UnderlineStyle};
    let mut text = String::new();
    let mut runs = Vec::new();
    for s in spans {
        let start = text.len();
        text.push_str(&s.text);
        let mut h = HighlightStyle::default();
        if s.style.bold {
            h.font_weight = Some(FontWeight::BOLD);
        }
        if s.style.italic {
            h.font_style = Some(gpui::FontStyle::Italic);
        }
        if s.style.code {
            h.background_color = Some(THEME.code_bg.into());
        }
        if s.style.link {
            h.color = Some(THEME.link.into());
            h.underline = Some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            });
        }
        if s.style.strike {
            h.strikethrough = Some(gpui::StrikethroughStyle {
                thickness: px(1.),
                ..Default::default()
            });
        }
        if h != HighlightStyle::default() {
            runs.push((start..text.len(), h));
        }
    }
    (text, runs)
}

impl Root {
    /// The conversation's messages; those far from the visible part as blanks (`row_window`). All of
    /// them while text is selected, since a selection reaches across rows.
    fn transcript_rows(
        &mut self,
        view: &SessionView,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let holds_for = (Some(view.session_id.clone()), self.col_w);
        if self.row_heights_for != holds_for {
            self.row_heights.clear();
            self.row_heights_for = holds_for;
        }
        let rows = &view.transcript.rows;
        let sigs: Vec<u64> = rows
            .iter()
            .map(|r| row_window::signature(r, view.expanded.contains(&r.key())))
            .collect();
        let heights: Vec<Option<f32>> = rows
            .iter()
            .zip(&sigs)
            .map(|(r, s)| self.row_heights.get(r.key(), *s))
            .collect();
        let shown = f32::from(self.scroll.bounds().size.height);
        let all = self.text_sel.is_some() || self.sel_all_waits || shown <= 0.;
        let draw = if all {
            vec![true; rows.len()]
        } else {
            let top = -f32::from(self.scroll.offset().y);
            row_window::drawn(&heights, top, shown, self.stick)
        };
        self.rows_left_out = draw.contains(&false);
        rows.iter()
            .enumerate()
            .map(|(i, r)| {
                if let (false, Some(h)) = (draw[i], heights[i]) {
                    return div().flex_none().h(px(h)).into_any_element();
                }
                let (seen, key, sig) = (self.row_heights.clone(), r.key(), sigs[i]);
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(self.row(r, view, cx))
                    .child(
                        gpui::canvas(
                            move |b, _, _| seen.set(key, sig, f32::from(b.size.height)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .into_any_element()
            })
            .collect()
    }

    /// Redraws for the working marks' fade a few times a second, while one is drawn. (An animation
    /// would redraw the whole window at the display's rate for as long as any agent works.)
    fn tick_pulse(&mut self, cx: &mut Context<Self>) {
        PULSING.store(false, std::sync::atomic::Ordering::Relaxed);
        let me = cx.entity();
        cx.defer(move |cx| {
            me.update(cx, |this, cx| {
                if this.pulse_tick || !PULSING.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                this.pulse_tick = true;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(PULSE_STEP))
                        .await;
                    let _ = this.update(cx, |t, cx| {
                        t.pulse_tick = false;
                        cx.notify();
                    });
                })
                .detach();
            })
        });
    }
}

/// A working mark was drawn this frame.
static PULSING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const PULSE_STEP: u64 = 300;

/// The working marks' opacity now: a fade of 1.2 seconds in steps.
fn pulse() -> f32 {
    PULSING.store(true, std::sync::atomic::Ordering::Relaxed);
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    [1.0, 0.7, 0.4, 0.7][(ms / PULSE_STEP % 4) as usize]
}

impl gpui::Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        perf_tick();
        self.tick_pulse(cx);
        self.sel_begin_frame(cx);
        // A selection belongs to the session it was made in (row keys repeat between sessions).
        let selected_now = self.model.read(cx).state.selected.clone();
        if selected_now != self.sel_session {
            self.sel_clear();
            self.sel_session = selected_now;
        }
        self.demo_lane(cx);
        self.demo_cron_sheet(window, cx);
        // `TALARIA_DEMO_ARTIFACT`: the demo's open artifact takes the main pane (once).
        if !self.demo_artifact_done && std::env::var_os("TALARIA_DEMO_ARTIFACT").is_some() {
            let open = self
                .model
                .read(cx)
                .state
                .artifacts
                .open
                .as_ref()
                .map(|o| o.id.clone());
            if let Some(id) = open {
                self.demo_artifact_done = true;
                // `TALARIA_DEMO_ACTIVITY=1`: its Activity screen is open.
                self.artifact_activity = std::env::var_os("TALARIA_DEMO_ACTIVITY").is_some();
                self.model.update(cx, |m, _| {
                    m.artifact = Some(id);
                    m.state.selected = None;
                });
            }
        }
        // `TALARIA_DEMO_MENU=row:<menu key>`: any row's ⋯ menu (`<indent>-<session id>`,
        // `t-<indent>-<block id>`), for screenshots.
        if self.session_menu_open.is_none() && !self.demo_sheet_done {
            if let Some(key) = std::env::var("TALARIA_DEMO_MENU")
                .ok()
                .and_then(|m| m.strip_prefix("row:").map(str::to_owned))
            {
                self.session_menu_open = Some(key);
                self.demo_sheet_done = true;
            }
        }
        // `TALARIA_DEMO_MENU=session`: the first recent session's ⋯ menu open, for screenshots.
        if self.session_menu_open.is_none()
            && !self.demo_sheet_done
            && std::env::var("TALARIA_DEMO_MENU").as_deref() == Ok("session")
        {
            if let Some(r) = self.model.read(cx).state.sessions.get(1) {
                self.session_menu_open = Some(format!("0-{}", r.session_id));
                self.demo_sheet_done = true;
            }
        }
        self.apply_appearance(window, cx);
        // The artifact web view: gone with its pane, hidden while not wanted (an overlay is open).
        if self.model.read(cx).artifact.is_none() {
            self.artifact_renaming = None;
            self.web.borrow_mut().close();
            self.web_page = None;
            self.web_pdf = None;
            self.web_data = None;
            self.artifact_menu = false;
        } else if !self.web_wanted(cx) {
            self.web.borrow_mut().hide();
        }
        // The dashboards' web views likewise (ADR 0021).
        self.sync_dashboards(cx);
        self.tick_running_tools(cx);
        // A terminal just put on screen takes the keyboard (never in a demo window, which must not
        // take the user's keys).
        self.drop_hidden_pane_views(cx);
        // The active pane, keyed `terminal/pane`, so moving between panes moves the keyboard too.
        let shown = self.shown_pane(cx);
        let key = shown.as_ref().map(|(b, p)| format!("{b}/{p}"));
        let same_terminal = match (&shown, &self.terminal_focused) {
            (Some((b, _)), Some(k)) => k.starts_with(&format!("{b}/")),
            _ => false,
        };
        // Within one terminal, the keyboard follows the active pane only if a pane had it: a pane
        // exiting while the composer has the keyboard leaves it there.
        let terminal_has_keys = self
            .terminal_views
            .values()
            .any(|v| v.read(cx).has_keys(window, cx));
        self.keys_in_terminal = terminal_has_keys;
        if key != self.terminal_focused
            && (!same_terminal || terminal_has_keys)
            && std::env::var_os("TALARIA_DEMO").is_none()
        {
            if let Some(v) = shown.as_ref().and_then(|(_, p)| self.terminal_views.get(p)) {
                window.focus(&v.read(cx).focus.clone());
                crate::web_view::take_keyboard(window);
                self.terminal_focused = key;
            } else if shown.is_none() {
                self.terminal_focused = None;
            }
        }
        if let Some(f) = self.focus_next.take() {
            let target = match f {
                Focus::Composer => &self.composer,
                Focus::Search => &self.search_box,
                Focus::Palette => &self.palette_box,
            };
            target.read(cx).focus(window);
        }
        // Follow the stream only if the reader had not scrolled up; a newly opened session starts at the end.
        let selected = self.model.read(cx).state.selected.clone();
        if selected != self.last_selected {
            // With a terminal docked, the keyboard was likely in it: a session just picked takes it back.
            let docks = self.model.read(cx).view.panes.docks();
            if docks && selected.is_some() && std::env::var_os("TALARIA_DEMO").is_none() {
                self.composer.read(cx).focus(window);
            }
            // Remember where the session being left was read (the handle still holds its offset), and
            // go back to where the one picked was left; the end when it was followed or is new.
            if let Some(old) = self.last_selected.take() {
                let (max, y) = (self.scroll.max_offset().height, self.scroll.offset().y);
                if follows_end(f32::from(max), f32::from(y)) {
                    self.scroll_marks.remove(&old);
                } else {
                    self.scroll_marks.insert(old, f32::from(-y));
                }
            }
            match selected.as_ref().and_then(|s| self.scroll_marks.get(s)) {
                Some(top) => {
                    self.stick = false;
                    self.scroll.set_offset(gpui::point(px(0.), px(-top)));
                    self.pending_mark = Some((*top, std::time::Instant::now()));
                }
                None => {
                    self.stick = true;
                    self.pending_mark = None;
                }
            }
            self.last_selected = selected;
        } else if let Some((top, since)) = self.pending_mark {
            // Layout clamps the offset to the content: until the rows are in, keep asking (briefly).
            let max = f32::from(self.scroll.max_offset().height);
            self.stick = false;
            self.scroll.set_offset(gpui::point(px(0.), px(-top)));
            if max >= top || since.elapsed() > std::time::Duration::from_secs(3) {
                self.pending_mark = None;
            }
        } else {
            let max = self.scroll.max_offset().height;
            self.stick = follows_end(f32::from(max), f32::from(self.scroll.offset().y));
        }
        // TALARIA_DEMO_TOP=<pixels> holds the transcript that far from its top, for screenshots.
        if let Some(top) = std::env::var("TALARIA_DEMO_TOP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        {
            self.stick = false;
            self.scroll.set_offset(gpui::point(px(0.), px(-top)));
        }
        if self.stick {
            self.scroll.scroll_to_bottom();
        }
        // The splash covers the first launch until there is something true to show.
        let splash = if self.splash_done {
            None
        } else {
            let m = self.model.read(cx);
            let projects = m.view.focus == talaria_core::projects::Focus::Projects;
            let step = m.state.loading_step(projects);
            let hold = std::env::var("TALARIA_DEMO").is_ok_and(|d| d == "splash");
            match step {
                Some(s) if hold || self.opened.elapsed() < splash_view::SPLASH_MAX => Some(s),
                _ if hold => Some("Connecting to Hermes…"),
                _ => {
                    self.splash_done = true;
                    None
                }
            }
        };
        let root = div()
            .size_full()
            .on_key_down(
                cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| this.on_shortcut(ev, cx)),
            )
            // Tab and Shift-Tab move between a form's fields, before the field itself sees them.
            .capture_action(cx.listener(|this, _: &crate::actions::Tab, window, cx| {
                this.step_form(false, window, cx)
            }))
            .capture_action(
                cx.listener(|this, _: &crate::actions::TabPrev, window, cx| {
                    this.step_form(true, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &crate::actions::NewSession, _, cx| {
                let m = this.model.read(cx);
                m.dispatch(Action::NewSession {
                    cwd: m.new_session_cwd(),
                })
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::NewSessionInFolder, _, cx| {
                    this.new_in_folder(cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::ExportMarkdown, _, cx| {
                    this.export("md", cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::ExportJson, _, cx| this.export("json", cx)),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::ExportHtml, _, cx| this.export("html", cx)),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::FindSessions, window, cx| {
                    this.search_box.read(cx).focus(window)
                }),
            )
            .on_action(
                cx.listener(|_, _: &crate::actions::CloseWindow, window, _| window.remove_window()),
            )
            .on_action(
                cx.listener(|_, _: &crate::actions::Minimize, window, _| window.minimize_window()),
            )
            .on_action(cx.listener(|_, _: &crate::actions::Zoom, window, _| window.zoom_window()))
            .on_action(cx.listener(|this, _: &crate::actions::SplitRight, _, cx| {
                this.split_shown(talaria_core::panes::Dir::Right, cx)
            }))
            .on_action(cx.listener(|this, _: &crate::actions::SplitDown, _, cx| {
                this.split_shown(talaria_core::panes::Dir::Down, cx)
            }))
            .on_action(cx.listener(|this, _: &crate::actions::ZoomPane, _, cx| {
                this.with_shown_panes(cx, talaria_core::panes::PaneTree::toggle_zoom)
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::NextPane, _, cx| this.cycle_pane(true, cx)),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::PreviousPane, _, cx| {
                    this.cycle_pane(false, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::FocusPaneLeft, _, cx| {
                    this.focus_pane(talaria_core::panes::Nav::Left, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::FocusPaneRight, _, cx| {
                    this.focus_pane(talaria_core::panes::Nav::Right, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &crate::actions::FocusPaneUp, _, cx| {
                this.focus_pane(talaria_core::panes::Nav::Up, cx)
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::FocusPaneDown, _, cx| {
                    this.focus_pane(talaria_core::panes::Nav::Down, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::GrowPaneLeft, _, cx| {
                    this.grow_pane(talaria_core::panes::Nav::Left, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::GrowPaneRight, _, cx| {
                    this.grow_pane(talaria_core::panes::Nav::Right, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &crate::actions::GrowPaneUp, _, cx| {
                this.grow_pane(talaria_core::panes::Nav::Up, cx)
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::GrowPaneDown, _, cx| {
                    this.grow_pane(talaria_core::panes::Nav::Down, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::CommandPalette, _, cx| {
                    if this.palette.is_some() {
                        this.close_palette(cx)
                    } else {
                        this.open_palette(palette_view::PaletteMode::All, cx)
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &crate::actions::InstallCli, _, cx| {
                let line = match std::env::current_exe() {
                    Ok(exe) => talaria_status::install::install_link(
                        &exe,
                        &talaria_status::install::default_bin_dir(),
                    )
                    .unwrap_or_else(|e| e),
                    Err(e) => format!("Could not find Talaria's own executable: {e}"),
                };
                this.show_toast(line, None, cx);
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::SwitchProfile, _, cx| {
                    this.open_palette(palette_view::PaletteMode::Profiles, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::actions::ToggleSidebar, _, cx| {
                    this.model
                        .update(cx, |m, cx| m.set_view(cx, |v| v.toggle_sidebar()))
                }),
            )
            .on_action(cx.listener(|this, _: &crate::actions::SwapSidebar, _, cx| {
                this.model
                    .update(cx, |m, cx| m.set_view(cx, |v| v.swap_side()))
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::Settings, _, cx| this.open_settings(cx)),
            )
            .on_action(cx.listener(|this, _: &crate::actions::GetStarted, _, cx| {
                this.model
                    .read(cx)
                    .dispatch(Action::ShowPanel(Some(talaria_core::manage::Panel::Setup)))
            }))
            .on_action(
                cx.listener(|this, _: &crate::actions::TakeTour, _, cx| this.tour_to(Some(0), cx)),
            )
            .on_action(cx.listener(|_, _: &crate::actions::ReportIssue, _, cx| {
                cx.open_url(&talaria_core::guide::issue_url("", ""))
            }))
            .on_action(cx.listener(|this, _: &crate::actions::About, _, cx| {
                this.about = true;
                this.title_menu = None;
                cx.notify();
            }))
            .relative()
            .flex()
            .flex_col()
            .bg(THEME.bg)
            .text_color(THEME.text);
        if let Some(step) = splash {
            return root.child(self.splash_view(step)).into_any_element();
        }
        root.child(self.title_bar(cx))
            .children(self.tour_offer(cx))
            .child({
                use talaria_core::projects::SidebarPlace;
                let place = self.model.read(cx).view.sidebar;
                let body = div().flex_1().min_h_0().flex();
                // The main pane may shrink below its content (a long code line, a long folder path);
                // otherwise a narrow window pushes it past the window's edge.
                let main = div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .child(
                        // A flex item would again refuse to shrink below its content.
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(self.main_area(cx)),
                    )
                    .when(
                        self.tour_spot() == Some(talaria_core::guide::Spot::Main),
                        |d| d.child(setup_view::outline()),
                    );
                match place {
                    SidebarPlace::Left => body.child(self.sidebar(cx)).child(main),
                    SidebarPlace::Right => body.child(main).child(self.sidebar(cx)),
                    SidebarPlace::Hidden => body.child(main),
                }
            })
            .children(self.voice_strip(cx))
            .children(self.title_menu_view(cx))
            .when(self.palette.is_some(), |d| d.child(self.palette_view(cx)))
            .when_some(self.tour, |d, n| d.child(self.tour_view(n, cx)))
            .when(self.about, |d| d.child(self.about_view(cx)))
            .into_any_element()
    }
}

thread_local! {
    /// The copy control clicked last and when: it reads "Copied" for `COPIED_SECS`.
    static COPIED: std::cell::RefCell<Option<(String, std::time::Instant)>> =
        const { std::cell::RefCell::new(None) };
}

const COPIED_SECS: u64 = 2;

/// A small Copy control (icon and label) that appears when its group is hovered, and confirms in
/// place ("Copied", shown without hovering) for a moment after a click.
fn copy_button(
    id: String,
    label: &str,
    text: String,
    group: &'static str,
) -> gpui::Stateful<gpui::Div> {
    let copied = COPIED.with(|c| {
        c.borrow().as_ref().is_some_and(|(k, at)| {
            *k == id && at.elapsed() < std::time::Duration::from_secs(COPIED_SECS)
        })
    });
    let key = id.clone();
    div()
        .id(SharedString::from(id))
        .when(!copied, |d| {
            d.invisible().group_hover(group, |s| s.visible())
        })
        .cursor_pointer()
        .flex()
        .items_center()
        .gap_1()
        .px_1p5()
        .py_0p5()
        .rounded_md()
        .text_xs()
        .bg(THEME.panel)
        .text_color(if copied { THEME.ok } else { THEME.muted })
        .hover(|d| d.text_color(THEME.text))
        .child(crate::icons::icon(
            if copied { "check" } else { "copy" },
            11.,
            if copied { THEME.ok } else { THEME.muted },
        ))
        .child(if copied {
            "Copied".to_owned()
        } else {
            label.to_owned()
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
            COPIED.with(|c| *c.borrow_mut() = Some((key.clone(), std::time::Instant::now())));
            window.refresh();
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(COPIED_SECS))
                    .await;
                let _ = cx.update(|cx| cx.refresh_windows());
            })
            .detach();
        })
}

/// A fixed-size status marker so titles stay aligned. Orange is reserved for "needs you"; green
/// marks a finished turn the user has not looked at (`unseen`).
fn status_dot(activity: Activity, unseen: bool) -> gpui::AnyElement {
    let dot = div().mt(px(5.)).size(px(8.)).rounded_full();
    if unseen && activity == Activity::Idle {
        return dot.bg(THEME.ok).into_any_element();
    }
    match activity {
        Activity::NeedsInput => dot.bg(THEME.accent).into_any_element(),
        Activity::Error => dot.bg(THEME.error).into_any_element(),
        Activity::Working => dot.bg(THEME.working).opacity(pulse()).into_any_element(),
        Activity::Idle => dot.into_any_element(),
    }
}

/// A session's leading mark, in a 12-pixel column like a terminal row's icon so titles line up: its
/// model's icon tinted by its state (as terminal icons are), or the status dot when it has none.
fn session_mark(
    face: Option<&std::path::Path>,
    model_icon: Option<&str>,
    activity: Activity,
    unseen: bool,
) -> gpui::AnyElement {
    if let Some(face) = face {
        let status = match activity {
            Activity::NeedsInput => Some(THEME.accent),
            Activity::Error => Some(THEME.error),
            Activity::Working => Some(THEME.working),
            Activity::Idle if unseen => Some(THEME.ok),
            Activity::Idle => None,
        };
        let icon = model_icon.map(str::to_owned);
        return face_mark(face, status, activity == Activity::Working, move || {
            session_mark(None, icon.as_deref(), activity, unseen)
        });
    }
    let col = div().w(px(12.)).flex_none().flex().justify_center();
    let Some(name) = model_icon else {
        return col.child(status_dot(activity, unseen)).into_any_element();
    };
    let color = match activity {
        Activity::NeedsInput => THEME.accent,
        Activity::Error => THEME.error,
        Activity::Working => THEME.working,
        Activity::Idle if unseen => THEME.ok,
        Activity::Idle => THEME.muted,
    };
    let mark = col.mt(px(3.)).child(crate::icons::icon(name, 12., color));
    if activity == Activity::Working {
        mark.opacity(pulse()).into_any_element()
    } else {
        mark.into_any_element()
    }
}

/// An ESP Buddy character's small face in place of a row's usual icon (ADR 0017 amendment): 16 px in the
/// 12 px icon column (it overflows a little either side, so titles stay aligned), with a dot of the status
/// colour at its corner unless idle. A face that cannot be drawn shows `usual` instead.
pub(crate) fn face_mark(
    face: &std::path::Path,
    status: Option<gpui::Rgba>,
    working: bool,
    usual: impl Fn() -> gpui::AnyElement + 'static,
) -> gpui::AnyElement {
    use gpui::StyledImage;
    let pic = gpui::img(face.to_path_buf())
        .size(px(16.))
        .rounded_sm()
        .with_fallback(usual);
    let dot = status.map(|c| {
        div()
            .absolute()
            .right(px(-2.))
            .bottom(px(-2.))
            .size(px(6.))
            .rounded_full()
            .bg(c)
            .border_1()
            .border_color(THEME.bg)
    });
    let mark = div().relative().size(px(16.)).child(pic).children(dot);
    let mark = if working {
        mark.opacity(pulse().max(0.6))
    } else {
        mark
    };
    div()
        .w(px(12.))
        .flex_none()
        .flex()
        .justify_center()
        .mt(px(1.))
        .child(mark)
        .into_any_element()
}

/// A header's ESP Buddy face (18 px), named in a tooltip; nothing when it cannot be drawn.
pub(crate) fn face_badge(
    id: &'static str,
    face: &std::path::Path,
    name: Option<&str>,
) -> gpui::AnyElement {
    use gpui::StyledImage;
    let label = match name {
        Some(n) => format!("ESP Buddy character: {n}"),
        None => "ESP Buddy character".to_owned(),
    };
    div()
        .id(id)
        .flex_none()
        .size(px(18.))
        .child(
            gpui::img(face.to_path_buf())
                .size(px(18.))
                .rounded_sm()
                .with_fallback(|| div().into_any_element()),
        )
        .tooltip(crate::root::sidebar_view::tip(label))
        .into_any_element()
}

/// A running tool's time so far, in whole seconds so it does not flicker: `7s`, `1m 05s`, `1h 02m`.
fn format_elapsed(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m {:02}s", secs / 60, secs % 60),
        _ => format!("{}h {:02}m", secs / 3600, secs % 3600 / 60),
    }
}

fn format_duration(secs: f64) -> String {
    if secs < 1.0 {
        format!("{:.0} ms", secs * 1000.0)
    } else if secs < 60.0 {
        format!("{secs:.1} s")
    } else {
        format!("{}m {:02.0}s", (secs / 60.0).floor(), secs % 60.0)
    }
}

/// A labelled monospace block that scrolls both ways and can be copied. Nothing is clipped.
impl Root {
    /// A tool's arguments, output or changes: selectable text in a scrolling box, with Copy.
    fn detail_block(&self, id: String, label: &str, text: String) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(THEME.muted)
                    .child(label.to_owned()),
            )
            .child(
                div()
                    .id(SharedString::from(format!("blk-{id}")))
                    .group("detail")
                    .relative()
                    .rounded_md()
                    .bg(THEME.code_bg)
                    .child(
                        div()
                            .id(SharedString::from(format!("blkscroll-{id}")))
                            .max_h(px(260.))
                            .overflow_scroll()
                            .px_3()
                            .py_2()
                            .font_family(MONO)
                            .text_xs()
                            .child(self.sel_text(format!("d{id}"), "", text.clone(), Vec::new())),
                    )
                    .child(
                        copy_button(format!("copy-{id}"), "Copy", text, "detail")
                            .absolute()
                            .top_1()
                            .right_1(),
                    ),
            )
    }
}

impl Root {
    /// A clickable header with a chevron that opens or closes a row's detail.
    fn toggle_header(
        &self,
        id: String,
        session_id: &str,
        key: talaria_core::transcript::RowKey,
        label: &str,
        open: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let model = self.model.clone();
        let sid = session_id.to_owned();
        div()
            .id(SharedString::from(id))
            .cursor_pointer()
            .flex()
            .gap_2()
            .child(div().child(if open { "▾" } else { "▸" }))
            .child(div().child(label.to_owned()))
            .on_click(move |_, _, cx| {
                let sid = sid.clone();
                model.update(cx, |m, cx| {
                    m.update_state(cx, |st| st.session_mut(&sid).toggle_expanded(key))
                });
            })
    }
}

/// A path as people write it: the home folder becomes `~`.
fn tidy_path(p: &str) -> String {
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() && (p == home || p.starts_with(&format!("{home}/"))) => {
            format!("~{}", &p[home.len()..])
        }
        _ => p.to_owned(),
    }
}

#[cfg(test)]
mod elapsed_tests {
    #[test]
    fn running_time_reads_in_whole_units() {
        assert_eq!(super::format_elapsed(0), "0s");
        assert_eq!(super::format_elapsed(59), "59s");
        assert_eq!(super::format_elapsed(65), "1m 05s");
        assert_eq!(super::format_elapsed(3725), "1h 02m");
    }
}

#[cfg(test)]
mod follow_tests {
    #[test]
    fn the_transcript_follows_only_a_reader_at_the_end() {
        assert!(super::follows_end(0., 0.), "nothing to scroll");
        assert!(super::follows_end(2000., -2000.), "at the end");
        assert!(super::follows_end(2000., -1970.), "just above the end");
        assert!(!super::follows_end(2000., 0.), "scrolled to the top");
        assert!(!super::follows_end(2000., -1000.), "halfway up");
    }
}

/// The demo project whose editor `TALARIA_DEMO_MENU=project` opens: Kraft, or
/// `TALARIA_DEMO_PROJECT=<id>` (Atlas, `p_atlas`, sits higher, so its whole Appearance fits).
fn demo_project() -> String {
    std::env::var("TALARIA_DEMO_PROJECT").unwrap_or_else(|_| "p_kraft".to_owned())
}
