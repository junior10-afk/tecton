use crate::apps::{discover_launcher_items, launch_target, LauncherItem};
use crate::config::{backup_path, load_config, save_config, TectonConfig};
use crate::palette::{palette_from_wallpaper, signature_palette, TectonPalette};
use crate::system::{collect_stats, run_doctor, DoctorCheck, SystemStats};
use crate::tiling::{
    close_active_window, focus_window, move_active_to_workspace, refresh_and_snapshot,
    restore_all_windows, swap_master, switch_workspace, tile_active_workspace, toggle_float_active,
    TilingStateSnapshot,
};
use crate::win32_shell::{
    configure_desktop_clock_window, get_audio_state, get_current_wallpaper_path, list_wallpapers,
    power_action, screen_dimensions, send_media_key, set_appbar, set_audio_volume, set_autostart,
    set_windows_taskbar_hidden, set_windows_wallpaper, toggle_audio_mute, AudioState,
    WallpaperEntry,
};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State};

pub struct AppState {
    pub config: Mutex<TectonConfig>,
}

pub fn resolve_palette(cfg: &TectonConfig) -> TectonPalette {
    if cfg.theme.color_source == "wallpaper" {
        let path = if !cfg.wallpaper.current_path.is_empty()
            && std::path::Path::new(&cfg.wallpaper.current_path).exists()
        {
            cfg.wallpaper.current_path.clone()
        } else {
            get_current_wallpaper_path()
        };
        palette_from_wallpaper(
            &path,
            cfg.theme.dark,
            cfg.theme.high_contrast,
            cfg.theme.tint_strength,
        )
    } else {
        signature_palette(cfg.theme.dark, cfg.theme.high_contrast)
    }
}

pub fn apply_surface_geometry(app: &AppHandle, cfg: &TectonConfig) {
    let (sw, sh, scale) = app
        .get_webview_window("bar")
        .and_then(|w| w.primary_monitor().ok().flatten())
        .map(|m| {
            let s = m.size();
            (s.width as i32, s.height as i32, m.scale_factor())
        })
        .unwrap_or_else(|| {
            let (w, h) = screen_dimensions();
            (w, h, 1.0)
        });

    let bar_phys_h = ((cfg.bar.height.max(30) as f64) * scale).round() as i32;

    // Top bar
    if let Some(bar) = app.get_webview_window("bar") {
        if cfg.bar.enabled {
            let margin = if cfg.bar.floating { (10.0 * scale) as i32 } else { 0 };
            let top_y = if cfg.bar.floating { (6.0 * scale) as i32 } else { 0 };
            let _ = bar.set_position(PhysicalPosition::new(margin, top_y));
            let _ = bar.set_size(PhysicalSize::new(
                (sw - margin * 2).max(640) as u32,
                bar_phys_h as u32,
            ));
            let _ = bar.show();
            if let Ok(hwnd) = bar.hwnd() {
                set_appbar(
                    hwnd.0 as isize,
                    bar_phys_h + top_y,
                    cfg.bar.reserve_space,
                );
            }
        } else {
            if let Ok(hwnd) = bar.hwnd() {
                set_appbar(hwnd.0 as isize, 0, false);
            }
            let _ = bar.hide();
        }
    }

    // Taskbar hide/show
    set_windows_taskbar_hidden(cfg.bar.hide_windows_taskbar);

    // Sidebar anchored top-right below bar
    if let Some(sidebar) = app.get_webview_window("sidebar") {
        let sb_w = (392.0 * scale) as i32;
        let sb_h = (sh - bar_phys_h - (44.0 * scale) as i32).clamp((500.0 * scale) as i32, (820.0 * scale) as i32);
        let x = (sw - sb_w - (14.0 * scale) as i32).max(0);
        let y = bar_phys_h + (12.0 * scale) as i32;
        let _ = sidebar.set_position(PhysicalPosition::new(x, y));
        let _ = sidebar.set_size(PhysicalSize::new(sb_w as u32, sb_h as u32));
    }

    // Desktop Clock
    if let Some(clock) = app.get_webview_window("clock") {
        if cfg.clock.enabled {
            let cw = (540.0 * scale) as i32;
            let ch = (250.0 * scale) as i32;
            let top_y = bar_phys_h + (44.0 * scale) as i32;
            let pad = (48.0 * scale) as i32;
            let (cx, cy) = match cfg.clock.position.as_str() {
                "top-center" => ((sw - cw) / 2, top_y),
                "top-right" => (sw - cw - pad, top_y),
                "center" => ((sw - cw) / 2, (sh - ch) / 2 - pad),
                _ => (pad, top_y),
            };
            let _ = clock.set_position(PhysicalPosition::new(cx.max(0), cy.max(0)));
            let _ = clock.set_size(PhysicalSize::new(cw as u32, ch as u32));
            let _ = clock.show();
            if let Ok(hwnd) = clock.hwnd() {
                configure_desktop_clock_window(hwnd.0 as isize, cfg.clock.click_through);
            }
        } else {
            let _ = clock.hide();
        }
    }
}

pub fn toggle_window_visibility(app: &AppHandle, label: &str, focus: bool) {
    if let Some(win) = app.get_webview_window(label) {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
        } else {
            let _ = win.show();
            if focus {
                let _ = win.set_focus();
            }
            let _ = app.emit("tecton://surface-opened", label);
        }
    }
}

pub fn show_window(app: &AppHandle, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        let _ = app.emit("tecton://surface-opened", label);
    }
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> TectonConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn update_config(
    app: AppHandle,
    state: State<AppState>,
    new_config: TectonConfig,
) -> Result<(TectonConfig, TectonPalette), String> {
    let autostart_changed = {
        let cur = state.config.lock().unwrap();
        cur.system.autostart != new_config.system.autostart
    };

    if autostart_changed {
        let _ = set_autostart(new_config.system.autostart);
    }

    save_config(&new_config)?;
    {
        let mut cur = state.config.lock().unwrap();
        *cur = new_config.clone();
    }

    apply_surface_geometry(&app, &new_config);
    let palette = resolve_palette(&new_config);

    let _ = app.emit("tecton://config-changed", &new_config);
    let _ = app.emit("tecton://palette-changed", &palette);

    Ok((new_config, palette))
}

#[tauri::command]
pub fn reset_config(app: AppHandle, state: State<AppState>) -> Result<(TectonConfig, TectonPalette), String> {
    let def = TectonConfig::default();
    update_config(app, state, def)
}

#[tauri::command]
pub fn get_palette(state: State<AppState>) -> TectonPalette {
    let cfg = state.config.lock().unwrap().clone();
    resolve_palette(&cfg)
}

#[tauri::command]
pub fn get_system_stats() -> SystemStats {
    collect_stats()
}

#[tauri::command]
pub fn get_audio() -> AudioState {
    get_audio_state()
}

#[tauri::command]
pub fn set_volume(volume: u32) -> AudioState {
    set_audio_volume(volume)
}

#[tauri::command]
pub fn toggle_mute() -> AudioState {
    toggle_audio_mute()
}

#[tauri::command]
pub fn media_control(action: String) {
    send_media_key(&action);
}

#[tauri::command]
pub fn run_power_action(action: String) -> Result<(), String> {
    power_action(&action)
}

#[tauri::command]
pub fn toggle_surface(app: AppHandle, label: String) {
    toggle_window_visibility(&app, &label, true);
}

#[tauri::command]
pub fn open_surface(app: AppHandle, label: String) {
    show_window(&app, &label);
}

#[tauri::command]
pub fn hide_surface(app: AppHandle, label: String) {
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.hide();
    }
}

#[tauri::command]
pub fn get_launcher_items() -> Vec<LauncherItem> {
    discover_launcher_items()
}

#[tauri::command]
pub fn launch_app(app: AppHandle, target: String) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.hide();
    }
    launch_target(&target)
}

#[tauri::command]
pub fn get_wallpapers(state: State<AppState>) -> Vec<WallpaperEntry> {
    let folder = state.config.lock().unwrap().wallpaper.custom_folder.clone();
    list_wallpapers(&folder)
}

#[tauri::command]
pub fn get_active_wallpaper() -> String {
    get_current_wallpaper_path()
}

#[tauri::command]
pub fn apply_wallpaper(
    app: AppHandle,
    state: State<AppState>,
    path: String,
    switch_to_wallpaper_colors: bool,
) -> Result<(TectonConfig, TectonPalette), String> {
    set_windows_wallpaper(&path)?;
    let mut cfg = state.config.lock().unwrap().clone();
    cfg.wallpaper.current_path = path;
    if switch_to_wallpaper_colors {
        cfg.theme.color_source = "wallpaper".to_string();
    }
    update_config(app, state, cfg)
}

#[tauri::command]
pub fn get_tiling_state(state: State<AppState>) -> TilingStateSnapshot {
    let cfg = state.config.lock().unwrap().clone();
    refresh_and_snapshot(&cfg.tiling)
}

#[tauri::command]
pub fn tile_now(app: AppHandle, state: State<AppState>) -> TilingStateSnapshot {
    let cfg = state.config.lock().unwrap().clone();
    tile_active_workspace(&cfg.tiling, &cfg.bar);
    let snap = refresh_and_snapshot(&cfg.tiling);
    let _ = app.emit("tecton://workspaces-changed", &snap);
    snap
}

#[tauri::command]
pub fn switch_ws(app: AppHandle, state: State<AppState>, workspace: usize) -> TilingStateSnapshot {
    let cfg = state.config.lock().unwrap().clone();
    let snap = switch_workspace(workspace, &cfg.tiling, &cfg.bar);
    let _ = app.emit("tecton://workspaces-changed", &snap);
    snap
}

#[tauri::command]
pub fn move_to_ws(app: AppHandle, state: State<AppState>, workspace: usize) -> TilingStateSnapshot {
    let cfg = state.config.lock().unwrap().clone();
    let snap = move_active_to_workspace(workspace, &cfg.tiling, &cfg.bar);
    let _ = app.emit("tecton://workspaces-changed", &snap);
    snap
}

#[tauri::command]
pub fn focus_managed_window(hwnd: isize) {
    focus_window(hwnd);
}

#[tauri::command]
pub fn toggle_float(state: State<AppState>) {
    let cfg = state.config.lock().unwrap().clone();
    toggle_float_active(&cfg.tiling, &cfg.bar);
}

#[tauri::command]
pub fn swap_master_window(state: State<AppState>) {
    let cfg = state.config.lock().unwrap().clone();
    swap_master(&cfg.tiling, &cfg.bar);
}

#[tauri::command]
pub fn close_focused_window() {
    close_active_window();
}

#[tauri::command]
pub fn restore_windows(app: AppHandle, state: State<AppState>) -> usize {
    let count = restore_all_windows();
    let cfg = state.config.lock().unwrap().clone();
    let snap = refresh_and_snapshot(&cfg.tiling);
    let _ = app.emit("tecton://workspaces-changed", &snap);
    count
}

#[tauri::command]
pub fn run_doctor_checks(state: State<AppState>) -> Vec<DoctorCheck> {
    let cfg = state.config.lock().unwrap().clone();
    run_doctor(&cfg)
}

#[tauri::command]
pub fn backup_windows_state(state: State<AppState>) -> Result<String, String> {
    let cfg = state.config.lock().unwrap().clone();
    let payload = serde_json::json!({
        "backedUpAt": chrono::Local::now().to_rfc3339(),
        "wallpaper": get_current_wallpaper_path(),
        "config": cfg,
    });
    let bp = backup_path();
    let text = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    std::fs::write(&bp, text).map_err(|e| e.to_string())?;
    Ok(bp.to_string_lossy().to_string())
}

#[tauri::command]
pub fn reload_from_disk(app: AppHandle, state: State<AppState>) -> (TectonConfig, TectonPalette) {
    let cfg = load_config();
    {
        let mut cur = state.config.lock().unwrap();
        *cur = cfg.clone();
    }
    apply_surface_geometry(&app, &cfg);
    let pal = resolve_palette(&cfg);
    let _ = app.emit("tecton://config-changed", &cfg);
    let _ = app.emit("tecton://palette-changed", &pal);
    (cfg, pal)
}

#[tauri::command]
pub fn quit_tecton(app: AppHandle) {
    crate::cleanup_windows();
    app.exit(0);
}
