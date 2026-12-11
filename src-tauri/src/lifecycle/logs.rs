// Log management

use std::path::PathBuf;
use std::sync::OnceLock;
use tracing_subscriber::fmt::writer::MakeWriterExt;

static LOG_WRITER: OnceLock<Box<dyn std::io::Write + Send + Sync>> = OnceLock::new();

pub fn get_log_dir() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| std::env::temp_dir());
    path.push("hindsight/logs");
    path
}

pub fn init_logging() -> Result<(), Box<dyn std::error::Error>> {
    let log_dir = get_log_dir();
    std::fs::create_dir_all(&log_dir)?;
    
    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("hindsight.log"))?;
    
    let (non_blocking, _guard) = tracing_appender::non_blocking(log_file);
    
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(false)
        .init();
    
    Ok(())
}

pub fn get_logs(lines: Option<usize>) -> Result<String, Box<dyn std::error::Error>> {
    let log_file = get_log_dir().join("hindsight.log");
    if !log_file.exists() {
        return Ok("No logs found".to_string());
    }
    
    let content = std::fs::read_to_string(&log_file)?;
    let lines = lines.unwrap_or(100);
    let result: Vec<&str> = content.lines().rev().take(lines).collect();
    Ok(result.join("\n"))
}

pub fn clear_logs() -> Result<(), Box<dyn std::error::Error>> {
    let log_file = get_log_dir().join("hindsight.log");
    if log_file.exists() {
        std::fs::remove_file(log_file)?;
    }
    Ok(())
}

pub fn get_log_path() -> PathBuf {
    get_log_dir().join("hindsight.log")
}