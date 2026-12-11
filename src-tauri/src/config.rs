use std::path::PathBuf;
use std::sync::OnceLock;
use age::secrecy::SecretString;
use base64::{engine::general_purpose, Engine as _};
use dirs;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

static CONFIG_STORE: OnceLock<std::sync::Arc<tauri_plugin_store::Store<tauri::Wry>>> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AppConfig {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub api_key: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default)]
    pub click_through: bool,
    #[serde(default)]
    pub opacity: f32,
    #[serde(default)]
    pub window_x: Option<f64>,
    #[serde(default)]
    pub window_y: Option<f64>,
}

fn default_model() -> String {
    "gpt-4o".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct PromptTemplates {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcq: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dsa: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavioral: Option<String>,
}

impl AppConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }
}

/// Initialize the config store
pub fn init_store(app_handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let store = app_handle.store("config.json")?;
    let _ = CONFIG_STORE.set(store);
    Ok(())
}

/// Get the config store
fn get_store() -> Result<std::sync::Arc<tauri_plugin_store::Store<tauri::Wry>>, Box<dyn std::error::Error>> {
    CONFIG_STORE.get().cloned().ok_or_else(|| "Config store not initialized".into())
}

/// Load configuration from store
pub fn load_config() -> Result<AppConfig, Box<dyn std::error::Error>> {
    let store = get_store()?;
    let config: AppConfig = store.get("config").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    Ok(config)
}

/// Save configuration to store
pub fn save_config(config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let store = get_store()?;
    store.set("config", serde_json::to_value(config)?);
    store.save()?;
    Ok(())
}

/// Load prompt templates
pub fn load_prompts() -> Result<PromptTemplates, Box<dyn std::error::Error>> {
    let store = get_store()?;
    let prompts: PromptTemplates = store.get("prompts").and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    Ok(prompts)
}

/// Save prompt templates
pub fn save_prompts(prompts: &PromptTemplates) -> Result<(), Box<dyn std::error::Error>> {
    let store = get_store()?;
    store.set("prompts", serde_json::to_value(prompts)?);
    store.save()?;
    Ok(())
}

/// Get config file path for manual backup
pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("hindsight").join("config.json"))
}

/// Encrypt sensitive data (API key) using age
pub fn encrypt_api_key(api_key: &str, passphrase: &str) -> Result<String, Box<dyn std::error::Error>> {
    let encryptor = age::Encryptor::with_user_passphrase(SecretString::new(passphrase.into()));
    let mut encrypted = vec![];
    {
        let mut writer = encryptor.wrap_output(&mut encrypted)?;
        std::io::Write::write_all(&mut writer, api_key.as_bytes())?;
        writer.finish()?;
    }
    Ok(general_purpose::STANDARD.encode(encrypted))
}

/// Decrypt API key
pub fn decrypt_api_key(encrypted: &str, passphrase: &str) -> Result<String, Box<dyn std::error::Error>> {
    let encrypted_bytes = general_purpose::STANDARD.decode(encrypted)?;
    let decryptor = age::Decryptor::new(&encrypted_bytes[..])?;
    let decryptor = match decryptor {
        age::Decryptor::Passphrase(d) => d,
        _ => return Err("Invalid encryption format".into()),
    };
    let mut decrypted = vec![];
    {
        let mut reader = decryptor.decrypt(&SecretString::new(passphrase.into()), None)?;
        std::io::Read::read_to_end(&mut reader, &mut decrypted)?;
    }
    Ok(String::from_utf8(decrypted)?)
}

/// Save window position
pub fn save_window_position(x: f64, y: f64) -> Result<(), Box<dyn std::error::Error>> {
    let mut config = load_config()?;
    config.window_x = Some(x);
    config.window_y = Some(y);
    save_config(&config)
}

/// Load window position
pub fn load_window_position() -> Result<Option<(f64, f64)>, Box<dyn std::error::Error>> {
    let config = load_config()?;
    match (config.window_x, config.window_y) {
        (Some(x), Some(y)) => Ok(Some((x, y))),
        _ => Ok(None),
    }
}