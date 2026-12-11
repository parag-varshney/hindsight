// macOS window management
// Note: Screen-sharing evasion code removed per requirements.
// This module now only provides standard window management utilities.

use objc2::rc::Retained;
use objc2_app_kit::{NSWindow, NSColor};
use std::os::raw::c_void;

/// Apply standard window styling for the Hindsight compact window
pub fn apply_standard_window_style(window: &Retained<NSWindow>) {
    unsafe {
        // Standard window level
        window.setLevel(objc2_app_kit::NSNormalWindowLevel);

        // Opaque background (not transparent)
        window.setBackgroundColor(Some(&*NSColor::windowBackgroundColor()));
        window.setOpaque(true);
        window.setHasShadow(true);

        // Normal mouse event handling
        window.setIgnoresMouseEvents(false);
    }
}

/// Set click-through mode (window ignores mouse events)
pub fn set_click_through(window: &Retained<NSWindow>, enabled: bool) {
    unsafe {
        window.setIgnoresMouseEvents(enabled);
    }
}

/// Show/hide the window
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