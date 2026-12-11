#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod ai;
mod capture;
mod ocr;
mod platform;
mod window_manager;
mod lifecycle;

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, WindowEvent,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = app.emit("single-instance-second-instance", ());
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            eprintln!("[SETUP] Initializing config store...");
            crate::config::init_store(app.handle())?;
            
            eprintln!("[SETUP] Initializing window manager...");
            crate::window_manager::init(app.handle())?;
            
            // Initialize lifecycle manager
            crate::lifecycle::init(app.handle())?;

            // Register global shortcuts
            let handle = app.handle().clone();
            let global_shortcut = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&handle);
            
            let handle_m = handle.clone();
            global_shortcut.on_shortcut("ctrl+m", move |_app, _shortcut, _event| {
                handle_m.emit("capture-mcq", ()).ok();
            })?;

            let handle_d = handle.clone();
            global_shortcut.on_shortcut("ctrl+d", move |_app, _shortcut, _event| {
                handle_d.emit("capture-dsa", ()).ok();
            })?;

            let handle_b = handle.clone();
            global_shortcut.on_shortcut("ctrl+b", move |_app, _shortcut, _event| {
                handle_b.emit("capture-behavioral", ()).ok();
            })?;

            // System tray
            let toggle_window = MenuItem::with_id(app, "toggle_window", "Show/Hide Window", true, None::<&str>)?;
            let capture_mcq = MenuItem::with_id(app, "capture_mcq", "Capture MCQ", true, None::<&str>)?;
            let capture_dsa = MenuItem::with_id(app, "capture_dsa", "Capture DSA", true, None::<&str>)?;
            let capture_behavioral = MenuItem::with_id(app, "capture_behavioral", "Capture Behavioral", true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_window, &capture_mcq, &capture_dsa, &capture_behavioral, &settings, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle_window" => { let _ = app.emit("toggle-window", ()); }
                    "capture_mcq" => { let _ = app.emit("capture-mcq", ()); }
                    "capture_dsa" => { let _ = app.emit("capture-dsa", ()); }
                    "capture_behavioral" => { let _ = app.emit("capture-behavioral", ()); }
                    "settings" => { let _ = app.emit("open-settings", ()); }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, .. } = event {
                        let _ = tray.app_handle().emit("toggle-window", ());
                    }
                })
                .build(app)?;

            // Handle window close event - hide instead of close
            if let Some(window) = app.get_webview_window("main") {
                let window_clone = window.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::capture_and_analyze,
            commands::test_openai_connection,
            commands::save_config,
            commands::load_config,
            commands::save_prompts,
            commands::load_prompts,
            commands::move_window,
            commands::copy_to_clipboard,
            commands::toggle_window_visibility,
            commands::get_window_state,
            commands::show_window,
            commands::hide_window,
            lifecycle::commands::lifecycle_start_background,
            lifecycle::commands::lifecycle_show_window,
            lifecycle::commands::lifecycle_hide_window,
            lifecycle::commands::lifecycle_toggle_window,
            lifecycle::commands::lifecycle_get_status,
            lifecycle::commands::lifecycle_stop_application,
            lifecycle::commands::lifecycle_get_logs,
            lifecycle::commands::lifecycle_autostart_enable,
            lifecycle::commands::lifecycle_autostart_disable,
            lifecycle::commands::lifecycle_autostart_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run()
}