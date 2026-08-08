use crate::config::AppConfig;
use crate::paths;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

pub fn load_config() -> AppConfig {
    let path = paths::config_file();
    let mut cfg = if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
            cfg
        } else {
            eprintln!("[store] config.json corrupted, rebuilding defaults");
            AppConfig::default()
        }
    } else {
        AppConfig::default()
    };
    if cfg.wallpaper_dirs.is_empty() {
        cfg.wallpaper_dirs.push(paths::default_wallpapers_dir());
    }
    let cleaned = crate::wallpaper::dedupe_dirs(cfg.wallpaper_dirs.clone());
    if cleaned != cfg.wallpaper_dirs {
        cfg.wallpaper_dirs = cleaned;
        save_config(&cfg);
    }
    cfg
}

pub fn save_config(cfg: &AppConfig) -> bool {
    match serde_json::to_string_pretty(cfg) {
        Ok(json) => {
            let path = paths::config_file();
            match std::fs::File::create(&path) {
                Ok(mut f) => {
                    let _ = f.write_all(json.as_bytes());
                    true
                }
                Err(e) => {
                    eprintln!("[store] failed to write config: {e}");
                    false
                }
            }
        }
        Err(e) => {
            eprintln!("[store] failed to serialize config: {e}");
            false
        }
    }
}

pub fn export_config(path: &Path) -> Result<(), String> {
    let json = std::fs::read_to_string(paths::config_file()).map_err(|e| e.to_string())?;
    let pretty: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    f.write_all(serde_json::to_string_pretty(&pretty).unwrap().as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn import_config(path: &Path) -> Result<AppConfig, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let cfg: AppConfig = serde_json::from_str(&raw).map_err(|e| format!("invalid config: {e}"))?;
    save_config(&cfg);
    Ok(cfg)
}

pub fn import_profile(path: &Path) -> Result<crate::config::Profile, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid profile: {e}"))
}

pub fn export_profile(path: &Path, profile: &crate::config::Profile) -> Result<(), String> {
    let json = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
    let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    f.write_all(json.as_bytes()).map_err(|e| e.to_string())
}
