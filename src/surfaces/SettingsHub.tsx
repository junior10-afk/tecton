import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  CheckCircle2,
  AlertTriangle,
  XCircle,
  Home,
  Palette,
  PanelTop,
  Image as ImageIcon,
  LayoutGrid,
  Keyboard,
  Terminal,
  Minus,
  Square,
  X,
  Undo2,
  RefreshCw,
  FolderOpen,
  RotateCcw,
  Sparkles,
  Power,
  ShieldCheck,
} from "lucide-react";
import {
  TectonMark,
  SectionHead,
  SegmentedControl,
  SettingRow,
  Switch,
} from "../components/Controls";
import { api } from "../lib/ipc";
import { DESIGN_STYLE_META, formatUptime } from "../lib/theme";
import type {
  ClockPosition,
  ClockStyle,
  DesignStyle,
  DoctorCheck,
  TectonConfig,
  TectonPalette,
  SystemStats,
  TilingLayout,
  TilingStateSnapshot,
  WallpaperEntry,
} from "../lib/types";

type PageId =
  | "home"
  | "appearance"
  | "bar"
  | "wallpaper"
  | "tiling"
  | "keybinds"
  | "system";

const NAV_PAGES: {
  id: PageId;
  num: string;
  label: string;
  tag: string;
  icon: typeof Home;
}[] = [
  { id: "home", num: "00", label: "Overview", tag: "Index", icon: Home },
  { id: "appearance", num: "01", label: "Style & Color", tag: "Theme", icon: Palette },
  { id: "bar", num: "02", label: "Bar & Clock", tag: "Shell", icon: PanelTop },
  { id: "wallpaper", num: "03", label: "Wallpapers", tag: "Media", icon: ImageIcon },
  { id: "tiling", num: "04", label: "Tiling & Windows", tag: "Layout", icon: LayoutGrid },
  { id: "keybinds", num: "05", label: "Shortcuts", tag: "Keys", icon: Keyboard },
  { id: "system", num: "06", label: "System & CLI", tag: "Win32", icon: Terminal },
];

const KEYBINDS = [
  { keys: ["Alt", "Space"], action: "Open / close quick Launcher", cat: "Shell" },
  { keys: ["Alt", "C"], action: "Open / close Control Center (Sidebar)", cat: "Shell" },
  { keys: ["Alt", ","], action: "Open Tecton Settings", cat: "Shell" },
  { keys: ["Alt", "1..5"], action: "Switch to Workspace 1–5", cat: "Workspaces" },
  { keys: ["Alt", "Shift", "1..5"], action: "Move active window to Workspace 1–5", cat: "Workspaces" },
  { keys: ["Alt", "Shift", "T"], action: "Tile windows in the active workspace", cat: "Tiling" },
  { keys: ["Alt", "F"], action: "Toggle active window Floating / Tiled", cat: "Tiling" },
  { keys: ["Alt", "S"], action: "Swap active window into Master slot", cat: "Tiling" },
  { keys: ["Alt", "Shift", "Q"], action: "Safely close active window (terminals protected)", cat: "Windows" },
];

export function SettingsHub({
  config,
  palette,
  stats,
  tiling,
  onConfigChange,
}: {
  config: TectonConfig;
  palette: TectonPalette;
  stats: SystemStats | null;
  tiling: TilingStateSnapshot | null;
  onConfigChange: (next: TectonConfig, undoLabel?: string) => void;
}) {
  const [page, setPage] = useState<PageId>("home");
  const [wallpapers, setWallpapers] = useState<WallpaperEntry[]>([]);
  const [customWpPath, setCustomWpPath] = useState("");
  const [doctor, setDoctor] = useState<DoctorCheck[]>([]);
  const [undoEntry, setUndoEntry] = useState<{
    prev: TectonConfig;
    label: string;
  } | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const pageIdx = NAV_PAGES.findIndex((p) => p.id === page) + 1;
  const activeMeta = NAV_PAGES.find((p) => p.id === page) ?? NAV_PAGES[0];

  useEffect(() => {
    if (page === "wallpaper") {
      api.getWallpapers().then(setWallpapers).catch(() => {});
    }
    if (page === "system" || page === "home") {
      api.runDoctorChecks().then(setDoctor).catch(() => {});
    }
  }, [page]);

  const applyPatch = (label: string, mutator: (c: TectonConfig) => TectonConfig) => {
    const prev = config;
    const next = mutator(config);
    setUndoEntry({ prev, label });
    onConfigChange(next, label);
  };

  const handleUndo = () => {
    if (!undoEntry) return;
    onConfigChange(undoEntry.prev);
    setUndoEntry(null);
  };

  const handleApplyWallpaper = async (path: string) => {
    try {
      await api.applyWallpaper(path, true);
      setStatusMsg("Wallpaper applied and palette updated.");
      setTimeout(() => setStatusMsg(null), 3500);
    } catch (err) {
      setStatusMsg(`Error: ${String(err)}`);
    }
  };

  const win = getCurrentWindow();

  return (
    <div className="ry-hub-shell ry-window-cut">
      {/* LEFT SIDEBAR TREE */}
      <aside className="ry-hub-nav">
        <div
          data-tauri-drag-region
          style={{
            display: "flex",
            alignItems: "center",
            gap: 10,
            padding: "4px 6px 12px",
            borderBottom: "1px solid var(--vein)",
            marginBottom: 6,
            cursor: "grab",
          }}
        >
          <TectonMark size={26} />
          <div>
            <div style={{ fontWeight: 700, fontSize: 14, letterSpacing: "0.04em" }}>
              TECTON
            </div>
            <div className="ry-mono" style={{ fontSize: 10, color: "var(--fg3)" }}>
              v1.0 · WIN32 NATIVE
            </div>
          </div>
        </div>

        <nav style={{ display: "flex", flexDirection: "column", gap: 4, flex: 1 }}>
          {NAV_PAGES.map((item) => {
            const Icon = item.icon;
            const active = item.id === page;
            return (
              <button
                key={item.id}
                type="button"
                className={`ry-hub-nav-item ${active ? "active" : ""}`}
                onClick={() => setPage(item.id)}
              >
                <span className="ry-hub-nav-num">{item.num}</span>
                <Icon size={15} />
                <span style={{ flex: 1, fontSize: 12.5, fontWeight: active ? 600 : 400 }}>
                  {item.label}
                </span>
                {config.theme.showSubtitles && (
                  <span
                    className="ry-mono"
                    style={{ fontSize: 9.5, color: "var(--fg3)", textTransform: "uppercase" }}
                  >
                    {item.tag}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        {/* Bottom quick surface launchers */}
        <div
          style={{
            borderTop: "1px solid var(--vein)",
            paddingTop: 10,
            display: "flex",
            flexDirection: "column",
            gap: 6,
          }}
        >
          <div style={{ display: "flex", gap: 6 }}>
            <button
              type="button"
              className="ry-plaque"
              style={{ flex: 1, padding: "6px 8px", fontSize: 11 }}
              onClick={() => api.toggleSurface("launcher")}
            >
              Launcher
            </button>
            <button
              type="button"
              className="ry-plaque"
              style={{ flex: 1, padding: "6px 8px", fontSize: 11 }}
              onClick={() => api.toggleSurface("sidebar")}
            >
              Sidebar
            </button>
          </div>
          <div
            className="ry-mono"
            style={{
              fontSize: 9.5,
              color: "var(--fg3)",
              textAlign: "center",
              letterSpacing: "0.1em",
            }}
          >
            BUILT FOR WINDOWS
          </div>
        </div>
      </aside>

      {/* RIGHT MAIN SHEET */}
      <div className="ry-hub-main ry-reg-sheet">
        {/* Masthead (draggable title bar) */}
        <header className="ry-hub-masthead" data-tauri-drag-region>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }} data-tauri-drag-region>
            <span style={{ color: "var(--gold-ink)", fontWeight: 600 }}>
              P {String(pageIdx).padStart(2, "0")}/{String(NAV_PAGES.length).padStart(2, "0")}
            </span>
            <span>/</span>
            <span style={{ color: "var(--fg)" }}>{activeMeta.label.toUpperCase()}</span>
            {config.theme.showSubtitles && (
              <span style={{ color: "var(--fg3)" }}>{activeMeta.tag.toUpperCase()}</span>
            )}
            <span>·</span>
            <span>
              {config.theme.design.toUpperCase()} ·{" "}
              {config.theme.colorSource === "wallpaper" ? "WALLPAPER" : "SIGNATURE"} ·{" "}
              {config.theme.dark ? "DARK" : "LIGHT"}
            </span>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
            <button
              type="button"
              className="ry-plaque quiet"
              style={{ padding: 5 }}
              title="Minimize"
              onClick={() => win.minimize()}
            >
              <Minus size={13} />
            </button>
            <button
              type="button"
              className="ry-plaque quiet"
              style={{ padding: 5 }}
              title="Maximize"
              onClick={() => win.toggleMaximize()}
            >
              <Square size={11} />
            </button>
            <button
              type="button"
              className="ry-plaque quiet"
              style={{ padding: 5 }}
              title="Hide (keeps running in tray)"
              onClick={() => win.hide()}
            >
              <X size={14} />
            </button>
          </div>
        </header>

        <div className="ry-tick-ruler" />

        {/* Page Body */}
        <main className="ry-hub-content">
          {statusMsg && (
            <div
              className="ry-slab"
              style={{
                padding: "10px 14px",
                borderColor: "var(--jade)",
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 12,
              }}
            >
              <CheckCircle2 size={15} className="ry-mineral-jade" />
              <span>{statusMsg}</span>
            </div>
          )}

          {/* ===================== 00 HOME ===================== */}
          {page === "home" && (
            <>
              <div
                className="ry-slab"
                style={{
                  padding: 22,
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  gap: 20,
                }}
              >
                <div>
                  <div
                    className="ry-mono"
                    style={{ fontSize: 10.5, color: "var(--gold-ink)", letterSpacing: "0.14em" }}
                  >
                    TECTON · WINDOWS DESKTOP SHELL
                  </div>
                  <h1 style={{ fontSize: 24, fontWeight: 600, marginTop: 6 }}>
                    Your Windows desktop, unified.
                  </h1>
                  <p style={{ color: "var(--fg2)", marginTop: 6, maxWidth: 520 }}>
                    Every setting below applies live across the top AppBar, quick launcher,
                    control center, and desktop clock. Built natively on Win32 with zero
                    background console spawns.
                  </p>
                  <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
                    <button
                      type="button"
                      className="ry-plaque gold"
                      onClick={() => setPage("appearance")}
                    >
                      <Palette size={14} /> Change Style
                    </button>
                    <button
                      type="button"
                      className="ry-plaque"
                      onClick={() => api.tileNow()}
                    >
                      <LayoutGrid size={14} /> Tile Windows
                    </button>
                    <button
                      type="button"
                      className="ry-plaque"
                      onClick={() => setPage("wallpaper")}
                    >
                      <ImageIcon size={14} /> Wallpapers
                    </button>
                  </div>
                </div>

                {/* Live System Summary Card */}
                <div
                  style={{
                    minWidth: 230,
                    padding: 14,
                    background: "var(--stone1)",
                    border: "1px solid var(--vein)",
                    borderRadius: "var(--radius-control)",
                    display: "flex",
                    flexDirection: "column",
                    gap: 8,
                  }}
                >
                  <div className="ry-mono" style={{ fontSize: 10, color: "var(--fg3)" }}>
                    SYSTEM · {stats?.hostname ?? "WINDOWS"}
                  </div>
                  <div style={{ fontSize: 12, color: "var(--fg2)" }}>
                    {stats?.osVersion ?? "Windows"}
                  </div>
                  <div className="ry-tick-ruler" />
                  <div
                    className="ry-mono"
                    style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, fontSize: 11 }}
                  >
                    <div>
                      <div style={{ color: "var(--fg3)", fontSize: 9.5 }}>CPU</div>
                      <div className="ry-mineral-jade">
                        {stats ? `${Math.round(stats.cpuPercent)}%` : "—"}
                      </div>
                    </div>
                    <div>
                      <div style={{ color: "var(--fg3)", fontSize: 9.5 }}>RAM</div>
                      <div className="ry-mineral-lapis">
                        {stats ? `${stats.ramUsedGb}/${stats.ramTotalGb} GB` : "—"}
                      </div>
                    </div>
                    <div>
                      <div style={{ color: "var(--fg3)", fontSize: 9.5 }}>WORKSPACE</div>
                      <div style={{ color: "var(--gold-ink)" }}>
                        WS {tiling?.activeWorkspace ?? 1} / 5
                      </div>
                    </div>
                    <div>
                      <div style={{ color: "var(--fg3)", fontSize: 9.5 }}>UPTIME</div>
                      <div>{stats ? formatUptime(stats.uptimeSeconds) : "—"}</div>
                    </div>
                  </div>
                </div>
              </div>

              <SectionHead
                index="00.1"
                title="Quick Style Switch"
                tag="Preset"
                showTag={config.theme.showSubtitles}
              />
              <div style={{ display: "grid", gridTemplateColumns: "repeat(4, 1fr)", gap: 10 }}>
                {(["lithic", "material", "adwaita", "fluent"] as DesignStyle[]).map((st) => {
                  const meta = DESIGN_STYLE_META[st];
                  const active = config.theme.design === st;
                  return (
                    <button
                      key={st}
                      type="button"
                      className="ry-slab"
                      style={{
                        padding: 14,
                        textAlign: "left",
                        borderColor: active ? "var(--sel)" : "var(--vein)",
                        background: active ? "var(--container)" : "var(--slab)",
                      }}
                      onClick={() =>
                        applyPatch(`Style ${meta.name}`, (c) => ({
                          ...c,
                          theme: { ...c.theme, design: st },
                        }))
                      }
                    >
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                        }}
                      >
                        <span style={{ fontWeight: 600, fontSize: 13.5 }}>{meta.name}</span>
                        {config.theme.showSubtitles && (
                          <span className="ry-mono" style={{ fontSize: 10, color: "var(--fg3)" }}>
                            {meta.tag}
                          </span>
                        )}
                      </div>
                      <div
                        className="ry-mono"
                        style={{
                          fontSize: 9.5,
                          color: active ? "var(--gold-ink)" : "var(--fg3)",
                          marginTop: 4,
                        }}
                      >
                        {meta.badge.toUpperCase()}
                      </div>
                      <p style={{ fontSize: 11, color: "var(--fg2)", marginTop: 8 }}>
                        {meta.tagline}
                      </p>
                    </button>
                  );
                })}
              </div>

              <SectionHead
                index="00.2"
                title="Module Status"
                tag="Health"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab" style={{ padding: "4px 0" }}>
                {doctor.slice(0, 4).map((chk) => (
                  <div key={chk.id} className="ry-setting-row">
                    <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                      {chk.status === "ok" ? (
                        <CheckCircle2 size={15} className="ry-mineral-jade" />
                      ) : chk.status === "warn" ? (
                        <AlertTriangle size={15} className="ry-mineral-amber" />
                      ) : (
                        <XCircle size={15} className="ry-mineral-jasper" />
                      )}
                      <div>
                        <div style={{ fontWeight: 500 }}>{chk.label}</div>
                        <div className="ry-mono" style={{ fontSize: 11, color: "var(--fg3)" }}>
                          {chk.detail}
                        </div>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {/* ===================== 01 APPEARANCE ===================== */}
          {page === "appearance" && (
            <>
              <SectionHead
                index="01.1"
                title="Visual Language (4 Styles)"
                tag="Design"
                showTag={config.theme.showSubtitles}
              />
              <div style={{ display: "grid", gridTemplateColumns: "repeat(2, 1fr)", gap: 10 }}>
                {(["lithic", "material", "adwaita", "fluent"] as DesignStyle[]).map((st) => {
                  const meta = DESIGN_STYLE_META[st];
                  const active = config.theme.design === st;
                  return (
                    <button
                      key={st}
                      type="button"
                      className="ry-slab"
                      style={{
                        padding: 16,
                        textAlign: "left",
                        borderColor: active ? "var(--sel)" : "var(--vein)",
                        background: active ? "var(--container)" : "var(--slab)",
                      }}
                      onClick={() =>
                        applyPatch(`Style ${meta.name}`, (c) => ({
                          ...c,
                          theme: { ...c.theme, design: st },
                        }))
                      }
                    >
                      <div style={{ display: "flex", justifyContent: "space-between" }}>
                        <strong style={{ fontSize: 14 }}>{meta.name}</strong>
                        <span
                          className="ry-mono"
                          style={{
                            fontSize: 10,
                            color: active ? "var(--gold-ink)" : "var(--fg3)",
                          }}
                        >
                          {active ? "ACTIVE" : meta.badge.toUpperCase()}
                        </span>
                      </div>
                      <p style={{ fontSize: 11.5, color: "var(--fg2)", marginTop: 6 }}>
                        {meta.tagline}
                      </p>
                    </button>
                  );
                })}
              </div>

              <SectionHead
                index="01.2"
                title="Color & Polarity"
                tag="Palette"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab">
                <SettingRow
                  title="Palette Source"
                  description="Use Tecton signature colors or extract hues dynamically from your Windows wallpaper."
                  control={
                    <SegmentedControl
                      value={config.theme.colorSource}
                      options={[
                        { value: "signature", label: "Signature" },
                        { value: "wallpaper", label: "Wallpaper" },
                      ]}
                      onChange={(val) =>
                        applyPatch(`Palette ${val}`, (c) => ({
                          ...c,
                          theme: { ...c.theme, colorSource: val },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Dark Mode"
                  description="Invert tonal polarity between warm obsidian dark and parchment light."
                  control={
                    <Switch
                      checked={config.theme.dark}
                      onChange={(dark) =>
                        applyPatch(dark ? "Dark mode" : "Light mode", (c) => ({
                          ...c,
                          theme: { ...c.theme, dark },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="High Contrast"
                  description="Strengthen hairline borders and foreground contrast."
                  control={
                    <Switch
                      checked={config.theme.highContrast}
                      onChange={(highContrast) =>
                        applyPatch("High contrast", (c) => ({
                          ...c,
                          theme: { ...c.theme, highContrast },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Wallpaper Tint Strength"
                  description={`Amount of wallpaper hue mixed into neutral surfaces (${Math.round(
                    config.theme.tintStrength * 100
                  )}%).`}
                  control={
                    <input
                      type="range"
                      min={0}
                      max={100}
                      value={Math.round(config.theme.tintStrength * 100)}
                      className="ry-slider"
                      onChange={(e) =>
                        applyPatch("Tint strength", (c) => ({
                          ...c,
                          theme: { ...c.theme, tintStrength: Number(e.target.value) / 100 },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Section Tags"
                  description="Display compact monospace labels next to navigation and section headings."
                  control={
                    <Switch
                      checked={config.theme.showSubtitles}
                      onChange={(showSubtitles) =>
                        applyPatch("Section tags", (c) => ({
                          ...c,
                          theme: { ...c.theme, showSubtitles },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Reduced Motion"
                  description="Disable motion transitions across all surfaces."
                  control={
                    <Switch
                      checked={config.theme.reducedMotion}
                      onChange={(reducedMotion) =>
                        applyPatch("Reduced motion", (c) => ({
                          ...c,
                          theme: { ...c.theme, reducedMotion },
                        }))
                      }
                    />
                  }
                />
              </div>

              <SectionHead
                index="01.3"
                title="Active Palette Tokens"
                tag="Tokens"
                showTag={config.theme.showSubtitles}
              />
              <div
                className="ry-slab"
                style={{
                  padding: 14,
                  display: "grid",
                  gridTemplateColumns: "repeat(6, 1fr)",
                  gap: 8,
                }}
              >
                {[
                  ["ground", palette.ground],
                  ["stone1", palette.stone1],
                  ["stone2", palette.stone2],
                  ["slab", palette.slab],
                  ["field", palette.field],
                  ["vein", palette.vein],
                  ["fg", palette.fg],
                  ["sel / accent", palette.sel],
                  ["jade", palette.jade],
                  ["lapis", palette.lapis],
                  ["amber", palette.amber],
                  ["jasper", palette.jasper],
                ].map(([name, hex]) => (
                  <div
                    key={name}
                    style={{
                      display: "flex",
                      flexDirection: "column",
                      gap: 5,
                      padding: 6,
                      background: "var(--stone1)",
                      border: "1px solid var(--vein)",
                      borderRadius: "var(--radius-control)",
                    }}
                  >
                    <div
                      style={{
                        height: 26,
                        background: hex,
                        border: "1px solid var(--vein)",
                        borderRadius: "var(--radius-control)",
                      }}
                    />
                    <div className="ry-mono" style={{ fontSize: 10, color: "var(--fg2)" }}>
                      {name}
                    </div>
                    <div className="ry-mono" style={{ fontSize: 9, color: "var(--fg3)" }}>
                      {hex}
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {/* ===================== 02 BAR & CLOCK ===================== */}
          {page === "bar" && (
            <>
              <SectionHead
                index="02.1"
                title="Top Bar (Win32 AppBar)"
                tag="AppBar"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab">
                <SettingRow
                  title="Show Tecton Top Bar"
                  description="Unified status bar with workspaces, clock, media controls, and telemetry."
                  control={
                    <Switch
                      checked={config.bar.enabled}
                      onChange={(enabled) =>
                        applyPatch("Top bar", (c) => ({
                          ...c,
                          bar: { ...c.bar, enabled },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Reserve Screen Space (Win32 AppBar)"
                  description="Prevents maximized Windows apps from overlapping the top bar."
                  control={
                    <Switch
                      checked={config.bar.reserveSpace}
                      onChange={(reserveSpace) =>
                        applyPatch("AppBar reservation", (c) => ({
                          ...c,
                          bar: { ...c.bar, reserveSpace },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Hide Windows Taskbar"
                  description="Hides Shell_TrayWnd (automatically restored when Tecton exits)."
                  control={
                    <Switch
                      checked={config.bar.hideWindowsTaskbar}
                      onChange={(hideWindowsTaskbar) =>
                        applyPatch("Windows taskbar", (c) => ({
                          ...c,
                          bar: { ...c.bar, hideWindowsTaskbar },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Floating Bar"
                  description="Adds outer breathing room around the top bar."
                  control={
                    <Switch
                      checked={config.bar.floating}
                      onChange={(floating) =>
                        applyPatch("Floating bar", (c) => ({
                          ...c,
                          bar: { ...c.bar, floating },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Bar Height"
                  description={`Currently ${config.bar.height}px.`}
                  control={
                    <input
                      type="range"
                      min={32}
                      max={54}
                      value={config.bar.height}
                      className="ry-slider"
                      onChange={(e) =>
                        applyPatch("Bar height", (c) => ({
                          ...c,
                          bar: { ...c.bar, height: Number(e.target.value) },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="24-Hour Clock"
                  description="Applies to both the top bar and the desktop clock widget."
                  control={
                    <Switch
                      checked={config.bar.clock24h}
                      onChange={(clock24h) =>
                        applyPatch("24h clock format", (c) => ({
                          ...c,
                          bar: { ...c.bar, clock24h },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Visible Bar Modules"
                  description="Toggle individual blocks in the top bar."
                  control={
                    <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                      {(
                        [
                          ["showWorkspaces", "Workspaces"],
                          ["showActiveWindow", "Active App"],
                          ["showMedia", "Media"],
                          ["showTelemetry", "CPU/RAM"],
                          ["showBattery", "Battery"],
                        ] as const
                      ).map(([key, label]) => {
                        const on = config.bar[key];
                        return (
                          <button
                            key={key}
                            type="button"
                            className={`ry-plaque ${on ? "gold" : ""}`}
                            style={{ padding: "4px 10px", fontSize: 11 }}
                            onClick={() =>
                              applyPatch(`Bar module ${label}`, (c) => ({
                                ...c,
                                bar: { ...c.bar, [key]: !c.bar[key] },
                              }))
                            }
                          >
                            {label}
                          </button>
                        );
                      })}
                    </div>
                  }
                />
              </div>

              <SectionHead
                index="02.2"
                title="Desktop Clock Widget"
                tag="Widget"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab">
                <SettingRow
                  title="Show Desktop Clock"
                  description="Transparent typographic clock pinned to the desktop layer (HWND_BOTTOM)."
                  control={
                    <Switch
                      checked={config.clock.enabled}
                      onChange={(enabled) =>
                        applyPatch("Desktop clock", (c) => ({
                          ...c,
                          clock: { ...c.clock, enabled },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Typographic Style"
                  control={
                    <SegmentedControl<ClockStyle>
                      value={config.clock.style}
                      options={[
                        { value: "editorial", label: "Editorial" },
                        { value: "minimal", label: "Minimal" },
                        { value: "monolith", label: "Monolith" },
                      ]}
                      onChange={(style) =>
                        applyPatch(`Clock style ${style}`, (c) => ({
                          ...c,
                          clock: { ...c.clock, style },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Screen Position"
                  control={
                    <SegmentedControl<ClockPosition>
                      value={config.clock.position}
                      options={[
                        { value: "top-left", label: "Top Left" },
                        { value: "top-center", label: "Top Center" },
                        { value: "top-right", label: "Top Right" },
                        { value: "center", label: "Center" },
                      ]}
                      onChange={(position) =>
                        applyPatch("Clock position", (c) => ({
                          ...c,
                          clock: { ...c.clock, position },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Click-Through"
                  description="Disable to drag the clock freely with the mouse."
                  control={
                    <Switch
                      checked={config.clock.clickThrough}
                      onChange={(clickThrough) =>
                        applyPatch("Clock click-through", (c) => ({
                          ...c,
                          clock: { ...c.clock, clickThrough },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Show Caption"
                  description="BUILT FOR WINDOWS · TECTON"
                  control={
                    <Switch
                      checked={config.clock.showMotto}
                      onChange={(showMotto) =>
                        applyPatch("Clock caption", (c) => ({
                          ...c,
                          clock: { ...c.clock, showMotto },
                        }))
                      }
                    />
                  }
                />
              </div>
            </>
          )}

          {/* ===================== 03 WALLPAPER ===================== */}
          {page === "wallpaper" && (
            <>
              <SectionHead
                index="03.1"
                title="Gallery & Dynamic Extraction"
                tag="Color"
                showTag={config.theme.showSubtitles}
                right={
                  <button
                    type="button"
                    className="ry-plaque"
                    onClick={() => api.getWallpapers().then(setWallpapers)}
                  >
                    <RefreshCw size={12} /> Refresh
                  </button>
                }
              />

              {/* Extracted swatches strip */}
              <div
                className="ry-slab"
                style={{
                  padding: 14,
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 12,
                }}
              >
                <div>
                  <div style={{ fontWeight: 600, fontSize: 13 }}>
                    Extracted Wallpaper Swatches
                  </div>
                  <div className="ry-mono" style={{ fontSize: 11, color: "var(--fg3)", marginTop: 2 }}>
                    Click any wallpaper to apply it to Windows and regenerate the UI palette.
                  </div>
                </div>
                <div style={{ display: "flex", gap: 6 }}>
                  {palette.swatches.map((hex, i) => (
                    <div
                      key={i}
                      title={hex}
                      style={{
                        width: 28,
                        height: 28,
                        background: hex,
                        border: "1px solid var(--edge)",
                        borderRadius: "var(--radius-control)",
                      }}
                    />
                  ))}
                </div>
              </div>

              {/* Wallpaper grid */}
              <div style={{ display: "grid", gridTemplateColumns: "repeat(2, 1fr)", gap: 12 }}>
                {wallpapers.map((wp) => {
                  const active =
                    config.wallpaper.currentPath.toLowerCase() === wp.path.toLowerCase();
                  return (
                    <button
                      key={wp.path}
                      type="button"
                      className="ry-slab"
                      style={{
                        padding: 10,
                        textAlign: "left",
                        borderColor: active ? "var(--sel)" : "var(--vein)",
                      }}
                      onClick={() => handleApplyWallpaper(wp.path)}
                    >
                      <div
                        style={{
                          width: "100%",
                          aspectRatio: "16 / 9",
                          overflow: "hidden",
                          background: "var(--ground)",
                          borderRadius: "var(--radius-control)",
                          marginBottom: 8,
                        }}
                      >
                        <img
                          src={wp.previewDataUrl}
                          alt={wp.name}
                          style={{ width: "100%", height: "100%", objectFit: "cover" }}
                        />
                      </div>
                      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                        <span style={{ fontWeight: 600, textTransform: "capitalize" }}>
                          {wp.name}
                        </span>
                        <span
                          className="ry-mono"
                          style={{
                            fontSize: 10,
                            color: active ? "var(--gold-ink)" : "var(--fg3)",
                          }}
                        >
                          {active ? "ACTIVE" : wp.builtin ? "TECTON" : "LOCAL"}
                        </span>
                      </div>
                    </button>
                  );
                })}
              </div>

              <SectionHead
                index="03.2"
                title="Custom File or Folder"
                tag="Path"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab" style={{ padding: 14, display: "flex", flexDirection: "column", gap: 10 }}>
                <div style={{ display: "flex", gap: 8 }}>
                  <input
                    type="text"
                    value={customWpPath}
                    onChange={(e) => setCustomWpPath(e.target.value)}
                    placeholder="C:\Users\...\Pictures\wallpaper.png"
                    style={{
                      flex: 1,
                      padding: "8px 12px",
                      background: "var(--field)",
                      border: "1px solid var(--vein)",
                      borderRadius: "var(--radius-control)",
                      outline: "none",
                      fontSize: 12,
                    }}
                  />
                  <button
                    type="button"
                    className="ry-plaque gold"
                    onClick={() => customWpPath.trim() && handleApplyWallpaper(customWpPath.trim())}
                  >
                    <Sparkles size={13} /> Apply
                  </button>
                </div>
                <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                  <FolderOpen size={14} style={{ color: "var(--fg3)" }} />
                  <input
                    type="text"
                    value={config.wallpaper.customFolder}
                    onChange={(e) =>
                      applyPatch("Wallpaper folder", (c) => ({
                        ...c,
                        wallpaper: { ...c.wallpaper, customFolder: e.target.value },
                      }))
                    }
                    placeholder="Folder to scan (e.g. C:\Users\...\Pictures\Wallpapers)"
                    style={{
                      flex: 1,
                      padding: "7px 11px",
                      background: "var(--field)",
                      border: "1px solid var(--vein)",
                      borderRadius: "var(--radius-control)",
                      outline: "none",
                      fontSize: 12,
                    }}
                  />
                </div>
              </div>
            </>
          )}

          {/* ===================== 04 TILING ===================== */}
          {page === "tiling" && (
            <>
              <SectionHead
                index="04.1"
                title="Win32 Tiling Engine"
                tag="Engine"
                showTag={config.theme.showSubtitles}
                right={
                  <div style={{ display: "flex", gap: 6 }}>
                    <button
                      type="button"
                      className="ry-plaque gold"
                      onClick={() => api.tileNow()}
                    >
                      <LayoutGrid size={13} /> Tile Now
                    </button>
                    <button
                      type="button"
                      className="ry-plaque"
                      onClick={() => api.restoreWindows()}
                    >
                      <RotateCcw size={13} /> Restore All
                    </button>
                  </div>
                }
              />

              <div className="ry-slab">
                <SettingRow
                  title="Enable Built-in Tiling"
                  description="Arranges Windows apps with DWM shadow-border compensation and async Win32 calls."
                  control={
                    <Switch
                      checked={config.tiling.enabled}
                      onChange={(enabled) =>
                        applyPatch("Built-in tiling", (c) => ({
                          ...c,
                          tiling: { ...c.tiling, enabled },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Layout"
                  control={
                    <SegmentedControl<TilingLayout>
                      value={config.tiling.layout}
                      options={[
                        { value: "master-stack", label: "Master / Stack" },
                        { value: "bsp", label: "BSP Split" },
                        { value: "columns", label: "Columns" },
                      ]}
                      onChange={(layout) =>
                        applyPatch(`Layout ${layout}`, (c) => ({
                          ...c,
                          tiling: { ...c.tiling, layout },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Outer Gap"
                  description={`${config.tiling.outerGap} px margin around the work area.`}
                  control={
                    <input
                      type="range"
                      min={0}
                      max={32}
                      value={config.tiling.outerGap}
                      className="ry-slider"
                      onChange={(e) =>
                        applyPatch("Outer gap", (c) => ({
                          ...c,
                          tiling: { ...c.tiling, outerGap: Number(e.target.value) },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Inner Gap"
                  description={`${config.tiling.innerGap} px spacing between tiled windows.`}
                  control={
                    <input
                      type="range"
                      min={0}
                      max={28}
                      value={config.tiling.innerGap}
                      className="ry-slider"
                      onChange={(e) =>
                        applyPatch("Inner gap", (c) => ({
                          ...c,
                          tiling: { ...c.tiling, innerGap: Number(e.target.value) },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Master Ratio"
                  description={`${Math.round(config.tiling.masterRatio * 100)}% width for the primary window.`}
                  control={
                    <input
                      type="range"
                      min={40}
                      max={75}
                      value={Math.round(config.tiling.masterRatio * 100)}
                      className="ry-slider"
                      onChange={(e) =>
                        applyPatch("Master ratio", (c) => ({
                          ...c,
                          tiling: { ...c.tiling, masterRatio: Number(e.target.value) / 100 },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Auto-tile on Workspace Switch"
                  control={
                    <Switch
                      checked={config.tiling.autoTile}
                      onChange={(autoTile) =>
                        applyPatch("Auto-tile", (c) => ({
                          ...c,
                          tiling: { ...c.tiling, autoTile },
                        }))
                      }
                    />
                  }
                />
              </div>

              <SectionHead
                index="04.2"
                title="Workspaces & Tracked Windows"
                tag="Live"
                showTag={config.theme.showSubtitles}
              />
              <div style={{ display: "grid", gridTemplateColumns: "repeat(5, 1fr)", gap: 8 }}>
                {(tiling?.workspaces ?? []).map((ws) => (
                  <div
                    key={ws.id}
                    className="ry-slab"
                    style={{
                      padding: 10,
                      borderColor: ws.active ? "var(--sel)" : "var(--vein)",
                    }}
                  >
                    <button
                      type="button"
                      style={{
                        width: "100%",
                        display: "flex",
                        justifyContent: "space-between",
                        marginBottom: 8,
                        fontWeight: 600,
                      }}
                      onClick={() => api.switchWs(ws.id)}
                    >
                      <span className="ry-mono" style={{ color: ws.active ? "var(--gold-ink)" : "var(--fg)" }}>
                        WS {ws.id}
                      </span>
                      <span className="ry-mono" style={{ fontSize: 10.5, color: "var(--fg3)" }}>
                        {ws.windowCount}
                      </span>
                    </button>
                    <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
                      {ws.windows.length === 0 ? (
                        <div style={{ fontSize: 10.5, color: "var(--fg3)" }}>Empty</div>
                      ) : (
                        ws.windows.slice(0, 5).map((w) => (
                          <button
                            key={w.hwnd}
                            type="button"
                            style={{
                              textAlign: "left",
                              fontSize: 11,
                              padding: "4px 6px",
                              background: w.active ? "var(--container)" : "var(--stone1)",
                              borderRadius: "var(--radius-control)",
                              overflow: "hidden",
                              textOverflow: "ellipsis",
                              whiteSpace: "nowrap",
                            }}
                            title={`${w.title} (${w.process})`}
                            onClick={() => api.focusManagedWindow(w.hwnd)}
                          >
                            {w.title}
                          </button>
                        ))
                      )}
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {/* ===================== 05 KEYBINDS ===================== */}
          {page === "keybinds" && (
            <>
              <SectionHead
                index="05.1"
                title="Active Global Shortcuts"
                tag="Hotkeys"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab">
                {KEYBINDS.map((kb, i) => (
                  <div key={i} className="ry-setting-row">
                    <div>
                      <div style={{ fontWeight: 500 }}>{kb.action}</div>
                      <div className="ry-mono" style={{ fontSize: 10.5, color: "var(--fg3)" }}>
                        {kb.cat.toUpperCase()}
                      </div>
                    </div>
                    <div style={{ display: "flex", gap: 4 }}>
                      {kb.keys.map((k) => (
                        <span key={k} className="ry-kbd">
                          {k}
                        </span>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {/* ===================== 06 SYSTEM & CLI ===================== */}
          {page === "system" && (
            <>
              <SectionHead
                index="06.1"
                title="Windows Integration & Safety"
                tag="System"
                showTag={config.theme.showSubtitles}
              />
              <div className="ry-slab">
                <SettingRow
                  title="Launch Tecton on Windows Startup"
                  description="Registers Tecton in HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run."
                  control={
                    <Switch
                      checked={config.system.autostart}
                      onChange={(autostart) =>
                        applyPatch("Autostart", (c) => ({
                          ...c,
                          system: { ...c.system, autostart },
                        }))
                      }
                    />
                  }
                />
                <SettingRow
                  title="Backup Current State"
                  description="Saves a snapshot of your configuration and active Windows wallpaper."
                  control={
                    <button
                      type="button"
                      className="ry-plaque"
                      onClick={async () => {
                        const path = await api.backupWindowsState();
                        setStatusMsg(`Backup saved: ${path}`);
                        setTimeout(() => setStatusMsg(null), 4000);
                      }}
                    >
                      <ShieldCheck size={13} /> Backup
                    </button>
                  }
                />
                <SettingRow
                  title="Reset Defaults"
                  description="Restores all Tecton settings to their default values."
                  control={
                    <button
                      type="button"
                      className="ry-plaque"
                      onClick={async () => {
                        await api.resetConfig();
                        setStatusMsg("Configuration reset to defaults.");
                        setTimeout(() => setStatusMsg(null), 3500);
                      }}
                    >
                      <RotateCcw size={13} /> Reset
                    </button>
                  }
                />
                <SettingRow
                  title="Quit Tecton Cleanly"
                  description="Restores the Windows taskbar, unregisters the AppBar, and restores minimized windows."
                  control={
                    <button
                      type="button"
                      className="ry-plaque"
                      style={{ borderColor: "var(--jasper)", color: "var(--jasper)" }}
                      onClick={() => api.quitTecton()}
                    >
                      <Power size={13} /> Quit Tecton
                    </button>
                  }
                />
              </div>

              <SectionHead
                index="06.2"
                title="Tecton Doctor"
                tag="Checks"
                showTag={config.theme.showSubtitles}
                right={
                  <button
                    type="button"
                    className="ry-plaque"
                    onClick={() => api.runDoctorChecks().then(setDoctor)}
                  >
                    <RefreshCw size={12} /> Re-run Doctor
                  </button>
                }
              />
              <div className="ry-slab">
                {doctor.map((chk) => (
                  <div key={chk.id} className="ry-setting-row">
                    <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                      {chk.status === "ok" ? (
                        <CheckCircle2 size={15} className="ry-mineral-jade" />
                      ) : chk.status === "warn" ? (
                        <AlertTriangle size={15} className="ry-mineral-amber" />
                      ) : (
                        <XCircle size={15} className="ry-mineral-jasper" />
                      )}
                      <div>
                        <div style={{ fontWeight: 500 }}>{chk.label}</div>
                        <div className="ry-mono" style={{ fontSize: 11, color: "var(--fg3)" }}>
                          {chk.detail}
                        </div>
                      </div>
                    </div>
                    <span
                      className={`ry-mono ${
                        chk.status === "ok"
                          ? "ry-mineral-jade"
                          : chk.status === "warn"
                          ? "ry-mineral-amber"
                          : "ry-mineral-jasper"
                      }`}
                      style={{ fontSize: 10.5, fontWeight: 600 }}
                    >
                      {chk.status.toUpperCase()}
                    </span>
                  </div>
                ))}
              </div>

              <SectionHead
                index="06.3"
                title="CLI Commands (tecton)"
                tag="Shell"
                showTag={config.theme.showSubtitles}
              />
              <div
                className="ry-slab ry-mono"
                style={{ padding: 14, fontSize: 11.5, lineHeight: 1.8, color: "var(--fg2)" }}
              >
                <div>tecton status                                  # shell and config status</div>
                <div>tecton style lithic|material|adwaita|fluent    # switch design live</div>
                <div>tecton theme dark|light                        # toggle dark/light mode</div>
                <div>tecton color signature|wallpaper               # switch palette source</div>
                <div>tecton doctor                                  # system diagnostics</div>
                <div>tecton start / stop                            # start or stop cleanly</div>
              </div>
            </>
          )}
        </main>
      </div>

      {/* Live Undo Placard */}
      {undoEntry && (
        <div className="ry-undo-placard">
          <span style={{ fontSize: 12 }}>
            Applied: <strong>{undoEntry.label}</strong>
          </span>
          <button
            type="button"
            className="ry-plaque gold"
            style={{ padding: "5px 10px", fontSize: 11 }}
            onClick={handleUndo}
          >
            <Undo2 size={12} /> Undo
          </button>
          <button
            type="button"
            className="ry-plaque quiet"
            style={{ padding: 4 }}
            onClick={() => setUndoEntry(null)}
          >
            <X size={13} />
          </button>
        </div>
      )}
    </div>
  );
}
