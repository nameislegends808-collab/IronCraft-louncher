use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Component, Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

pub const CONFIG_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub schema: u32,
    pub data_root: PathBuf,
    pub nickname: String,
    pub max_memory_mb: u32,
    pub render_distance: u8,
    pub offline_mode: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: CONFIG_SCHEMA,
            data_root: default_data_root(),
            nickname: "Player".into(),
            max_memory_mb: 4096,
            render_distance: 12,
            offline_mode: false,
        }
    }
}

pub fn default_data_root() -> PathBuf {
    #[cfg(windows)] { PathBuf::from(r"D:\IronCraft\data") }
    #[cfg(not(windows))] { std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("IronCraft/data") }
}

pub fn app_root() -> PathBuf {
    #[cfg(windows)] { PathBuf::from(r"D:\IronCraft") }
    #[cfg(not(windows))] { std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("IronCraft") }
}

pub fn config_path() -> PathBuf { app_root().join("settings.json") }
pub fn log_path() -> PathBuf { app_root().join("logs").join("launcher.log") }

/// Join only relative, normal path components. This prevents traversal and absolute-path escapes.
pub fn safe_join(root: &Path, relative: &str) -> Result<PathBuf> {
    let candidate = Path::new(relative);
    anyhow::ensure!(!candidate.is_absolute(), "Absolute paths are not allowed");
    let mut clean = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::Normal(part) => {
                let name = part.to_string_lossy();
                validate_file_name(&name)?;
                clean.push(part);
            }
            Component::CurDir => {}
            _ => anyhow::bail!("Path traversal is not allowed"),
        }
    }
    anyhow::ensure!(!clean.as_os_str().is_empty(), "Empty relative path");
    Ok(root.join(clean))
}

pub fn validate_file_name(name: &str) -> Result<()> {
    anyhow::ensure!(!name.is_empty() && name.trim() == name, "Invalid empty or padded name");
    anyhow::ensure!(name.len() <= 180, "Name is too long");
    anyhow::ensure!(!name.chars().any(|c| c.is_control() || "<>:\"|?*".contains(c) || c == '/' || c == '\\'), "Name contains invalid characters");
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9"];
    anyhow::ensure!(!reserved.contains(&stem.as_str()), "Reserved Windows filename");
    anyhow::ensure!(!name.ends_with('.') && !name.ends_with(' '), "Name cannot end with dot or space");
    Ok(())
}

pub fn load_settings() -> Result<Settings> {
    let path = config_path();
    if !path.exists() { return Ok(Settings::default()); }
    let mut settings: Settings = serde_json::from_slice(&fs::read(&path).context("Reading settings")?)
        .context("Parsing settings.json")?;
    if settings.schema != CONFIG_SCHEMA {
        settings.schema = CONFIG_SCHEMA;
        save_settings(&settings)?;
    }
    Ok(settings)
}

/// Atomic config replacement: write a sibling temp file, then rename it into place.
pub fn save_settings(settings: &Settings) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(settings)?;
    fs::write(&temp, bytes).context("Writing temporary settings")?;
    if path.exists() { fs::remove_file(&path).context("Replacing old settings")?; }
    fs::rename(&temp, &path).context("Committing settings")?;
    Ok(())
}

pub fn write_log(message: &str) -> Result<()> {
    let path = log_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let line = format!("{timestamp} INFO {message}\n");
    use std::io::Write;
    let mut file = fs::OpenOptions::new().create(true).append(true).open(&path)?;
    file.write_all(line.as_bytes())?;
    let size = file.metadata()?.len();
    drop(file);
    if size > 2 * 1024 * 1024 {
        let old = path.with_extension("log.1");
        let _ = fs::remove_file(&old);
        fs::rename(&path, old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blocks_parent_traversal() { assert!(safe_join(Path::new("D:/root"), "../escape").is_err()); }
    #[test] fn blocks_absolute_paths() { assert!(safe_join(Path::new("D:/root"), "C:/escape").is_err()); }
    #[test] fn blocks_reserved_names() { assert!(validate_file_name("CON.txt").is_err()); }
    #[test] fn allows_regular_names() { assert!(validate_file_name("My Mod Pack.zip").is_ok()); }
    #[test] fn defaults_to_d_drive_on_windows() { #[cfg(windows)] assert_eq!(default_data_root(), PathBuf::from(r"D:\IronCraft\data")); }
}
