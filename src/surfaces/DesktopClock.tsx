import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { formatClock } from "../lib/theme";
import type { TectonConfig } from "../lib/types";

export function DesktopClock({ config }: { config: TectonConfig }) {
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(id);
  }, []);

  const clock = formatClock(now, config.bar.clock24h);
  const dateEn = now.toLocaleDateString("en-US", {
    weekday: "long",
    day: "numeric",
    month: "long",
  });
  const shortCode = `W${String(
    Math.ceil(
      ((now.getTime() - new Date(now.getFullYear(), 0, 1).getTime()) / 86400000 +
        new Date(now.getFullYear(), 0, 1).getDay() +
        1) /
        7
    )
  ).padStart(2, "0")} · ${now.getFullYear()}`;

  const align =
    config.clock.position === "top-right"
      ? "flex-end"
      : config.clock.position === "top-center" || config.clock.position === "center"
      ? "center"
      : "flex-start";

  const onDrag = () => {
    if (!config.clock.clickThrough) {
      getCurrentWindow().startDragging().catch(() => {});
    }
  };

  return (
    <div
      className="ry-clock-root"
      style={{
        alignItems: align,
        textAlign: align === "flex-end" ? "right" : align === "center" ? "center" : "left",
        opacity: config.clock.opacity,
        cursor: config.clock.clickThrough ? "default" : "grab",
      }}
      onMouseDown={onDrag}
    >
      {config.clock.style === "monolith" ? (
        <div style={{ display: "flex", alignItems: "flex-end", gap: 18 }}>
          <div className="ry-clock-digits ry-mono" style={{ fontSize: 78, fontWeight: 400 }}>
            {clock.time}
          </div>
          <div
            style={{
              display: "flex",
              flexDirection: "column",
              paddingBottom: 10,
              gap: 4,
              borderLeft: "2px solid var(--gold)",
              paddingLeft: 12,
            }}
          >
            <span style={{ fontSize: 16, fontWeight: 600, color: "var(--fg)" }}>
              {dateEn}
            </span>
            <span className="ry-mono" style={{ fontSize: 11, color: "var(--gold-ink)" }}>
              {shortCode}
            </span>
          </div>
        </div>
      ) : config.clock.style === "minimal" ? (
        <>
          <div className="ry-clock-digits" style={{ fontSize: 74, fontWeight: 200 }}>
            {clock.time}
          </div>
          <div className="ry-clock-date">{dateEn}</div>
        </>
      ) : (
        /* Editorial Tecton style */
        <>
          <div style={{ display: "flex", alignItems: "baseline", gap: 12 }}>
            <span className="ry-clock-digits">{clock.time}</span>
            <span
              className="ry-mono"
              style={{
                fontSize: 18,
                color: "var(--gold-ink)",
                fontWeight: 500,
                textShadow: "0 2px 12px rgba(0,0,0,0.6)",
              }}
            >
              {clock.ampm || `:${clock.seconds}`}
            </span>
          </div>
          <div className="ry-clock-date">
            {dateEn}
            {config.theme.showSubtitles && (
              <span style={{ marginLeft: 12, color: "var(--gold-ink)" }}>
                · {shortCode}
              </span>
            )}
          </div>
        </>
      )}

      {config.clock.showMotto && (
        <div
          className="ry-mono"
          style={{
            marginTop: 10,
            fontSize: 10.5,
            letterSpacing: "0.18em",
            color: "var(--fg3)",
            textShadow: "0 2px 8px rgba(0,0,0,0.7)",
          }}
        >
          BUILT FOR WINDOWS · TECTON
        </div>
      )}
    </div>
  );
}
