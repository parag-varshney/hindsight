// Test program to verify window invisibility settings
// Run with: cargo run --example test_invisibility

use core_graphics::window::{CGWindowListCopyWindowInfo, kCGWindowListOptionOnScreenOnly, kCGNullWindowID};
use core_graphics::window::{kCGWindowOwnerName, kCGWindowName, kCGWindowSharingState, kCGWindowLayer, kCGWindowAlpha};
use std::collections::HashMap;

fn main() {
    println!("Scanning for Hindsight overlay window...\n");
    
    unsafe {
        let window_list = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID);
        
        if let Some(windows) = window_list {
            let count = core_foundation::array::CFArrayGetCount(windows);
            
            for i in 0..count {
                let window_ref = core_foundation::array::CFArrayGetValueAtIndex(windows, i);
                let window_dict = window_ref as *mut core_foundation::dictionary::CFDictionaryRef;
                
                // Get window owner name
                let owner_name_key = core_foundation::string::CFString::new(kCGWindowOwnerName);
                let owner_name = core_foundation::dictionary::CFDictionaryGetValue(window_dict, owner_name_key.as_concrete_TypeRef());
                
                let window_name_key = core_foundation::string::CFString::new(kCGWindowName);
                let window_name = core_foundation::dictionary::CFDictionaryGetValue(window_dict, window_name_key.as_concrete_TypeRef());
                
                // Convert to Rust strings
                let owner = if !owner_name.is_null() {
                    let cf_str = owner_name as core_foundation::string::CFStringRef;
                    core_foundation::string::CFString::wrap_under_get_rule(cf_str).to_string()
                } else {
                    String::new()
                };
                
                let name = if !window_name.is_null() {
                    let cf_str = window_name as core_foundation::string::CFStringRef;
                    core_foundation::string::CFString::wrap_under_get_rule(cf_str).to_string()
                } else {
                    String::new()
                };
                
                // Check if it's our overlay window
                if owner.contains("hindsight") || name.contains("Overlay") || name.contains("Hindsight") {
                    println!("Found window: Owner='{}', Name='{}'", owner, name);
                    
                    // Get sharing state
                    let sharing_key = core_foundation::string::CFString::new(kCGWindowSharingState);
                    let sharing_state = core_foundation::dictionary::CFDictionaryGetValue(window_dict, sharing_key.as_concrete_TypeRef());
                    
                    if !sharing_state.is_null() {
                        let cf_num = sharing_state as core_foundation::number::CFNumberRef;
                        let mut state: i32 = 0;
                        if core_foundation::number::CFNumberGetValue(cf_num, core_foundation::number::kCFNumberIntType, &mut state as *mut _ as *mut _) {
                            println!("  Sharing State: {} ({})", state, sharing_state_str(state));
                        }
                    }
                    
                    // Get window layer
                    let layer_key = core_foundation::string::CFString::new(kCGWindowLayer);
                    let layer = core_foundation::dictionary::CFDictionaryGetValue(window_dict, layer_key.as_concrete_TypeRef());
                    
                    if !layer.is_null() {
                        let cf_num = layer as core_foundation::number::CFNumberRef;
                        let mut layer_val: i32 = 0;
                        if core_foundation::number::CFNumberGetValue(cf_num, core_foundation::number::kCFNumberIntType, &mut layer_val as *mut _ as *mut _) {
                            println!("  Window Layer: {}", layer_val);
                        }
                    }
                    
                    // Get alpha
                    let alpha_key = core_foundation::string::CFString::new(kCGWindowAlpha);
                    let alpha = core_foundation::dictionary::CFDictionaryGetValue(window_dict, alpha_key.as_concrete_TypeRef());
                    
                    if !alpha.is_null() {
                        let cf_num = alpha as core_foundation::number::CFNumberRef;
                        let mut alpha_val: f64 = 0.0;
                        if core_foundation::number::CFNumberGetValue(cf_num, core_foundation::number::kCFNumberDoubleType, &mut alpha_val as *mut _ as *mut _) {
                            println!("  Alpha: {}", alpha_val);
                        }
                    }
                    
                    println!();
                }
            }
        }
    }
}

fn sharing_state_str(state: i32) -> &'static str {
    match state {
        0 => "kCGWindowSharingStateNone (INVISIBLE TO CAPTURE)",
        1 => "kCGWindowSharingStateReadOnly",
        2 => "kCGWindowSharingStateReadWrite",
        _ => "Unknown",
    }
}