use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeConfig {
    /// "lithic" | "material" | "adwaita" | "fluent"
    pub design: String,
    /// "signature" | "wallpaper"
    pub color_source: String,
    pub dark: bool,
    pub high_contrast: bool,
    /// 0.0 .. 1.0 tint strength when using wallpaper colors
    pub tint_strength: f32,
    pub show_subtitles: bool,
    pub reduced_motion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BarConfig {
    pub enabled: bool,
    pub height: i32,
    pub floating: bool,
    pub reserve_space: bool,
    pub hide_windows_taskbar: bool,
    pub clock_24h: bool,
    pub show_workspaces: bool,
    pub show_active_window: bool,
    pub show_media: bool,
    pub show_telemetry: bool,
    pub show_battery: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClockWidgetConfig {
    pub enabled: bool,
    /// "top-left" | "top-center" | "top-right" | "center"
    pub position: String,
    /// "editorial" | "minimal" | "monolith"
    pub style: String,
    pub click_through: bool,
    pub show_motto: bool,
    pub opacity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TilingConfig {
    pub enabled: bool,
    /// "bsp" | "master-stack" | "columns"
    pub layout: String,
    pub outer_gap: i32,
    pub inner_gap: i32,
    pub master_ratio: f32,
    pub auto_tile: bool,
    pub prefer_glazewm: bool,
    pub excluded_processes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperConfig {
    pub current_path: String,
    pub custom_folder: String,
    pub auto_extract_palette: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemConfig {
    pub autostart: bool,
    pub show_tray_icon: bool,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TectonConfig {
    pub version: u32,
    pub theme: ThemeConfig,
    pub bar: BarConfig,
    pub clock: ClockWidgetConfig,
    pub tiling: TilingConfig,
    pub wallpaper: WallpaperConfig,
    pub system: SystemConfig,
}

impl Default for TectonConfig {
    fn default() -> Self {
        Self {
            version: 1,
            theme: ThemeConfig {
                design: "lithic".to_string(),
                color_source: "signature".to_string(),
                dark: true,
                high_contrast: false,
                tint_strength: 0.65,
                show_subtitles: true,
                reduced_motion: false,
            },
            bar: BarConfig {
                enabled: true,
                height: 40,
                floating: false,
                reserve_space: true,
                hide_windows_taskbar: false,
                clock_24h: true,
                show_workspaces: true,
                show_active_window: true,
                show_media: true,
                show_telemetry: true,
                show_battery: true,
            },
            clock: ClockWidgetConfig {
                enabled: true,
                position: "top-left".to_string(),
                style: "editorial".to_string(),
                click_through: true,
                show_motto: true,
                opacity: 0.94,
            },
            tiling: TilingConfig {
                enabled: true,
                layout: "master-stack".to_string(),
                outer_gap: 12,
                inner_gap: 10,
                master_ratio: 0.56,
                auto_tile: false,
                prefer_glazewm: false,
                excluded_processes: vec![
                    "tecton.exe".to_string(),
                    "Taskmgr.exe".to_string(),
                    "SnippingTool.exe".to_string(),
                    "ScreenClippingHost.exe".to_string(),
                    "ApplicationFrameHost.exe".to_string(),
                ],
            },
            wallpaper: WallpaperConfig {
                current_path: String::new(),
                custom_folder: String::new(),
                auto_extract_palette: true,
            },
            system: SystemConfig {
                autostart: false,
                show_tray_icon: true,
                language: "en".to_string(),
            },
        }
    }
}

pub fn config_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("tecton");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn wallpapers_dir() -> PathBuf {
    let dir = config_dir().join("wallpapers");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn backup_path() -> PathBuf {
    config_dir().join("backup-windows.json")
}

pub fn load_config() -> TectonConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<TectonConfig>(&raw) {
            return cfg;
        }
    }
    let cfg = TectonConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &TectonConfig) -> Result<(), String> {
    let path = config_path();
    let data = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, data).map_err(|e| e.to_string())
}
