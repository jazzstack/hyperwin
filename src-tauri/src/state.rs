use crate::config::AppConfig;
use crate::hotkeys::{HotkeyAction, HotkeyController};
use crate::renderer::MediaRequest;
use std::collections::HashMap;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Instant;

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub hotkey_ctrl: Mutex<Option<HotkeyController>>,
    pub hotkey_action_tx: Mutex<Option<std::sync::mpsc::Sender<HotkeyAction>>>,
    pub watcher_handle: Mutex<Option<(JoinHandle<()>, std::sync::mpsc::Sender<()>)>>,
    pub renderer_media: Mutex<Option<MediaRequest>>,
    pub automation_last_fire: Mutex<HashMap<String, Instant>>,
    pub automation_last_day: Mutex<HashMap<String, u32>>,
    pub wallhaven: Mutex<crate::wallhaven::WallhavenClient>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            config: Mutex::new(AppConfig::default()),
            hotkey_ctrl: Mutex::new(None),
            hotkey_action_tx: Mutex::new(None),
            watcher_handle: Mutex::new(None),
            renderer_media: Mutex::new(None),
            automation_last_fire: Mutex::new(HashMap::new()),
            automation_last_day: Mutex::new(HashMap::new()),
            wallhaven: Mutex::new(crate::wallhaven::WallhavenClient::default()),
        }
    }
}
