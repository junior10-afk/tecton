import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  api,
  onConfigChanged,
  onPaletteChanged,
  onSystemStats,
  onWorkspacesChanged,
} from "./lib/ipc";
import { applyThemeToDocument } from "./lib/theme";
import type {
  TectonConfig,
  TectonPalette,
  SystemStats,
  TilingStateSnapshot,
} from "./lib/types";
import { TopBar } from "./surfaces/TopBar";
import { Launcher } from "./surfaces/Launcher";
import { Sidebar } from "./surfaces/Sidebar";
import { DesktopClock } from "./surfaces/DesktopClock";
import { SettingsHub } from "./surfaces/SettingsHub";

const DEFAULT_CONFIG: TectonConfig = {
  version: 1,
  theme: {
    design: "lithic",
    colorSource: "signature",
    dark: true,
    highContrast: false,
    tintStrength: 0.65,
    showSubtitles: true,
    reducedMotion: false,
  },
  bar: {
    enabled: true,
    height: 40,
    floating: false,
    reserveSpace: true,
    hideWindowsTaskbar: false,
    clock24h: true,
    showWorkspaces: true,
    showActiveWindow: true,
    showMedia: true,
    showTelemetry: true,
    showBattery: true,
  },
  clock: {
    enabled: true,
    position: "top-left",
    style: "editorial",
    clickThrough: true,
    showMotto: true,
    opacity: 0.94,
  },
  tiling: {
    enabled: true,
    layout: "master-stack",
    outerGap: 12,
    innerGap: 10,
    masterRatio: 0.56,
    autoTile: false,
    preferGlazewm: false,
    excludedProcesses: [],
  },
  wallpaper: {
    currentPath: "",
    customFolder: "",
    autoExtractPalette: true,
  },
  system: {
    autostart: false,
    showTrayIcon: true,
    language: "en",
  },
};

const DEFAULT_PALETTE: TectonPalette = {
  source: "signature",
  dark: true,
  highContrast: false,
  seedHex: "#ce5e32",
  swatches: ["#ce5e32", "#e7774d", "#7ab8a0", "#8aa2d6", "#d8ad52"],
  ground: "#0e0a07",
  stone1: "#17130e",
  stone2: "#211c16",
  slab: "#2e2820",
  stone3: "#39322a",
  stone4: "#352e26",
  field: "#3d352c",
  vein: "#4a4138",
  edge: "#6d6357",
  fg: "#ece2d7",
  fg2: "#cac1b6",
  fg3: "#a69d93",
  sel: "#ce5e32",
  onSel: "#000000",
  container: "#3b2319",
  containerInk: "#f4ccb9",
  gold: "#ce5e32",
  goldInk: "#e7774d",
  onGold: "#000000",
  jade: "#7ab8a0",
  lapis: "#8aa2d6",
  amber: "#d8ad52",
  jasper: "#f16b7d",
  scrim: "rgba(0, 0, 0, 0.62)",
};

function detectSurface(): string {
  try {
    const label = getCurrentWindow().label;
    if (label) return label;
  } catch {
    // fallback for browser preview
  }
  const params = new URLSearchParams(window.location.search);
  return params.get("surface") ?? "settings";
}

export function App() {
  const surface = detectSurface();
  const [config, setConfig] = useState<TectonConfig>(DEFAULT_CONFIG);
  const [palette, setPalette] = useState<TectonPalette>(DEFAULT_PALETTE);
  const [stats, setStats] = useState<SystemStats | null>(null);
  const [tiling, setTiling] = useState<TilingStateSnapshot | null>(null);

  useEffect(() => {
    let mounted = true;
    applyThemeToDocument(DEFAULT_CONFIG, DEFAULT_PALETTE);

    api
      .getConfig()
      .then((cfg) => {
        if (mounted) setConfig(cfg);
      })
      .catch((err) => console.error("getConfig error:", err));

    api
      .getPalette()
      .then((pal) => {
        if (mounted) setPalette(pal);
      })
      .catch((err) => console.error("getPalette error:", err));

    api
      .getSystemStats()
      .then((st) => {
        if (mounted) setStats(st);
      })
      .catch((err) => console.error("getSystemStats error:", err));

    api
      .getTilingState()
      .then((til) => {
        if (mounted) setTiling(til);
      })
      .catch((err) => console.error("getTilingState error:", err));

    const unlisteners = [
      onConfigChanged((cfg) => setConfig(cfg)),
      onPaletteChanged((pal) => setPalette(pal)),
      onSystemStats((st) => setStats(st)),
      onWorkspacesChanged((til) => setTiling(til)),
    ];

    return () => {
      mounted = false;
      unlisteners.forEach((p) => p.then((u) => u()).catch(() => {}));
    };
  }, []);

  useEffect(() => {
    applyThemeToDocument(config, palette);
  }, [config, palette]);

  const handleConfigChange = useCallback(async (next: TectonConfig) => {
    setConfig(next);
    try {
      const [saved, pal] = await api.updateConfig(next);
      setConfig(saved);
      setPalette(pal);
      applyThemeToDocument(saved, pal);
    } catch (err) {
      console.error("Failed to update config:", err);
    }
  }, []);

  switch (surface) {
    case "bar":
      return <TopBar config={config} stats={stats} tiling={tiling} />;
    case "launcher":
      return <Launcher config={config} />;
    case "sidebar":
      return (
        <Sidebar
          config={config}
          stats={stats}
          onConfigChange={handleConfigChange}
        />
      );
    case "clock":
      return <DesktopClock config={config} />;
    case "settings":
    default:
      return (
        <SettingsHub
          config={config}
          palette={palette}
          stats={stats}
          tiling={tiling}
          onConfigChange={handleConfigChange}
        />
      );
  }
}

export default App;
