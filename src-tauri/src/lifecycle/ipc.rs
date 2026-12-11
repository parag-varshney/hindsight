// IPC for CLI-to-background communication

use tokio::net::{UnixListener, UnixStream, TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tokio_util::codec::{Framed, LinesCodec};
use tokio_stream::StreamExt;
use futures_util::SinkExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use anyhow::Result;
use tauri::{AppHandle, Manager, Emitter};

static IPC_SERVER: OnceLock<tokio::task::JoinHandle<()>> = OnceLock::new();

#[cfg(unix)]
fn get_socket_path() -> PathBuf {
    let mut path = dirs::runtime_dir().unwrap_or_else(|| std::env::temp_dir());
    path.push("hindsight.sock");
    path
}

#[cfg(windows)]
fn get_pipe_name() -> String {
    r"\\.\pipe\hindsight".to_string()
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
#[serde(tag = "command")]
pub enum IpcCommand {
    Show,
    Hide,
    Toggle,
    Status,
    Stop,
    Capture { mode: String },
    Settings,
    AutostartEnable,
    AutostartDisable,
    AutostartStatus,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct IpcResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

pub async fn start_ipc_server(app_handle: tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(unix)]
    {
        let socket_path = get_socket_path();
        // Remove stale socket file
        let _ = std::fs::remove_file(&socket_path);
        
        let listener = UnixListener::bind(&socket_path)?;
        let app_handle = app_handle.clone();
        
        let handle = tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, _)) => {
                        let app_handle = app_handle.clone();
                        tokio::spawn(handle_connection(stream, app_handle));
                    }
                    Err(e) => {
                        eprintln!("IPC accept error: {}", e);
                    }
                }
            }
        });
        
        let _ = IPC_SERVER.set(handle);
    }
    
    #[cfg(windows)]
    {
        // Windows named pipe implementation would go here
        // For now, we'll use a simple TCP approach on localhost
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        // Store port for CLI to connect
        let app_handle = app_handle.clone();
        
        let handle = tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((stream, _)) => {
                        let app_handle = app_handle.clone();
                        tokio::spawn(handle_connection(stream, app_handle));
                    }
                    Err(e) => {
                        eprintln!("IPC accept error: {}", e);
                    }
                }
            }
        });
        
        let _ = IPC_SERVER.set(handle);
    }
    
    Ok(())
}

async fn handle_connection<S>(stream: S, app_handle: tauri::AppHandle)
where
    S: AsyncReadExt + AsyncWriteExt + Unpin + Send + 'static,
{
    let mut framed = Framed::new(stream, LinesCodec::new());
    
    while let Some(line) = framed.next().await {
        match line {
            Ok(line) => {
                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(&line) {
                    let response = handle_command(cmd, &app_handle).await;
                    let response_json = serde_json::to_string(&response).unwrap_or_default();
                    let _ = framed.send(response_json).await;
                }
            }
            Err(e) => {
                eprintln!("IPC read error: {}", e);
                break;
            }
        }
    }
}

async fn handle_command(cmd: IpcCommand, app_handle: &tauri::AppHandle) -> IpcResponse {
    match cmd {
        IpcCommand::Show => {
            if let Some(window) = app_handle.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
                IpcResponse { success: true, message: "Window shown".to_string(), data: None }
            } else {
                IpcResponse { success: false, message: "Window not found".to_string(), data: None }
            }
        }
        IpcCommand::Hide => {
            if let Some(window) = app_handle.get_webview_window("main") {
                let _ = window.hide();
                IpcResponse { success: true, message: "Window hidden".to_string(), data: None }
            } else {
                IpcResponse { success: false, message: "Window not found".to_string(), data: None }
            }
        }
        IpcCommand::Toggle => {
            if let Some(window) = app_handle.get_webview_window("main") {
                let visible = window.is_visible().unwrap_or(false);
                if visible {
                    let _ = window.hide();
                    IpcResponse { success: true, message: "Window hidden".to_string(), data: Some(serde_json::json!({"visible": false})) }
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                    IpcResponse { success: true, message: "Window shown".to_string(), data: Some(serde_json::json!({"visible": true})) }
                }
            } else {
                IpcResponse { success: false, message: "Window not found".to_string(), data: None }
            }
        }
        IpcCommand::Status => {
            let window = app_handle.get_webview_window("main");
            let visible = window.as_ref().map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false);
            IpcResponse { 
                success: true, 
                message: "Status retrieved".to_string(), 
                data: Some(serde_json::json!({
                    "running": true,
                    "visible": visible,
                    "version": env!("CARGO_PKG_VERSION"),
                    "pid": std::process::id(),
                }))
            }
        }
        IpcCommand::Stop => {
            app_handle.exit(0);
            IpcResponse { success: true, message: "Shutting down".to_string(), data: None }
        }
        IpcCommand::Capture { mode } => {
            app_handle.emit("capture-requested", mode).ok();
            IpcResponse { success: true, message: "Capture requested".to_string(), data: None }
        }
        IpcCommand::Settings => {
            app_handle.emit("open-settings", ()).ok();
            IpcResponse { success: true, message: "Settings opened".to_string(), data: None }
        }
        IpcCommand::AutostartEnable => {
            match crate::lifecycle::autostart::enable_internal().await {
                Ok(_) => IpcResponse { success: true, message: "Autostart enabled".to_string(), data: None },
                Err(e) => IpcResponse { success: false, message: e.to_string(), data: None }
            }
        }
        IpcCommand::AutostartDisable => {
            match crate::lifecycle::autostart::disable_internal().await {
                Ok(_) => IpcResponse { success: true, message: "Autostart disabled".to_string(), data: None },
                Err(e) => IpcResponse { success: false, message: e.to_string(), data: None }
            }
        }
        IpcCommand::AutostartStatus => {
            match crate::lifecycle::autostart::status_internal().await {
                Ok(enabled) => IpcResponse { success: true, message: "Status retrieved".to_string(), data: Some(serde_json::json!({"enabled": enabled})) },
                Err(e) => IpcResponse { success: false, message: e.to_string(), data: None }
            }
        }
    }
}

/// Connect to the IPC server from CLI
pub async fn connect_cli() -> Result<impl AsyncReadExt + AsyncWriteExt + Unpin, Box<dyn std::error::Error>> {
    #[cfg(unix)]
    {
        let socket_path = get_socket_path();
        let stream = UnixStream::connect(socket_path).await?;
        Ok(stream)
    }
    
    #[cfg(windows)]
    {
        // Connect to named pipe or TCP port
        let stream = TcpStream::connect("127.0.0.1:0").await?; // Port would be stored somewhere
        Ok(stream)
    }
}