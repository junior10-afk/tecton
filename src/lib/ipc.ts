import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AudioState,
  DoctorCheck,
  LauncherItem,
  TectonConfig,
  TectonPalette,
  SystemStats,
  TilingStateSnapshot,
  WallpaperEntry,
} from "./types";

export const api = {
  getConfig: () => invoke<TectonConfig>("get_config"),
  updateConfig: (newConfig: TectonConfig) =>
    invoke<[TectonConfig, TectonPalette]>("update_config", { newConfig }),
  resetConfig: () => invoke<[TectonConfig, TectonPalette]>("reset_config"),
  getPalette: () => invoke<TectonPalette>("get_palette"),
  getSystemStats: () => invoke<SystemStats>("get_system_stats"),
  getAudio: () => invoke<AudioState>("get_audio"),
  setVolume: (volume: number) => invoke<AudioState>("set_volume", { volume }),
  toggleMute: () => invoke<AudioState>("toggle_mute"),
  mediaControl: (action: "play-pause" | "next" | "prev") =>
    invoke<void>("media_control", { action }),
  runPowerAction: (action: "lock" | "sleep" | "restart" | "shutdown") =>
    invoke<void>("run_power_action", { action }),
  toggleSurface: (label: "bar" | "launcher" | "sidebar" | "clock" | "settings") =>
    invoke<void>("toggle_surface", { label }),
  openSurface: (label: "bar" | "launcher" | "sidebar" | "clock" | "settings") =>
    invoke<void>("open_surface", { label }),
  hideSurface: (label: "bar" | "launcher" | "sidebar" | "clock" | "settings") =>
    invoke<void>("hide_surface", { label }),
  getLauncherItems: () => invoke<LauncherItem[]>("get_launcher_items"),
  launchApp: (target: string) => invoke<void>("launch_app", { target }),
  getWallpapers: () => invoke<WallpaperEntry[]>("get_wallpapers"),
  getActiveWallpaper: () => invoke<string>("get_active_wallpaper"),
  applyWallpaper: (path: string, switchToWallpaperColors: boolean) =>
    invoke<[TectonConfig, TectonPalette]>("apply_wallpaper", {
      path,
      switchToWallpaperColors,
    }),
  getTilingState: () => invoke<TilingStateSnapshot>("get_tiling_state"),
  tileNow: () => invoke<TilingStateSnapshot>("tile_now"),
  switchWs: (workspace: number) =>
    invoke<TilingStateSnapshot>("switch_ws", { workspace }),
  moveToWs: (workspace: number) =>
    invoke<TilingStateSnapshot>("move_to_ws", { workspace }),
  focusManagedWindow: (hwnd: number) =>
    invoke<void>("focus_managed_window", { hwnd }),
  toggleFloat: () => invoke<void>("toggle_float"),
  swapMasterWindow: () => invoke<void>("swap_master_window"),
  closeFocusedWindow: () => invoke<void>("close_focused_window"),
  restoreWindows: () => invoke<number>("restore_windows"),
  runDoctorChecks: () => invoke<DoctorCheck[]>("run_doctor_checks"),
  backupWindowsState: () => invoke<string>("backup_windows_state"),
  reloadFromDisk: () => invoke<[TectonConfig, TectonPalette]>("reload_from_disk"),
  quitTecton: () => invoke<void>("quit_tecton"),
};

export async function onConfigChanged(
  cb: (cfg: TectonConfig) => void
): Promise<UnlistenFn> {
  return listen<TectonConfig>("tecton://config-changed", (e) => cb(e.payload));
}

export async function onPaletteChanged(
  cb: (pal: TectonPalette) => void
): Promise<UnlistenFn> {
  return listen<TectonPalette>("tecton://palette-changed", (e) => cb(e.payload));
}

export async function onSystemStats(
  cb: (stats: SystemStats) => void
): Promise<UnlistenFn> {
  return listen<SystemStats>("tecton://system-stats", (e) => cb(e.payload));
}

export async function onWorkspacesChanged(
  cb: (snap: TilingStateSnapshot) => void
): Promise<UnlistenFn> {
  return listen<TilingStateSnapshot>("tecton://workspaces-changed", (e) =>
    cb(e.payload)
  );
}

export async function onSurfaceOpened(
  cb: (label: string) => void
): Promise<UnlistenFn> {
  return listen<string>("tecton://surface-opened", (e) => cb(e.payload));
}
