use crate::{ai, capture, config, ocr};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder, WebviewUrl};

#[derive(Debug, Serialize, Deserialize)]
pub struct CaptureRequest {
    pub mode: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CaptureResult {
    pub success: bool,
    pub mode: String,
    pub question: String,
    pub answer: String,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestConnectionResult {
    pub success: bool,
    pub message: String,
}

const OVERLAY_LABEL: &str = "overlay";

fn get_or_create_overlay(app_handle: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    if let Some(window) = app_handle.get_webview_window(OVERLAY_LABEL) {
        Ok(window)
    } else {
        let monitor = app_handle.primary_monitor().map_err(|e| e.to_string())?.ok_or("No primary monitor")?;
        let size = monitor.size();
        let scale = monitor.scale_factor();

        let width = 400.0;
        let height = 600.0;
        let x = (size.width as f64 / scale) - width - 20.0;
        let y = 20.0;

        let window = WebviewWindowBuilder::new(
            app_handle,
            OVERLAY_LABEL,
            WebviewUrl::App("/overlay".into()),
        )
        .title("Hindsight Overlay")
        .inner_size(width, height)
        .position(x, y)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .resizable(false)
        .focused(false)
        .build()
        .map_err(|e| e.to_string())?;
        Ok(window)
    }
}

/// Capture screen, run OCR, and analyze with AI
#[tauri::command]
pub async fn capture_and_analyze(
    app_handle: AppHandle,
    request: CaptureRequest,
) -> Result<CaptureResult, String> {
    let cfg = config::load_config().map_err(|e| e.to_string())?;
    if !cfg.is_configured() {
        return Ok(CaptureResult {
            success: false,
            mode: request.mode,
            question: String::new(),
            answer: String::new(),
            error: Some("API key not configured".to_string()),
        });
    }

    let prompts = config::load_prompts().map_err(|e| e.to_string())?;
    let custom_prompt = match request.mode.as_str() {
        "mcq" => prompts.mcq,
        "dsa" => prompts.dsa,
        "behavioral" => prompts.behavioral,
        _ => None,
    };

    let image = capture::smart_capture_question_region().map_err(|e| e.to_string())?;
    let processed = capture::preprocess_for_ocr(&image);
    let text = ocr::extract_text(&processed).map_err(|e| e.to_string())?;
    
    if text.trim().is_empty() {
        return Ok(CaptureResult {
            success: false,
            mode: request.mode,
            question: String::new(),
            answer: String::new(),
            error: Some("No text detected on screen".to_string()),
        });
    }

    let regions = ocr::detect_question_regions(&text);
    let question_text = if regions.is_empty() {
        text
    } else {
        regions.iter()
            .max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap())
            .map(|r| r.text.clone())
            .unwrap_or(text)
    };

    let answer = ai::analyze_with_ai(
        &cfg.api_key,
        &cfg.model,
        &request.mode,
        &question_text,
        custom_prompt.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = CaptureResult {
        success: true,
        mode: request.mode.clone(),
        question: question_text.clone(),
        answer: answer.clone(),
        error: None,
    };

    app_handle.emit("overlay-answer", serde_json::json!({
        "mode": request.mode,
        "question": question_text,
        "answer": answer,
    })).ok();

    Ok(result)
}

/// Test OpenAI API connection
#[tauri::command]
pub async fn test_openai_connection(api_key: String) -> Result<TestConnectionResult, String> {
    if api_key.trim().is_empty() {
        return Ok(TestConnectionResult {
            success: false,
            message: "API key is empty".to_string(),
        });
    }

    let client = reqwest::Client::new();
    let response = client
        .get("https://api.openai.com/v1/models")
        .header("Authorization", format!("Bearer {}", api_key))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if response.status().is_success() {
        Ok(TestConnectionResult {
            success: true,
            message: "Connection successful! API key is valid.".to_string(),
        })
    } else {
        let error = response.text().await.unwrap_or_default();
        Ok(TestConnectionResult {
            success: false,
            message: format!("API error: {}", error),
        })
    }
}

/// Save configuration
#[tauri::command]
pub fn save_config(api_key: String, model: String) -> Result<(), String> {
    let cfg = config::AppConfig {
        api_key,
        model,
        click_through: false,
        opacity: 0.95,
    };
    config::save_config(&cfg).map_err(|e| e.to_string())
}

/// Load configuration
#[tauri::command]
pub fn load_config() -> Result<config::AppConfig, String> {
    config::load_config().map_err(|e| e.to_string())
}

/// Save prompt templates
#[tauri::command]
pub fn save_prompts(prompts: config::PromptTemplates) -> Result<(), String> {
    config::save_prompts(&prompts).map_err(|e| e.to_string())
}

/// Load prompt templates
#[tauri::command]
pub fn load_prompts() -> Result<config::PromptTemplates, String> {
    config::load_prompts().map_err(|e| e.to_string())
}

/// Move overlay window
#[tauri::command]
pub fn move_overlay_window(app_handle: AppHandle, x: f64, y: f64) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window(OVERLAY_LABEL) {
        window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { 
            x: x as i32, 
            y: y as i32 
        })).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Copy text to clipboard (frontend should use navigator.clipboard.writeText)
#[tauri::command]
pub fn copy_to_clipboard(_text: String) -> Result<(), String> {
    Ok(())
}

/// Toggle overlay visibility
#[tauri::command]
pub fn toggle_overlay_visibility(app_handle: AppHandle) -> Result<bool, String> {
    let window = get_or_create_overlay(&app_handle)?;
    let visible = window.is_visible().map_err(|e| e.to_string())?;
    if visible {
        window.hide().map_err(|e| e.to_string())?;
    } else {
        window.show().map_err(|e| e.to_string())?;
    }
    Ok(!visible)
}

/// Get overlay state
#[tauri::command]
pub fn get_overlay_state(app_handle: AppHandle) -> Result<bool, String> {
    if let Some(window) = app_handle.get_webview_window(OVERLAY_LABEL) {
        window.is_visible().map_err(|e| e.to_string())
    } else {
        Ok(false)
    }
}