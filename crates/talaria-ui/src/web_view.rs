//! A locked-down WKWebView for HTML and PDF artifacts (ADR 0016), laid over its pane in the gpui window.
//!
//! The page is untrusted. Layered defences against reaching the network or leaving the page:
//! - the page carries a no-network Content Security Policy (`talaria_core::artifact_page::CSP`);
//! - a content rule list blocks every `scheme://` URL (http, https, ws, file, …) before WebKit loads it;
//! - a navigation guard allows only the load Talaria starts; links, `location=`, forms, refreshes and
//!   frames are cancelled; with no UI delegate `window.open` does nothing;
//! - an ephemeral data store per view: no cookies, storage or cache on disk or between artifacts.
//!
//! One message handler, `talaria`, takes the page's requests (`assets/web/bridge.js`, `window.talaria`):
//! main frame only, text only, size-capped, passed on as is to `talaria_core::artifact_bridge`, which
//! checks them. The artifact a message is about is the one on screen, never one the page names.
//! A native view draws above gpui, so the pane hides it while any overlay is open (`hide`).
//!
//! A project tool's dashboard (an MCP App, ADR 0021) uses a pane of its own (`WebPane::for_mcp_app`):
//! the same layers, with `assets/web/mcp_bridge.js` (a stand-in `window.parent`) in place of
//! `window.talaria`; its messages go to `talaria_core::mcp_app::PageBridge`.

use std::cell::{Cell, RefCell};

use gpui::{Bounds, Pixels, Window};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSView, NSWindow,
};
use objc2_foundation::{
    NSData, NSError, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_web_kit::{
    WKContentRuleList, WKContentRuleListStore, WKNavigationAction, WKNavigationActionPolicy,
    WKNavigationDelegate, WKScriptMessage, WKScriptMessageHandler, WKUserContentController,
    WKUserScript, WKUserScriptInjectionTime, WKWebView, WKWebViewConfiguration, WKWebsiteDataStore,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Blocks every URL with an authority (`http://`, `https://`, `ws://`, `file://`, …). The page itself is
/// `about:blank` and data or blob URLs have no `//`, so they still load.
const RULES: &str =
    r#"[{"trigger":{"url-filter":"^[a-zA-Z][a-zA-Z0-9+.-]*://"},"action":{"type":"block"}}]"#;

#[derive(Clone)]
enum Rules {
    NotStarted,
    Pending,
    Ready(Retained<WKContentRuleList>),
    Failed,
}

thread_local! {
    static RULE_LIST: RefCell<Rules> = const { RefCell::new(Rules::NotStarted) };
}

/// Starts compiling the rule list; the first view waits for it. Call early (it takes a moment).
pub fn prepare() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    if !matches!(RULE_LIST.with(|r| r.borrow().clone()), Rules::NotStarted) {
        return;
    }
    RULE_LIST.with(|r| *r.borrow_mut() = Rules::Pending);
    let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(mtm) }) else {
        RULE_LIST.with(|r| *r.borrow_mut() = Rules::Failed);
        return;
    };
    let done = block2::RcBlock::new(|list: *mut WKContentRuleList, _err: *mut NSError| {
        let got = unsafe { Retained::retain(list) };
        RULE_LIST.with(|r| {
            *r.borrow_mut() = match got {
                Some(l) => Rules::Ready(l),
                None => Rules::Failed,
            }
        });
    });
    unsafe {
        store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
            Some(&NSString::from_str("talaria-artifacts-no-network")),
            Some(&NSString::from_str(RULES)),
            Some(&done),
        );
    }
}

thread_local! {
    /// Whether this WebKit took the engine switch for peer connections (the script runs regardless).
    pub static PEER_OFF_IN_ENGINE: Cell<bool> = const { Cell::new(false) };
}

/// Run first in every frame: no WebRTC (it can reach any host), camera, microphone or location, and no
/// link takes a click (WebKit connects to its host before the navigation guard is asked).
const FIRST: &str = include_str!("../assets/web/guard.js");

/// `window.talaria`, in the main frame after the guard.
const BRIDGE: &str = include_str!("../assets/web/bridge.js");

/// The stand-in `window.parent` of an MCP App page (ADR 0021), in the main frame after the guard.
const MCP_BRIDGE: &str = include_str!("../assets/web/mcp_bridge.js");

/// The handler's name in `webkit.messageHandlers`.
const HANDLER: &str = "talaria";

/// Where page messages go: the pane's owner reads them (with the content key loaded when each came).
pub type Inbox = tokio::sync::mpsc::UnboundedSender<(String, String)>;

pub struct BridgeIvars {
    inbox: RefCell<Option<Inbox>>,
    /// The content key of the page loaded now.
    loaded: RefCell<Option<String>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TalariaArtifactBridge"]
    #[ivars = BridgeIvars]
    struct Bridge;

    unsafe impl NSObjectProtocol for Bridge {}

    unsafe impl WKScriptMessageHandler for Bridge {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn received(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            if !unsafe { message.frameInfo().isMainFrame() } {
                return;
            }
            let body = unsafe { message.body() };
            let Ok(text) = body.downcast::<NSString>() else {
                return;
            };
            let text = text.to_string();
            if text.len() > talaria_core::artifact_bridge::MAX_MESSAGE {
                return;
            }
            let key = self.ivars().loaded.borrow().clone();
            if let (Some(tx), Some(key)) = (self.ivars().inbox.borrow().as_ref(), key) {
                let _ = tx.send((key, text));
            }
        }
    }
);

impl Bridge {
    fn new(mtm: MainThreadMarker, inbox: Option<Inbox>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(BridgeIvars {
            inbox: RefCell::new(inbox),
            loaded: RefCell::new(None),
        });
        unsafe { msg_send![super(this), init] }
    }
}

pub struct GuardIvars {
    /// Navigations still allowed: one per load Talaria starts.
    allow: Cell<u32>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TalariaArtifactNavigationGuard"]
    #[ivars = GuardIvars]
    struct NavigationGuard;

    unsafe impl NSObjectProtocol for NavigationGuard {}

    unsafe impl WKNavigationDelegate for NavigationGuard {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            _view: &WKWebView,
            action: &WKNavigationAction,
            handler: &block2::DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            let main = unsafe { action.targetFrame() }.is_some_and(|f| unsafe { f.isMainFrame() });
            let allow = self.ivars().allow.get();
            let ok = main && allow > 0;
            if ok {
                self.ivars().allow.set(allow - 1);
            }
            handler.call((if ok {
                WKNavigationActionPolicy::Allow
            } else {
                WKNavigationActionPolicy::Cancel
            },));
        }
    }
);

impl NavigationGuard {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(GuardIvars {
            allow: Cell::new(0),
        });
        unsafe { msg_send![super(this), init] }
    }
}

/// What the pane shows; `key` changes when the content does (id and version).
pub enum Content<'a> {
    Html { key: &'a str, html: &'a str },
    Pdf { key: &'a str, bytes: &'a [u8] },
}

impl Content<'_> {
    fn key(&self) -> &str {
        match self {
            Content::Html { key, .. } | Content::Pdf { key, .. } => key,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Waiting for the rule list.
    Preparing,
    Shown,
    /// The lock-down could not be set up: nothing is loaded.
    Unavailable,
}

#[derive(Default)]
pub struct WebPane {
    view: Option<Retained<WKWebView>>,
    guard: Option<Retained<NavigationGuard>>,
    bridge: Option<Retained<Bridge>>,
    inbox: Option<Inbox>,
    loaded: Option<String>,
    dark: Option<bool>,
    hidden: bool,
    /// An MCP App page (its bridge script) rather than an artifact.
    mcp_app: bool,
}

fn parent_view(window: &Window) -> Option<Retained<NSView>> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(h) = handle.as_raw() else {
        return None;
    };
    unsafe { Retained::retain(h.ns_view.as_ptr().cast::<NSView>()) }
}

/// Gives macOS's keyboard focus back to gpui. A click in the web view takes it, and gpui never asks for it
/// again (its view is made first responder once, when the window opens): without this, keys only beep.
/// Call it wherever gpui's own focus moves to something that takes typing.
pub fn take_keyboard(window: &Window) {
    let Some(view) = parent_view(window) else {
        return;
    };
    let Some(win) = view.window() else { return };
    let has = win
        .firstResponder()
        .is_some_and(|r| std::ptr::eq(Retained::as_ptr(&r).cast::<NSView>(), &*view));
    if !has {
        win.makeFirstResponder(Some(&view));
    }
}

/// Before the web view goes out of sight: if the keyboard is in it, gpui's view (its parent) gets it.
fn release_keyboard(view: &WKWebView) {
    let Some(win) = view.window() else { return };
    let inside = win
        .firstResponder()
        .and_then(|r| r.downcast::<NSView>().ok())
        .is_some_and(|v| v.isDescendantOf(view));
    if inside {
        let parent = unsafe { view.superview() };
        win.makeFirstResponder(parent.as_deref().map(|v| &**v));
    }
}

impl WebPane {
    /// A pane for MCP App pages (ADR 0021): the same lock-down, with the MCP App bridge in place of
    /// `window.talaria`.
    pub fn for_mcp_app() -> Self {
        let mut p = Self::default();
        p.mcp_app = true;
        p
    }

    /// Where the page's `window.talaria` requests go (set once, before the first `show`).
    pub fn set_inbox(&mut self, inbox: Inbox) {
        self.inbox = Some(inbox);
    }

    /// Shows `content` over `bounds` (window coordinates), creating the view and loading as needed.
    pub fn show(
        &mut self,
        window: &Window,
        bounds: Bounds<Pixels>,
        content: &Content,
        dark: bool,
    ) -> State {
        let Some(mtm) = MainThreadMarker::new() else {
            return State::Unavailable;
        };
        let Some(parent) = parent_view(window) else {
            return State::Unavailable;
        };
        if self.view.is_none() {
            prepare();
            let rules = match RULE_LIST.with(|r| r.borrow().clone()) {
                Rules::Ready(l) => l,
                Rules::Failed => return State::Unavailable,
                Rules::NotStarted | Rules::Pending => return State::Preparing,
            };
            let config = unsafe { WKWebViewConfiguration::new(mtm) };
            unsafe {
                config.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(mtm));
                config.userContentController().addContentRuleList(&rules);
                config
                    .preferences()
                    .setJavaScriptCanOpenWindowsAutomatically(false);
                // WebRTC is outside CSP and the rule list: STUN and TURN reach any host (a hostile
                // page's packets got to a local listener). Off in the engine where it can be, and its
                // constructors gone from every frame before the page runs.
                let prefs = config.preferences();
                let rtc_off: bool =
                    msg_send![&*prefs, respondsToSelector: objc2::sel!(_setPeerConnectionEnabled:)];
                if rtc_off {
                    let _: () = msg_send![&*prefs, _setPeerConnectionEnabled: false];
                }
                PEER_OFF_IN_ENGINE.with(|c| c.set(rtc_off));
                let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                    WKUserScript::alloc(mtm),
                    &NSString::from_str(FIRST),
                    WKUserScriptInjectionTime::AtDocumentStart,
                    false,
                );
                config.userContentController().addUserScript(&script);
            }
            let bridge = Bridge::new(mtm, self.inbox.clone());
            unsafe {
                let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                    WKUserScript::alloc(mtm),
                    &NSString::from_str(if self.mcp_app { MCP_BRIDGE } else { BRIDGE }),
                    WKUserScriptInjectionTime::AtDocumentStart,
                    true,
                );
                let ucc = config.userContentController();
                ucc.addUserScript(&script);
                ucc.addScriptMessageHandler_name(
                    ProtocolObject::from_ref(&*bridge),
                    &NSString::from_str(HANDLER),
                );
            }
            self.bridge = Some(bridge);
            let view = unsafe {
                WKWebView::initWithFrame_configuration(WKWebView::alloc(mtm), NSRect::ZERO, &config)
            };
            let guard = NavigationGuard::new(mtm);
            unsafe {
                view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*guard)));
                parent.addSubview(&view);
            }
            self.view = Some(view);
            self.guard = Some(guard);
            self.loaded = None;
            self.dark = None;
        }
        let (view, guard) = (self.view.as_ref().unwrap(), self.guard.as_ref().unwrap());
        let flipped: bool = unsafe { msg_send![&*parent, isFlipped] };
        let ph = parent.frame().size.height;
        let (x, y, w, h) = (
            f64::from(f32::from(bounds.origin.x)),
            f64::from(f32::from(bounds.origin.y)),
            f64::from(f32::from(bounds.size.width)),
            f64::from(f32::from(bounds.size.height)),
        );
        let frame = NSRect::new(
            NSPoint::new(x, if flipped { y } else { ph - y - h }),
            NSSize::new(w, h),
        );
        if view.frame() != frame {
            view.setFrame(frame);
        }
        if self.hidden {
            view.setHidden(false);
            self.hidden = false;
        }
        if self.dark != Some(dark) {
            let name = unsafe {
                if dark {
                    NSAppearanceNameDarkAqua
                } else {
                    NSAppearanceNameAqua
                }
            };
            let appearance = NSAppearance::appearanceNamed(name);
            view.setAppearance(appearance.as_deref());
            self.dark = Some(dark);
        }
        if self.loaded.as_deref() != Some(content.key()) {
            guard.ivars().allow.set(1);
            let blank = NSURL::URLWithString(&NSString::from_str("about:blank"));
            unsafe {
                match content {
                    Content::Html { html, .. } => {
                        view.loadHTMLString_baseURL(&NSString::from_str(html), blank.as_deref());
                    }
                    Content::Pdf { bytes, .. } => {
                        if let Some(base) = blank.as_deref() {
                            view.loadData_MIMEType_characterEncodingName_baseURL(
                                &NSData::with_bytes(bytes),
                                &NSString::from_str("application/pdf"),
                                &NSString::from_str(""),
                                base,
                            );
                        }
                    }
                }
            }
            self.loaded = Some(content.key().to_owned());
            if let Some(b) = &self.bridge {
                *b.ivars().loaded.borrow_mut() = self.loaded.clone();
            }
        }
        State::Shown
    }

    /// Runs script in the page (Talaria's own: new data for a dashboard). No result is read.
    pub fn eval(&self, script: &str) {
        if let Some(view) = &self.view {
            unsafe {
                view.evaluateJavaScript_completionHandler(
                    &NSString::from_str(script),
                    None::<&block2::DynBlock<dyn Fn(*mut AnyObject, *mut NSError)>>,
                )
            };
        }
    }

    /// Hides the view (an overlay is open, or the pane is not shown); it keeps its page.
    pub fn hide(&mut self) {
        if let (Some(view), false) = (&self.view, self.hidden) {
            release_keyboard(view);
            view.setHidden(true);
            self.hidden = true;
        }
    }

    /// Removes the view and its page.
    pub fn close(&mut self) {
        if let Some(view) = self.view.take() {
            release_keyboard(&view);
            unsafe {
                view.configuration()
                    .userContentController()
                    .removeScriptMessageHandlerForName(&NSString::from_str(HANDLER));
                view.setNavigationDelegate(None);
                view.removeFromSuperview();
            }
        }
        if let Some(b) = self.bridge.take() {
            *b.ivars().inbox.borrow_mut() = None;
        }
        self.guard = None;
        self.loaded = None;
        self.hidden = false;
    }

    pub fn loaded_key(&self) -> Option<&str> {
        self.loaded.as_deref()
    }
}

impl Drop for WebPane {
    fn drop(&mut self) {
        self.close();
    }
}

/// Chart.js 4.6.2 (MIT, `assets/web/LICENSE-chartjs.md`), for `<script src="talaria:chart.js">`.
pub const CHART_JS: &str = include_str!("../assets/web/chart.umd.min.js");

/// The libraries a page can name.
pub fn libraries() -> [talaria_core::artifact_page::Library<'static>; 1] {
    [talaria_core::artifact_page::Library {
        name: "chart.js",
        source: CHART_JS,
    }]
}

impl WebPane {
    /// Demo check only (`TALARIA_DEMO_WEBCHECK_KEYS=1`): gives the page the keyboard, as a click does, and
    /// writes to `<dir>/keys.txt` who has it after each way of leaving the page. All should say gpui.
    pub fn demo_check_keys(&mut self, window: &Window, dir: &std::path::Path) {
        let (Some(parent), Some(view)) = (parent_view(window), self.view.clone()) else {
            return;
        };
        let Some(win) = parent.window() else { return };
        let holder = || match win.firstResponder() {
            Some(r) if std::ptr::eq(Retained::as_ptr(&r).cast::<NSView>(), &*parent) => "gpui",
            Some(r)
                if r.downcast_ref::<NSView>()
                    .is_some_and(|v| v.isDescendantOf(&view)) =>
            {
                "the page"
            }
            Some(r) if r.downcast_ref::<NSWindow>().is_some() => "the window (keys beep)",
            _ => "something else",
        };
        win.makeFirstResponder(Some(&view));
        let mut out = format!("clicked in the page: {}\n", holder());
        take_keyboard(window);
        out += &format!("then a text field focused: {}\n", holder());
        win.makeFirstResponder(Some(&view));
        self.hide();
        out += &format!("page hidden: {}\n", holder());
        view.setHidden(false);
        self.hidden = false;
        win.makeFirstResponder(Some(&view));
        self.close();
        out += &format!("page closed: {}\n", holder());
        let _ = std::fs::write(dir.join("keys.txt"), out);
    }

    /// Demo check only (`TALARIA_DEMO_WEBCHECK=<dir>` with a demo artifact, never user content): writes
    /// WebKit's snapshot of the page to `<dir>/web.tiff` and the page's text, URL and frame to
    /// `<dir>/web.txt`, so a page can be checked without screen recording.
    pub fn demo_check(&self, dir: &std::path::Path) {
        let Some(view) = &self.view else { return };
        let (png, txt) = (dir.join("web.tiff"), dir.join("web.txt"));
        let shot =
            block2::RcBlock::new(move |img: *mut objc2_app_kit::NSImage, _e: *mut NSError| {
                if let Some(img) = unsafe { img.as_ref() } {
                    if let Some(data) = img.TIFFRepresentation() {
                        let _ = std::fs::write(&png, data.to_vec());
                    }
                }
            });
        unsafe { view.takeSnapshotWithConfiguration_completionHandler(None, &shot) };
        let frame = view.frame();
        let url = unsafe { view.URL() }
            .and_then(|u| u.absoluteString())
            .map(|s| s.to_string());
        let head = format!(
            "frame: {:.0},{:.0} {:.0}x{:.0}\npeer connections off in engine: {}\nurl: {}\n",
            frame.origin.x,
            frame.origin.y,
            frame.size.width,
            frame.size.height,
            PEER_OFF_IN_ENGINE.with(|c| c.get()),
            url.unwrap_or_default()
        );
        let text = block2::RcBlock::new(move |v: *mut AnyObject, _e: *mut NSError| {
            let body = unsafe { v.as_ref() }
                .and_then(|o| o.downcast_ref::<NSString>())
                .map(|s| s.to_string())
                .unwrap_or_default();
            let _ = std::fs::write(&txt, format!("{head}{body}"));
        });
        unsafe {
            view.evaluateJavaScript_completionHandler(
                &NSString::from_str("document.compatMode + '\\n' + document.body.innerText"),
                Some(&text),
            )
        };
    }
}
