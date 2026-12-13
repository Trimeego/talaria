//! In-app updates with Sparkle 2 (ADR 0008).
//!
//! Sparkle.framework is loaded at run time from the bundle's `Contents/Frameworks`, never linked:
//! a bare `cargo run` or test binary has no bundle and must still start. The feed URL and the
//! EdDSA public key are in the bundle's Info.plist (`xtask bundle`), so Sparkle accepts only
//! updates signed with Talaria's key. Sparkle asks the user, on the second launch, whether to check
//! automatically; "Check for Updates…" in the app menu checks now.
//!
//! The beta channel (Settings → General) is a second feed with the newest beta and the newest stable
//! release. The choice is kept in the app's defaults beside Sparkle's own settings, since Sparkle may
//! ask for the feed before Talaria's saved state is read.

use std::cell::RefCell;

use objc2::{
    define_class, msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
    MainThreadMarker, MainThreadOnly,
};
use objc2_foundation::{ns_string, NSBundle, NSObject, NSSet, NSString, NSUserDefaults};

/// Rewritten by every release (`xtask release`).
const BETA_FEED: &str =
    "https://github.com/Trimeego/talaria/releases/download/beta-feed/appcast-beta.xml";

define_class!(
    // Sparkle's updater delegate: which feed and channels to look in.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TalariaUpdaterDelegate"]
    struct Delegate;

    impl Delegate {
        /// None is the bundle's own feed (`SUFeedURL`).
        #[unsafe(method_id(feedURLStringForUpdater:))]
        fn feed(&self, _updater: &AnyObject) -> Option<Retained<NSString>> {
            // `TalariaBetaFeedURL` in the defaults is for trying an update locally, as `SUFeedURL` is.
            beta().then(|| {
                NSUserDefaults::standardUserDefaults()
                    .stringForKey(ns_string!("TalariaBetaFeedURL"))
                    .unwrap_or_else(|| NSString::from_str(BETA_FEED))
            })
        }

        #[unsafe(method_id(allowedChannelsForUpdater:))]
        fn channels(&self, _updater: &AnyObject) -> Retained<NSSet<NSString>> {
            match beta() {
                true => NSSet::from_retained_slice(&[NSString::from_str("beta")]),
                false => NSSet::new(),
            }
        }

        #[unsafe(method(updater:didFindValidUpdate:))]
        fn found(&self, _updater: &AnyObject, item: &AnyObject) {
            // SAFETY: an SUAppcastItem's `displayVersionString` is a nonnull NSString.
            let version: Retained<NSString> = unsafe { msg_send![item, displayVersionString] };
            tracing::info!(beta = beta(), "update found: {version}");
        }

        #[unsafe(method(updaterDidNotFindUpdate:))]
        fn not_found(&self, _updater: &AnyObject) {
            tracing::info!(beta = beta(), "no update found");
        }
    }
);

/// Sparkle's controller, and the delegate it only refers to weakly.
type Updater = (Retained<AnyObject>, Retained<Delegate>);

thread_local! {
    static UPDATER: RefCell<Option<Updater>> = const { RefCell::new(None) };
}

/// Whether the user chose beta updates.
pub fn beta() -> bool {
    NSUserDefaults::standardUserDefaults().boolForKey(ns_string!("TalariaBetaUpdates"))
}

/// Changes the channel. Sparkle's next check, soon if it checks by itself, uses the new feed.
pub fn set_beta(on: bool) {
    if on == beta() {
        return;
    }
    NSUserDefaults::standardUserDefaults().setBool_forKey(on, ns_string!("TalariaBetaUpdates"));
    UPDATER.with(|u| {
        if let Some((controller, _)) = u.borrow().as_ref() {
            // SAFETY: `-updater` returns the controller's SPUUpdater, and
            // `-resetUpdateCycleAfterShortDelay` takes and returns nothing.
            unsafe {
                let updater: Retained<AnyObject> = msg_send![&**controller, updater];
                let _: () = msg_send![&*updater, resetUpdateCycleAfterShortDelay];
            }
        }
    });
}

/// Starts Sparkle's updater when Talaria runs from a bundle that carries Sparkle. Returns whether
/// it started (so the menu item can be offered). Call once, on the main thread.
pub fn start() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let main = NSBundle::mainBundle();
    if main.bundleIdentifier().is_none() {
        return false;
    }
    let Some(frameworks) = main.privateFrameworksPath() else {
        return false;
    };
    let path = NSString::from_str(&format!("{frameworks}/Sparkle.framework"));
    let Some(sparkle) = NSBundle::bundleWithPath(&path) else {
        tracing::info!("no Sparkle.framework in the bundle: in-app updates are off");
        return false;
    };
    // SAFETY: loads a framework we ship, signed with the app (library validation checks it).
    if !unsafe { sparkle.load() } {
        tracing::warn!("Sparkle.framework would not load: in-app updates are off");
        return false;
    }
    let Some(class) = AnyClass::get(c"SPUStandardUpdaterController") else {
        tracing::warn!("Sparkle has no SPUStandardUpdaterController: in-app updates are off");
        return false;
    };
    let nil = std::ptr::null_mut::<AnyObject>();
    // SAFETY: a plain NSObject subclass without instance variables.
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    // SAFETY: `-initWithStartingUpdater:updaterDelegate:userDriverDelegate:` takes a BOOL and two
    // optional delegates and returns the initialised controller, which we keep for the app's life.
    let controller: Option<Retained<AnyObject>> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send![class, alloc];
        msg_send![alloc, initWithStartingUpdater: true, updaterDelegate: &*delegate, userDriverDelegate: nil]
    };
    let Some(controller) = controller else {
        tracing::warn!("Sparkle's updater did not start");
        return false;
    };
    UPDATER.with(|u| *u.borrow_mut() = Some((controller, delegate)));
    tracing::info!(beta = beta(), "in-app updates on");
    true
}

/// Checks for an update now, showing Sparkle's window (also when Talaria is up to date).
pub fn check() {
    UPDATER.with(|u| {
        if let Some((controller, _)) = u.borrow().as_ref() {
            let nil = std::ptr::null_mut::<AnyObject>();
            // SAFETY: `-checkForUpdates:` is an IBAction taking an optional sender.
            let _: () = unsafe { msg_send![&**controller, checkForUpdates: nil] };
        }
    });
}
