// macOS window invisibility using objc2
// Uses NSWindowSharingType::None (macOS 13+) to exclude from screen capture

use objc2::rc::Retained;
use objc2_app_kit::{NSWindow, NSWindowSharingType, NSWindowCollectionBehavior, NSColor, NSFloatingWindowLevel};
use std::os::raw::c_void;

/// Make an existing window invisible to screen sharing
pub fn make_window_invisible(window: &Retained<NSWindow>) {
    unsafe {
        // CRITICAL: Make window invisible to screen capture (macOS 13+)
        window.setSharingType(NSWindowSharingType::None);

        // Additional window behaviors for invisibility
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );

        // Window level - overlay level to stay on top
        window.setLevel(objc2_app_kit::NSFloatingWindowLevel);

        // Transparent background
        window.setBackgroundColor(Some(&*NSColor::clearColor()));
        window.setOpaque(false);
        window.setHasShadow(false);

        // Don't activate app when clicking
        window.setIgnoresMouseEvents(false);
    }
}

/// Set click-through mode (window ignores mouse events)
pub fn set_click_through(window: &Retained<NSWindow>, enabled: bool) {
    unsafe {
        window.setIgnoresMouseEvents(enabled);
    }
}

/// Show/hide the overlay window
pub fn set_overlay_visibility(window: &Retained<NSWindow>, visible: bool) {
    unsafe {
        if visible {
            window.orderFrontRegardless();
        } else {
            window.orderOut(None);
        }
    }
}

/// Create a Retained<NSWindow> from Tauri's raw pointer
pub fn ns_window_from_raw(ptr: *mut c_void) -> Option<Retained<NSWindow>> {
    unsafe { Retained::from_raw(ptr as *mut NSWindow) }
}