use crate::state::AppState;
use crate::system;
use serde::Serialize;
use tauri::{Emitter, Manager};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::{BOOL, w};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaRequest {
    pub path: String,
    pub fit: String,
    pub transition: String,
}

const WINDOW_LABEL: &str = "wallpaper";

struct WorkerCtx {
    found: HWND,
}

unsafe extern "system" fn find_workerw_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut WorkerCtx);
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), 128);
    if len > 0 && String::from_utf16_lossy(&buf[..len as usize]) == "WorkerW" {
        ctx.found = hwnd;
        return 0;
    }
    1
}

unsafe extern "system" fn find_workerw_top(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut WorkerCtx);
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), 128);
    if len > 0 && String::from_utf16_lossy(&buf[..len as usize]) == "WorkerW" {
        // Skip the WorkerW that hosts the icons layer (it owns SHELLDLL_DefView).
        let mut ictx = WorkerCtx { found: std::ptr::null_mut() };
        EnumChildWindows(hwnd, Some(find_shellview_child), &mut ictx as *mut _ as LPARAM);
        if ictx.found.is_null() {
            ctx.found = hwnd;
            return 0;
        }
    }
    1
}

unsafe extern "system" fn find_shellview_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut WorkerCtx);
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), 128);
    if len > 0 && String::from_utf16_lossy(&buf[..len as usize]) == "SHELLDLL_DefView" {
        ctx.found = hwnd;
        return 0;
    }
    1
}

fn find_workerw() -> HWND {
    unsafe {
        let progman = FindWindowW(w!("Progman"), std::ptr::null());
        let mut ctx = WorkerCtx { found: std::ptr::null_mut() };
        if !progman.is_null() {
            SendMessageW(progman, 0x052C, 0, 0);
            EnumChildWindows(progman, Some(find_workerw_child), &mut ctx as *mut _ as LPARAM);
        }
        if !ctx.found.is_null() {
            return ctx.found;
        }
        let mut top = WorkerCtx { found: std::ptr::null_mut() };
        EnumWindows(Some(find_workerw_top), &mut top as *mut _ as LPARAM);
        top.found
    }
}

fn reparent(app: &tauri::AppHandle) -> Result<(), String> {
    let workerw = find_workerw();
    if workerw.is_null() {
        return Err("could not locate desktop WorkerW window".into());
    }
    let win = app
        .get_webview_window(WINDOW_LABEL)
        .ok_or_else(|| "wallpaper window missing".to_string())?;
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0;

    unsafe {
        SetParent(hwnd, workerw);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let new_style = (style & !(WS_POPUP as isize)) | (WS_CHILD as isize) | (WS_VISIBLE as isize);
        SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
        let mut rect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetClientRect(workerw, &mut rect);
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            rect.right,
            rect.bottom,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        );
    }
    Ok(())
}

pub fn ensure_window(app: &tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(WINDOW_LABEL) {
        let _ = win.show();
        return Ok(());
    }

    let (min_x, min_y, w, h) = system::virtual_bounds();
    if w == 0 || h == 0 {
        return Err("invalid virtual screen bounds".into());
    }

    let win = tauri::WebviewWindowBuilder::new(
        app,
        WINDOW_LABEL,
        tauri::WebviewUrl::App("wallpaper.html".into()),
    )
    .title("HyperWin Wallpaper")
    .inner_size(w as f64, h as f64)
    .position(min_x as f64, min_y as f64)
    .decorations(false)
    .transparent(true)
    .skip_taskbar(true)
    .focusable(false)
    .resizable(false)
    .shadow(false)
    .always_on_top(false)
    .visible(false)
    .build()
    .map_err(|e| e.to_string())?;

    win.set_ignore_cursor_events(true).map_err(|e| e.to_string())?;

    let res = reparent(app);
    match res {
        Ok(()) => {
            win.show().map_err(|e| e.to_string())?;
            // Re-apply any pending media so the fresh page renders it.
            if let Some(m) = app.state::<AppState>().renderer_media.lock().unwrap().clone() {
                let _ = win.emit("set-media", m);
            }
            Ok(())
        }
        Err(e) => {
            let _ = win.close();
            Err(format!("enhanced renderer unavailable: {e}"))
        }
    }
}

pub fn destroy_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window(WINDOW_LABEL) {
        let _ = win.close();
    }
    *app.state::<AppState>().renderer_media.lock().unwrap() = None;
}

pub fn set_media(app: &tauri::AppHandle, path: &str, fit: &str, transition: &str) {
    let request = MediaRequest {
        path: path.to_string(),
        fit: fit.to_string(),
        transition: transition.to_string(),
    };
    *app.state::<AppState>().renderer_media.lock().unwrap() = Some(request.clone());
    if let Some(win) = app.get_webview_window(WINDOW_LABEL) {
        let _ = win.emit("set-media", request);
    }
}
