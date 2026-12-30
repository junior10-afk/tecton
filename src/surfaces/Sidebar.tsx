import { useMemo } from "react";
import {
  Clock,
  EyeOff,
  HardDrive,
  LayoutGrid,
  Lock,
  Moon,
  Palette,
  Play,
  Power,
  Settings,
  SkipBack,
  SkipForward,
  Sun,
  Tag,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { api } from "../lib/ipc";
import { formatUptime } from "../lib/theme";
import type { TectonConfig, SystemStats } from "../lib/types";

export function Sidebar({
  config,
  stats,
  onConfigChange,
}: {
  config: TectonConfig;
  stats: SystemStats | null;
  onConfigChange: (next: TectonConfig) => void;
}) {
  const today = new Date();
  const calendar = useMemo(() => {
    const year = today.getFullYear();
    const month = today.getMonth();
    const first = new Date(year, month, 1);
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    const offset = (first.getDay() + 6) % 7;
    const cells: (number | null)[] = Array(offset).fill(null);
    for (let d = 1; d <= daysInMonth; d++) cells.push(d);
    return {
      label: today.toLocaleDateString("en-US", { month: "long", year: "numeric" }),
      day: today.getDate(),
      cells,
    };
  }, [today.toDateString()]);

  const patch = (fn: (c: TectonConfig) => TectonConfig) => {
    onConfigChange(fn(config));
  };

  return (
    <aside className="ry-sidebar-root">
      <div className="ry-sidebar-frame ry-window-cut">
        {/* Header */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div>
            <div style={{ fontWeight: 600, fontSize: 14 }}>Control Center</div>
            <div className="ry-mono" style={{ fontSize: 10.5, color: "var(--fg3)" }}>
              {stats?.hostname ?? "WINDOWS"} · {config.theme.design.toUpperCase()}
            </div>
          </div>
          <button
            type="button"
            className="ry-plaque quiet"
            style={{ padding: 6 }}
            onClick={() => api.hideSurface("sidebar")}
            title="Close (Alt+C)"
          >
            <X size={15} />
          </button>
        </div>

        <div className="ry-tick-ruler" />

        {/* Quick Toggles Grid */}
        <div className="ry-quick-grid">
          <button
            type="button"
            className={`ry-quick-tile ${config.theme.dark ? "on" : ""}`}
            onClick={() =>
              patch((c) => ({ ...c, theme: { ...c.theme, dark: !c.theme.dark } }))
            }
          >
            {config.theme.dark ? <Moon size={16} /> : <Sun size={16} />}
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>
                {config.theme.dark ? "Dark Mode" : "Light Mode"}
              </div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>Appearance</div>
            </div>
          </button>

          <button
            type="button"
            className={`ry-quick-tile ${
              config.theme.colorSource === "wallpaper" ? "on" : ""
            }`}
            onClick={() =>
              patch((c) => ({
                ...c,
                theme: {
                  ...c.theme,
                  colorSource:
                    c.theme.colorSource === "wallpaper" ? "signature" : "wallpaper",
                },
              }))
            }
          >
            <Palette size={16} />
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>
                {config.theme.colorSource === "wallpaper" ? "Wallpaper" : "Tecton"}
              </div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>Palette</div>
            </div>
          </button>

          <button
            type="button"
            className={`ry-quick-tile ${config.tiling.enabled ? "on" : ""}`}
            onClick={() =>
              patch((c) => ({
                ...c,
                tiling: { ...c.tiling, enabled: !c.tiling.enabled },
              }))
            }
          >
            <LayoutGrid size={16} />
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>Tiling WM</div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>{config.tiling.layout}</div>
            </div>
          </button>

          <button
            type="button"
            className={`ry-quick-tile ${config.bar.hideWindowsTaskbar ? "on" : ""}`}
            onClick={() =>
              patch((c) => ({
                ...c,
                bar: { ...c.bar, hideWindowsTaskbar: !c.bar.hideWindowsTaskbar },
              }))
            }
          >
            <EyeOff size={16} />
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>Win Taskbar</div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>
                {config.bar.hideWindowsTaskbar ? "Hidden" : "Visible"}
              </div>
            </div>
          </button>

          <button
            type="button"
            className={`ry-quick-tile ${config.clock.enabled ? "on" : ""}`}
            onClick={() =>
              patch((c) => ({
                ...c,
                clock: { ...c.clock, enabled: !c.clock.enabled },
              }))
            }
          >
            <Clock size={16} />
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>Desktop Clock</div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>{config.clock.style}</div>
            </div>
          </button>

          <button
            type="button"
            className={`ry-quick-tile ${config.theme.showSubtitles ? "on" : ""}`}
            onClick={() =>
              patch((c) => ({
                ...c,
                theme: {
                  ...c.theme,
                  showSubtitles: !c.theme.showSubtitles,
                },
              }))
            }
          >
            <Tag size={16} />
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>Section Tags</div>
              <div style={{ fontSize: 10.5, opacity: 0.72 }}>
                {config.theme.showSubtitles ? "Shown" : "Hidden"}
              </div>
            </div>
          </button>
        </div>

        {/* Volume + Media Slab */}
        <div className="ry-slab" style={{ padding: 13, display: "flex", flexDirection: "column", gap: 12 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <button
              type="button"
              className="ry-plaque"
              style={{ padding: 7 }}
              onClick={() => api.toggleMute()}
              title="Mute / Unmute"
            >
              {stats?.muted ? (
                <VolumeX size={15} className="ry-mineral-jasper" />
              ) : (
                <Volume2 size={15} className="ry-mineral-lapis" />
              )}
            </button>
            <input
              type="range"
              min={0}
              max={100}
              value={stats?.volume ?? 50}
              className="ry-slider"
              style={{ flex: 1, width: "auto" }}
              onChange={(e) => api.setVolume(Number(e.target.value))}
            />
            <span className="ry-mono" style={{ width: 36, textAlign: "right", fontSize: 11 }}>
              {stats?.muted ? "0%" : `${stats?.volume ?? 50}%`}
            </span>
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              paddingTop: 8,
              borderTop: "1px solid var(--vein)",
            }}
          >
            <div>
              <div style={{ fontSize: 12, fontWeight: 600 }}>Media Controls</div>
              <div style={{ fontSize: 11, color: "var(--fg3)" }}>Windows Transport</div>
            </div>
            <div style={{ display: "flex", gap: 6 }}>
              <button
                type="button"
                className="ry-plaque"
                style={{ padding: "6px 9px" }}
                onClick={() => api.mediaControl("prev")}
              >
                <SkipBack size={13} />
              </button>
              <button
                type="button"
                className="ry-plaque gold"
                style={{ padding: "6px 11px" }}
                onClick={() => api.mediaControl("play-pause")}
              >
                <Play size={13} />
              </button>
              <button
                type="button"
                className="ry-plaque"
                style={{ padding: "6px 9px" }}
                onClick={() => api.mediaControl("next")}
              >
                <SkipForward size={13} />
              </button>
            </div>
          </div>
        </div>

        {/* Live Telemetry Slab */}
        {stats && (
          <div className="ry-slab" style={{ padding: 13, display: "flex", flexDirection: "column", gap: 9 }}>
            <div
              style={{
                display: "flex",
                justifyContent: "space-between",
                fontSize: 11,
                color: "var(--fg3)",
              }}
              className="ry-mono"
            >
              <span>TELEMETRY</span>
              <span>UP {formatUptime(stats.uptimeSeconds)}</span>
            </div>

            {[
              {
                label: "CPU",
                val: `${Math.round(stats.cpuPercent)}%`,
                pct: stats.cpuPercent,
                color: "var(--jade)",
              },
              {
                label: "RAM",
                val: `${stats.ramUsedGb} / ${stats.ramTotalGb} GB`,
                pct: stats.ramPercent,
                color: "var(--lapis)",
              },
              {
                label: "DISK C:",
                val: `${stats.diskUsedGb} / ${stats.diskTotalGb} GB`,
                pct: stats.diskPercent,
                color: "var(--amber)",
              },
            ].map((m) => (
              <div key={m.label}>
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    fontSize: 11,
                    marginBottom: 4,
                  }}
                >
                  <span style={{ color: "var(--fg2)", fontWeight: 500 }}>{m.label}</span>
                  <span className="ry-mono" style={{ color: "var(--fg3)" }}>
                    {m.val}
                  </span>
                </div>
                <div
                  style={{
                    height: 5,
                    background: "var(--field)",
                    overflow: "hidden",
                    borderRadius: "var(--radius-pill)",
                  }}
                >
                  <div
                    style={{
                      width: `${Math.min(100, Math.max(2, m.pct))}%`,
                      height: "100%",
                      background: m.color,
                      transition: "width 300ms var(--ease)",
                    }}
                  />
                </div>
              </div>
            ))}
          </div>
        )}

        {/* Mini Calendar */}
        <div className="ry-slab" style={{ padding: 13 }}>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              marginBottom: 8,
              fontSize: 12,
              fontWeight: 600,
            }}
          >
            <span>{calendar.label}</span>
            <HardDrive size={13} style={{ color: "var(--fg3)" }} />
          </div>
          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(7, 1fr)",
              gap: 3,
              textAlign: "center",
              fontFamily: "var(--font-mono)",
              fontSize: 10.5,
            }}
          >
            {["M", "T", "W", "T", "F", "S", "S"].map((d, i) => (
              <div key={i} style={{ color: "var(--fg3)", paddingBottom: 3 }}>
                {d}
              </div>
            ))}
            {calendar.cells.map((day, idx) => {
              const isToday = day === calendar.day;
              return (
                <div
                  key={idx}
                  style={{
                    padding: "4px 0",
                    borderRadius: "var(--radius-control)",
                    background: isToday ? "var(--sel)" : "transparent",
                    color: isToday ? "var(--on-sel)" : day ? "var(--fg2)" : "transparent",
                    fontWeight: isToday ? 700 : 400,
                  }}
                >
                  {day ?? "."}
                </div>
              );
            })}
          </div>
        </div>

        {/* Footer Actions */}
        <div style={{ display: "flex", gap: 6, marginTop: "auto" }}>
          <button
            type="button"
            className="ry-plaque gold"
            style={{ flex: 1 }}
            onClick={() => {
              api.hideSurface("sidebar");
              api.openSurface("settings");
            }}
          >
            <Settings size={13} /> Settings
          </button>
          <button
            type="button"
            className="ry-plaque"
            title="Lock Windows"
            onClick={() => api.runPowerAction("lock")}
          >
            <Lock size={13} />
          </button>
          <button
            type="button"
            className="ry-plaque"
            title="Sleep"
            onClick={() => api.runPowerAction("sleep")}
          >
            <Moon size={13} />
          </button>
          <button
            type="button"
            className="ry-plaque"
            title="Quit Tecton"
            onClick={() => api.quitTecton()}
          >
            <Power size={13} className="ry-mineral-jasper" />
          </button>
        </div>
      </div>
    </aside>
  );
}
