// Autostart management for launch at login

use std::path::PathBuf;
use std::sync::OnceLock;
use anyhow::Result;

static AUTOSTART_ENABLED: OnceLock<bool> = OnceLock::new();

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::process::Command;
    
    fn get_plist_path() -> std::path::PathBuf {
        let mut path = dirs::home_dir().unwrap();
        path.push("Library/LaunchAgents/com.paragvarshney.hindsight.plist");
        path
    }
    
    pub async fn enable() -> Result<()> {
        let plist_path = get_plist_path();
        let exe_path = std::env::current_exe()?;
        
        let plist_content = format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.paragvarshney.hindsight</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>start</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>"#, exe_path.display());
        
        std::fs::write(&plist_path, plist_content)?;
        Command::new("launchctl").args(["load", plist_path.to_str().unwrap()]).output()?;
        Ok(())
    }
    
    pub async fn disable() -> Result<()> {
        let plist_path = get_plist_path();
        let _ = Command::new("launchctl").args(["unload", plist_path.to_str().unwrap()]).output();
        let _ = std::fs::remove_file(&plist_path);
        Ok(())
    }
    
    pub async fn status() -> Result<bool> {
        let plist_path = get_plist_path();
        Ok(plist_path.exists())
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use super::*;
    use std::process::Command;
    use winreg::enums::*;
    use winreg::RegKey;
    
    pub async fn enable() -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
        let exe_path = std::env::current_exe()?;
        key.set_value("Hindsight", &format!("\"{}\" start", exe_path.display()))?;
        Ok(())
    }
    
    pub async fn disable() -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
        key.delete_value("Hindsight").ok();
        Ok(())
    }
    
    pub async fn status() -> Result<bool> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
        Ok(key.get_value::<String, _>("Hindsight").is_ok())
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::fs;
    
    fn get_autostart_path() -> std::path::PathBuf {
        let mut path = dirs::config_dir().unwrap();
        path.push("autostart/hindsight.desktop");
        path
    }
    
    pub async fn enable() -> Result<()> {
        let autostart_path = get_autostart_path();
        if let Some(parent) = autostart_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let exe_path = std::env::current_exe()?;
        let desktop_content = format!(r#"[Desktop Entry]
Type=Application
Name=Hindsight
Exec={} start
Hidden=false
NoDisplay=false
X-GNOME-Autostart-enabled=true
"#, exe_path.display());
        
        fs::write(&autostart_path, desktop_content)?;
        Ok(())
    }
    
    pub async fn disable() -> Result<()> {
        let autostart_path = get_autostart_path();
        let _ = fs::remove_file(&autostart_path);
        Ok(())
    }
    
    pub async fn status() -> Result<bool> {
        Ok(get_autostart_path().exists())
    }
}

pub async fn enable() -> Result<()> {
    #[cfg(target_os = "macos")]
    return macos::enable().await;
    #[cfg(target_os = "windows")]
    return windows::enable().await;
    #[cfg(target_os = "linux")]
    return linux::enable().await;
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Err(anyhow::anyhow!("Autostart not supported on this platform"));
}

pub async fn disable() -> Result<()> {
    #[cfg(target_os = "macos")]
    return macos::disable().await;
    #[cfg(target_os = "windows")]
    return windows::disable().await;
    #[cfg(target_os = "linux")]
    return linux::disable().await;
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Err(anyhow::anyhow!("Autostart not supported on this platform"));
}

pub async fn status() -> Result<bool> {
    #[cfg(target_os = "macos")]
    return macos::status().await;
    #[cfg(target_os = "windows")]
    return windows::status().await;
    #[cfg(target_os = "linux")]
    return linux::status().await;
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Ok(false);
}

// Internal functions for IPC
pub async fn enable_internal() -> Result<()> {
    enable().await
}

pub async fn disable_internal() -> Result<()> {
    disable().await
}

pub async fn status_internal() -> Result<bool> {
    status().await
}