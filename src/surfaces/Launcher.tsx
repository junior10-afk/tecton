import { useEffect, useMemo, useRef, useState } from "react";
import {
  AppWindow,
  Calculator,
  Command,
  CornerDownLeft,
  LayoutGrid,
  Lock,
  Moon,
  Palette,
  Power,
  RotateCcw,
  Search,
  Settings,
  Sparkles,
} from "lucide-react";
import { api, onSurfaceOpened } from "../lib/ipc";
import type { DesignStyle, LauncherItem, TectonConfig } from "../lib/types";

interface BuiltinAction {
  id: string;
  name: string;
  subtitle: string;
  kind: "tecton" | "system";
  keywords: string;
  run: () => Promise<void> | void;
}

function tryEvalMath(expr: string): string | null {
  const cleaned = expr.trim().replace(/^=\s*/, "");
  if (!cleaned || !/^[0-9+\-*/().,\s%^]+$/.test(cleaned)) return null;
  if (!/[+\-*/%^]/.test(cleaned)) return null;
  try {
    const jsExpr = cleaned.replace(/,/g, ".").replace(/\^/g, "**");
    const val = Function(`"use strict"; return (${jsExpr});`)();
    if (typeof val === "number" && Number.isFinite(val)) {
      return Number.isInteger(val) ? String(val) : String(Number(val.toFixed(6)));
    }
  } catch {
    return null;
  }
  return null;
}

export function Launcher({ config }: { config: TectonConfig }) {
  const [query, setQuery] = useState("");
  const [apps, setApps] = useState<LauncherItem[]>([]);
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    api.getLauncherItems().then(setApps).catch(() => {});
    const unlistenPromise = onSurfaceOpened((label) => {
      if (label === "launcher") {
        setQuery("");
        setSelected(0);
        setTimeout(() => inputRef.current?.focus(), 30);
      }
    });
    return () => {
      unlistenPromise.then((u) => u());
    };
  }, []);

  const setStyle = async (design: DesignStyle) => {
    await api.updateConfig({
      ...config,
      theme: { ...config.theme, design },
    });
    await api.hideSurface("launcher");
  };

  const builtinActions: BuiltinAction[] = useMemo(
    () => [
      {
        id: "cmd:settings",
        name: "Open Tecton Settings",
        subtitle: "Appearance, Top Bar, Wallpaper, Tiling, System",
        kind: "tecton",
        keywords: "settings preferences hub tecton config",
        run: async () => {
          await api.hideSurface("launcher");
          await api.openSurface("settings");
        },
      },
      {
        id: "cmd:sidebar",
        name: "Open Control Center",
        subtitle: "Quick toggles, volume, media, telemetry, calendar",
        kind: "tecton",
        keywords: "sidebar control center quick toggles",
        run: async () => {
          await api.hideSurface("launcher");
          await api.openSurface("sidebar");
        },
      },
      {
        id: "cmd:tile",
        name: "Tile Active Workspace",
        subtitle: `Current layout: ${config.tiling.layout}`,
        kind: "tecton",
        keywords: "tile tiling windows bsp master stack columns",
        run: async () => {
          await api.hideSurface("launcher");
          await api.tileNow();
        },
      },
      {
        id: "cmd:restore",
        name: "Restore All Windows",
        subtitle: "Bring back all windows across workspaces 1–5",
        kind: "tecton",
        keywords: "restore windows workspaces",
        run: async () => {
          await api.hideSurface("launcher");
          await api.restoreWindows();
        },
      },
      {
        id: "cmd:toggle-dark",
        name: config.theme.dark ? "Switch to Light Mode" : "Switch to Dark Mode",
        subtitle: "Instant switch across every Tecton surface",
        kind: "tecton",
        keywords: "dark light theme mode appearance",
        run: async () => {
          await api.updateConfig({
            ...config,
            theme: { ...config.theme, dark: !config.theme.dark },
          });
          await api.hideSurface("launcher");
        },
      },
      {
        id: "cmd:toggle-color-source",
        name:
          config.theme.colorSource === "wallpaper"
            ? "Colors: Tecton Signature"
            : "Colors: Dynamic (Wallpaper)",
        subtitle: "Toggle between signature palette and wallpaper extraction",
        kind: "tecton",
        keywords: "colors palette wallpaper dynamic theme",
        run: async () => {
          await api.updateConfig({
            ...config,
            theme: {
              ...config.theme,
              colorSource:
                config.theme.colorSource === "wallpaper" ? "signature" : "wallpaper",
            },
          });
          await api.hideSurface("launcher");
        },
      },
      ...(["lithic", "material", "adwaita", "fluent"] as DesignStyle[]).map((st) => ({
        id: `cmd:style:${st}`,
        name: `Style: ${st[0].toUpperCase()}${st.slice(1)}`,
        subtitle: "Apply this visual language immediately",
        kind: "tecton" as const,
        keywords: `style design theme ${st}`,
        run: () => setStyle(st),
      })),
      {
        id: "sys:lock",
        name: "Lock Windows",
        subtitle: "LockWorkStation",
        kind: "system",
        keywords: "lock session windows",
        run: async () => {
          await api.hideSurface("launcher");
          await api.runPowerAction("lock");
        },
      },
      {
        id: "sys:sleep",
        name: "Sleep",
        subtitle: "Suspend this PC",
        kind: "system",
        keywords: "sleep suspend standby",
        run: async () => {
          await api.hideSurface("launcher");
          await api.runPowerAction("sleep");
        },
      },
      {
        id: "sys:restart",
        name: "Restart Windows",
        subtitle: "Immediate reboot",
        kind: "system",
        keywords: "restart reboot",
        run: async () => {
          await api.hideSurface("launcher");
          await api.runPowerAction("restart");
        },
      },
      {
        id: "sys:shutdown",
        name: "Shut Down",
        subtitle: "Power off this PC",
        kind: "system",
        keywords: "shutdown power off",
        run: async () => {
          await api.hideSurface("launcher");
          await api.runPowerAction("shutdown");
        },
      },
    ],
    [config]
  );

  const mathResult = useMemo(() => tryEvalMath(query), [query]);

  const results = useMemo(() => {
    const q = query.trim().toLowerCase();
    const onlyCmd = q.startsWith(">");
    const term = onlyCmd ? q.slice(1).trim() : q;

    type Unified =
      | { type: "math"; id: string; name: string; subtitle: string }
      | { type: "action"; action: BuiltinAction }
      | { type: "app"; app: LauncherItem };

    const list: Unified[] = [];

    if (mathResult !== null) {
      list.push({
        type: "math",
        id: "math:result",
        name: `= ${mathResult}`,
        subtitle: `Copy result of "${query.trim()}" to clipboard`,
      });
    }

    const matchText = (hay: string) =>
      !term || term.split(/\s+/).every((part) => hay.includes(part));

    if (!onlyCmd) {
      for (const app of apps) {
        if (matchText(`${app.name.toLowerCase()} ${app.keywords}`)) {
          list.push({ type: "app", app });
        }
      }
    }

    for (const action of builtinActions) {
      if (matchText(`${action.name.toLowerCase()} ${action.keywords}`)) {
        list.push({ type: "action", action });
      }
    }

    return list.slice(0, 36);
  }, [query, apps, builtinActions, mathResult]);

  useEffect(() => {
    setSelected(0);
  }, [query]);

  const executeItem = async (idx: number) => {
    const item = results[idx];
    if (!item) return;
    if (item.type === "math") {
      if (mathResult) {
        await navigator.clipboard.writeText(mathResult).catch(() => {});
      }
      await api.hideSurface("launcher");
    } else if (item.type === "action") {
      await item.action.run();
    } else {
      await api.launchApp(item.app.target);
    }
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.hideSurface("launcher");
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setSelected((s) => Math.min(s + 1, Math.max(0, results.length - 1)));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSelected((s) => Math.max(0, s - 1));
      } else if (e.key === "Enter") {
        e.preventDefault();
        executeItem(selected);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [results, selected]);

  return (
    <div className="ry-launcher-root">
      <div className="ry-launcher-frame ry-window-cut">
        <div className="ry-launcher-input-row">
          <Search size={18} style={{ color: "var(--gold-ink)", flexShrink: 0 }} />
          <input
            ref={inputRef}
            autoFocus
            className="ry-launcher-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Launch an app, calculate (24*17), or > Tecton command..."
          />
          <span className="ry-kbd">ESC</span>
        </div>

        <div className="ry-tick-ruler" />

        <div className="ry-launcher-list">
          {results.length === 0 ? (
            <div
              style={{
                padding: 32,
                textAlign: "center",
                color: "var(--fg3)",
                fontFamily: "var(--font-mono)",
                fontSize: 12,
              }}
            >
              No results for "{query}"
            </div>
          ) : (
            results.map((item, idx) => {
              const isSel = idx === selected;
              let title = "";
              let subtitle = "";
              let badge = "";
              let icon = <AppWindow size={15} />;

              if (item.type === "math") {
                title = item.name;
                subtitle = item.subtitle;
                badge = "CALC";
                icon = <Calculator size={15} className="ry-mineral-amber" />;
              } else if (item.type === "action") {
                title = item.action.name;
                subtitle = item.action.subtitle;
                badge = item.action.kind === "tecton" ? "TECTON" : "SYSTEM";
                if (item.action.id.includes("style")) icon = <Palette size={15} />;
                else if (item.action.id.includes("tile")) icon = <LayoutGrid size={15} />;
                else if (item.action.id.includes("settings")) icon = <Settings size={15} />;
                else if (item.action.id.includes("lock")) icon = <Lock size={15} />;
                else if (item.action.id.includes("sleep")) icon = <Moon size={15} />;
                else if (item.action.id.includes("restore")) icon = <RotateCcw size={15} />;
                else if (item.action.kind === "system") icon = <Power size={15} />;
                else icon = <Sparkles size={15} />;
              } else {
                title = item.app.name;
                subtitle = item.app.subtitle;
                badge = "APP";
              }

              return (
                <button
                  key={item.type === "app" ? item.app.id : item.type === "action" ? item.action.id : item.id}
                  type="button"
                  className={`ry-launcher-row ${isSel ? "selected" : ""}`}
                  onMouseEnter={() => setSelected(idx)}
                  onClick={() => executeItem(idx)}
                >
                  <div style={{ display: "flex", alignItems: "center", gap: 11, minWidth: 0 }}>
                    <span
                      style={{
                        display: "inline-flex",
                        alignItems: "center",
                        justifyContent: "center",
                        width: 28,
                        height: 28,
                        background: isSel ? "var(--sel)" : "var(--field)",
                        color: isSel ? "var(--on-sel)" : "var(--fg2)",
                        borderRadius: "var(--radius-control)",
                        flexShrink: 0,
                      }}
                    >
                      {icon}
                    </span>
                    <div style={{ minWidth: 0 }}>
                      <div
                        style={{
                          fontWeight: 500,
                          fontSize: 13,
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {title}
                      </div>
                      <div
                        style={{
                          fontSize: 11,
                          opacity: 0.72,
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {subtitle}
                      </div>
                    </div>
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <span
                      className="ry-mono"
                      style={{ fontSize: 10, opacity: 0.7, letterSpacing: "0.06em" }}
                    >
                      {badge}
                    </span>
                    {isSel && <CornerDownLeft size={13} />}
                  </div>
                </button>
              );
            })
          )}
        </div>

        <div className="ry-launcher-footer">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
            <Command size={11} /> Type <strong style={{ color: "var(--fg)" }}>&gt;</strong> for Tecton commands
          </span>
          <span>
            {apps.length} apps indexed · {results.length} shown
          </span>
        </div>
      </div>
    </div>
  );
}
