// Lifecycle CLI commands exposed via Tauri

use tauri::{AppHandle, Emitter, Manager, State};
use crate::lifecycle::{self, process, ipc};

#[tauri::command]
pub async fn lifecycle_start_background(app_handle: AppHandle) -> Result<String, String> {
    let result = process::ensure_single_instance(&app_handle).await;
    match result {
        Ok(_) => Ok("Background application started".to_string()),
        Err(e) => Err(e),
    }
}

#[tauri::command]
pub async fn lifecycle_show_window(app_handle: AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn lifecycle_hide_window(app_handle: AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn lifecycle_toggle_window(app_handle: AppHandle) -> Result<bool, String> {
    if let Some(window) = app_handle.get_webview_window("main") {
        let visible = window.is_visible().map_err(|e| e.to_string())?;
        if visible {
            window.hide().map_err(|e| e.to_string())?;
            Ok(false)
        } else {
            window.show().map_err(|e| e.to_string())?;
            window.set_focus().map_err(|e| e.to_string())?;
            Ok(true)
        }
    } else {
        Err("Main window not found".to_string())
    }
}

#[tauri::command]
pub async fn lifecycle_get_status(app_handle: AppHandle) -> Result<serde_json::Value, String> {
    let window = app_handle.get_webview_window("main");
    let visible = window.as_ref().map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false);
    
    Ok(serde_json::json!({
        "running": true,
        "visible": visible,
        "version": env!("CARGO_PKG_VERSION"),
        "pid": std::process::id(),
    }))
}

#[tauri::command]
pub async fn lifecycle_stop_application(app_handle: AppHandle) -> Result<(), String> {
    app_handle.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn lifecycle_get_logs(app_handle: AppHandle, lines: Option<usize>) -> Result<String, String> {
    Ok("Logs not yet implemented".to_string())
}

#[tauri::command]
pub async fn lifecycle_autostart_enable(_app_handle: AppHandle) -> Result<(), String> {
    crate::lifecycle::autostart::enable().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn lifecycle_autostart_disable(_app_handle: AppHandle) -> Result<(), String> {
    crate::lifecycle::autostart::disable().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn lifecycle_autostart_status(_app_handle: AppHandle) -> Result<bool, String> {
    crate::lifecycle::autostart::status().await.map_err(|e| e.to_string())
}