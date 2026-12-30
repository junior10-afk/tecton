import type { DesignStyle, TectonConfig, TectonPalette } from "./types";

export function applyThemeToDocument(cfg: TectonConfig, pal: TectonPalette): void {
  const root = document.documentElement;
  root.dataset.style = cfg.theme.design;
  root.dataset.mode = cfg.theme.dark ? "dark" : "light";
  root.dataset.contrast = cfg.theme.highContrast ? "high" : "standard";
  root.dataset.reducedMotion = cfg.theme.reducedMotion ? "true" : "false";

  const vars: Record<string, string> = {
    "--ground": pal.ground,
    "--stone1": pal.stone1,
    "--stone2": pal.stone2,
    "--slab": pal.slab,
    "--stone3": pal.stone3,
    "--stone4": pal.stone4,
    "--field": pal.field,
    "--vein": pal.vein,
    "--edge": pal.edge,
    "--fg": pal.fg,
    "--fg2": pal.fg2,
    "--fg3": pal.fg3,
    "--sel": pal.sel,
    "--on-sel": pal.onSel,
    "--container": pal.container,
    "--container-ink": pal.containerInk,
    "--gold": pal.gold,
    "--gold-ink": pal.goldInk,
    "--on-gold": pal.onGold,
    "--jade": pal.jade,
    "--lapis": pal.lapis,
    "--amber": pal.amber,
    "--jasper": pal.jasper,
    "--scrim": pal.scrim,
  };

  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v);
  }
}

export const DESIGN_STYLE_META: Record<
  DesignStyle,
  { name: string; tag: string; tagline: string; badge: string }
> = {
  lithic: {
    name: "Lithic",
    tag: "01",
    tagline: "45° chamfered corners, engraved slabs, tick rulers, and a single warm accent.",
    badge: "Tecton Original",
  },
  material: {
    name: "Material",
    tag: "02",
    tagline: "Expressive tonal pills, soft elevation, and generous curved geometry.",
    badge: "Expressive",
  },
  adwaita: {
    name: "Adwaita",
    tag: "03",
    tagline: "Clean boxed lists, calm neutral washes, and crisp transitions.",
    badge: "Boxed Lists",
  },
  fluent: {
    name: "Fluent",
    tag: "04",
    tagline: "Refined Windows 11 radii, 1px hairline borders, and layered planes.",
    badge: "Windows Native",
  },
};

export function formatClock(date: Date, use24h: boolean): {
  time: string;
  ampm: string;
  seconds: string;
} {
  const h24 = date.getHours();
  const m = String(date.getMinutes()).padStart(2, "0");
  const s = String(date.getSeconds()).padStart(2, "0");
  if (use24h) {
    return {
      time: `${String(h24).padStart(2, "0")}:${m}`,
      ampm: "",
      seconds: s,
    };
  }
  const ampm = h24 >= 12 ? "PM" : "AM";
  const h12 = h24 % 12 || 12;
  return {
    time: `${String(h12).padStart(2, "0")}:${m}`,
    ampm,
    seconds: s,
  };
}

export function formatUptime(totalSeconds: number): string {
  const d = Math.floor(totalSeconds / 86400);
  const h = Math.floor((totalSeconds % 86400) / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  if (d > 0) return `${d}d ${h}h ${m}m`;
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}
