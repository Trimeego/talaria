//! In-app updates with Sparkle 2 (ADR 0008).
//!
//! Sparkle.framework is loaded at run time from the bundle's `Contents/Frameworks`, never linked:
//! a bare `cargo run` or test binary has no bundle and must still start. The feed URL and the
//! EdDSA public key are in the bundle's Info.plist (`xtask bundle`), so Sparkle accepts only
//! updates signed with Talaria's key. Sparkle asks the user, on the second launch, whether to check
//! automatically; "Check for Updates…" in the app menu checks now.

use std::cell::RefCell;

use objc2::{
    msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
    MainThreadMarker,
};
use objc2_foundation::{NSBundle, NSString};

thread_local! {
    static CONTROLLER: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

/// Starts Sparkle's updater when Talaria runs from a bundle that carries Sparkle. Returns whether
/// it started (so the menu item can be offered). Call once, on the main thread.
pub fn start() -> bool {
    if MainThreadMarker::new().is_none() {
        return false;
    }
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
    // SAFETY: `-initWithStartingUpdater:updaterDelegate:userDriverDelegate:` takes a BOOL and two
    // optional delegates and returns the initialised controller, which we keep for the app's life.
    let controller: Option<Retained<AnyObject>> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send![class, alloc];
        msg_send![alloc, initWithStartingUpdater: true, updaterDelegate: nil, userDriverDelegate: nil]
    };
    let Some(controller) = controller else {
        tracing::warn!("Sparkle's updater did not start");
        return false;
    };
    CONTROLLER.with(|c| *c.borrow_mut() = Some(controller));
    tracing::info!("in-app updates on");
    true
}

/// Checks for an update now, showing Sparkle's window (also when Talaria is up to date).
pub fn check() {
    CONTROLLER.with(|c| {
        if let Some(controller) = c.borrow().as_ref() {
            let nil = std::ptr::null_mut::<AnyObject>();
            // SAFETY: `-checkForUpdates:` is an IBAction taking an optional sender.
            let _: () = unsafe { msg_send![&**controller, checkForUpdates: nil] };
        }
    });
}
