export type DesignStyle = "lithic" | "material" | "adwaita" | "fluent";
export type ColorSource = "signature" | "wallpaper";
export type TilingLayout = "master-stack" | "bsp" | "columns";
export type ClockPosition = "top-left" | "top-center" | "top-right" | "center";
export type ClockStyle = "editorial" | "minimal" | "monolith";

export interface ThemeConfig {
  design: DesignStyle;
  colorSource: ColorSource;
  dark: boolean;
  highContrast: boolean;
  tintStrength: number;
  showSubtitles: boolean;
  reducedMotion: boolean;
}

export interface BarConfig {
  enabled: boolean;
  height: number;
  floating: boolean;
  reserveSpace: boolean;
  hideWindowsTaskbar: boolean;
  clock24h: boolean;
  showWorkspaces: boolean;
  showActiveWindow: boolean;
  showMedia: boolean;
  showTelemetry: boolean;
  showBattery: boolean;
}

export interface ClockWidgetConfig {
  enabled: boolean;
  position: ClockPosition;
  style: ClockStyle;
  clickThrough: boolean;
  showMotto: boolean;
  opacity: number;
}

export interface TilingConfig {
  enabled: boolean;
  layout: TilingLayout;
  outerGap: number;
  innerGap: number;
  masterRatio: number;
  autoTile: boolean;
  preferGlazewm: boolean;
  excludedProcesses: string[];
}

export interface WallpaperConfig {
  currentPath: string;
  customFolder: string;
  autoExtractPalette: boolean;
}

export interface SystemConfig {
  autostart: boolean;
  showTrayIcon: boolean;
  language: string;
}

export interface TectonConfig {
  version: number;
  theme: ThemeConfig;
  bar: BarConfig;
  clock: ClockWidgetConfig;
  tiling: TilingConfig;
  wallpaper: WallpaperConfig;
  system: SystemConfig;
}

export interface TectonPalette {
  source: string;
  dark: boolean;
  highContrast: boolean;
  seedHex: string;
  swatches: string[];
  ground: string;
  stone1: string;
  stone2: string;
  slab: string;
  stone3: string;
  stone4: string;
  field: string;
  vein: string;
  edge: string;
  fg: string;
  fg2: string;
  fg3: string;
  sel: string;
  onSel: string;
  container: string;
  containerInk: string;
  gold: string;
  goldInk: string;
  onGold: string;
  jade: string;
  lapis: string;
  amber: string;
  jasper: string;
  scrim: string;
}

export interface SystemStats {
  cpuPercent: number;
  ramUsedGb: number;
  ramTotalGb: number;
  ramPercent: number;
  diskUsedGb: number;
  diskTotalGb: number;
  diskPercent: number;
  batteryPercent: number | null;
  batteryCharging: boolean;
  volume: number;
  muted: boolean;
  uptimeSeconds: number;
  hostname: string;
  osVersion: string;
}

export interface ManagedWindow {
  hwnd: number;
  title: string;
  process: string;
  workspace: number;
  floating: boolean;
  active: boolean;
}

export interface WorkspaceSummary {
  id: number;
  active: boolean;
  windowCount: number;
  windows: ManagedWindow[];
}

export interface TilingStateSnapshot {
  activeWorkspace: number;
  layout: string;
  enabled: boolean;
  glazewmInstalled: boolean;
  workspaces: WorkspaceSummary[];
  activeWindowTitle: string;
  activeWindowProcess: string;
}

export interface LauncherItem {
  id: string;
  name: string;
  subtitle: string;
  target: string;
  kind: "app" | "system" | "tecton";
  keywords: string;
}

export interface WallpaperEntry {
  name: string;
  path: string;
  builtin: boolean;
  previewDataUrl: string;
}

export interface DoctorCheck {
  id: string;
  label: string;
  status: "ok" | "warn" | "fail";
  detail: string;
}

export interface AudioState {
  volume: number;
  muted: boolean;
}
