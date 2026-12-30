use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherItem {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub target: String,
    pub kind: String, // "app" | "system" | "tecton"
    pub keywords: String,
}

fn scan_shortcuts(dir: &Path, depth: u32, seen: &mut HashSet<String>, out: &mut Vec<LauncherItem>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_shortcuts(&path, depth + 1, seen, out);
        } else if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            if ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url") {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if name.is_empty()
                    || name.to_lowercase().contains("uninstall")
                    || name.to_lowercase().contains("readme")
                    || name.to_lowercase().contains("documentation")
                {
                    continue;
                }
                let key = name.to_lowercase();
                if seen.insert(key.clone()) {
                    let parent = path
                        .parent()
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("Application")
                        .to_string();
                    out.push(LauncherItem {
                        id: format!("app:{}", key),
                        name,
                        subtitle: parent,
                        target: path.to_string_lossy().to_string(),
                        kind: "app".to_string(),
                        keywords: format!("{} {}", key, path.to_string_lossy().to_lowercase()),
                    });
                }
            }
        }
    }
}

pub fn discover_launcher_items() -> Vec<LauncherItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    // Curated essential Windows apps
    let builtins = [
        ("Terminal", "Windows Terminal / PowerShell", "wt.exe", "terminal shell cmd console"),
        ("File Explorer", "Windows Explorer", "explorer.exe", "files explorer folders"),
        ("Task Manager", "System Process Monitor", "taskmgr.exe", "task manager cpu ram"),
        ("Notepad", "Plain Text Editor", "notepad.exe", "notes text editor"),
        ("Calculator", "Windows Calculator", "calc.exe", "calc math"),
        ("Windows Settings", "System Preferences", "ms-settings:", "windows settings config"),
        ("Snipping Tool", "Screen Capture", "ms-screenclip:", "screenshot capture snip"),
    ];
    for (name, sub, target, kw) in builtins {
        seen.insert(name.to_lowercase());
        items.push(LauncherItem {
            id: format!("builtin:{}", target),
            name: name.to_string(),
            subtitle: sub.to_string(),
            target: target.to_string(),
            kind: "app".to_string(),
            keywords: format!("{} {}", name.to_lowercase(), kw),
        });
    }

    // Scan Windows Start Menu folders
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(pd).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(ad).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    for root in roots {
        if root.exists() {
            scan_shortcuts(&root, 0, &mut seen, &mut items);
        }
    }

    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

pub fn launch_target(target: &str) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("Empty target".to_string());
    }

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let op: Vec<u16> = OsStr::new("open")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let file: Vec<u16> = OsStr::new(trimmed)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        // Native Win32 ShellExecuteW: zero cmd.exe spawn, zero flashing console window.
        let res = unsafe {
            ShellExecuteW(
                HWND(std::ptr::null_mut()),
                PCWSTR(op.as_ptr()),
                PCWSTR(file.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };

        if (res.0 as isize) <= 32 {
            return Err(format!(
                "Failed to launch {} (ShellExecute code {})",
                trimmed, res.0 as isize
            ));
        }
        return Ok(());
    }

    #[cfg(not(windows))]
    {
        Err("Not supported outside Windows".to_string())
    }
}
