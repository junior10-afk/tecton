use crate::config::wallpapers_dir;
use base64::Engine;
use image::{ImageBuffer, Rgb};
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
    VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetSystemMetrics, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, GWL_EXSTYLE, HWND_BOTTOM, SM_CXSCREEN, SM_CYSCREEN, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SW_HIDE, SW_SHOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT,
};

static APPBAR_REGISTERED: AtomicBool = AtomicBool::new(false);
static APPBAR_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_HIDDEN_BY_US: AtomicBool = AtomicBool::new(false);
static INSTANCE_MUTEX: AtomicIsize = AtomicIsize::new(0);

/// Acquire a Windows named mutex so only one instance of Tecton runs at a time.
/// Returns `true` if this is the first instance, `false` if another is already running.
pub fn acquire_single_instance_mutex() -> bool {
    let name = to_wide("Local\\TectonShellMutex");
    unsafe {
        let Ok(handle): Result<HANDLE, _> = CreateMutexW(None, false, PCWSTR(name.as_ptr()))
        else {
            return true;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = windows::Win32::Foundation::CloseHandle(handle);
            return false;
        }
        INSTANCE_MUTEX.store(handle.0 as isize, Ordering::SeqCst);
        true
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn screen_dimensions() -> (i32, i32) {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let h = GetSystemMetrics(SM_CYSCREEN).max(720);
        (w, h)
    }
}

/// Register or update a Win32 Top AppBar so maximized windows respect the Tecton bar.
pub fn set_appbar(hwnd_raw: isize, height: i32, enable: bool) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if !enable {
            unregister_appbar();
            return;
        }

        // Use the actual monitor hosting the AppBar window (DPI & multi-monitor safe).
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (mon_left, mon_top, mon_right) = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            (mi.rcMonitor.left, mi.rcMonitor.top, mi.rcMonitor.right)
        } else {
            let (sw, _) = screen_dimensions();
            (0, 0, sw)
        };

        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uEdge: ABE_TOP,
            rc: RECT {
                left: mon_left,
                top: mon_top,
                right: mon_right,
                bottom: mon_top + height,
            },
            ..Default::default()
        };

        if !APPBAR_REGISTERED.load(Ordering::SeqCst)
            || APPBAR_HWND.load(Ordering::SeqCst) != hwnd_raw
        {
            if APPBAR_REGISTERED.load(Ordering::SeqCst) {
                unregister_appbar();
            }
            let _ = SHAppBarMessage(ABM_NEW, &mut abd);
            APPBAR_REGISTERED.store(true, Ordering::SeqCst);
            APPBAR_HWND.store(hwnd_raw, Ordering::SeqCst);
        }

        let _ = SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.left = mon_left;
        abd.rc.right = mon_right;
        abd.rc.top = mon_top;
        abd.rc.bottom = mon_top + height;
        let _ = SHAppBarMessage(ABM_SETPOS, &mut abd);
    }
}

pub fn unregister_appbar() {
    if !APPBAR_REGISTERED.swap(false, Ordering::SeqCst) {
        return;
    }
    let raw = APPBAR_HWND.swap(0, Ordering::SeqCst);
    if raw == 0 {
        return;
    }
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: HWND(raw as *mut _),
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
}

/// Hide or restore the native Windows taskbar cleanly.
pub fn set_windows_taskbar_hidden(hide: bool) {
    unsafe {
        let cls = to_wide("Shell_TrayWnd");
        if let Ok(hwnd) = FindWindowW(PCWSTR(cls.as_ptr()), PCWSTR::null()) {
            let _ = ShowWindow(hwnd, if hide { SW_HIDE } else { SW_SHOW });
            TASKBAR_HIDDEN_BY_US.store(hide, Ordering::SeqCst);
        }
        // Secondary monitors' taskbars
        let cls2 = to_wide("Shell_SecondaryTrayWnd");
        if let Ok(hwnd2) = FindWindowW(PCWSTR(cls2.as_ptr()), PCWSTR::null()) {
            let _ = ShowWindow(hwnd2, if hide { SW_HIDE } else { SW_SHOW });
        }
    }
}

pub fn restore_taskbar_if_hidden() {
    if TASKBAR_HIDDEN_BY_US.swap(false, Ordering::SeqCst) {
        set_windows_taskbar_hidden(false);
    }
}

/// Configure the desktop clock window as bottom-level + optional click-through.
pub fn configure_desktop_clock_window(hwnd_raw: isize, click_through: bool) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let mut next = ex | (WS_EX_TOOLWINDOW.0 as isize);
        if click_through {
            next |= WS_EX_TRANSPARENT.0 as isize;
        } else {
            next &= !(WS_EX_TRANSPARENT.0 as isize);
        }
        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        let _ = SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Read the active Windows desktop wallpaper file path.
pub fn get_current_wallpaper_path() -> String {
    unsafe {
        let mut buf = [0u16; 520];
        let res = SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        if res.is_ok() {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            return String::from_utf16_lossy(&buf[..end]);
        }
    }
    String::new()
}

/// Set the Windows desktop wallpaper immediately.
pub fn set_windows_wallpaper(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return Err(format!("Fichier introuvable: {}", path));
    }
    let wide = to_wide(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| format!("SPI_SETDESKWALLPAPER failed: {}", e))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperEntry {
    pub name: String,
    pub path: String,
    pub builtin: bool,
    pub preview_data_url: String,
}

/// Generate 4 curated wallpapers on first run so the shell looks cohesive out of the box.
pub fn ensure_curated_wallpapers() -> Vec<PathBuf> {
    let dir = wallpapers_dir();
    let specs: &[(&str, [u8; 3], [u8; 3], [u8; 3], f32, f32)] = &[
        // Name, top sky, bottom horizon, sun/orb color, sun X, sun Y
        ("blue-hour.png", [14, 24, 48], [32, 62, 102], [228, 168, 106], 0.72, 0.34),
        ("red-august.png", [24, 14, 14], [64, 20, 18], [218, 68, 46], 0.52, 0.42),
        ("teal-dusk.png", [10, 26, 30], [22, 66, 72], [226, 74, 72], 0.66, 0.36),
        ("aether-sand.png", [44, 34, 26], [108, 86, 66], [234, 198, 152], 0.28, 0.32),
    ];

    let mut paths = Vec::new();
    for &(filename, c_top, c_bot, orb, ox, oy) in specs {
        let out = dir.join(filename);
        if !out.exists() {
            let _ = render_procedural_wallpaper(&out, c_top, c_bot, orb, ox, oy);
        }
        paths.push(out);
    }
    paths
}

fn render_procedural_wallpaper(
    out: &Path,
    top: [u8; 3],
    bot: [u8; 3],
    orb: [u8; 3],
    ox: f32,
    oy: f32,
) -> Result<(), String> {
    let (w, h) = (1280u32, 720u32);
    let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(w, h);

    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;

            // Smooth atmospheric vertical gradient
            let mut r = top[0] as f32 * (1.0 - ny) + bot[0] as f32 * ny;
            let mut g = top[1] as f32 * (1.0 - ny) + bot[1] as f32 * ny;
            let mut b = top[2] as f32 * (1.0 - ny) + bot[2] as f32 * ny;

            // Subtle architectural sun disc + atmospheric halo
            let dx = (nx - ox) * (w as f32 / h as f32);
            let dy = ny - oy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 0.145 {
                let edge = ((0.145 - dist) / 0.008).clamp(0.0, 1.0);
                r = r * (1.0 - edge) + orb[0] as f32 * edge;
                g = g * (1.0 - edge) + orb[1] as f32 * edge;
                b = b * (1.0 - edge) + orb[2] as f32 * edge;
            } else {
                let glow = (1.0 - (dist / 0.62)).clamp(0.0, 1.0).powf(2.4) * 0.42;
                r += orb[0] as f32 * glow;
                g += orb[1] as f32 * glow;
                b += orb[2] as f32 * glow;
            }

            // Layered mountain / architectural horizon ridges
            let ridge1 = 0.68 + 0.055 * (nx * 4.5 + 0.8).sin() + 0.025 * (nx * 11.0).cos();
            let ridge2 = 0.77 + 0.042 * (nx * 6.2 + 2.3).sin() + 0.018 * (nx * 14.0).sin();
            let ridge3 = 0.86 + 0.028 * (nx * 3.8 + 4.1).cos();

            if ny > ridge3 {
                r *= 0.24;
                g *= 0.24;
                b *= 0.26;
            } else if ny > ridge2 {
                r *= 0.42;
                g *= 0.42;
                b *= 0.45;
            } else if ny > ridge1 {
                r *= 0.64;
                g *= 0.64;
                b *= 0.68;
            }

            // Fine film grain (deterministic hash)
            let hash = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) & 255) as f32;
            let grain = (hash / 255.0 - 0.5) * 6.5;

            img.put_pixel(
                x,
                y,
                Rgb([
                    (r + grain).clamp(0.0, 255.0) as u8,
                    (g + grain).clamp(0.0, 255.0) as u8,
                    (b + grain).clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }

    img.save(out).map_err(|e| e.to_string())
}

pub fn list_wallpapers(custom_folder: &str) -> Vec<WallpaperEntry> {
    let mut entries = Vec::new();
    let builtins = ensure_curated_wallpapers();
    for p in builtins {
        if let Some(entry) = make_wallpaper_entry(&p, true) {
            entries.push(entry);
        }
    }

    // Also include current Windows wallpaper if not already listed
    let current = get_current_wallpaper_path();
    if !current.is_empty() {
        let cp = PathBuf::from(&current);
        if cp.exists() && !entries.iter().any(|e| e.path.eq_ignore_ascii_case(&current)) {
            if let Some(entry) = make_wallpaper_entry(&cp, false) {
                entries.insert(0, entry);
            }
        }
    }

    // Optional user folder
    if !custom_folder.is_empty() {
        if let Ok(rd) = std::fs::read_dir(custom_folder) {
            for item in rd.flatten().take(24) {
                let p = item.path();
                if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                    let ext = ext.to_lowercase();
                    if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp") {
                        let s = p.to_string_lossy().to_string();
                        if !entries.iter().any(|e| e.path.eq_ignore_ascii_case(&s)) {
                            if let Some(entry) = make_wallpaper_entry(&p, false) {
                                entries.push(entry);
                            }
                        }
                    }
                }
            }
        }
    }

    entries
}

fn make_wallpaper_entry(path: &Path, builtin: bool) -> Option<WallpaperEntry> {
    let img = image::open(path).ok()?;
    let thumb = img.thumbnail(320, 180);
    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    thumb.write_to(&mut cursor, image::ImageFormat::Jpeg).ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Wallpaper")
        .replace('-', " ");

    Some(WallpaperEntry {
        name,
        path: path.to_string_lossy().to_string(),
        builtin,
        preview_data_url: format!("data:image/jpeg;base64,{}", b64),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioState {
    pub volume: u32,
    pub muted: bool,
}

fn with_audio_endpoint<T, F: FnOnce(&IAudioEndpointVolume) -> windows::core::Result<T>>(
    f: F,
) -> Option<T> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        f(&endpoint).ok()
    }
}

pub fn get_audio_state() -> AudioState {
    with_audio_endpoint(|ep| unsafe {
        let vol = (ep.GetMasterVolumeLevelScalar()? * 100.0).round() as u32;
        let muted = ep.GetMute()?.as_bool();
        Ok(AudioState {
            volume: vol.min(100),
            muted,
        })
    })
    .unwrap_or(AudioState {
        volume: 50,
        muted: false,
    })
}

pub fn set_audio_volume(volume: u32) -> AudioState {
    let scalar = (volume.min(100) as f32) / 100.0;
    let _ = with_audio_endpoint(|ep| unsafe {
        ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())
    });
    get_audio_state()
}

pub fn toggle_audio_mute() -> AudioState {
    let current = get_audio_state();
    let _ = with_audio_endpoint(|ep| unsafe { ep.SetMute(!current.muted, std::ptr::null()) });
    get_audio_state()
}

pub fn send_media_key(action: &str) {
    let vk: VIRTUAL_KEY = match action {
        "play-pause" => VK_MEDIA_PLAY_PAUSE,
        "next" => VK_MEDIA_NEXT_TRACK,
        "prev" => VK_MEDIA_PREV_TRACK,
        _ => return,
    };
    unsafe {
        let inputs = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        ..Default::default()
                    },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        dwFlags: KEYEVENTF_KEYUP,
                        ..Default::default()
                    },
                },
            },
        ];
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

pub fn power_action(action: &str) -> Result<(), String> {
    match action {
        "lock" => unsafe {
            LockWorkStation().map_err(|e| e.to_string())
        },
        "sleep" => unsafe {
            let _ = SetSuspendState(false, false, false);
            Ok(())
        },
        "restart" => {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            std::process::Command::new("shutdown")
                .args(["/r", "/t", "0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        "shutdown" => {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            std::process::Command::new("shutdown")
                .args(["/s", "/t", "0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        _ => Err(format!("Unknown power action: {}", action)),
    }
}

pub fn set_autostart(enable: bool) -> Result<(), String> {
    let run_key = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let value_name = to_wide("Tecton");
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(run_key.as_ptr()),
            0,
            KEY_WRITE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| e.to_string())?;

        let result = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .to_string();
            let quoted = format!("\"{}\"", exe);
            let data = to_wide(&quoted);
            let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
            RegSetValueExW(hkey, PCWSTR(value_name.as_ptr()), 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| e.to_string())
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
            Ok(())
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

pub fn is_autostart_enabled() -> bool {
    let run_key = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let value_name = to_wide("Tecton");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(run_key.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let mut size = 0u32;
        let exists = RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}
