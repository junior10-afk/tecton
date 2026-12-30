use crate::config::{config_path, TectonConfig};
use crate::tiling::is_glazewm_installed;
use crate::win32_shell::{get_audio_state, get_current_wallpaper_path, is_autostart_enabled};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use sysinfo::{Disks, System};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

static SYS: once_cell::sync::Lazy<Mutex<System>> =
    once_cell::sync::Lazy::new(|| Mutex::new(System::new_all()));

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub ram_percent: f32,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
    pub disk_percent: f32,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub volume: u32,
    pub muted: bool,
    pub uptime_seconds: u64,
    pub hostname: String,
    pub os_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorCheck {
    pub id: String,
    pub label: String,
    pub status: String, // "ok" | "warn" | "fail"
    pub detail: String,
}

pub fn collect_stats() -> SystemStats {
    let mut sys = SYS.lock().unwrap();
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu_percent = sys.global_cpu_usage();
    let ram_total_gb = sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
    let ram_used_gb = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
    let ram_percent = if ram_total_gb > 0.0 {
        (ram_used_gb / ram_total_gb) * 100.0
    } else {
        0.0
    };

    let disks = Disks::new_with_refreshed_list();
    let mut disk_total = 0u64;
    let mut disk_avail = 0u64;
    for d in disks.list() {
        let mp = d.mount_point().to_string_lossy();
        if mp.starts_with("C:") || disk_total == 0 {
            disk_total = d.total_space();
            disk_avail = d.available_space();
            if mp.starts_with("C:") {
                break;
            }
        }
    }
    let disk_total_gb = disk_total as f32 / (1024.0 * 1024.0 * 1024.0);
    let disk_used_gb = (disk_total.saturating_sub(disk_avail)) as f32 / (1024.0 * 1024.0 * 1024.0);
    let disk_percent = if disk_total_gb > 0.0 {
        (disk_used_gb / disk_total_gb) * 100.0
    } else {
        0.0
    };

    let (battery_percent, battery_charging) = unsafe {
        let mut sps = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut sps).is_ok() && sps.BatteryLifePercent <= 100 {
            (Some(sps.BatteryLifePercent), sps.ACLineStatus == 1)
        } else {
            (None, true)
        }
    };

    let audio = get_audio_state();

    SystemStats {
        cpu_percent: (cpu_percent * 10.0).round() / 10.0,
        ram_used_gb: (ram_used_gb * 10.0).round() / 10.0,
        ram_total_gb: (ram_total_gb * 10.0).round() / 10.0,
        ram_percent: ram_percent.round(),
        disk_used_gb: (disk_used_gb * 10.0).round() / 10.0,
        disk_total_gb: (disk_total_gb * 10.0).round() / 10.0,
        disk_percent: disk_percent.round(),
        battery_percent,
        battery_charging,
        volume: audio.volume,
        muted: audio.muted,
        uptime_seconds: System::uptime(),
        hostname: System::host_name().unwrap_or_else(|| "WINDOWS".to_string()),
        os_version: System::long_os_version().unwrap_or_else(|| "Windows 11".to_string()),
    }
}

pub fn run_doctor(cfg: &TectonConfig) -> Vec<DoctorCheck> {
    let mut checks = Vec::new();

    let cp = config_path();
    checks.push(DoctorCheck {
        id: "config".into(),
        label: "Tecton Configuration".into(),
        status: if cp.exists() { "ok" } else { "warn" }.into(),
        detail: cp.to_string_lossy().to_string(),
    });

    let wp = get_current_wallpaper_path();
    checks.push(DoctorCheck {
        id: "wallpaper".into(),
        label: "Windows Wallpaper".into(),
        status: if !wp.is_empty() && std::path::Path::new(&wp).exists() {
            "ok"
        } else {
            "warn"
        }
        .into(),
        detail: if wp.is_empty() {
            "No file detected — use the Tecton gallery".into()
        } else {
            wp
        },
    });

    checks.push(DoctorCheck {
        id: "appbar".into(),
        label: "Win32 Top AppBar".into(),
        status: if cfg.bar.enabled && cfg.bar.reserve_space {
            "ok"
        } else {
            "warn"
        }
        .into(),
        detail: format!(
            "Height {}px · Reserve screen space: {}",
            cfg.bar.height,
            if cfg.bar.reserve_space { "ON" } else { "OFF" }
        ),
    });

    checks.push(DoctorCheck {
        id: "tiling".into(),
        label: "Win32 Tiling Engine".into(),
        status: if cfg.tiling.enabled { "ok" } else { "warn" }.into(),
        detail: format!(
            "Layout: {} · Gaps: {}px/{}px",
            cfg.tiling.layout, cfg.tiling.outer_gap, cfg.tiling.inner_gap
        ),
    });

    let gwm = is_glazewm_installed();
    checks.push(DoctorCheck {
        id: "glazewm".into(),
        label: "GlazeWM (optional)".into(),
        status: if gwm { "ok" } else { "warn" }.into(),
        detail: if gwm {
            "Detected on PATH".into()
        } else {
            "Not installed — built-in Win32 tiling engine active".into()
        },
    });

    checks.push(DoctorCheck {
        id: "autostart".into(),
        label: "Windows Autostart".into(),
        status: if is_autostart_enabled() { "ok" } else { "warn" }.into(),
        detail: if is_autostart_enabled() {
            "Enabled (HKCU\\...\\Run\\Tecton)".into()
        } else {
            "Disabled (toggle in System)".into()
        },
    });

    checks
}
