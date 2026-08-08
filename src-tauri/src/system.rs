use crate::types::{BatteryInfo, MonitorInfo};
use std::mem::size_of;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::{CloseHandle, LPARAM, RECT};
use windows_sys::Win32::System::Registry::HKEY;
use windows_sys::core::BOOL;

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---------------------------------------------------------------------------
// Registry helpers
// ---------------------------------------------------------------------------

fn reg_open(hive: HKEY, subkey: &str, sam: u32) -> Option<HKEY> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let wide = to_wide(subkey);
        let mut key: HKEY = std::ptr::null_mut();
        let status = RegOpenKeyExW(hive, wide.as_ptr(), 0, sam, &mut key);
        if status == 0 {
            Some(key)
        } else {
            None
        }
    }
}

pub fn reg_set_dword(subkey: &str, value: &str, data: u32) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key = reg_open(HKEY_CURRENT_USER, subkey, KEY_SET_VALUE)
            .ok_or_else(|| format!("cannot open registry key {subkey}"))?;
        let vname = to_wide(value);
        let bytes = data.to_le_bytes();
        let status = RegSetValueExW(key, vname.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4);
        RegCloseKey(key);
        if status == 0 {
            Ok(())
        } else {
            Err(format!("RegSetValueExW failed: {status}"))
        }
    }
}

pub fn reg_set_sz(subkey: &str, value: &str, data: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key = reg_open(HKEY_CURRENT_USER, subkey, KEY_SET_VALUE)
            .ok_or_else(|| format!("cannot open registry key {subkey}"))?;
        let vname = to_wide(value);
        let wdata = to_wide(data);
        let bytes: &[u8] =
            std::slice::from_raw_parts(wdata.as_ptr() as *const u8, wdata.len() * 2);
        let status = RegSetValueExW(key, vname.as_ptr(), 0, REG_SZ, bytes.as_ptr(), bytes.len() as u32);
        RegCloseKey(key);
        if status == 0 {
            Ok(())
        } else {
            Err(format!("RegSetValueExW failed: {status}"))
        }
    }
}

pub fn reg_delete_value(subkey: &str, value: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key = reg_open(HKEY_CURRENT_USER, subkey, KEY_SET_VALUE)
            .ok_or_else(|| format!("cannot open registry key {subkey}"))?;
        let vname = to_wide(value);
        let status = RegDeleteValueW(key, vname.as_ptr());
        RegCloseKey(key);
        if status == 0 {
            Ok(())
        } else {
            Err(format!("RegDeleteValueW failed: {status}"))
        }
    }
}

pub fn reg_get_dword(subkey: &str, value: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key = reg_open(HKEY_CURRENT_USER, subkey, KEY_QUERY_VALUE)?;
        let vname = to_wide(value);
        let mut data: u32 = 0;
        let mut size: u32 = 4;
        let mut kind: u32 = 0;
        let status = RegGetValueW(
            key,
            std::ptr::null(),
            vname.as_ptr(),
            RRF_RT_REG_DWORD,
            &mut kind,
            &mut data as *mut u32 as *mut _,
            &mut size,
        );
        RegCloseKey(key);
        if status == 0 {
            Some(data)
        } else {
            None
        }
    }
}

pub fn reg_get_sz(subkey: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key = reg_open(HKEY_CURRENT_USER, subkey, KEY_QUERY_VALUE)?;
        let vname = to_wide(value);
        let mut buf = vec![0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let mut kind: u32 = 0;
        let status = RegGetValueW(
            key,
            std::ptr::null(),
            vname.as_ptr(),
            RRF_RT_REG_SZ,
            &mut kind,
            buf.as_mut_ptr() as *mut _,
            &mut size,
        );
        RegCloseKey(key);
        if status == 0 && size > 0 {
            let len = (size / 2) as usize;
            let end = buf[..len].iter().position(|&c| c == 0).unwrap_or(len);
            Some(String::from_utf16_lossy(&buf[..end]))
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Monitors
// ---------------------------------------------------------------------------

pub fn monitors() -> Vec<MonitorInfo> {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe extern "system" fn enum_proc(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let list = &mut *(lparam as *mut Vec<MonitorInfo>);
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let ok = GetMonitorInfoW(hmonitor, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO);
        if ok != 0 {
            let rect = info.monitorInfo.rcMonitor;
            let name_end = info.szDevice.iter().position(|&c| c == 0).unwrap_or(31);
            let device = String::from_utf16_lossy(&info.szDevice[..name_end]);
            let is_primary = (info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0;
            let id = format!("monitor-{}", list.len());
            list.push(MonitorInfo {
                id,
                name: if is_primary { "Primary Display".into() } else { device.clone() },
                device_name: device,
                x: rect.left,
                y: rect.top,
                width: (rect.right - rect.left) as u32,
                height: (rect.bottom - rect.top) as u32,
                is_primary,
            });
        }
        1
    }

    unsafe {
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(enum_proc), &mut list as *mut _ as LPARAM);
    }
    list
}

pub fn virtual_bounds() -> (i32, i32, i32, i32) {
    let mons = monitors();
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    if mons.is_empty() {
        return (0, 0, 0, 0);
    }
    for m in &mons {
        min_x = min_x.min(m.x);
        min_y = min_y.min(m.y);
        max_x = max_x.max(m.x + m.width as i32);
        max_y = max_y.max(m.y + m.height as i32);
    }
    (min_x, min_y, max_x, max_y)
}

// ---------------------------------------------------------------------------
// Wallpaper (native)
// ---------------------------------------------------------------------------

pub const FIT_FILL: &str = "fill";
pub const FIT_FIT: &str = "fit";
pub const FIT_STRETCH: &str = "stretch";
pub const FIT_CENTER: &str = "center";
pub const FIT_TILE: &str = "tile";
pub const FIT_SPAN: &str = "span";

pub fn fit_style(fit: &str) -> (u32, u32) {
    match fit {
        FIT_FILL => (10, 0),
        FIT_FIT => (6, 0),
        FIT_STRETCH => (2, 0),
        FIT_CENTER => (0, 0),
        FIT_TILE => (0, 1),
        _ => (10, 0),
    }
}

pub fn set_wallpaper_style(fit: &str) {
    let (style, tile) = fit_style(fit);
    let _ = reg_set_sz(r"Control Panel\Desktop", "WallpaperStyle", &style.to_string());
    let _ = reg_set_sz(r"Control Panel\Desktop", "TileWallpaper", &tile.to_string());
}

pub fn set_wallpaper(path: &PathBuf, fit: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let path_str = path
        .canonicalize()
        .unwrap_or_else(|_| path.clone())
        .to_string_lossy()
        .to_string();
    set_wallpaper_style(fit);
    let wide = to_wide(&path_str);
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_ptr() as *mut std::ffi::c_void,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        Err("SystemParametersInfoW(SPI_SETDESKWALLPAPER) failed".into())
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Accent color & dark mode
// ---------------------------------------------------------------------------

pub fn hex_to_abgr(hex: &str) -> Option<u32> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    let r = (v >> 16) & 0xFF;
    let g = (v >> 8) & 0xFF;
    let b = v & 0xFF;
    Some(0xFF00_0000 | (b << 16) | (g << 8) | r)
}

pub fn set_accent_color(hex: &str) -> Result<(), String> {
    let abgr = hex_to_abgr(hex).ok_or_else(|| format!("invalid hex color: {hex}"))?;
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
    reg_set_dword(subkey, "StartColorMenu", abgr)?;
    reg_set_dword(subkey, "AccentColorMenu", abgr)?;
    broadcast_immersive_change();
    Ok(())
}

pub fn get_accent_color() -> Option<String> {
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
    let abgr = reg_get_dword(subkey, "StartColorMenu").or_else(|| reg_get_dword(subkey, "AccentColorMenu"))?;
    let b = (abgr >> 16) & 0xFF;
    let g = (abgr >> 8) & 0xFF;
    let r = abgr & 0xFF;
    Some(format!("#{:02x}{:02x}{:02x}", r, g, b))
}

pub fn set_dark_mode(dark: bool) -> Result<(), String> {
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    let v = if dark { 0 } else { 1 };
    reg_set_dword(subkey, "AppsUseLightTheme", v)?;
    reg_set_dword(subkey, "SystemUsesLightTheme", v)?;
    broadcast_immersive_change();
    Ok(())
}

pub fn get_dark_mode() -> Option<bool> {
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    reg_get_dword(subkey, "AppsUseLightTheme").map(|v| v == 0)
}

pub fn broadcast_immersive_change() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let param = to_wide("ImmersiveColorSet");
    let mut result: usize = 0;
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            param.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            2000,
            &mut result,
        );
    }
}

// ---------------------------------------------------------------------------
// Power / battery
// ---------------------------------------------------------------------------

pub fn battery() -> BatteryInfo {
    use windows_sys::Win32::System::Power::*;
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe {
        GetSystemPowerStatus(&mut s);
    }
    let charging = s.BatteryFlag == 8 || s.BatteryFlag == 9 || s.ACLineStatus == 1 && s.BatteryFlag == 128;
    BatteryInfo {
        ac_line_status: s.ACLineStatus,
        battery_flag: s.BatteryFlag,
        percent: s.BatteryLifePercent,
        charging,
    }
}

// ---------------------------------------------------------------------------
// Foreground application
// ---------------------------------------------------------------------------

pub fn foreground_app() -> Option<String> {
    use windows_sys::Win32::System::Threading::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(process);
        if ok == 0 || size == 0 {
            return None;
        }
        let len = (size / 2) as usize;
        let s = String::from_utf16_lossy(&buf[..len]);
        Some(
            std::path::Path::new(&s)
                .file_name()
                .map(|f| f.to_string_lossy().to_lowercase())
                .unwrap_or(s),
        )
    }
}

// ---------------------------------------------------------------------------
// Autostart
// ---------------------------------------------------------------------------

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if exe.is_empty() {
            return Err("cannot locate executable".into());
        }
        reg_set_sz(subkey, "HyperWin", &format!("\"{exe}\""))
    } else {
        reg_delete_value(subkey, "HyperWin")
    }
}

pub fn autostart_enabled() -> bool {
    let subkey = r"Software\Microsoft\Windows\CurrentVersion\Run";
    reg_get_sz(subkey, "HyperWin").is_some_and(|v| !v.is_empty())
}

pub fn set_dpi_awareness() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
