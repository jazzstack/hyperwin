mod actions;
mod automation;
mod commands;
mod config;
mod hotkeys;
mod msvc_shim;
mod paths;
mod renderer;
mod samples;
mod state;
mod store;
mod system;
mod tray;
mod types;
mod wallpaper;
mod wallhaven;
mod watcher;

use tauri::Manager;

pub const APP_LOGO: &[u8] = include_bytes!("../../public/logo.jpg");

pub fn run() {
    system::set_dpi_awareness();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let args: Vec<String> = argv.iter().skip(1).cloned().collect();
            if !args.is_empty() {
                actions::handle_cli_args(app, &args);
            }
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::apply_profile,
            commands::apply_wallpaper,
            commands::apply_monitor_wallpapers,
            commands::get_monitors,
            commands::get_wallpapers,
            commands::scan_wallpapers,
            commands::get_battery,
            commands::get_foreground_app,
            commands::extract_colors,
            commands::set_accent,
            commands::set_dark_mode,
            commands::get_accent,
            commands::get_dark_mode_state,
            commands::get_status,
            commands::add_wallpaper_dir,
            commands::remove_wallpaper_dir,
            commands::export_config,
            commands::import_config,
            commands::export_profile,
            commands::import_profile,
            commands::set_enhanced_renderer,
            commands::toggle_automation,
            commands::renderer_media,
            commands::show_main,
            commands::open_data_dir,
            commands::quit_app,
            commands::wallhaven_search,
            commands::wallhaven_get_by_id,
            commands::wallhaven_download,
            commands::wallhaven_cached,
        ])
        .setup(|app| {
            let cfg = store::load_config();
            *app.state::<state::AppState>().config.lock().unwrap() = cfg.clone();
            samples::ensure();

            // --- global hotkeys + action dispatcher ------------------------
            let (action_tx, action_rx) = std::sync::mpsc::channel::<hotkeys::HotkeyAction>();
            let app_handle = app.handle().clone();
            std::thread::Builder::new()
                .name("hyperwin-actions".into())
                .spawn(move || {
                    while let Ok(action) = action_rx.recv() {
                        actions::handle_hotkey_action(&app_handle, action);
                    }
                })
                .ok();
            {
                let st = app.state::<state::AppState>();
                *st.hotkey_action_tx.lock().unwrap() = Some(action_tx);
                let ctrl = hotkeys::spawn(st.hotkey_action_tx.lock().unwrap().clone().unwrap());
                *st.hotkey_ctrl.lock().unwrap() = Some(ctrl);
            }
            hotkeys::apply(app.handle());

            // --- tray, watcher, automation --------------------------------
            tray::build(app.handle(), &cfg)?;
            watcher::restart(app.handle(), &cfg.wallpaper_dirs);
            automation::spawn(app.handle().clone());

            // --- window branding (taskbar / alt-tab icon) ------------------
            if let Some(icon) = tauri::image::Image::from_bytes(APP_LOGO).ok() {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.set_icon(icon);
                }
            }

            // --- autostart sync --------------------------------------------
            let on_login = system::autostart_enabled();
            if cfg.settings.start_on_login != on_login {
                let _ = system::set_autostart(cfg.settings.start_on_login);
            }

            // --- apply startup profile -------------------------------------
            if let Some(pid) = &cfg.settings.apply_profile_on_startup {
                let _ = actions::apply_profile(app.handle(), pid);
            }

            // --- enhanced renderer if requested ----------------------------
            if cfg.settings.enhanced_renderer {
                if let Err(e) = renderer::ensure_window(app.handle()) {
                    eprintln!("[renderer] {e}");
                }
            }

            // --- close-to-tray ---------------------------------------------
            if let Some(main) = app.get_webview_window("main") {
                let app_handle = app.handle().clone();
                main.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        let close_to_tray = app_handle
                            .state::<state::AppState>()
                            .config
                            .lock()
                            .unwrap()
                            .settings
                            .close_to_tray;
                        if close_to_tray {
                            api.prevent_close();
                            let _ = app_handle.get_webview_window("main").map(|w| w.hide());
                        }
                    }
                });
            }

            // --- CLI args on first launch ----------------------------------
            let args: Vec<String> = std::env::args().skip(1).collect();
            if !args.is_empty() {
                actions::handle_cli_args(app.handle(), &args);
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build HyperWin");

    app.run(|_app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            let _ = event;
        }
    });
}
