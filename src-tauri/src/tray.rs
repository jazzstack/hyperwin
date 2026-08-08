use crate::config::AppConfig;
use crate::state::AppState;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager};

pub fn build(app: &tauri::AppHandle, cfg: &AppConfig) -> tauri::Result<()> {
    let menu = build_menu(app, cfg)?;
    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("HyperWin — theme switcher")
        .on_menu_event(|app, event| {
            crate::actions::on_tray_menu(app, event);
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
        });

    if let Ok(icon) = tauri::image::Image::from_bytes(crate::APP_LOGO) {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

pub fn rebuild(app: &tauri::AppHandle) {
    let cfg = app.state::<AppState>().config.lock().unwrap().clone();
    if let Some(tray) = app.tray_by_id("main") {
        if let Ok(menu) = build_menu(app, &cfg) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn build_menu(app: &tauri::AppHandle, cfg: &AppConfig) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;

    menu.append(&MenuItem::with_id(app, "open", "Open HyperWin", true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    if cfg.settings.tray_show_profiles {
        for p in &cfg.profiles {
            menu.append(&MenuItem::with_id(
                app,
                format!("profile:{}", p.id),
                p.name.clone(),
                true,
                None::<&str>,
            )?)?;
        }
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }

    menu.append(&MenuItem::with_id(app, "next", "Next wallpaper", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "prev", "Previous wallpaper", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "cycle", "Cycle profile", true, None::<&str>)?)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&CheckMenuItem::with_id(
        app,
        "automation",
        "Automation enabled",
        true,
        cfg.settings.automation_enabled,
        None::<&str>,
    )?)?;
    menu.append(&CheckMenuItem::with_id(
        app,
        "darkmode",
        "Dark mode",
        true,
        cfg.settings.active_dark_mode.unwrap_or(false),
        None::<&str>,
    )?)?;

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Exit HyperWin", true, None::<&str>)?)?;

    Ok(menu)
}
