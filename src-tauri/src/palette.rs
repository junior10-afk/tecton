use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TectonPalette {
    pub source: String,
    pub dark: bool,
    pub high_contrast: bool,
    pub seed_hex: String,
    pub swatches: Vec<String>,
    pub ground: String,
    pub stone1: String,
    pub stone2: String,
    pub slab: String,
    pub stone3: String,
    pub stone4: String,
    pub field: String,
    pub vein: String,
    pub edge: String,
    pub fg: String,
    pub fg2: String,
    pub fg3: String,
    pub sel: String,
    pub on_sel: String,
    pub container: String,
    pub container_ink: String,
    pub gold: String,
    pub gold_ink: String,
    pub on_gold: String,
    pub jade: String,
    pub lapis: String,
    pub amber: String,
    pub jasper: String,
    pub scrim: String,
}

pub fn signature_palette(dark: bool, high_contrast: bool) -> TectonPalette {
    if dark && high_contrast {
        TectonPalette {
            source: "signature".into(),
            dark: true,
            high_contrast: true,
            seed_hex: "#ce5e32".into(),
            swatches: vec![
                "#ce5e32".into(),
                "#ea784c".into(),
                "#7ab8a0".into(),
                "#8aa2d6".into(),
                "#d8ad52".into(),
            ],
            ground: "#060402".into(),
            stone1: "#110d09".into(),
            stone2: "#1b1611".into(),
            slab: "#27211a".into(),
            stone3: "#352e26".into(),
            stone4: "#322b23".into(),
            field: "#3c342b".into(),
            vein: "#5a5045".into(),
            edge: "#8f8478".into(),
            fg: "#faf0e5".into(),
            fg2: "#e3d9ce".into(),
            fg3: "#c2b9ae".into(),
            sel: "#ce5e32".into(),
            on_sel: "#000000".into(),
            container: "#3d2218".into(),
            container_ink: "#ffd8c7".into(),
            gold: "#ce5e32".into(),
            gold_ink: "#ea784c".into(),
            on_gold: "#000000".into(),
            jade: "#7ab8a0".into(),
            lapis: "#8aa2d6".into(),
            amber: "#d8ad52".into(),
            jasper: "#fa6777".into(),
            scrim: "rgba(0, 0, 0, 0.72)".into(),
        }
    } else if dark {
        // Tecton Lithic dark palette
        TectonPalette {
            source: "signature".into(),
            dark: true,
            high_contrast: false,
            seed_hex: "#ce5e32".into(),
            swatches: vec![
                "#ce5e32".into(),
                "#e7774d".into(),
                "#7ab8a0".into(),
                "#8aa2d6".into(),
                "#d8ad52".into(),
            ],
            ground: "#0e0a07".into(),
            stone1: "#17130e".into(),
            stone2: "#211c16".into(),
            slab: "#2e2820".into(),
            stone3: "#39322a".into(),
            stone4: "#352e26".into(),
            field: "#3d352c".into(),
            vein: "#4a4138".into(),
            edge: "#6d6357".into(),
            fg: "#ece2d7".into(),
            fg2: "#cac1b6".into(),
            fg3: "#a69d93".into(),
            sel: "#ce5e32".into(),
            on_sel: "#000000".into(),
            container: "#3b2319".into(),
            container_ink: "#f4ccb9".into(),
            gold: "#ce5e32".into(),
            gold_ink: "#e7774d".into(),
            on_gold: "#000000".into(),
            jade: "#7ab8a0".into(),
            lapis: "#8aa2d6".into(),
            amber: "#d8ad52".into(),
            jasper: "#f16b7d".into(),
            scrim: "rgba(0, 0, 0, 0.62)".into(),
        }
    } else if high_contrast {
        TectonPalette {
            source: "signature".into(),
            dark: false,
            high_contrast: true,
            seed_hex: "#b3471e".into(),
            swatches: vec![
                "#b3471e".into(),
                "#8f3512".into(),
                "#25715c".into(),
                "#3d5f99".into(),
                "#855d00".into(),
            ],
            ground: "#e4dcd2".into(),
            stone1: "#efe8df".into(),
            stone2: "#faf6f0".into(),
            slab: "#ffffff".into(),
            stone3: "#f0e7dc".into(),
            stone4: "#ffffff".into(),
            field: "#e7ddd1".into(),
            vein: "#b3a798".into(),
            edge: "#73675b".into(),
            fg: "#16110c".into(),
            fg2: "#3b3229".into(),
            fg3: "#5c5146".into(),
            sel: "#b3471e".into(),
            on_sel: "#ffffff".into(),
            container: "#f5d7c9".into(),
            container_ink: "#4f1b07".into(),
            gold: "#b3471e".into(),
            gold_ink: "#8f3512".into(),
            on_gold: "#ffffff".into(),
            jade: "#25715c".into(),
            lapis: "#3d5f99".into(),
            amber: "#855d00".into(),
            jasper: "#b8283e".into(),
            scrim: "rgba(20, 14, 10, 0.45)".into(),
        }
    } else {
        // Warm parchment paper Lithic light
        TectonPalette {
            source: "signature".into(),
            dark: false,
            high_contrast: false,
            seed_hex: "#c45026".into(),
            swatches: vec![
                "#c45026".into(),
                "#a33e18".into(),
                "#25715c".into(),
                "#3d5f99".into(),
                "#855d00".into(),
            ],
            ground: "#eae2d8".into(),
            stone1: "#f1ebe2".into(),
            stone2: "#f7f3ec".into(),
            slab: "#fcfaf6".into(),
            stone3: "#ede5da".into(),
            stone4: "#fdfbf8".into(),
            field: "#e5dcd0".into(),
            vein: "#d1c7b9".into(),
            edge: "#9b9082".into(),
            fg: "#1d1711".into(),
            fg2: "#4d443b".into(),
            fg3: "#746a5f".into(),
            sel: "#c45026".into(),
            on_sel: "#ffffff".into(),
            container: "#f3dcd1".into(),
            container_ink: "#59200a".into(),
            gold: "#c45026".into(),
            gold_ink: "#a33e18".into(),
            on_gold: "#ffffff".into(),
            jade: "#25715c".into(),
            lapis: "#3d5f99".into(),
            amber: "#855d00".into(),
            jasper: "#c4384b".into(),
            scrim: "rgba(20, 14, 10, 0.36)".into(),
        }
    }
}

/// Extract dominant accent & neutral hues from a wallpaper image and build a cohesive Lithic tonal ladder.
pub fn palette_from_wallpaper(
    path: &str,
    dark: bool,
    high_contrast: bool,
    tint_strength: f32,
) -> TectonPalette {
    if path.is_empty() || !Path::new(path).exists() {
        return signature_palette(dark, high_contrast);
    }

    let Ok(img) = image::open(path) else {
        return signature_palette(dark, high_contrast);
    };

    // Fast downsample to 64x64 for instant quantization
    let small = img.thumbnail(64, 64).to_rgb8();

    // 24 hue buckets (15 degrees each) weighted by saturation & mid-lightness
    let mut hue_weight = [0.0f64; 24];
    let mut hue_r = [0.0f64; 24];
    let mut hue_g = [0.0f64; 24];
    let mut hue_b = [0.0f64; 24];

    let mut sum_r = 0.0f64;
    let mut sum_g = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut count = 0.0f64;

    for px in small.pixels() {
        let [r, g, b] = px.0;
        sum_r += r as f64;
        sum_g += g as f64;
        sum_b += b as f64;
        count += 1.0;

        let (h, s, l) = rgb_to_hsl(r, g, b);
        if s > 0.14 && l > 0.10 && l < 0.88 {
            let bucket = (((h / 360.0) * 24.0).floor() as usize).min(23);
            // Favor vivid, usable midtones
            let l_factor = 1.0 - ((l - 0.5).abs() * 1.4).min(0.85);
            let w = (s as f64).powf(1.6) * (l_factor as f64);
            hue_weight[bucket] += w;
            hue_r[bucket] += r as f64 * w;
            hue_g[bucket] += g as f64 * w;
            hue_b[bucket] += b as f64 * w;
        }
    }

    let mut ranked: Vec<(usize, f64)> = hue_weight
        .iter()
        .enumerate()
        .filter(|(_, &w)| w > 0.01)
        .map(|(i, &w)| (i, w))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let (accent_h, accent_s) = if let Some(&(best_idx, w)) = ranked.first() {
        let r = (hue_r[best_idx] / w).clamp(0.0, 255.0) as u8;
        let g = (hue_g[best_idx] / w).clamp(0.0, 255.0) as u8;
        let b = (hue_b[best_idx] / w).clamp(0.0, 255.0) as u8;
        let (h, s, _) = rgb_to_hsl(r, g, b);
        (h, s.clamp(0.38, 0.78))
    } else if count > 0.0 {
        let (h, s, _) = rgb_to_hsl(
            (sum_r / count) as u8,
            (sum_g / count) as u8,
            (sum_b / count) as u8,
        );
        (h, s.max(0.35))
    } else {
        (24.0, 0.62)
    };

    // Neutral hue follows the average wallpaper hue subtly
    let neutral_h = if count > 0.0 {
        let (h, _, _) = rgb_to_hsl(
            (sum_r / count) as u8,
            (sum_g / count) as u8,
            (sum_b / count) as u8,
        );
        h
    } else {
        accent_h
    };

    // Collect top 5 distinct swatches for display in Settings
    let mut swatches: Vec<String> = Vec::new();
    for &(idx, w) in ranked.iter().take(5) {
        let r = (hue_r[idx] / w).clamp(0.0, 255.0) as u8;
        let g = (hue_g[idx] / w).clamp(0.0, 255.0) as u8;
        let b = (hue_b[idx] / w).clamp(0.0, 255.0) as u8;
        swatches.push(rgb_hex(r, g, b));
    }
    if swatches.is_empty() {
        swatches.push(hsl_hex(accent_h, accent_s, 0.54));
    }

    let tint = tint_strength.clamp(0.0, 1.0);
    let stone_s = 0.06 + tint * 0.16;
    let ink_s = 0.05 + tint * 0.12;
    let seed_hex = hsl_hex(accent_h, accent_s, if dark { 0.58 } else { 0.44 });

    if dark {
        let hc: f32 = if high_contrast { 0.03 } else { 0.0 };
        let sel_l: f32 = if high_contrast { 0.65 } else { 0.58 };
        let sel = hsl_hex(accent_h, (accent_s + 0.08).min(0.84), sel_l);
        let gold_ink = hsl_hex(accent_h, (accent_s + 0.10).min(0.88), 0.69);
        let on_sel = if relative_luminance_hsl(accent_h, accent_s, sel_l) > 0.34 {
            "#0b0908".to_string()
        } else {
            "#f8f5f0".to_string()
        };

        TectonPalette {
            source: "wallpaper".into(),
            dark: true,
            high_contrast,
            seed_hex,
            swatches,
            ground: hsl_hex(neutral_h, stone_s * 0.9, (0.055 - hc).max(0.025)),
            stone1: hsl_hex(neutral_h, stone_s, (0.085 - hc * 0.6).max(0.05)),
            stone2: hsl_hex(neutral_h, stone_s, (0.118 - hc * 0.4).max(0.08)),
            slab: hsl_hex(neutral_h, stone_s * 1.05, 0.155),
            stone3: hsl_hex(neutral_h, stone_s * 1.1, 0.195),
            stone4: hsl_hex(neutral_h, stone_s * 1.05, 0.18),
            field: hsl_hex(neutral_h, stone_s * 1.1, 0.215),
            vein: hsl_hex(neutral_h, stone_s * 0.95, if high_contrast { 0.34 } else { 0.26 }),
            edge: hsl_hex(neutral_h, stone_s * 0.9, if high_contrast { 0.52 } else { 0.39 }),
            fg: hsl_hex(neutral_h, ink_s, if high_contrast { 0.96 } else { 0.91 }),
            fg2: hsl_hex(neutral_h, ink_s * 0.9, if high_contrast { 0.85 } else { 0.77 }),
            fg3: hsl_hex(neutral_h, ink_s * 0.8, if high_contrast { 0.72 } else { 0.62 }),
            sel: sel.clone(),
            on_sel: on_sel.clone(),
            container: hsl_hex(accent_h, (accent_s * 0.68).clamp(0.24, 0.55), 0.19),
            container_ink: hsl_hex(accent_h, (accent_s * 0.75).clamp(0.30, 0.70), 0.86),
            gold: sel,
            gold_ink,
            on_gold: on_sel,
            jade: "#7ab8a0".into(),
            lapis: "#8aa2d6".into(),
            amber: "#d8ad52".into(),
            jasper: "#f16b7d".into(),
            scrim: "rgba(0, 0, 0, 0.64)".into(),
        }
    } else {
        let sel_l = if high_contrast { 0.37 } else { 0.43 };
        let sel = hsl_hex(accent_h, (accent_s + 0.08).min(0.82), sel_l);
        let gold_ink = hsl_hex(accent_h, (accent_s + 0.10).min(0.84), 0.34);

        TectonPalette {
            source: "wallpaper".into(),
            dark: false,
            high_contrast,
            seed_hex,
            swatches,
            ground: hsl_hex(neutral_h, stone_s * 0.85, if high_contrast { 0.87 } else { 0.90 }),
            stone1: hsl_hex(neutral_h, stone_s * 0.75, 0.93),
            stone2: hsl_hex(neutral_h, stone_s * 0.65, 0.96),
            slab: hsl_hex(neutral_h, stone_s * 0.45, 0.985),
            stone3: hsl_hex(neutral_h, stone_s * 0.85, 0.905),
            stone4: "#ffffff".into(),
            field: hsl_hex(neutral_h, stone_s * 0.9, 0.875),
            vein: hsl_hex(neutral_h, stone_s * 0.8, if high_contrast { 0.68 } else { 0.78 }),
            edge: hsl_hex(neutral_h, stone_s * 0.75, if high_contrast { 0.44 } else { 0.57 }),
            fg: hsl_hex(neutral_h, ink_s, if high_contrast { 0.07 } else { 0.11 }),
            fg2: hsl_hex(neutral_h, ink_s * 0.85, if high_contrast { 0.22 } else { 0.29 }),
            fg3: hsl_hex(neutral_h, ink_s * 0.75, if high_contrast { 0.36 } else { 0.45 }),
            sel: sel.clone(),
            on_sel: "#ffffff".into(),
            container: hsl_hex(accent_h, (accent_s * 0.58).clamp(0.24, 0.58), 0.87),
            container_ink: hsl_hex(accent_h, (accent_s * 0.72).clamp(0.32, 0.72), 0.21),
            gold: sel,
            gold_ink,
            on_gold: "#ffffff".into(),
            jade: "#25715c".into(),
            lapis: "#3d5f99".into(),
            amber: "#855d00".into(),
            jasper: "#c4384b".into(),
            scrim: "rgba(18, 14, 12, 0.38)".into(),
        }
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;

    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }

    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };

    let mut h = if (max - rf).abs() < 1e-6 {
        (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h *= 60.0;
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r1, g1, b1) = match h as i32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn hsl_hex(h: f32, s: f32, l: f32) -> String {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    rgb_hex(r, g, b)
}

fn rgb_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

fn relative_luminance_hsl(h: f32, s: f32, l: f32) -> f32 {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    0.2126 * (r as f32 / 255.0) + 0.7152 * (g as f32 / 255.0) + 0.0722 * (b as f32 / 255.0)
}
