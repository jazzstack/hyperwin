use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub settings: Settings,
    pub profiles: Vec<Profile>,
    pub automation: AutomationConfig,
    pub hotkeys: HotkeyConfig,
    pub wallpaper_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub start_on_login: bool,
    pub automation_enabled: bool,
    pub transition: String,
    pub tray_show_profiles: bool,
    pub close_to_tray: bool,
    pub apply_profile_on_startup: Option<String>,
    pub active_profile_id: Option<String>,
    pub active_accent: Option<String>,
    pub active_dark_mode: Option<bool>,
    pub current_wallpaper: Option<String>,
    pub enhanced_renderer: bool,
    #[serde(default)]
    pub wallhaven_api_key: Option<String>,
    #[serde(default)]
    pub wallhaven_allow_sketchy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub wallpaper: Option<String>,
    pub wallpaper_per_monitor: Option<HashMap<String, String>>,
    pub fit_mode: String,
    pub accent_color: Option<String>,
    pub dark_mode: Option<bool>,
    pub apply_accent: bool,
    pub apply_dark_mode: bool,
    pub transition: Option<String>,
    pub tags: Vec<String>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationConfig {
    pub rules: Vec<TriggerRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggerRule {
    pub id: String,
    pub name: String,
    pub profile_id: String,
    pub kind: RuleKind,
    pub enabled: bool,
    pub cooldown_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RuleKind {
    Time {
        start: String,
        end: String,
        days: Vec<u32>,
    },
    AppFocus {
        apps: Vec<String>,
    },
    Battery {
        level_below: u8,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyConfig {
    pub next_wallpaper: String,
    pub prev_wallpaper: String,
    pub cycle_profile: String,
    pub toggle_automation: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            settings: Settings {
                start_on_login: false,
                automation_enabled: false,
                transition: "instant".into(),
                tray_show_profiles: true,
                close_to_tray: true,
                apply_profile_on_startup: None,
                active_profile_id: None,
                active_accent: None,
                active_dark_mode: None,
                current_wallpaper: None,
                enhanced_renderer: false,
                wallhaven_api_key: None,
                wallhaven_allow_sketchy: false,
            },
            profiles: Vec::new(),
            automation: AutomationConfig { rules: Vec::new() },
            hotkeys: HotkeyConfig {
                next_wallpaper: "Ctrl+Alt+Right".into(),
                prev_wallpaper: "Ctrl+Alt+Left".into(),
                cycle_profile: "Ctrl+Alt+P".into(),
                toggle_automation: "Ctrl+Alt+U".into(),
            },
            wallpaper_dirs: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn profile_mut(&mut self, id: &str) -> Option<&mut Profile> {
        self.profiles.iter_mut().find(|p| p.id == id)
    }
}
