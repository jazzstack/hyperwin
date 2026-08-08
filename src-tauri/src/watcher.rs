use crate::state::AppState;
use crate::wallpaper;
use notify::Watcher;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, RecvTimeoutError};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;
use tauri::{Emitter, Manager};

pub fn restart(app: &tauri::AppHandle, dirs: &[PathBuf]) {
    let state = app.state::<AppState>();
    if let Some((handle, stop)) = state.watcher_handle.lock().unwrap().take() {
        let _ = stop.send(());
        let _ = handle.join();
    }
    let (handle, stop) = spawn(app.clone(), dirs.to_vec());
    *state.watcher_handle.lock().unwrap() = Some((handle, stop));
    let _ = app.emit("wallpapers_scanned", ());
}

fn spawn(app: tauri::AppHandle, dirs: Vec<PathBuf>) -> (JoinHandle<()>, Sender<()>) {
    let (tx, rx) = mpsc::channel::<notify::Event>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();

    let mut watcher = match notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
        if let Ok(ev) = res {
            let _ = tx.send(ev);
        }
    }) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("[watcher] failed to create watcher: {e}");
            let handle = std::thread::spawn(|| {});
            return (handle, stop_tx);
        }
    };

    for d in &dirs {
        if let Err(e) = watcher.watch(d, notify::RecursiveMode::Recursive) {
            eprintln!("[watcher] cannot watch {}: {}", d.display(), e);
        }
    }

    let handle = std::thread::Builder::new()
        .name("hyperwin-watcher".into())
        .spawn(move || run_loop(rx, stop_rx, app))
        .expect("failed to spawn watcher thread");
    (handle, stop_tx)
}

fn run_loop(rx: Receiver<notify::Event>, stop_rx: Receiver<()>, app: tauri::AppHandle) {
    let mut dirty = false;
    loop {
        if stop_rx.try_recv().is_ok() {
            break;
        }
        match rx.recv_timeout(Duration::from_millis(700)) {
            Ok(ev) => {
                if ev.paths.iter().any(|p| wallpaper::is_supported(p)) {
                    dirty = true;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if dirty {
                    dirty = false;
                    let _ = app.emit("wallpapers_scanned", ());
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
