mod apps;
mod commands;
mod config;
mod palette;
mod system;
mod tiling;
mod win32_shell;

use commands::{
    apply_surface_geometry, apply_wallpaper, backup_windows_state, close_focused_window,
    focus_managed_window, get_active_wallpaper, get_audio, get_config, get_launcher_items,
    get_palette, get_system_stats, get_tiling_state, get_wallpapers, hide_surface, launch_app,
    media_control, move_to_ws, open_surface, quit_tecton, reload_from_disk, reset_config,
    restore_windows, run_doctor_checks, run_power_action, set_volume, show_window,
    swap_master_window, switch_ws, tile_now, toggle_float, toggle_mute, toggle_surface,
    toggle_window_visibility, update_config, AppState,
};
use config::load_config;
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

pub fn cleanup_windows() {
    tiling::restore_all_windows();
    win32_shell::unregister_appbar();
    win32_shell::restore_taskbar_if_hidden();
}

fn register_hotkeys(app: &AppHandle) {
    let shortcuts: Vec<(Shortcut, &'static str)> = vec![
        (Shortcut::new(Some(Modifiers::ALT), Code::Space), "launcher"),
        (Shortcut::new(Some(Modifiers::ALT), Code::KeyC), "sidebar"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Comma), "settings"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyT), "tile"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyQ), "close"),
        (Shortcut::new(Some(Modifiers::ALT), Code::KeyF), "float"),
        (Shortcut::new(Some(Modifiers::ALT), Code::KeyS), "swap"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Digit1), "ws-1"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Digit2), "ws-2"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Digit3), "ws-3"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Digit4), "ws-4"),
        (Shortcut::new(Some(Modifiers::ALT), Code::Digit5), "ws-5"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Digit1), "move-1"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Digit2), "move-2"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Digit3), "move-3"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Digit4), "move-4"),
        (Shortcut::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::Digit5), "move-5"),
    ];

    for (sc, action) in shortcuts {
        let _ = app.global_shortcut().on_shortcut(sc, move |app_handle, _shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let state = app_handle.state::<AppState>();
            let cfg = state.config.lock().unwrap().clone();
            match action {
                "launcher" => toggle_window_visibility(app_handle, "launcher", true),
                "sidebar" => toggle_window_visibility(app_handle, "sidebar", true),
                "settings" => show_window(app_handle, "settings"),
                "tile" => {
                    tiling::tile_active_workspace(&cfg.tiling, &cfg.bar);
                    let snap = tiling::refresh_and_snapshot(&cfg.tiling);
                    let _ = app_handle.emit("tecton://workspaces-changed", &snap);
                }
                "close" => tiling::close_active_window(),
                "float" => tiling::toggle_float_active(&cfg.tiling, &cfg.bar),
                "swap" => tiling::swap_master(&cfg.tiling, &cfg.bar),
                a if a.starts_with("ws-") => {
                    if let Ok(ws) = a[3..].parse::<usize>() {
                        let snap = tiling::switch_workspace(ws, &cfg.tiling, &cfg.bar);
                        let _ = app_handle.emit("tecton://workspaces-changed", &snap);
                    }
                }
                a if a.starts_with("move-") => {
                    if let Ok(ws) = a[5..].parse::<usize>() {
                        let snap = tiling::move_active_to_workspace(ws, &cfg.tiling, &cfg.bar);
                        let _ = app_handle.emit("tecton://workspaces-changed", &snap);
                    }
                }
                _ => {}
            }
        });
    }
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Open Tecton Settings (Alt+,)", true, None::<&str>)?;
    let launcher = MenuItem::with_id(app, "launcher", "Quick Launcher (Alt+Space)", true, None::<&str>)?;
    let sidebar = MenuItem::with_id(app, "sidebar", "Control Center (Alt+C)", true, None::<&str>)?;
    let tile = MenuItem::with_id(app, "tile", "Tile Windows (Alt+Shift+T)", true, None::<&str>)?;
    let restore = MenuItem::with_id(app, "restore", "Restore All Windows", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Tecton", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&settings, &launcher, &sidebar, &tile, &restore, &sep, &quit])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Tecton — Native Windows Shell")
        .on_menu_event(|app_handle, event| match event.id().as_ref() {
            "settings" => show_window(app_handle, "settings"),
            "launcher" => toggle_window_visibility(app_handle, "launcher", true),
            "sidebar" => toggle_window_visibility(app_handle, "sidebar", true),
            "tile" => {
                let state = app_handle.state::<AppState>();
                let cfg = state.config.lock().unwrap().clone();
                tiling::tile_active_workspace(&cfg.tiling, &cfg.bar);
            }
            "restore" => {
                tiling::restore_all_windows();
            }
            "quit" => {
                cleanup_windows();
                app_handle.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let log_path = config::config_dir().join("tecton.log");
    let log_clone = log_path.clone();
    std::panic::set_hook(Box::new(move |info| {
        cleanup_windows();
        let msg = format!("[PANIC] {}\n", info);
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_clone)
            .and_then(|mut f| std::io::Write::write_all(&mut f, msg.as_bytes()));
    }));
    let _ = std::fs::write(&log_path, "[BOOT] Starting Tecton...\n");

    // Prevent multiple Tecton instances from fighting over global hotkeys and AppBar.
    if !win32_shell::acquire_single_instance_mutex() {
        let _ = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_path)
            .and_then(|mut f| {
                std::io::Write::write_all(&mut f, b"[BOOT] Already running; exiting duplicate.\n")
            });
        return;
    }

    let initial_config = load_config();
    // Ensure curated wallpapers exist on first boot
    let _ = win32_shell::ensure_curated_wallpapers();
    let _ = std::fs::OpenOptions::new().append(true).open(&log_path).and_then(|mut f| std::io::Write::write_all(&mut f, b"[BOOT] Config + wallpapers ready\n"));

    let app_result = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            config: Mutex::new(initial_config.clone()),
        })
        .setup(move |app| {
            let lp = config::config_dir().join("tecton.log");
            let log = |s: &str| {
                let _ = std::fs::OpenOptions::new().create(true).append(true).open(&lp)
                    .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{}\n", s).as_bytes()));
            };
            log("[SETUP] entered setup()");
            let handle = app.handle().clone();
            apply_surface_geometry(&handle, &initial_config);
            log("[SETUP] geometry applied");
            if let Err(e) = setup_tray(&handle) {
                log(&format!("[SETUP] tray error: {}", e));
            } else {
                log("[SETUP] tray OK");
            }
            register_hotkeys(&handle);
            log("[SETUP] hotkeys registered");

            // Hide settings/launcher/sidebar instead of destroying them on close
            for label in ["settings", "launcher", "sidebar"] {
                if let Some(win) = app.get_webview_window(label) {
                    let w_clone = win.clone();
                    win.on_window_event(move |event| {
                        if let WindowEvent::CloseRequested { api, .. } = event {
                            api.prevent_close();
                            let _ = w_clone.hide();
                        }
                    });
                }
            }

            // Background telemetry + active window + external config file watcher
            let bg_handle = handle.clone();
            std::thread::spawn(move || {
                let cfg_file = config::config_path();
                let mut last_mtime = std::fs::metadata(&cfg_file)
                    .and_then(|m| m.modified())
                    .ok();
                let mut tick: u64 = 0;

                loop {
                    std::thread::sleep(Duration::from_millis(1500));
                    tick += 1;

                    // Emit live workspace & active window snapshot
                    let cfg = {
                        let state = bg_handle.state::<AppState>();
                        let guard = state.config.lock().unwrap();
                        guard.clone()
                    };

                    let ws_snap = tiling::refresh_and_snapshot(&cfg.tiling);
                    let _ = bg_handle.emit("tecton://workspaces-changed", &ws_snap);

                    // Emit system stats every ~2.4s
                    if tick % 2 == 0 {
                        let stats = system::collect_stats();
                        let _ = bg_handle.emit("tecton://system-stats", &stats);
                    }

                    // Watch external CLI edits to config.json
                    let cur_mtime = std::fs::metadata(&cfg_file)
                        .and_then(|m| m.modified())
                        .ok();
                    if cur_mtime != last_mtime && cur_mtime.is_some() {
                        last_mtime = cur_mtime;
                        let disk_cfg = config::load_config();
                        let changed = {
                            let state = bg_handle.state::<AppState>();
                            let mut guard = state.config.lock().unwrap();
                            if *guard != disk_cfg {
                                *guard = disk_cfg.clone();
                                true
                            } else {
                                false
                            }
                        };
                        if changed {
                            apply_surface_geometry(&bg_handle, &disk_cfg);
                            let pal = commands::resolve_palette(&disk_cfg);
                            let _ = bg_handle.emit("tecton://config-changed", &disk_cfg);
                            let _ = bg_handle.emit("tecton://palette-changed", &pal);
                        }
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            reset_config,
            get_palette,
            get_system_stats,
            get_audio,
            set_volume,
            toggle_mute,
            media_control,
            run_power_action,
            toggle_surface,
            open_surface,
            hide_surface,
            get_launcher_items,
            launch_app,
            get_wallpapers,
            get_active_wallpaper,
            apply_wallpaper,
            get_tiling_state,
            tile_now,
            switch_ws,
            move_to_ws,
            focus_managed_window,
            toggle_float,
            swap_master_window,
            close_focused_window,
            restore_windows,
            run_doctor_checks,
            backup_windows_state,
            reload_from_disk,
            quit_tecton,
        ])
        .build(tauri::generate_context!());

    let app = match app_result {
        Ok(a) => {
            let _ = std::fs::OpenOptions::new().append(true).open(&log_path).and_then(|mut f| std::io::Write::write_all(&mut f, b"[BOOT] Tauri build OK, entering run loop\n"));
            a
        }
        Err(e) => {
            let msg = format!("[BUILD_ERROR] {}\n", e);
            let _ = std::fs::OpenOptions::new().append(true).open(&log_path).and_then(|mut f| std::io::Write::write_all(&mut f, msg.as_bytes()));
            panic!("Failed to build Tecton: {}", e);
        }
    };

    app.run(|_app_handle, event| {
        match event {
            tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. } => {
                cleanup_windows();
            }
            _ => {}
        }
    });
}
