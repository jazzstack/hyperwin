use std::path::PathBuf;

pub const APP_DIR_NAME: &str = "hyperwin";

pub fn data_dir() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join(APP_DIR_NAME);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn config_file() -> PathBuf {
    data_dir().join("config.json")
}

pub fn composite_file() -> PathBuf {
    data_dir().join("composite.png")
}

pub fn default_wallpapers_dir() -> PathBuf {
    let dir = data_dir().join("wallpapers");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn samples_dir() -> PathBuf {
    let dir = default_wallpapers_dir().join("samples");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn wallhaven_dir() -> PathBuf {
    let dir = default_wallpapers_dir().join("Wallhaven");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn wallhaven_cache_file() -> PathBuf {
    data_dir().join("wallhaven_last.json")
}
