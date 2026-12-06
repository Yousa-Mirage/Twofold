//! The few macOS calls twofold needs.

use std::path::{Path, PathBuf};

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSScreen, NSWorkspace};
use objc2_foundation::{NSDictionary, NSHomeDirectory, NSNumber, NSString, NSURL};

/// AppKit calls are only allowed on the main thread, which `main` runs on.
pub fn main_thread() -> Result<MainThreadMarker, String> {
    MainThreadMarker::new().ok_or_else(|| "twofold 必须在主线程上运行".into())
}

/// The user's home folder. Unlike `$HOME`, this never fails (falls back to
/// the account record), even under launchd with a bare environment.
pub fn home_dir() -> PathBuf {
    PathBuf::from(NSHomeDirectory().to_string())
}

/// Shows `path` as the desktop picture on every screen.
pub fn show(path: &Path, mtm: MainThreadMarker) -> Result<(), String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let ws = NSWorkspace::sharedWorkspace();
    let options = NSDictionary::new();
    for screen in NSScreen::screens(mtm) {
        // SAFETY: an empty options dictionary is always valid.
        unsafe { ws.setDesktopImageURL_forScreen_options_error(&url, &screen, &options) }
            .map_err(|e| format!("设置壁纸失败：{}", e.localizedDescription()))?;
    }
    Ok(())
}

/// Whether every screen currently shows `path`.
pub fn is_showing(path: &Path, mtm: MainThreadMarker) -> bool {
    let ws = NSWorkspace::sharedWorkspace();
    NSScreen::screens(mtm).iter().all(|screen| {
        ws.desktopImageURLForScreen(&screen)
            .and_then(|url| url.path())
            .is_some_and(|p| PathBuf::from(p.to_string()) == path)
    })
}

/// Pixel sizes of all screens.
pub fn screen_pixel_sizes(mtm: MainThreadMarker) -> Vec<(f64, f64)> {
    NSScreen::screens(mtm)
        .iter()
        .map(|s| {
            let size = s.frame().size;
            let scale = s.backingScaleFactor();
            (size.width * scale, size.height * scale)
        })
        .collect()
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGSessionCopyCurrentDictionary() -> *mut NSDictionary<NSString, AnyObject>;
}

/// Whether the login session's screen is currently locked.
pub fn is_screen_locked() -> bool {
    // SAFETY: returns a +1 CFDictionary (toll-free bridged to NSDictionary) or
    // NULL; `from_raw` takes over that reference and maps NULL to `None`.
    let Some(dict) = (unsafe { Retained::from_raw(CGSessionCopyCurrentDictionary()) }) else {
        return false;
    };
    dict.objectForKey(&NSString::from_str("CGSSessionScreenIsLocked"))
        .and_then(|v| v.downcast::<NSNumber>().ok())
        .is_some_and(|n| n.boolValue())
}
