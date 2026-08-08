use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub device_name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub ac_line_status: u8,
    pub battery_flag: u8,
    pub percent: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorExtraction {
    pub accent: String,
    pub palette: Vec<PaletteColor>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteColor {
    pub hex: String,
    pub ratio: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub current_wallpaper: Option<String>,
    pub active_profile_id: Option<String>,
    pub automation_enabled: bool,
    pub transition: String,
    pub enhanced_renderer: bool,
    pub battery: BatteryInfo,
    pub foreground_app: Option<String>,
    pub monitors: Vec<MonitorInfo>,
}
