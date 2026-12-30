import { useEffect, useState } from "react";
import {
  Battery,
  BatteryCharging,
  Cpu,
  LayoutGrid,
  Pause,
  Settings,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  Volume2,
  VolumeX,
} from "lucide-react";
import { TectonMark } from "../components/Controls";
import { api } from "../lib/ipc";
import { formatClock } from "../lib/theme";
import type { TectonConfig, SystemStats, TilingStateSnapshot } from "../lib/types";

export function TopBar({
  config,
  stats,
  tiling,
}: {
  config: TectonConfig;
  stats: SystemStats | null;
  tiling: TilingStateSnapshot | null;
}) {
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(id);
  }, []);

  const clock = formatClock(now, config.bar.clock24h);
  const dateLabel = now.toLocaleDateString("en-US", {
    weekday: "short",
    day: "2-digit",
    month: "short",
  });

  const workspaces = tiling?.workspaces ?? [
    { id: 1, active: true, windowCount: 0, windows: [] },
    { id: 2, active: false, windowCount: 0, windows: [] },
    { id: 3, active: false, windowCount: 0, windows: [] },
    { id: 4, active: false, windowCount: 0, windows: [] },
    { id: 5, active: false, windowCount: 0, windows: [] },
  ];

  return (
    <header className={`ry-bar-shell ${config.bar.floating ? "floating" : ""}`}>
      {/* LEFT: Tecton mark + Workspaces + Active Window */}
      <div className="ry-bar-left">
        <button
          type="button"
          className="ry-brand-btn"
          title="Open Launcher (Alt+Space)"
          onClick={() => api.toggleSurface("launcher")}
        >
          <TectonMark size={16} />
          <span className="ry-mono" style={{ fontSize: 11, letterSpacing: "0.08em" }}>
            TECTON
          </span>
        </button>

        {config.bar.showWorkspaces && (
          <nav className="ry-ws-strip" aria-label="Workspaces">
            {workspaces.map((ws) => (
              <button
                key={ws.id}
                type="button"
                className={`ry-ws-btn ${ws.active ? "active" : ""} ${
                  ws.windowCount > 0 ? "occupied" : ""
                }`}
                title={`Workspace ${ws.id} (${ws.windowCount} windows) — Alt+${ws.id}`}
                onClick={() => api.switchWs(ws.id)}
              >
                <span>{ws.id}</span>
                {ws.windowCount > 0 && !ws.active && <span className="ry-ws-dot" />}
              </button>
            ))}
          </nav>
        )}

        {config.bar.showActiveWindow && (
          <div className="ry-active-title" title={tiling?.activeWindowTitle ?? "Desktop"}>
            <span style={{ color: "var(--fg3)", marginRight: 6 }}>
              {tiling?.activeWindowProcess
                ? tiling.activeWindowProcess.replace(/\.exe$/i, "")
                : "Windows"}
            </span>
            <span>{tiling?.activeWindowTitle || "Desktop"}</span>
          </div>
        )}
      </div>

      {/* CENTER: Clock + Date */}
      <div className="ry-bar-center">
        <button
          type="button"
          className="ry-bar-chip"
          style={{ gap: 8, padding: "0 12px" }}
          title="Open Control Center (Alt+C)"
          onClick={() => api.toggleSurface("sidebar")}
        >
          <span style={{ color: "var(--fg3)" }}>{dateLabel}</span>
          <span
            className="ry-mono"
            style={{ color: "var(--fg)", fontWeight: 600, fontSize: 12 }}
          >
            {clock.time}
            {clock.ampm && (
              <span style={{ fontSize: 10, marginLeft: 3, color: "var(--fg3)" }}>
                {clock.ampm}
              </span>
            )}
          </span>
        </button>
      </div>

      {/* RIGHT: Media, Telemetry, Volume, Battery, Tiling, Sidebar, Settings */}
      <div className="ry-bar-right">
        {config.bar.showMedia && (
          <div className="ry-bar-chip" style={{ gap: 2, padding: "0 5px" }}>
            <button
              type="button"
              style={{ padding: "2px 4px", color: "var(--fg2)" }}
              title="Previous track"
              onClick={() => api.mediaControl("prev")}
            >
              <SkipBack size={12} />
            </button>
            <button
              type="button"
              style={{ padding: "2px 4px", color: "var(--gold-ink)" }}
              title="Play / Pause"
              onClick={() => api.mediaControl("play-pause")}
            >
              <Pause size={12} />
            </button>
            <button
              type="button"
              style={{ padding: "2px 4px", color: "var(--fg2)" }}
              title="Next track"
              onClick={() => api.mediaControl("next")}
            >
              <SkipForward size={12} />
            </button>
          </div>
        )}

        {config.bar.showTelemetry && stats && (
          <button
            type="button"
            className="ry-bar-chip ry-mono"
            style={{ fontSize: 10.5 }}
            title={`CPU ${stats.cpuPercent}% · RAM ${stats.ramUsedGb}/${stats.ramTotalGb} GB`}
            onClick={() => api.toggleSurface("sidebar")}
          >
            <Cpu size={12} className="ry-mineral-jade" />
            <span>{Math.round(stats.cpuPercent)}%</span>
            <span style={{ color: "var(--vein)" }}>|</span>
            <span>{Math.round(stats.ramPercent)}%</span>
          </button>
        )}

        {stats && (
          <button
            type="button"
            className="ry-bar-chip ry-mono"
            style={{ fontSize: 10.5 }}
            title="Click to mute / unmute"
            onClick={() => api.toggleMute()}
          >
            {stats.muted ? (
              <VolumeX size={13} className="ry-mineral-jasper" />
            ) : (
              <Volume2 size={13} className="ry-mineral-lapis" />
            )}
            <span>{stats.muted ? "MUTE" : `${stats.volume}%`}</span>
          </button>
        )}

        {config.bar.showBattery && stats && stats.batteryPercent !== null && (
          <div className="ry-bar-chip ry-mono" style={{ fontSize: 10.5 }}>
            {stats.batteryCharging ? (
              <BatteryCharging size={13} className="ry-mineral-jade" />
            ) : (
              <Battery
                size={13}
                className={
                  stats.batteryPercent < 20 ? "ry-mineral-jasper" : "ry-mineral-amber"
                }
              />
            )}
            <span>{stats.batteryPercent}%</span>
          </div>
        )}

        <button
          type="button"
          className="ry-bar-chip"
          title="Tile active workspace (Alt+Shift+T)"
          onClick={() => api.tileNow()}
          style={{
            borderColor: config.tiling.enabled ? "var(--sel)" : "var(--vein)",
            color: config.tiling.enabled ? "var(--gold-ink)" : "var(--fg3)",
          }}
        >
          <LayoutGrid size={13} />
        </button>

        <button
          type="button"
          className="ry-bar-chip"
          title="Control Center (Alt+C)"
          onClick={() => api.toggleSurface("sidebar")}
        >
          <SlidersHorizontal size={13} />
        </button>

        <button
          type="button"
          className="ry-bar-chip"
          title="Tecton Settings (Alt+,)"
          onClick={() => api.openSurface("settings")}
        >
          <Settings size={13} />
        </button>
      </div>
    </header>
  );
}
