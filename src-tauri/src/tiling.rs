use crate::config::{BarConfig, TilingConfig};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::sync::Mutex;

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::System::ProcessStatus::GetModuleBaseNameW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow,
    IsWindowVisible, PostMessageW, SetForegroundWindow, SetWindowPos, ShowWindow,
    SystemParametersInfoW, GWL_EXSTYLE, GWL_STYLE, HWND_TOP, SPI_GETWORKAREA,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOZORDER, SW_RESTORE, SW_SHOW, SW_SHOWMINNOACTIVE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_CLOSE, WS_CHILD, WS_DISABLED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_VISIBLE,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedWindow {
    pub hwnd: isize,
    pub title: String,
    pub process: String,
    pub workspace: usize,
    pub floating: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSummary {
    pub id: usize,
    pub active: bool,
    pub window_count: usize,
    pub windows: Vec<ManagedWindow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TilingStateSnapshot {
    pub active_workspace: usize,
    pub layout: String,
    pub enabled: bool,
    pub glazewm_installed: bool,
    pub workspaces: Vec<WorkspaceSummary>,
    pub active_window_title: String,
    pub active_window_process: String,
}

pub struct TilingManager {
    pub active_workspace: usize,
    /// Maps HWND -> workspace index (1..=5)
    pub window_ws: HashMap<isize, usize>,
    /// Floating HWNDs skipped during tiling
    pub floating: HashSet<isize>,
    /// Windows we hid when switching away from their workspace (so we ALWAYS restore on exit)
    pub hidden_by_ws: HashSet<isize>,
    /// Ordering preference per workspace (master first)
    pub order: HashMap<usize, Vec<isize>>,
}

impl Default for TilingManager {
    fn default() -> Self {
        Self {
            active_workspace: 1,
            window_ws: HashMap::new(),
            floating: HashSet::new(),
            hidden_by_ws: HashSet::new(),
            order: HashMap::new(),
        }
    }
}

pub static TILING: once_cell::sync::Lazy<Mutex<TilingManager>> =
    once_cell::sync::Lazy::new(|| Mutex::new(TilingManager::default()));

/// Pure-Rust PATH check for GlazeWM, cached once at first call.
/// Never spawns `where.exe` or any console process!
pub fn is_glazewm_installed() -> bool {
    static CACHED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let Some(paths) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&paths).any(|dir| dir.join("glazewm.exe").is_file())
    })
}

fn get_window_class(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut buf);
        if len <= 0 {
            return String::new();
        }
        OsString::from_wide(&buf[..len as usize])
            .to_string_lossy()
            .to_string()
    }
}

fn is_protected_from_close(process: &str) -> bool {
    const PROTECTED: &[&str] = &[
        "tecton.exe",
        "explorer.exe",
        "windowsterminal.exe",
        "powershell.exe",
        "pwsh.exe",
        "cmd.exe",
        "conhost.exe",
        "dwm.exe",
        "lockapp.exe",
        "winlogon.exe",
    ];
    let lower = process.to_ascii_lowercase();
    PROTECTED.iter().any(|&p| p == lower)
}

fn get_process_name(hwnd: HWND) -> String {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 260];
        let len = GetModuleBaseNameW(handle, None, &mut buf);
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if len == 0 {
            return String::new();
        }
        OsString::from_wide(&buf[..len as usize])
            .to_string_lossy()
            .to_string()
    }
}

fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buf);
        OsString::from_wide(&buf[..copied as usize])
            .to_string_lossy()
            .trim()
            .to_string()
    }
}

fn is_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked: u32 = 0;
        let res = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        res.is_ok() && cloaked != 0
    }
}

fn is_eligible_window(hwnd: HWND, excluded: &[String]) -> Option<(String, String)> {
    unsafe {
        if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return None;
        }
        if IsIconic(hwnd).as_bool() || is_cloaked(hwnd) {
            return None;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;

        if (style & WS_VISIBLE.0) == 0
            || (style & WS_CHILD.0) != 0
            || (style & WS_DISABLED.0) != 0
        {
            return None;
        }
        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 || (ex_style & WS_EX_NOACTIVATE.0) != 0 {
            return None;
        }

        let class_name = get_window_class(hwnd);
        if matches!(
            class_name.as_str(),
            "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Progman"
                | "WorkerW"
                | "DV2ControlHost"
                | "MsgrIMEWindowClass"
                | "SysShadow"
                | "Windows.UI.Core.CoreWindow"
        ) {
            return None;
        }

        let title = get_window_title(hwnd);
        if title.is_empty()
            || title == "Program Manager"
            || title == "Windows Input Experience"
            || title.starts_with("Tecton ")
        {
            return None;
        }

        let process = get_process_name(hwnd);
        if process.is_empty()
            || process.eq_ignore_ascii_case("tecton.exe")
            || process.eq_ignore_ascii_case("TextInputHost.exe")
            || process.eq_ignore_ascii_case("ShellExperienceHost.exe")
            || process.eq_ignore_ascii_case("SearchHost.exe")
            || process.eq_ignore_ascii_case("StartMenuExperienceHost.exe")
            || process.eq_ignore_ascii_case("LockApp.exe")
            || process.eq_ignore_ascii_case("dwm.exe")
            || process.eq_ignore_ascii_case("conhost.exe")
            || process.eq_ignore_ascii_case("CredentialUIBroker.exe")
            || process.eq_ignore_ascii_case("WinLogon.exe")
        {
            return None;
        }

        if excluded
            .iter()
            .any(|e| e.eq_ignore_ascii_case(&process))
        {
            return None;
        }

        Some((title, process))
    }
}

struct EnumCtx<'a> {
    excluded: &'a [String],
    out: Vec<(isize, String, String)>,
}

unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumCtx);
    if let Some((title, proc_name)) = is_eligible_window(hwnd, ctx.excluded) {
        ctx.out.push((hwnd.0 as isize, title, proc_name));
    }
    BOOL(1)
}

fn enumerate_visible_windows(excluded: &[String]) -> Vec<(isize, String, String)> {
    let mut ctx = EnumCtx {
        excluded,
        out: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.out
}

pub fn get_foreground_info() -> (isize, String, String) {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return (0, "Desktop".into(), String::new());
        }
        let title = get_window_title(hwnd);
        let proc_name = get_process_name(hwnd);
        (
            hwnd.0 as isize,
            if title.is_empty() {
                "Desktop".into()
            } else {
                title
            },
            proc_name,
        )
    }
}

fn get_work_area(bar: &BarConfig) -> RECT {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rc as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    // Ensure top respects Tecton bar even if AppBar reservation is disabled
    if bar.enabled {
        let min_top = bar.height + if bar.floating { 10 } else { 0 };
        if rc.top < min_top {
            rc.top = min_top;
        }
    }
    rc
}

fn set_window_rect_compensated(hwnd_raw: isize, target: RECT) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        // Restore if maximized so SetWindowPos takes full effect cleanly
        let _ = ShowWindow(hwnd, SW_RESTORE);

        // Compute invisible DWM drop-shadow border offset
        let mut win_rect = RECT::default();
        let mut frame_rect = RECT::default();
        let mut pad_l = 0;
        let mut pad_t = 0;
        let mut pad_r = 0;
        let mut pad_b = 0;

        if GetWindowRect(hwnd, &mut win_rect).is_ok()
            && DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut frame_rect as *mut _ as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )
            .is_ok()
        {
            pad_l = frame_rect.left - win_rect.left;
            pad_t = frame_rect.top - win_rect.top;
            pad_r = win_rect.right - frame_rect.right;
            pad_b = win_rect.bottom - frame_rect.bottom;
        }

        let x = target.left - pad_l;
        let y = target.top - pad_t;
        let w = (target.right - target.left) + pad_l + pad_r;
        let h = (target.bottom - target.top) + pad_t + pad_b;

        if w > 80 && h > 80 {
            let _ = SetWindowPos(
                hwnd,
                HWND_TOP,
                x,
                y,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            );
        }
    }
}

fn compute_rects(
    count: usize,
    area: RECT,
    layout: &str,
    outer_gap: i32,
    inner_gap: i32,
    master_ratio: f32,
) -> Vec<RECT> {
    if count == 0 {
        return Vec::new();
    }
    let left = area.left + outer_gap;
    let top = area.top + outer_gap;
    let right = area.right - outer_gap;
    let bottom = area.bottom - outer_gap;
    let total_w = (right - left).max(200);
    let total_h = (bottom - top).max(200);

    if count == 1 {
        return vec![RECT {
            left,
            top,
            right,
            bottom,
        }];
    }

    match layout {
        "columns" => {
            let gaps = inner_gap * (count as i32 - 1);
            let col_w = (total_w - gaps) / count as i32;
            (0..count)
                .map(|i| {
                    let l = left + i as i32 * (col_w + inner_gap);
                    let r = if i + 1 == count { right } else { l + col_w };
                    RECT {
                        left: l,
                        top,
                        right: r,
                        bottom,
                    }
                })
                .collect()
        }
        "bsp" => {
            let mut rects = Vec::with_capacity(count);
            let mut cur = RECT {
                left,
                top,
                right,
                bottom,
            };
            for i in 0..count {
                if i + 1 == count {
                    rects.push(cur);
                    break;
                }
                let w = cur.right - cur.left;
                let h = cur.bottom - cur.top;
                if w >= h {
                    let split = ((w - inner_gap) as f32 * master_ratio.clamp(0.35, 0.72)) as i32;
                    rects.push(RECT {
                        left: cur.left,
                        top: cur.top,
                        right: cur.left + split,
                        bottom: cur.bottom,
                    });
                    cur.left = cur.left + split + inner_gap;
                } else {
                    let split = ((h - inner_gap) as f32 * 0.5) as i32;
                    rects.push(RECT {
                        left: cur.left,
                        top: cur.top,
                        right: cur.right,
                        bottom: cur.top + split,
                    });
                    cur.top = cur.top + split + inner_gap;
                }
            }
            rects
        }
        _ => {
            // "master-stack"
            let ratio = master_ratio.clamp(0.35, 0.78);
            let master_w = ((total_w - inner_gap) as f32 * ratio) as i32;
            let stack_x = left + master_w + inner_gap;
            let stack_n = (count - 1) as i32;
            let stack_h = (total_h - inner_gap * (stack_n - 1)) / stack_n;

            let mut rects = Vec::with_capacity(count);
            rects.push(RECT {
                left,
                top,
                right: left + master_w,
                bottom,
            });
            for i in 0..(count - 1) {
                let t = top + i as i32 * (stack_h + inner_gap);
                let b = if i + 1 == count - 1 {
                    bottom
                } else {
                    t + stack_h
                };
                rects.push(RECT {
                    left: stack_x,
                    top: t,
                    right,
                    bottom: b,
                });
            }
            rects
        }
    }
}

pub fn refresh_and_snapshot(tiling_cfg: &TilingConfig) -> TilingStateSnapshot {
    let visible = enumerate_visible_windows(&tiling_cfg.excluded_processes);
    let (fg_hwnd, fg_title, fg_proc) = get_foreground_info();

    let mut mgr = TILING.lock().unwrap();
    let active_ws = mgr.active_workspace;

    // Clean dead handles
    mgr.window_ws
        .retain(|&h, _| unsafe { IsWindow(HWND(h as *mut _)).as_bool() });
    mgr.hidden_by_ws
        .retain(|&h| unsafe { IsWindow(HWND(h as *mut _)).as_bool() });
    mgr.floating
        .retain(|&h| unsafe { IsWindow(HWND(h as *mut _)).as_bool() });

    // Assign any newly discovered visible windows to the active workspace
    for (h, _, _) in &visible {
        mgr.window_ws.entry(*h).or_insert(active_ws);
        mgr.hidden_by_ws.remove(h);
    }

    // Build per-workspace window list
    let mut vis_map: HashMap<isize, (String, String)> = HashMap::new();
    for (h, t, p) in visible {
        vis_map.insert(h, (t, p));
    }

    let mut workspaces = Vec::new();
    for ws_id in 1..=5 {
        let mut wins = Vec::new();
        for (&h, &assigned_ws) in &mgr.window_ws {
            if assigned_ws == ws_id {
                let (title, process) = if let Some((t, p)) = vis_map.get(&h) {
                    (t.clone(), p.clone())
                } else {
                    (get_window_title(HWND(h as *mut _)), get_process_name(HWND(h as *mut _)))
                };
                if title.is_empty() {
                    continue;
                }
                wins.push(ManagedWindow {
                    hwnd: h,
                    title,
                    process,
                    workspace: ws_id,
                    floating: mgr.floating.contains(&h),
                    active: h == fg_hwnd,
                });
            }
        }
        wins.sort_by(|a, b| a.title.cmp(&b.title));
        workspaces.push(WorkspaceSummary {
            id: ws_id,
            active: ws_id == active_ws,
            window_count: wins.len(),
            windows: wins,
        });
    }

    TilingStateSnapshot {
        active_workspace: active_ws,
        layout: tiling_cfg.layout.clone(),
        enabled: tiling_cfg.enabled,
        glazewm_installed: is_glazewm_installed(),
        workspaces,
        active_window_title: fg_title,
        active_window_process: fg_proc,
    }
}

pub fn tile_active_workspace(tiling_cfg: &TilingConfig, bar_cfg: &BarConfig) -> usize {
    if !tiling_cfg.enabled {
        return 0;
    }
    let visible = enumerate_visible_windows(&tiling_cfg.excluded_processes);
    let mut mgr = TILING.lock().unwrap();
    let ws = mgr.active_workspace;

    let mut target_hwnds: Vec<isize> = Vec::new();
    for (h, _, _) in &visible {
        let assigned = *mgr.window_ws.entry(*h).or_insert(ws);
        if assigned == ws && !mgr.floating.contains(h) {
            target_hwnds.push(*h);
        }
    }

    // Preserve previous order if any
    if let Some(prev) = mgr.order.get(&ws) {
        let mut ordered = Vec::new();
        for &h in prev {
            if target_hwnds.contains(&h) {
                ordered.push(h);
            }
        }
        for h in target_hwnds {
            if !ordered.contains(&h) {
                ordered.push(h);
            }
        }
        target_hwnds = ordered;
    }
    mgr.order.insert(ws, target_hwnds.clone());
    drop(mgr);

    let area = get_work_area(bar_cfg);
    let rects = compute_rects(
        target_hwnds.len(),
        area,
        &tiling_cfg.layout,
        tiling_cfg.outer_gap,
        tiling_cfg.inner_gap,
        tiling_cfg.master_ratio,
    );

    for (h, rect) in target_hwnds.iter().zip(rects.iter()) {
        set_window_rect_compensated(*h, *rect);
    }
    target_hwnds.len()
}

pub fn switch_workspace(
    target_ws: usize,
    tiling_cfg: &TilingConfig,
    bar_cfg: &BarConfig,
) -> TilingStateSnapshot {
    let target_ws = target_ws.clamp(1, 5);
    let visible = enumerate_visible_windows(&tiling_cfg.excluded_processes);

    {
        let mut mgr = TILING.lock().unwrap();
        let old_ws = mgr.active_workspace;
        if old_ws == target_ws {
            drop(mgr);
            return refresh_and_snapshot(tiling_cfg);
        }

        // Record all currently visible windows under old_ws
        for (h, _, _) in &visible {
            mgr.window_ws.entry(*h).or_insert(old_ws);
        }

        let to_hide: Vec<isize> = mgr
            .window_ws
            .iter()
            .filter(|(_, &w)| w == old_ws)
            .map(|(&h, _)| h)
            .collect();

        let to_show: Vec<isize> = mgr
            .window_ws
            .iter()
            .filter(|(_, &w)| w == target_ws)
            .map(|(&h, _)| h)
            .collect();

        // On Windows, minimize cleanly instead of SW_HIDE so apps remain visible in
        // the taskbar and Alt+Tab — PowerShell / terminals never appear "closed" or lost.
        for h in to_hide {
            unsafe {
                if IsWindow(HWND(h as *mut _)).as_bool() {
                    let _ = ShowWindow(HWND(h as *mut _), SW_SHOWMINNOACTIVE);
                    mgr.hidden_by_ws.insert(h);
                }
            }
        }

        for h in &to_show {
            unsafe {
                if IsWindow(HWND(*h as *mut _)).as_bool() {
                    let _ = ShowWindow(HWND(*h as *mut _), SW_RESTORE);
                    mgr.hidden_by_ws.remove(h);
                }
            }
        }

        if let Some(&first) = to_show.first() {
            unsafe {
                let _ = SetForegroundWindow(HWND(first as *mut _));
            }
        }

        mgr.active_workspace = target_ws;
    }

    if tiling_cfg.enabled && tiling_cfg.auto_tile {
        tile_active_workspace(tiling_cfg, bar_cfg);
    }
    refresh_and_snapshot(tiling_cfg)
}

pub fn move_active_to_workspace(
    target_ws: usize,
    tiling_cfg: &TilingConfig,
    bar_cfg: &BarConfig,
) -> TilingStateSnapshot {
    let target_ws = target_ws.clamp(1, 5);
    let (fg_hwnd, _, proc_name) = get_foreground_info();
    if fg_hwnd != 0 && !is_protected_from_close(&proc_name) {
        let mut mgr = TILING.lock().unwrap();
        let cur_ws = mgr.active_workspace;
        if target_ws != cur_ws {
            mgr.window_ws.insert(fg_hwnd, target_ws);
            unsafe {
                let _ = ShowWindow(HWND(fg_hwnd as *mut _), SW_SHOWMINNOACTIVE);
            }
            mgr.hidden_by_ws.insert(fg_hwnd);
        }
    }
    if tiling_cfg.enabled && tiling_cfg.auto_tile {
        tile_active_workspace(tiling_cfg, bar_cfg);
    }
    refresh_and_snapshot(tiling_cfg)
}

pub fn toggle_float_active(tiling_cfg: &TilingConfig, bar_cfg: &BarConfig) {
    let (fg_hwnd, _, proc_name) = get_foreground_info();
    if fg_hwnd == 0 || proc_name.eq_ignore_ascii_case("tecton.exe") {
        return;
    }
    {
        let mut mgr = TILING.lock().unwrap();
        if !mgr.floating.remove(&fg_hwnd) {
            mgr.floating.insert(fg_hwnd);
        }
    }
    if tiling_cfg.enabled {
        tile_active_workspace(tiling_cfg, bar_cfg);
    }
}

pub fn swap_master(tiling_cfg: &TilingConfig, bar_cfg: &BarConfig) {
    let (fg_hwnd, _, _) = get_foreground_info();
    {
        let mut mgr = TILING.lock().unwrap();
        let ws = mgr.active_workspace;
        if let Some(list) = mgr.order.get_mut(&ws) {
            if list.len() >= 2 {
                if let Some(pos) = list.iter().position(|&h| h == fg_hwnd) {
                    if pos > 0 {
                        list.swap(0, pos);
                    } else {
                        list.swap(0, 1);
                    }
                } else {
                    list.rotate_left(1);
                }
            }
        }
    }
    tile_active_workspace(tiling_cfg, bar_cfg);
}

pub fn close_active_window() {
    let (fg_hwnd, _, proc_name) = get_foreground_info();
    if fg_hwnd == 0 || is_protected_from_close(&proc_name) {
        return;
    }
    unsafe {
        let _ = PostMessageW(HWND(fg_hwnd as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

pub fn focus_window(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if IsWindow(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// Safely restores every window minimized across virtual workspaces (called on exit or user button).
pub fn restore_all_windows() -> usize {
    let mut mgr = TILING.lock().unwrap();
    let hidden: Vec<isize> = mgr.hidden_by_ws.drain().collect();
    let mut count = 0;
    for h in hidden {
        unsafe {
            let hwnd = HWND(h as *mut _);
            if IsWindow(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                count += 1;
            }
        }
    }
    for (_, ws) in mgr.window_ws.iter_mut() {
        *ws = 1;
    }
    mgr.active_workspace = 1;
    count
}
