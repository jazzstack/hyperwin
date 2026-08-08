use crate::config::{AppConfig, Profile};
use crate::hotkeys::HotkeyAction;
use crate::renderer;
use crate::state::AppState;
use crate::{store, system, wallpaper};
use crate::wallpaper::WallpaperSpec;
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::{Emitter, Manager};

const DEFAULT_FIT: &str = "fill";

pub fn persist_and_emit(app: &tauri::AppHandle) {
    let cfg = app.state::<AppState>().config.lock().unwrap().clone();
    store::save_config(&cfg);
    let _ = app.emit("config_changed", cfg);
}

fn set_config(app: &tauri::AppHandle, f: impl FnOnce(&mut AppConfig)) {
    {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().unwrap();
        f(&mut cfg);
    }
    persist_and_emit(app);
    crate::tray::rebuild(app);
}

// ---------------------------------------------------------------------------
// Wallpaper application
// ---------------------------------------------------------------------------

fn apply_wallpaper_common(app: &tauri::AppHandle, path: &str, fit: &str, transition: Option<&str>) -> Result<(), String> {
    let cfg = app.state::<AppState>().config.lock().unwrap().clone();
    let enhanced = cfg.settings.enhanced_renderer;
    let transition = transition
        .map(|s| s.to_string())
        .unwrap_or_else(|| cfg.settings.transition.clone());

    let p = PathBuf::from(path);
    let kind = wallpaper::media_kind(&p);

    if enhanced {
        let _ = renderer::ensure_window(app);
        renderer::set_media(app, path, fit, &transition);
        if kind == wallpaper::MediaKind::Image {
            let _ = system::set_wallpaper(&p, fit);
        }
        Ok(())
    } else {
        if kind != wallpaper::MediaKind::Image {
            return Err(
                "Animated wallpapers need the enhanced renderer. Enable it in Settings → Renderer.".into(),
            );
        }
        system::set_wallpaper(&p, fit)
    }
}

pub fn apply_wallpaper(app: &tauri::AppHandle, path: &str, fit: &str) -> Result<(), String> {
    apply_wallpaper_common(app, path, fit, None)?;
    set_config(app, |cfg| {
        cfg.settings.current_wallpaper = Some(path.to_string());
        if let Some(pid) = cfg.settings.active_profile_id.clone() {
            if let Some(p) = cfg.profile_mut(&pid) {
                p.wallpaper = Some(path.to_string());
            }
        }
    });
    let _ = app.emit("wallpaper_applied", serde_json::json!({ "path": path }));
    Ok(())
}

pub fn apply_monitor_wallpapers(
    app: &tauri::AppHandle,
    items: &[(String, String, String)],
) -> Result<(), String> {
    let mons = system::monitors();
    let mut specs: HashMap<String, WallpaperSpec> = HashMap::new();
    for (monitor_id, path, fit) in items {
        specs.insert(
            monitor_id.clone(),
            WallpaperSpec {
                path: PathBuf::from(path),
                fit: fit.clone(),
            },
        );
    }
    if specs.is_empty() {
        return Err("no wallpapers provided".into());
    }

    // For the simple case, fall back to the first assignment for all displays.
    if mons.len() > 1 && specs.len() > 1 {
        let applied = wallpaper::apply_per_monitor(&specs)?;
        let cfg = app.state::<AppState>().config.lock().unwrap().clone();
        if cfg.settings.enhanced_renderer {
            let _ = renderer::ensure_window(app);
            renderer::set_media(app, &applied.to_string_lossy(), system::FIT_SPAN, &cfg.settings.transition);
        }
    } else {
        let spec = specs.values().next().unwrap();
        apply_wallpaper_common(app, &spec.path.to_string_lossy(), &spec.fit, None)?;
    }

    set_config(app, |cfg| {
        cfg.settings.current_wallpaper = Some(format!("composite:{}", mons.len()));
        if let Some(pid) = cfg.settings.active_profile_id.clone() {
            if let Some(p) = cfg.profile_mut(&pid) {
                p.wallpaper_per_monitor = Some(
                    specs
                        .iter()
                        .map(|(k, v)| (k.clone(), v.path.to_string_lossy().to_string()))
                        .collect(),
                );
            }
        }
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// Profiles
// ---------------------------------------------------------------------------

pub fn apply_profile(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let (profile, transition) = {
        let cfg = state.config.lock().unwrap();
        let p = cfg
            .profile(id)
            .cloned()
            .ok_or_else(|| format!("profile '{id}' not found"))?;
        let t = p
            .transition
            .clone()
            .unwrap_or_else(|| cfg.settings.transition.clone());
        (p, t)
    };
    let enhanced = state.config.lock().unwrap().settings.enhanced_renderer;

    let mut applied_wp: Option<String> = None;

    if let Some(wp) = &profile.wallpaper {
        let per_monitor = profile.wallpaper_per_monitor.clone().unwrap_or_default();
        let mons = system::monitors();

        if per_monitor.len() > 1 && mons.len() > 1 {
            let mut specs: HashMap<String, WallpaperSpec> = HashMap::new();
            for m in &mons {
                if let Some(p) = per_monitor.get(&m.id) {
                    specs.insert(
                        m.id.clone(),
                        WallpaperSpec {
                            path: PathBuf::from(p),
                            fit: profile.fit_mode.clone(),
                        },
                    );
                }
            }
            if !specs.is_empty() {
                let applied = wallpaper::apply_per_monitor(&specs)?;
                if enhanced {
                    let _ = renderer::ensure_window(app);
                    renderer::set_media(app, &applied.to_string_lossy(), system::FIT_SPAN, &transition);
                }
                applied_wp = Some(format!("composite:{}", specs.len()));
            }
        } else if let Some(any) = per_monitor.values().next() {
            apply_wallpaper_common(app, any, &profile.fit_mode, Some(transition.as_str()))?;
            applied_wp = Some(any.clone());
        } else {
            apply_wallpaper_common(app, wp, &profile.fit_mode, Some(transition.as_str()))?;
            applied_wp = Some(wp.clone());
        }
    }

    if profile.apply_accent {
        if let Some(acc) = &profile.accent_color {
            let _ = system::set_accent_color(acc);
        }
    }
    if profile.apply_dark_mode {
        if let Some(dark) = profile.dark_mode {
            let _ = system::set_dark_mode(dark);
        }
    }

    {
        let mut cfg = state.config.lock().unwrap();
        cfg.settings.active_profile_id = Some(profile.id.clone());
        if let Some(w) = applied_wp {
            cfg.settings.current_wallpaper = Some(w);
        }
        if profile.apply_accent {
            cfg.settings.active_accent = profile.accent_color.clone();
        }
        if profile.apply_dark_mode {
            cfg.settings.active_dark_mode = profile.dark_mode;
        }
    }
    persist_and_emit(app);
    crate::tray::rebuild(app);
    let _ = app.emit("profile_applied", profile);
    Ok(())
}

pub fn apply_profile_by_name(app: &tauri::AppHandle, name: &str) -> Result<(), String> {
    let cfg = app.state::<AppState>().config.lock().unwrap().clone();
    let lower = name.to_lowercase();
    let found = cfg
        .profiles
        .iter()
        .find(|p| p.id.to_lowercase() == lower || p.name.to_lowercase() == lower)
        .map(|p| p.id.clone())
        .or_else(|| {
            // partial match
            cfg.profiles
                .iter()
                .find(|p| p.name.to_lowercase().contains(&lower))
                .map(|p| p.id.clone())
        });
    drop(cfg);
    match found {
        Some(id) => apply_profile(app, &id),
        None => Err(format!("no profile matches '{name}'")),
    }
}

pub fn cycle_profile(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let profiles = state.config.lock().unwrap().profiles.clone();
    if profiles.is_empty() {
        return;
    }
    let active = state.config.lock().unwrap().settings.active_profile_id.clone();
    let idx = profiles
        .iter()
        .position(|p| Some(p.id.as_str()) == active.as_deref())
        .unwrap_or(usize::MAX);
    let next = (idx + 1) % profiles.len();
    let _ = apply_profile(app, &profiles[next].id);
}

// ---------------------------------------------------------------------------
// Wallpaper rotation
// ---------------------------------------------------------------------------

pub fn rotate_wallpaper(app: &tauri::AppHandle, dir: i32) {
    let state = app.state::<AppState>();
    let (dirs, current, fit) = {
        let cfg = state.config.lock().unwrap();
        (
            cfg.wallpaper_dirs.clone(),
            cfg.settings.current_wallpaper.clone().unwrap_or_default(),
            cfg.profile_active_fit(),
        )
    };
    let mut all: Vec<PathBuf> = Vec::new();
    for d in &dirs {
        all.extend(wallpaper::list_wallpapers(d));
    }
    all.sort();
    all.dedup();
    if all.is_empty() {
        return;
    }
    let idx = all.iter().position(|p| p.to_string_lossy() == current).unwrap_or(0);
    let next_idx = ((idx as i64 + dir as i64).rem_euclid(all.len() as i64)) as usize;
    let path = all[next_idx].to_string_lossy().to_string();
    let _ = apply_wallpaper(app, &path, &fit);
}

// ---------------------------------------------------------------------------
// Automation / renderer toggles
// ---------------------------------------------------------------------------

pub fn toggle_automation(app: &tauri::AppHandle) -> bool {
    let mut new_state = false;
    set_config(app, |cfg| {
        cfg.settings.automation_enabled = !cfg.settings.automation_enabled;
        new_state = cfg.settings.automation_enabled;
    });
    new_state
}

pub fn set_enhanced_renderer(app: &tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let current = app.state::<AppState>().config.lock().unwrap().settings.enhanced_renderer;
    if current == enabled {
        return Ok(());
    }
    set_config(app, |cfg| cfg.settings.enhanced_renderer = enabled);
    if enabled {
        renderer::ensure_window(app)?;
    } else {
        renderer::destroy_window(app);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Config side effects
// ---------------------------------------------------------------------------

pub fn apply_config_side_effects(app: &tauri::AppHandle, old: &AppConfig, new: &AppConfig) {
    if old.settings.start_on_login != new.settings.start_on_login {
        let _ = system::set_autostart(new.settings.start_on_login);
    }
    if old.hotkeys != new.hotkeys {
        crate::hotkeys::apply(app);
    }
    if old.wallpaper_dirs != new.wallpaper_dirs {
        crate::watcher::restart(app, &new.wallpaper_dirs);
    }
    if old.settings.enhanced_renderer != new.settings.enhanced_renderer {
        if new.settings.enhanced_renderer {
            let _ = renderer::ensure_window(app);
        } else {
            renderer::destroy_window(app);
        }
    }
    crate::tray::rebuild(app);
}

// ---------------------------------------------------------------------------
// Hotkey dispatch
// ---------------------------------------------------------------------------

pub fn handle_hotkey_action(app: &tauri::AppHandle, action: HotkeyAction) {
    match action {
        HotkeyAction::NextWallpaper => rotate_wallpaper(app, 1),
        HotkeyAction::PrevWallpaper => rotate_wallpaper(app, -1),
        HotkeyAction::CycleProfile => cycle_profile(app),
        HotkeyAction::ToggleAutomation => {
            toggle_automation(app);
        }
    }
}

// ---------------------------------------------------------------------------
// Tray menu dispatch
// ---------------------------------------------------------------------------

pub fn on_tray_menu(app: &tauri::AppHandle, event: tauri::menu::MenuEvent) {
    let id = event.id().as_ref();
    if let Some(profile_id) = id.strip_prefix("profile:") {
        let _ = apply_profile(app, profile_id);
        return;
    }
    match id {
        "open" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }
        "next" => rotate_wallpaper(app, 1),
        "prev" => rotate_wallpaper(app, -1),
        "cycle" => cycle_profile(app),
        "automation" => {
            toggle_automation(app);
        }
        "darkmode" => {
            let dark = !app.state::<AppState>().config.lock().unwrap().settings.active_dark_mode.unwrap_or(false);
            let _ = system::set_dark_mode(dark);
            set_config(app, |cfg| cfg.settings.active_dark_mode = Some(dark));
        }
        "quit" => {
            let _ = app.exit(0);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

pub fn handle_cli_args(app: &tauri::AppHandle, args: &[String]) {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--next-wallpaper" | "next" | "--next" => rotate_wallpaper(app, 1),
            "--prev-wallpaper" | "prev" | "--prev" => rotate_wallpaper(app, -1),
            "--next-profile" | "cycle" => cycle_profile(app),
            "--profile" => {
                if let Some(name) = args.get(i + 1) {
                    let _ = apply_profile_by_name(app, name);
                    i += 1;
                }
            }
            "--toggle-automation" => {
                toggle_automation(app);
            }
            "--apply-accent" => {
                if let Some(hex) = args.get(i + 1) {
                    let _ = system::set_accent_color(hex);
                    i += 1;
                }
            }
            "--dark" | "dark" => {
                let _ = system::set_dark_mode(true);
            }
            "--light" | "light" => {
                let _ = system::set_dark_mode(false);
            }
            "--enhanced" => {
                let _ = set_enhanced_renderer(app, true);
            }
            "--native" => {
                let _ = set_enhanced_renderer(app, false);
            }
            "--quit" | "--exit" => {
                let _ = app.exit(0);
            }
            "--status" => print_status(app),
            other if !other.starts_with('-') => {
                let _ = apply_profile_by_name(app, other);
            }
            _ => {}
        }
        i += 1;
    }
}

pub fn print_status(app: &tauri::AppHandle) {
    use std::io::Write;
    let state = app.state::<AppState>();
    let cfg = state.config.lock().unwrap().clone();
    let status = crate::commands::get_status_internal(app);
    let json = serde_json::to_string_pretty(&status).unwrap_or_default();
    let _ = std::io::stdout().write_all(json.as_bytes());
    let _ = std::io::stdout().write_all(b"\n");
    let _ = cfg;
}

// helper accessor on AppConfig
impl AppConfig {
    fn profile_active_fit(&self) -> String {
        self.settings
            .active_profile_id
            .as_ref()
            .and_then(|id| self.profile(id))
            .map(|p| p.fit_mode.clone())
            .unwrap_or_else(|| DEFAULT_FIT.to_string())
    }
}

// Keep an explicit use so `Profile` stays referenced (public API surface).
#[allow(dead_code)]
fn _profile_type(_: Profile) {}
