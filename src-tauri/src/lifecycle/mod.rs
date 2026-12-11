// Background application lifecycle management

pub mod commands;
pub mod ipc;
pub mod process;
pub mod autostart;
pub mod logs;

use tauri::{AppHandle, Manager};
use std::sync::OnceLock;

static LIFECYCLE_MANAGER: OnceLock<LifecycleManager> = OnceLock::new();

pub struct LifecycleManager {
    app_handle: tauri::AppHandle,
    ipc_server: Option<tokio::task::JoinHandle<()>>,
}

impl LifecycleManager {
    pub fn new(app_handle: AppHandle) -> Self {
        Self {
            app_handle,
            ipc_server: None,
        }
    }

    pub fn start_ipc_server(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement IPC server
        Ok(())
    }

    pub fn get_app_handle(&self) -> &AppHandle {
        &self.app_handle
    }
}

pub fn init(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let manager = LifecycleManager::new(app_handle.clone());
    let _ = LIFECYCLE_MANAGER.set(manager);
    Ok(())
}

pub fn get_manager() -> Option<&'static LifecycleManager> {
    LIFECYCLE_MANAGER.get()
}