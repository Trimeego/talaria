//! macOS surfaces outside the window: the Dock badge, user notifications and the menu-bar item.
//! Everything here runs on the main thread (gpui's), and reports clicks back over a channel.

use std::cell::RefCell;

use objc2::{
    define_class, msg_send, rc::Retained, runtime::ProtocolObject, sel, MainThreadMarker,
    MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem,
    NSVariableStatusItemLength,
};
use objc2_foundation::{NSBundle, NSDictionary, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use talaria_core::attention::{Busy, TerminalItem, Waiting};
use talaria_core::session::Activity;
use talaria_core::terminals::{TerminalActivity, Wait};
use talaria_gateway::prompt::PromptKind;
use tokio::sync::mpsc::UnboundedSender;

/// What the user clicked outside the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacEvent {
    /// Bring the window forward, on this session when given.
    Open {
        profile: Option<String>,
        session_id: Option<String>,
    },
    NewSession,
    /// The global hotkey (or its menu item): open the quick-entry panel.
    QuickEntry,
    /// The talk keys went down (true) or came up (ADR 0023).
    Talk(bool),
    /// Bring Rex forward at this terminal (block id).
    Terminal(String),
}

/// What the menu-bar menu was last built from.
type MenuState = (Vec<Waiting>, Vec<Busy>, Vec<TerminalItem>, Vec<String>);

thread_local! {
    static EVENTS: RefCell<Option<UnboundedSender<MacEvent>>> = const { RefCell::new(None) };
    static STATE: RefCell<Option<Surfaces>> = const { RefCell::new(None) };
}

fn send(e: MacEvent) {
    EVENTS.with(|t| {
        if let Some(tx) = t.borrow().as_ref() {
            let _ = tx.send(e);
        }
    });
}

/// "profile\tsession" in a menu item's represented object or a notification's user info.
fn encode(profile: &str, session: &str) -> Retained<NSString> {
    NSString::from_str(&format!("{profile}\t{session}"))
}

/// A terminal's target: a block id behind a marker no profile name can contain.
const TERMINAL_MARK: &str = "\u{1}rex\t";

fn encode_terminal(block: &str) -> Retained<NSString> {
    NSString::from_str(&format!("{TERMINAL_MARK}{block}"))
}

fn decode(s: &NSString) -> MacEvent {
    let s = s.to_string();
    if let Some(block) = s.strip_prefix(TERMINAL_MARK) {
        return MacEvent::Terminal(block.to_owned());
    }
    let (p, id) = s.split_once('\t').unwrap_or(("", &s));
    MacEvent::Open {
        profile: Some(p.to_owned()).filter(|p| !p.is_empty()),
        session_id: Some(id.to_owned()).filter(|i| !i.is_empty()),
    }
}

define_class!(
    // Receives menu-bar clicks and notification clicks.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TalariaMacTarget"]
    struct Target;

    impl Target {
        #[unsafe(method(openSession:))]
        fn open_session(&self, item: &NSMenuItem) {
            let obj = item.representedObject();
            match obj.and_then(|o| o.downcast::<NSString>().ok()) {
                Some(s) => send(decode(&s)),
                None => send(MacEvent::Open { profile: None, session_id: None }),
            }
        }

        #[unsafe(method(newSession:))]
        fn new_session(&self, _item: &NSMenuItem) {
            send(MacEvent::NewSession);
        }

        #[unsafe(method(quickEntry:))]
        fn quick_entry(&self, _item: &NSMenuItem) {
            send(MacEvent::QuickEntry);
        }
    }

    unsafe impl NSObjectProtocol for Target {}

    unsafe impl UNUserNotificationCenterDelegate for Target {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            handler: &block2::DynBlock<dyn Fn()>,
        ) {
            let info = response.notification().request().content().userInfo();
            let key = NSString::from_str("target");
            let target = info
                .objectForKey(&key)
                .and_then(|o| o.downcast::<NSString>().ok());
            send(match target {
                Some(s) => decode(&s),
                None => MacEvent::Open { profile: None, session_id: None },
            });
            handler.call(());
        }

        // A notification that arrives while Talaria is frontmost still shows (we only post one when
        // the window is not focused, so it is wanted).
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _n: &UNNotification,
            handler: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            handler.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::Sound,));
        }
    }
);

impl Target {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

struct Surfaces {
    target: Retained<Target>,
    status: Retained<NSStatusItem>,
    /// Notifications need a bundle id; a bare `cargo run` binary has none and would crash asking.
    notify: bool,
    last_badge: Option<String>,
    last_menu: Option<MenuState>,
}

/// Sets up the badge, notifications and the menu-bar item. Call once on the main thread.
pub fn init(events: UnboundedSender<MacEvent>) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    EVENTS.with(|t| *t.borrow_mut() = Some(events));
    let target = Target::new(mtm);
    let notify = NSBundle::mainBundle().bundleIdentifier().is_some();
    if notify {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.setDelegate(Some(ProtocolObject::from_ref(&*target)));
        let done = block2::RcBlock::new(
            |_granted: objc2::runtime::Bool, _err: *mut objc2_foundation::NSError| {},
        );
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &done,
        );
    } else {
        tracing::info!("not running from an app bundle: system notifications are off");
    }
    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(button) = status.button(mtm) {
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str("bird"),
            Some(&NSString::from_str("Talaria")),
        );
        match image {
            Some(img) => {
                img.setTemplate(true);
                button.setImage(Some(&img));
            }
            None => button.setTitle(&NSString::from_str("Talaria")),
        }
    }
    STATE.with(|s| {
        *s.borrow_mut() = Some(Surfaces {
            target,
            status,
            notify,
            last_badge: None,
            last_menu: None,
        })
    });
    update(&[], &[], &[], &[]);
    hotkey::register();
}

/// Brings the badge and the menu-bar item up to date. Cheap when nothing changed. `signins` are the
/// labels of open sign-in requests (the user's own words; ADR 0022).
pub fn update(waiting: &[Waiting], busy: &[Busy], terminals: &[TerminalItem], signins: &[String]) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(s) = guard.as_mut() else { return };
        let badge = talaria_core::attention::badge(waiting, busy, terminals, signins.len());
        if badge != s.last_badge {
            if std::env::var_os("TALARIA_DEMO").is_some() {
                eprintln!("dock badge: {badge:?}");
            }
            let tile = NSApplication::sharedApplication(mtm).dockTile();
            tile.setBadgeLabel(badge.as_deref().map(NSString::from_str).as_deref());
            if let Some(button) = s.status.button(mtm) {
                // The count beside the menu-bar glyph: the one place it shows without the Dock.
                button.setTitle(&NSString::from_str(
                    &badge
                        .as_deref()
                        .map(|b| format!(" {b}"))
                        .unwrap_or_default(),
                ));
            }
            s.last_badge = badge;
        }
        let menu_state = (
            waiting.to_vec(),
            busy.to_vec(),
            terminals.to_vec(),
            signins.to_vec(),
        );
        if s.last_menu.as_ref() != Some(&menu_state) {
            s.status.setMenu(Some(&build_menu(
                mtm, &s.target, waiting, busy, terminals, signins,
            )));
            s.last_menu = Some(menu_state);
        }
    });
}

fn item(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<objc2::runtime::Sel>,
    target: Option<&Target>,
) -> Retained<NSMenuItem> {
    let it = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(""),
        )
    };
    if let Some(t) = target {
        unsafe { it.setTarget(Some(t)) };
    } else if action.is_none() {
        it.setEnabled(false);
    }
    it
}

fn shorten(s: &str, n: usize) -> String {
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > n {
        format!("{}…", one_line.chars().take(n).collect::<String>())
    } else {
        one_line
    }
}

fn build_menu(
    mtm: MainThreadMarker,
    target: &Target,
    waiting: &[Waiting],
    busy: &[Busy],
    terminals: &[TerminalItem],
    signins: &[String],
) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    let terminal_item = |t: &TerminalItem, title: String| {
        let it = item(mtm, &title, Some(sel!(openSession:)), Some(target));
        unsafe { it.setRepresentedObject(Some(&encode_terminal(&t.block_id))) };
        it
    };
    let shown: Vec<&TerminalItem> = terminals
        .iter()
        .filter(|t| {
            matches!(
                t.activity,
                TerminalActivity::NeedsYou(_)
                    | TerminalActivity::Working
                    | TerminalActivity::Failed
                    | TerminalActivity::Finished
            )
        })
        .collect();
    if waiting.is_empty() && busy.is_empty() && shown.is_empty() && signins.is_empty() {
        menu.addItem(&item(mtm, "Nothing needs you", None, None));
    }
    if !waiting.is_empty() || !signins.is_empty() || shown.iter().any(|t| t.waiting()) {
        menu.addItem(&item(mtm, "Needs you", None, None));
        // Opens Talaria, where the request's Run button is.
        for label in signins {
            menu.addItem(&item(
                mtm,
                &format!("Sign in: {}", shorten(label, 48)),
                Some(sel!(openSession:)),
                Some(target),
            ));
        }
        // A terminal's wait by its kind only; never what the program asked.
        for t in shown.iter().filter(|t| t.waiting()) {
            let what = match t.activity {
                TerminalActivity::NeedsYou(Some(Wait::Permission)) => "Approve",
                TerminalActivity::NeedsYou(Some(Wait::Auth)) => "Sign in",
                _ => "Answer",
            };
            menu.addItem(&terminal_item(
                t,
                format!("{what}: {}", shorten(&t.label, 48)),
            ));
        }
        for w in waiting {
            let what = match w.kind {
                PromptKind::Approval => "Approve",
                PromptKind::Clarify => "Answer",
            };
            let it = item(
                mtm,
                // Titles only: a command can hold a secret, and this menu shows during screen sharing.
                &format!("{what}: {}", shorten(&w.title, 48)),
                Some(sel!(openSession:)),
                Some(target),
            );
            unsafe { it.setRepresentedObject(Some(&encode(&w.profile, &w.session_id))) };
            menu.addItem(&it);
        }
    }
    for (label, kind, term) in [
        ("Working", Activity::Working, TerminalActivity::Working),
        (
            "Last turn failed",
            Activity::Error,
            TerminalActivity::Failed,
        ),
        // In the menu, Idle means finished with a reply not looked at yet (`attention::busy`).
        (
            "Finished, not seen yet",
            Activity::Idle,
            TerminalActivity::Finished,
        ),
    ] {
        let rows: Vec<&Busy> = busy.iter().filter(|b| b.activity == kind).collect();
        let term_rows: Vec<&&TerminalItem> = shown.iter().filter(|t| t.activity == term).collect();
        if rows.is_empty() && term_rows.is_empty() {
            continue;
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&item(mtm, label, None, None));
        for t in term_rows {
            menu.addItem(&terminal_item(t, shorten(&t.label, 48)));
        }
        for b in rows {
            let it = item(
                mtm,
                &shorten(&b.title, 48),
                Some(sel!(openSession:)),
                Some(target),
            );
            unsafe { it.setRepresentedObject(Some(&encode(&b.profile, &b.session_id))) };
            menu.addItem(&it);
        }
    }
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&item(
        mtm,
        "Open Talaria",
        Some(sel!(openSession:)),
        Some(target),
    ));
    menu.addItem(&item(
        mtm,
        "New Session",
        Some(sel!(newSession:)),
        Some(target),
    ));
    menu.addItem(&item(
        mtm,
        &format!("Quick Entry…  {HOTKEY_LABEL}"),
        Some(sel!(quickEntry:)),
        Some(target),
    ));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    // Sent up the responder chain to NSApplication, which quits.
    let quit = item(mtm, "Quit Talaria", Some(sel!(terminate:)), None);
    quit.setEnabled(true);
    menu.addItem(&quit);
    menu
}

/// Posts a notification per new prompt, or one summary when several arrive together (a launch or a
/// reconnect replaying what was already pending). Only call while the window is not focused.
///
/// The text names the session and the kind of prompt, never the command or the question: a command
/// can carry a token or a private path, and notifications show on the lock screen and stay in
/// Notification Center. The same rule as the status socket.
pub fn notify(fresh: &[Waiting]) {
    let on = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.notify));
    if !on || fresh.is_empty() {
        return;
    }
    if std::env::var_os("TALARIA_DEMO").is_some() {
        eprintln!("notifying about {} prompt(s)", fresh.len());
    }
    if fresh.len() > 2 {
        let sessions: std::collections::HashSet<_> =
            fresh.iter().map(|w| (&w.profile, &w.session_id)).collect();
        post(
            "talaria-summary".into(),
            &format!("{} prompts are waiting for you", fresh.len()),
            &format!("in {} session(s)", sessions.len()),
            "Open Talaria to answer.",
            None,
        );
        return;
    }
    for w in fresh {
        let heading = match w.kind {
            PromptKind::Approval => "Approval needed",
            PromptKind::Clarify => "Hermes has a question",
        };
        post(
            format!("{}:{}:{}", w.profile, w.session_id, w.prompt_id),
            heading,
            &w.title,
            "Open Talaria to answer.",
            Some((&w.profile, &w.session_id)),
        );
    }
}

/// Posts a notification per session that finished a turn the user has not looked at (only while
/// the window is not focused). It names the session only, never the reply: notifications show on
/// the lock screen and stay in Notification Center.
pub fn notify_unseen(fresh: &[Busy]) {
    let on = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.notify));
    if fresh.is_empty() {
        return;
    }
    tracing::info!(
        count = fresh.len(),
        enabled = on,
        "unseen reply notification"
    );
    if !on {
        return;
    }
    if std::env::var_os("TALARIA_DEMO").is_some() {
        eprintln!("notifying about {} unseen repl(ies)", fresh.len());
    }
    // A fresh id per finish, so a later reply in the same session notifies again.
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    if fresh.len() > 2 {
        post(
            format!("talaria-replies:{at}"),
            &format!("{} sessions finished", fresh.len()),
            "Replies you have not seen yet",
            "Open Talaria to read them.",
            None,
        );
        return;
    }
    for b in fresh {
        post(
            format!("reply:{}:{}:{at}", b.profile, b.session_id),
            "Hermes finished",
            &b.title,
            "Click to read the reply.",
            Some((&b.profile, &b.session_id)),
        );
    }
}

/// Project tools whose state turned bad (ADR 0021 amendment): the project's name and the kind of
/// state only, never what the tool said.
pub fn notify_tools(fresh: &[(String, talaria_core::mcp_app::Summary)]) {
    let on = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.notify));
    if fresh.is_empty() {
        return;
    }
    if std::env::var_os("TALARIA_DEMO").is_some() {
        eprintln!("notifying about {} project tool(s)", fresh.len());
    }
    if !on {
        return;
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    for (project, state) in fresh {
        let title = match state {
            talaria_core::mcp_app::Summary::Failed => "A project's tool failed",
            _ => "A project's tool needs attention",
        };
        post(
            format!("tool:{project}:{at}"),
            title,
            project,
            "Open its dashboard in Talaria.",
            None,
        );
    }
}

/// A sign-in helper was asked for (ADR 0022): the helper's label (the user's own words) and the
/// asking terminal's name only, never the agent's reason.
pub fn notify_signin(label: &str, pane: Option<&str>) {
    if std::env::var_os("TALARIA_DEMO").is_some() {
        eprintln!("notifying about a sign-in request");
    }
    let on = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.notify));
    if !on {
        return;
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let body = match pane {
        Some(p) => format!("Asked for by {p}. Run it from Talaria's sidebar."),
        None => "Run it from Talaria's sidebar.".to_owned(),
    };
    post(
        format!("signin:{at}"),
        "A sign-in is needed",
        label,
        &body,
        None,
    );
}

/// Posts one notification; a click opens `target` (profile, session), or just Talaria.
fn post(id: String, title: &str, subtitle: &str, body: &str, target: Option<(&str, &str)>) {
    let center = UNUserNotificationCenter::currentNotificationCenter();
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setSubtitle(&NSString::from_str(subtitle));
    content.setBody(&NSString::from_str(body));
    if let Some((profile, session_id)) = target {
        content.setThreadIdentifier(&NSString::from_str(session_id));
        let info: Retained<NSDictionary<NSString, objc2::runtime::AnyObject>> =
            NSDictionary::from_retained_objects(
                &[&*NSString::from_str("target")],
                &[Retained::into_super(Retained::into_super(encode(
                    profile, session_id,
                )))],
            );
        // userInfo is typed loosely (`[AnyHashable: Any]`); a string-keyed dictionary is one.
        let info: Retained<NSDictionary<objc2::runtime::AnyObject, objc2::runtime::AnyObject>> =
            unsafe { Retained::cast_unchecked(info) };
        unsafe { content.setUserInfo(&info) };
    }
    let req = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(&id),
        &content,
        None,
    );
    center.addNotificationRequest_withCompletionHandler(&req, None);
}

/// Posts a notification per terminal that started waiting or finished unseen (only while the window
/// is not focused). It names the terminal and the kind of wait, never the program's message.
pub fn notify_terminals(fresh: &[TerminalItem]) {
    let on = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.notify));
    if !on || fresh.is_empty() {
        return;
    }
    let center = UNUserNotificationCenter::currentNotificationCenter();
    for t in fresh {
        let embedded = talaria_rex::is_embedded(&t.block_id);
        if !embedded && rex_in_front() {
            continue; // the user is likely looking at it in Rex already
        }
        let heading = match t.activity {
            TerminalActivity::NeedsYou(Some(Wait::Permission)) => "Approval needed in a terminal",
            TerminalActivity::NeedsYou(Some(Wait::Auth)) => "A terminal needs you to sign in",
            TerminalActivity::Finished => "A terminal finished",
            _ => "A terminal is waiting for you",
        };
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(heading));
        content.setSubtitle(&NSString::from_str(&t.label));
        content.setBody(&NSString::from_str(if embedded {
            "Click to open it in Talaria."
        } else {
            "Click to open it in Rex."
        }));
        content.setThreadIdentifier(&NSString::from_str(&t.block_id));
        let info: Retained<NSDictionary<NSString, objc2::runtime::AnyObject>> =
            NSDictionary::from_retained_objects(
                &[&*NSString::from_str("target")],
                &[Retained::into_super(Retained::into_super(encode_terminal(
                    &t.block_id,
                )))],
            );
        let info: Retained<NSDictionary<objc2::runtime::AnyObject, objc2::runtime::AnyObject>> =
            unsafe { Retained::cast_unchecked(info) };
        unsafe { content.setUserInfo(&info) };
        let req = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&format!("rex:{}:{}", t.block_id, t.updated_at)),
            &content,
            None,
        );
        center.addNotificationRequest_withCompletionHandler(&req, None);
    }
}

/// Whether Rex is the app in front: the user is likely looking at the terminal already.
fn rex_in_front() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .and_then(|a| a.bundleIdentifier())
        .is_some_and(|id| id.to_string() == "com.superlogical.rex")
}

/// How the quick-entry hotkey is shown in menus.
pub const HOTKEY_LABEL: &str = "⌘⇧Space";

/// The alert sound: something asked for from another app did not work.
pub fn beep() {
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {
        fn NSBeep();
    }
    // SAFETY: takes nothing and returns nothing; called on the main thread.
    unsafe { NSBeep() }
}

/// Takes ⌃⇧Space for talking while voice is on, or gives it back. False: another app has it.
pub fn talk_key(on: bool) -> bool {
    hotkey::talk(on)
}

/// The global hotkeys, through Carbon's `RegisterEventHotKey`: it works without the Accessibility
/// permission an event tap would need, and only ever sees these key combinations.
mod hotkey {
    use std::{cell::Cell, ffi::c_void};

    type OSStatus = i32;
    type EventTargetRef = *mut c_void;
    type EventHandlerRef = *mut c_void;
    type EventHandlerCallRef = *mut c_void;
    type EventRef = *mut c_void;
    type EventHotKeyRef = *mut c_void;

    #[repr(C)]
    struct EventTypeSpec {
        event_class: u32,
        event_kind: u32,
    }

    #[repr(C)]
    struct EventHotKeyID {
        signature: u32,
        id: u32,
    }

    type Handler = extern "C" fn(EventHandlerCallRef, EventRef, *mut c_void) -> OSStatus;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn GetApplicationEventTarget() -> EventTargetRef;
        fn InstallEventHandler(
            target: EventTargetRef,
            handler: Handler,
            num_types: u32,
            list: *const EventTypeSpec,
            user_data: *mut c_void,
            out_ref: *mut EventHandlerRef,
        ) -> OSStatus;
        fn RegisterEventHotKey(
            key_code: u32,
            modifiers: u32,
            id: EventHotKeyID,
            target: EventTargetRef,
            options: u32,
            out_ref: *mut EventHotKeyRef,
        ) -> OSStatus;
        fn UnregisterEventHotKey(hot: EventHotKeyRef) -> OSStatus;
        fn GetEventKind(event: EventRef) -> u32;
        fn GetEventParameter(
            event: EventRef,
            name: u32,
            kind: u32,
            actual_kind: *mut u32,
            size: usize,
            actual_size: *mut usize,
            data: *mut c_void,
        ) -> OSStatus;
    }

    const fn four_cc(s: &[u8; 4]) -> u32 {
        (s[0] as u32) << 24 | (s[1] as u32) << 16 | (s[2] as u32) << 8 | s[3] as u32
    }

    const K_EVENT_CLASS_KEYBOARD: u32 = four_cc(b"keyb");
    const K_EVENT_HOT_KEY_PRESSED: u32 = 5;
    const K_EVENT_HOT_KEY_RELEASED: u32 = 6;
    const QUICK: u32 = 1;
    const TALK: u32 = 2;
    const KEY_SPACE: u32 = 49;
    const CMD_KEY: u32 = 1 << 8;
    const SHIFT_KEY: u32 = 1 << 9;
    const CONTROL_KEY: u32 = 1 << 12;

    extern "C" fn on_hotkey(_: EventHandlerCallRef, event: EventRef, _: *mut c_void) -> OSStatus {
        let mut id = EventHotKeyID {
            signature: 0,
            id: 0,
        };
        // SAFETY: `event` is the one being handled, and `id` is as large as the size given.
        let (down, got) = unsafe {
            (
                GetEventKind(event) == K_EVENT_HOT_KEY_PRESSED,
                GetEventParameter(
                    event,
                    four_cc(b"----"),
                    four_cc(b"hkid"),
                    std::ptr::null_mut(),
                    std::mem::size_of::<EventHotKeyID>(),
                    std::ptr::null_mut(),
                    (&raw mut id).cast(),
                ),
            )
        };
        match (got, id.id, down) {
            (0, TALK, _) => super::send(super::MacEvent::Talk(down)),
            (0, QUICK, true) => super::send(super::MacEvent::QuickEntry),
            _ => {}
        }
        0
    }

    thread_local! {
        static TALKING: Cell<EventHotKeyRef> = const { Cell::new(std::ptr::null_mut()) };
    }

    pub fn talk(on: bool) -> bool {
        TALKING.with(|t| {
            let mut hot = t.get();
            // SAFETY: plain Carbon calls on the main thread; the ref is the one registered here.
            unsafe {
                if !on && !hot.is_null() {
                    UnregisterEventHotKey(hot);
                    hot = std::ptr::null_mut();
                } else if on && hot.is_null() {
                    let id = EventHotKeyID {
                        signature: four_cc(b"TLRA"),
                        id: TALK,
                    };
                    let keys = CONTROL_KEY | SHIFT_KEY;
                    let target = GetApplicationEventTarget();
                    if RegisterEventHotKey(KEY_SPACE, keys, id, target, 0, &mut hot) != 0 {
                        hot = std::ptr::null_mut();
                    }
                }
            }
            t.set(hot);
            !on || !hot.is_null()
        })
    }

    pub fn register() {
        let spec =
            [K_EVENT_HOT_KEY_PRESSED, K_EVENT_HOT_KEY_RELEASED].map(|event_kind| EventTypeSpec {
                event_class: K_EVENT_CLASS_KEYBOARD,
                event_kind,
            });
        let mut handler: EventHandlerRef = std::ptr::null_mut();
        let mut hot: EventHotKeyRef = std::ptr::null_mut();
        // SAFETY: plain Carbon calls on the main thread; the refs live as long as the app.
        unsafe {
            let target = GetApplicationEventTarget();
            let a = InstallEventHandler(
                target,
                on_hotkey,
                spec.len() as u32,
                spec.as_ptr(),
                std::ptr::null_mut(),
                &mut handler,
            );
            let b = RegisterEventHotKey(
                KEY_SPACE,
                CMD_KEY | SHIFT_KEY,
                EventHotKeyID {
                    signature: four_cc(b"TLRA"),
                    id: QUICK,
                },
                target,
                0,
                &mut hot,
            );
            if a != 0 || b != 0 {
                // Another app holds the combination; the menu item still opens the panel.
                eprintln!("quick-entry hotkey not registered (handler {a}, hotkey {b})");
            }
        }
    }
}
