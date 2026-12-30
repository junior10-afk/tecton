# Tecton

**A native architectural desktop shell for Windows**, built with **Rust, Tauri v2, Win32 APIs, and React/TypeScript**.

Tecton unifies a top AppBar, quick launcher, control center, desktop clock widget, dynamic wallpaper theming, and a safe Win32 tiling engine into a single lightweight application designed specifically for how Windows works.

## Features

- **Win32 Top AppBar** — Workspaces 1–5, active window indicator, 12h/24h clock, media transport controls, CPU/RAM telemetry, volume & battery status, multi-monitor/DPI-aware space reservation (`SHAppBarMessage`), and reversible Windows taskbar hiding.
- **Quick Launcher (`Alt + Space`)** — Indexes Start Menu shortcuts, includes an inline calculator (`24 * 17`), Tecton commands (`> style material`, `> theme light`, `> tile`), and power actions. Launched natively via `ShellExecuteW` with zero console window flashes.
- **Control Center (`Alt + C`)** — Quick toggles, native Windows master volume (`IAudioEndpointVolume`), media controls, live CPU/RAM/Disk metrics, and a monthly calendar.
- **Desktop Clock Widget** — Transparent typographic clock (*Editorial*, *Minimal*, *Monolith*) pinned behind windows (`HWND_BOTTOM`) with optional click-through mode.
- **Unified Settings Hub (`Alt + ,`)** — Live-updating configuration panel with instant **Undo**, health diagnostics (**Doctor**), backup export, and clean quit.
- **4 Design Languages & Dynamic Palettes** — Switch live between **Lithic**, **Material**, **Adwaita**, and **Fluent** in Dark or Light mode with optional High Contrast. Extract colors directly from your Windows wallpaper or use Tecton's signature palette.
- **Safe Win32 Tiling Engine** — *Master-Stack*, *BSP Split*, and *Columns* layouts with configurable gaps, DWM border compensation, async window positioning (`SWP_ASYNCWINDOWPOS`), and 5 virtual workspaces. Windows are minimized with `SW_SHOWMINNOACTIVE` instead of hidden, so apps (including terminals and PowerShell) always remain visible and recoverable in the taskbar and Alt+Tab.
- **Windows Reliability** — Single-instance Win32 mutex, pure-Rust cached PATH detection (no `where.exe` or `cmd.exe` spawns), panic-hook cleanup, and terminal protection against accidental `Alt + Shift + Q` closure.
- **Installer & CLI** — PowerShell installer (`scripts/install.ps1` with `-DryRun` and backup), clean uninstaller (`scripts/uninstall.ps1`), and `tecton` CLI.

## Global Shortcuts

| Shortcut | Action |
|---|---|
| `Alt + Space` | Open / close Quick Launcher |
| `Alt + C` | Open / close Control Center |
| `Alt + ,` | Open Tecton Settings |
| `Alt + 1..5` | Switch to Workspace 1–5 |
| `Alt + Shift + 1..5` | Move active window to Workspace 1–5 |
| `Alt + Shift + T` | Tile windows in active workspace |
| `Alt + F` | Toggle active window Floating / Tiled |
| `Alt + S` | Swap active window into Master slot |
| `Alt + Shift + Q` | Safely close active window (terminals protected) |

## Getting Started

### Development

```powershell
bun install
bun run tauri:dev
```

### Build & Install

```powershell
# Preview install without modifying Windows
.\scripts\install.ps1 -DryRun

# Build and install to %LOCALAPPDATA%\Tecton (adds 'tecton' to PATH)
.\scripts\install.ps1
```

### CLI Commands

```powershell
tecton start
tecton stop
tecton status
tecton style lithic|material|adwaita|fluent
tecton theme dark|light
tecton color signature|wallpaper
tecton doctor
tecton config
```

## License

Licensed under the [MIT License](LICENSE).
