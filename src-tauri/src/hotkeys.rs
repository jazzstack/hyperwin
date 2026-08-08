use crate::config::HotkeyConfig;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, Clone, PartialEq)]
pub enum HotkeyAction {
    NextWallpaper,
    PrevWallpaper,
    CycleProfile,
    ToggleAutomation,
}

pub struct HotkeyDef {
    pub id: u32,
    pub mods: u32,
    pub vk: u32,
    pub action: HotkeyAction,
}

enum HotkeyControl {
    Set(Vec<HotkeyDef>),
}

pub struct HotkeyController {
    tx: mpsc::Sender<HotkeyControl>,
    tid: Arc<AtomicU32>,
}

impl HotkeyController {
    pub fn set(&self, defs: Vec<HotkeyDef>) {
        let _ = self.tx.send(HotkeyControl::Set(defs));
        self.wake();
    }

    fn wake(&self) {
        let tid = self.tid.load(Ordering::Relaxed);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_APP, 0, 0);
            }
        }
    }
}

pub fn spawn(action_tx: mpsc::Sender<HotkeyAction>) -> HotkeyController {
    let (tx, rx) = mpsc::channel::<HotkeyControl>();
    let (tid_tx, tid_rx) = mpsc::channel::<u32>();
    let tid = Arc::new(AtomicU32::new(0));
    let tid2 = tid.clone();
    std::thread::Builder::new()
        .name("hyperwin-hotkeys".into())
        .spawn(move || {
            let thread_id = unsafe { GetCurrentThreadId() };
            tid2.store(thread_id, Ordering::Relaxed);
            let _ = tid_tx.send(thread_id);

            let mut registered: Vec<(u32, u32, u32)> = Vec::new();
            let mut actions: HashMap<u32, HotkeyAction> = HashMap::new();

            loop {
                if let Ok(ctrl) = rx.try_recv() {
                    match ctrl {
                        HotkeyControl::Set(defs) => {
                            for &(id, _, _) in &registered {
                                unsafe {
                                    UnregisterHotKey(std::ptr::null_mut(), id as i32);
                                }
                            }
                            registered.clear();
                            actions.clear();
                            for d in defs {
                                let ok = unsafe { RegisterHotKey(std::ptr::null_mut(), d.id as i32, d.mods, d.vk) };
                                if ok != 0 {
                                    registered.push((d.id, d.mods, d.vk));
                                    actions.insert(d.id, d.action);
                                } else {
                                    eprintln!("[hotkeys] failed to register id {}", d.id);
                                }
                            }
                        }
                    }
                    continue;
                }

                let mut msg: MSG = unsafe { std::mem::zeroed() };
                let res = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
                if res == -1 || res == 0 {
                    break;
                }
                if msg.message == WM_HOTKEY {
                    if let Some(action) = actions.get(&(msg.wParam as u32)) {
                        let _ = action_tx.send(action.clone());
                    }
                } else {
                    unsafe {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
        })
        .expect("failed to spawn hotkey thread");

    let tid_val = tid_rx.recv().unwrap_or(0);
    tid.store(tid_val, Ordering::Relaxed);
    HotkeyController { tx, tid }
}

pub fn apply(app: &tauri::AppHandle) {
    use crate::state::AppState;
    use tauri::Manager;

    let cfg = app.state::<AppState>().config.lock().unwrap().clone();
    let defs = build_defs(&cfg.hotkeys);
    if let Some(ctrl) = app.state::<AppState>().hotkey_ctrl.lock().unwrap().as_ref() {
        ctrl.set(defs);
    }
}

pub fn build_defs(hk: &HotkeyConfig) -> Vec<HotkeyDef> {
    let mut defs = Vec::new();
    let mut id = 1u32;
    let mut push = |defs: &mut Vec<HotkeyDef>, combo: &str, action: HotkeyAction| {
        if let Some((mods, vk)) = parse_combo(combo) {
            defs.push(HotkeyDef {
                id,
                mods: mods | MOD_NOREPEAT,
                vk,
                action,
            });
            id += 1;
        } else {
            eprintln!("[hotkeys] invalid combo: {combo}");
        }
    };
    push(&mut defs, &hk.next_wallpaper, HotkeyAction::NextWallpaper);
    push(&mut defs, &hk.prev_wallpaper, HotkeyAction::PrevWallpaper);
    push(&mut defs, &hk.cycle_profile, HotkeyAction::CycleProfile);
    push(&mut defs, &hk.toggle_automation, HotkeyAction::ToggleAutomation);
    defs
}

pub fn parse_combo(combo: &str) -> Option<(u32, u32)> {
    let mut mods = 0u32;
    let mut key: Option<u32> = None;
    for part in combo.split('+') {
        let p = part.trim().to_ascii_lowercase();
        match p.as_str() {
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "alt" => mods |= MOD_ALT,
            "shift" => mods |= MOD_SHIFT,
            "win" | "cmd" | "super" => mods |= MOD_WIN,
            other => key = vk_from_name(other),
        }
    }
    if mods == 0 {
        return None;
    }
    key.map(|vk| (mods, vk))
}

fn vk_from_name(name: &str) -> Option<u32> {
    if name.len() == 1 {
        let c = name.chars().next()?;
        if c.is_ascii_alphanumeric() {
            return Some(c.to_ascii_uppercase() as u32);
        }
    }
    if let Some(num) = name.strip_prefix('f') {
        if let Ok(n) = num.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + n - 1);
            }
        }
    }
    let code = match name {
        "space" => 0x20,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "escape" | "esc" => 0x1B,
        "backspace" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "up" => 0x26,
        "down" => 0x28,
        "left" => 0x25,
        "right" => 0x27,
        "`" => 0xC0,
        "-" => 0xBD,
        "=" => 0xBB,
        "," => 0xBC,
        "." => 0xBE,
        ";" => 0xBA,
        "'" => 0xDE,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" => 0xDC,
        "/" => 0xBF,
        _ => return None,
    };
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_combo() {
        let (mods, vk) = parse_combo("Ctrl+Alt+Right").unwrap();
        assert_eq!(vk, 0x27);
        assert!(mods & MOD_CONTROL != 0 && mods & MOD_ALT != 0);

        let (_, vk) = parse_combo("Shift+F5").unwrap();
        assert_eq!(vk, 0x70 + 4);

        assert!(parse_combo("Right").is_none());
        assert!(parse_combo("Ctrl+???garbage").is_none());
    }
}
