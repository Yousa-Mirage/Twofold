//! `twofold run`: swap to the lock picture on lock, back to the desktop one on unlock.

use std::cell::Cell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy,
    NSApplicationDidChangeScreenParametersNotification, NSWorkspace,
    NSWorkspaceActiveSpaceDidChangeNotification, NSWorkspaceDidWakeNotification,
    NSWorkspaceScreensDidSleepNotification, NSWorkspaceScreensDidWakeNotification,
    NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{
    NSCopying, NSDistributedNotificationCenter, NSNotification, NSNotificationCenter,
    NSOperationQueue, NSString, NSTimer,
};

use crate::{macos, store};

thread_local! {
    static LOCKED: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy)]
enum Action {
    /// Something hides the screen (display off, sleep, screen saver): swap early
    /// so the lock screen already has the right picture when it appears.
    Hide,
    Locked,
    Unlocked,
    /// Woke up or screen saver ended, maybe without a lock.
    Woke,
    /// New Space or display: they start with whatever macOS gives them.
    Refresh,
}

pub fn run() -> Result<(), String> {
    let mtm = macos::main_thread()?;
    // NSApplication makes AppKit deliver workspace and screen notifications;
    // "prohibited" keeps it out of the Dock and app switcher.
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Prohibited);

    let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
    let distributed = NSDistributedNotificationCenter::defaultCenter();
    let local = NSNotificationCenter::defaultCenter();

    // SAFETY: the statics are valid notification names provided by AppKit.
    let observers = unsafe {
        [
            (
                &*workspace,
                NSWorkspaceScreensDidSleepNotification.copy(),
                Action::Hide,
            ),
            (
                &*workspace,
                NSWorkspaceWillSleepNotification.copy(),
                Action::Hide,
            ),
            (
                &*workspace,
                NSWorkspaceScreensDidWakeNotification.copy(),
                Action::Woke,
            ),
            (
                &*workspace,
                NSWorkspaceDidWakeNotification.copy(),
                Action::Woke,
            ),
            (
                &*workspace,
                NSWorkspaceActiveSpaceDidChangeNotification.copy(),
                Action::Refresh,
            ),
            (
                &*local,
                NSApplicationDidChangeScreenParametersNotification.copy(),
                Action::Refresh,
            ),
            (
                &**distributed,
                NSString::from_str("com.apple.screensaver.didstart"),
                Action::Hide,
            ),
            (
                &**distributed,
                NSString::from_str("com.apple.screensaver.didstop"),
                Action::Woke,
            ),
            (
                &**distributed,
                NSString::from_str("com.apple.screenIsLocked"),
                Action::Locked,
            ),
            (
                &**distributed,
                NSString::from_str("com.apple.screenIsUnlocked"),
                Action::Unlocked,
            ),
        ]
    }
    .into_iter()
    .map(|(center, name, action)| {
        // The main queue runs on the main thread, so the marker stays valid there.
        let block = RcBlock::new(move |_: NonNull<NSNotification>| handle(action, mtm));
        // SAFETY: the block only touches main-thread state and runs on the main queue.
        unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(&name),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &block,
            )
        }
    })
    .collect::<Vec<_>>();

    LOCKED.set(macos::is_screen_locked());
    restore_desktop(mtm);
    eprintln!("twofold: running");
    app.run();
    drop(observers);
    Ok(())
}

fn handle(action: Action, mtm: MainThreadMarker) {
    match action {
        Action::Hide => show_lock(mtm),
        Action::Locked => {
            LOCKED.set(true);
            show_lock(mtm);
        }
        Action::Unlocked => {
            LOCKED.set(false);
            restore_desktop(mtm);
        }
        Action::Woke => {
            // Lock notifications can trail the wake ones; ask the session itself.
            let block = RcBlock::new(move |_: NonNull<NSTimer>| {
                LOCKED.set(macos::is_screen_locked());
                restore_desktop(mtm);
            });
            // SAFETY: a one-shot timer on the main run loop.
            unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0, false, &block) };
        }
        Action::Refresh => restore_desktop(mtm),
    }
}

fn show_lock(mtm: MainThreadMarker) {
    if let Some(lock) = store::lock_image().filter(|p| !macos::is_showing(p, mtm)) {
        report(macos::show(&lock, mtm));
    }
}

fn restore_desktop(mtm: MainThreadMarker) {
    if LOCKED.get() || store::lock_image().is_none() {
        return;
    }
    if let Some(desktop) = store::desktop_image().filter(|p| !macos::is_showing(p, mtm)) {
        report(macos::show(&desktop, mtm));
    }
}

fn report(result: Result<(), String>) {
    if let Err(e) = result {
        eprintln!("twofold: {e}");
    }
}
