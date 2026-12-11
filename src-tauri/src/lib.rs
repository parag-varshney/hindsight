#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod ai;
mod capture;
mod ocr;
mod platform;
mod window_manager;

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter,
};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            eprintln!("[SETUP] Initializing window manager...");
            crate::window_manager::init(app.handle())?;
            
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
            let toggle_overlay = MenuItem::with_id(app, "toggle_overlay", "Toggle Overlay", true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_overlay, &settings, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle_overlay" => { let _ = app.emit("toggle-overlay", ()); }
                    "settings" => { let _ = app.emit("open-settings", ()); }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::capture_and_analyze,
            commands::test_openai_connection,
            commands::save_config,
            commands::load_config,
            commands::save_prompts,
            commands::load_prompts,
            commands::move_overlay_window,
            commands::copy_to_clipboard,
            commands::toggle_overlay_visibility,
            commands::get_overlay_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run()
}