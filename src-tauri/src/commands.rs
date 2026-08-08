use crate::actions;
use crate::config::{AppConfig, Profile};
use crate::renderer::MediaRequest;
use crate::state::AppState;
use crate::types::{AppStatus, BatteryInfo, ColorExtraction, MonitorInfo};
use crate::wallhaven::{
    CachedWallhavenPage, WallhavenItem, WallhavenPage, WallhavenSearchArgs,
};
use crate::{store, system, wallpaper};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorWallpaper {
    pub monitor_id: String,
    pub path: String,
    pub fit: String,
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_config(app: AppHandle, state: State<AppState>, config: AppConfig) -> Result<AppConfig, String> {
    let old = state.config.lock().unwrap().clone();
    *state.config.lock().unwrap() = config.clone();
    actions::apply_config_side_effects(&app, &old, &config);
    store::save_config(&config);
    let _ = app.emit("config_changed", &config);
    Ok(config)
}

#[tauri::command]
pub fn apply_profile(app: AppHandle, id: String) -> Result<Profile, String> {
    actions::apply_profile(&app, &id)?;
    Ok(app.state::<AppState>().config.lock().unwrap().profile(&id).cloned().unwrap())
}

#[tauri::command]
pub fn apply_wallpaper(app: AppHandle, path: String, fit: String) -> Result<(), String> {
    actions::apply_wallpaper(&app, &path, &fit)
}

#[tauri::command]
pub fn apply_monitor_wallpapers(app: AppHandle, items: Vec<MonitorWallpaper>, fallback_fit: String) -> Result<(), String> {
    let tuples: Vec<(String, String, String)> = items
        .into_iter()
        .map(|i| {
            let fit = if i.fit.is_empty() { fallback_fit.clone() } else { i.fit };
            (i.monitor_id, i.path, fit)
        })
        .collect();
    actions::apply_monitor_wallpapers(&app, &tuples)
}

#[tauri::command]
pub fn get_monitors() -> Vec<MonitorInfo> {
    system::monitors()
}

#[tauri::command]
pub fn get_wallpapers(dir: String) -> Vec<String> {
    wallpaper::list_wallpapers(&PathBuf::from(dir))
        .into_iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}

#[tauri::command]
pub fn scan_wallpapers(state: State<AppState>) -> Vec<String> {
    let dirs = wallpaper::dedupe_dirs(state.config.lock().unwrap().wallpaper_dirs.clone());
    let mut out = Vec::new();
    for d in &dirs {
        out.extend(wallpaper::list_wallpapers(d));
    }
    out.sort();
    out.dedup();
    out.into_iter().map(|p| p.to_string_lossy().to_string()).collect()
}

#[tauri::command]
pub fn get_battery() -> BatteryInfo {
    system::battery()
}

#[tauri::command]
pub fn get_foreground_app() -> Option<String> {
    system::foreground_app()
}

#[tauri::command]
pub fn extract_colors(path: String) -> Result<ColorExtraction, String> {
    wallpaper::extract_colors(&PathBuf::from(path))
}

#[tauri::command]
pub fn set_accent(hex: String) -> Result<(), String> {
    system::set_accent_color(&hex)
}

#[tauri::command]
pub fn set_dark_mode(dark: bool) -> Result<(), String> {
    system::set_dark_mode(dark)
}

#[tauri::command]
pub fn get_accent() -> Option<String> {
    system::get_accent_color()
}

#[tauri::command]
pub fn get_dark_mode_state() -> Option<bool> {
    system::get_dark_mode()
}

pub fn get_status_internal(app: &AppHandle) -> AppStatus {
    let state = app.state::<AppState>();
    let cfg = state.config.lock().unwrap().clone();
    AppStatus {
        current_wallpaper: cfg.settings.current_wallpaper.clone(),
        active_profile_id: cfg.settings.active_profile_id.clone(),
        automation_enabled: cfg.settings.automation_enabled,
        transition: cfg.settings.transition.clone(),
        enhanced_renderer: cfg.settings.enhanced_renderer,
        battery: system::battery(),
        foreground_app: system::foreground_app(),
        monitors: system::monitors(),
    }
}

#[tauri::command]
pub fn get_status(app: AppHandle) -> AppStatus {
    get_status_internal(&app)
}

#[tauri::command]
pub fn add_wallpaper_dir(app: AppHandle, state: State<AppState>, path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err(format!("not a directory: {path}"));
    }
    {
        let mut cfg = state.config.lock().unwrap();
        if cfg.wallpaper_dirs.contains(&p) {
            return Ok(());
        }
        cfg.wallpaper_dirs.push(p.clone());
    }
    actions::persist_and_emit(&app);
    crate::watcher::restart(&app, &state.config.lock().unwrap().wallpaper_dirs.clone());
    Ok(())
}

#[tauri::command]
pub fn remove_wallpaper_dir(app: AppHandle, state: State<AppState>, path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    {
        let mut cfg = state.config.lock().unwrap();
        cfg.wallpaper_dirs.retain(|d| d != &p);
    }
    actions::persist_and_emit(&app);
    crate::watcher::restart(&app, &state.config.lock().unwrap().wallpaper_dirs.clone());
    Ok(())
}

#[tauri::command]
pub fn export_config(path: String) -> Result<(), String> {
    store::export_config(&PathBuf::from(path))
}

#[tauri::command]
pub fn import_config(app: AppHandle, state: State<AppState>, path: String) -> Result<AppConfig, String> {
    let cfg = store::import_config(&PathBuf::from(path))?;
    let old = state.config.lock().unwrap().clone();
    *state.config.lock().unwrap() = cfg.clone();
    actions::apply_config_side_effects(&app, &old, &cfg);
    let _ = app.emit("config_changed", &cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn export_profile(app: AppHandle, path: String, profile_id: String) -> Result<(), String> {
    let profile = app
        .state::<AppState>()
        .config
        .lock()
        .unwrap()
        .profile(&profile_id)
        .cloned()
        .ok_or_else(|| "profile not found".to_string())?;
    store::export_profile(&PathBuf::from(path), &profile)
}

#[tauri::command]
pub fn import_profile(app: AppHandle, state: State<AppState>, path: String) -> Result<Profile, String> {
    let profile = store::import_profile(&PathBuf::from(path))?;
    {
        let mut cfg = state.config.lock().unwrap();
        if let Some(existing) = cfg.profile_mut(&profile.id) {
            *existing = profile.clone();
        } else {
            cfg.profiles.push(profile.clone());
        }
    }
    actions::persist_and_emit(&app);
    Ok(profile)
}

#[tauri::command]
pub fn set_enhanced_renderer(app: AppHandle, enabled: bool) -> Result<(), String> {
    actions::set_enhanced_renderer(&app, enabled)
}

#[tauri::command]
pub fn toggle_automation(app: AppHandle) -> Result<bool, String> {
    Ok(actions::toggle_automation(&app))
}

#[tauri::command]
pub fn renderer_media(state: State<AppState>) -> Option<MediaRequest> {
    state.renderer_media.lock().unwrap().clone()
}

#[tauri::command]
pub fn show_main(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
pub fn open_data_dir() {
    let dir = crate::paths::data_dir();
    let _ = std::process::Command::new("explorer")
        .arg(&dir)
        .spawn();
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    let _ = app.exit(0);
}

#[tauri::command]
pub fn wallhaven_search(
    state: State<AppState>,
    args: WallhavenSearchArgs,
) -> Result<WallhavenPage, String> {
    let client = state.wallhaven.lock().unwrap();
    let api_key = state
        .config
        .lock()
        .unwrap()
        .settings
        .wallhaven_api_key
        .clone()
        .unwrap_or_default();
    client.search(&args, &api_key, args.prefetch != Some(true))
}

#[tauri::command]
pub fn wallhaven_get_by_id(state: State<AppState>, id: String) -> Result<WallhavenItem, String> {
    let client = state.wallhaven.lock().unwrap();
    client.get_by_id(&id)
}

#[tauri::command]
pub fn wallhaven_download(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    save_path: Option<String>,
) -> Result<String, String> {
    let path = {
        let client = state.wallhaven.lock().unwrap();
        client.download(&url, save_path.as_deref())?
    };

    let dir = crate::paths::wallhaven_dir();
    let mut changed = false;
    {
        let mut cfg = state.config.lock().unwrap();
        let covered = cfg.wallpaper_dirs.iter().any(|d| dir.starts_with(d));
        if !covered {
            cfg.wallpaper_dirs.push(dir);
            changed = true;
        }
        let cleaned = wallpaper::dedupe_dirs(cfg.wallpaper_dirs.clone());
        if cleaned != cfg.wallpaper_dirs {
            cfg.wallpaper_dirs = cleaned;
            changed = true;
        }
    }
    if changed {
        actions::persist_and_emit(&app);
        crate::watcher::restart(&app, &state.config.lock().unwrap().wallpaper_dirs.clone());
    }
    let _ = app.emit("wallpapers_scanned", ());
    Ok(path)
}

#[tauri::command]
pub fn wallhaven_cached(state: State<AppState>) -> Option<CachedWallhavenPage> {
    state.wallhaven.lock().unwrap().cached()
}
