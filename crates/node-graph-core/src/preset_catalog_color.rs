//! Kho 18/18 Color Grade Presets chuyển đổi 1:1 từ FilmCraft `lumetri_presets`.

use crate::node::DarkNode;
use crate::preset_library::{PresetCatalogEntry, PresetSource, single_filter_doc};

fn wheel_vec2(deg: f64, len: f64) -> [f32; 2] {
    let a = deg.to_radians();
    [(a.cos() * len) as f32, (a.sin() * len) as f32]
}

fn color_grade_entry(
    id: &str,
    name: &str,
    sub_folder: &str,
    description: &str,
    aliases: &[&str],
    configure: impl FnOnce(&mut DarkNode),
) -> PresetCatalogEntry {
    let mut node = DarkNode::default_color_grade();
    configure(&mut node);
    let mut all_aliases: Vec<String> = aliases.iter().map(|s| (*s).to_string()).collect();
    all_aliases.push("lumetri".to_string());
    all_aliases.push("color grading".to_string());
    PresetCatalogEntry {
        id: id.to_string(),
        name: name.to_string(),
        category: format!("Color Grade / {sub_folder}"),
        source: PresetSource::ColorLook,
        description: description.to_string(),
        aliases: all_aliases,
        doc: single_filter_doc(node),
    }
}

/// Trả về toàn bộ 18/18 Color Grade Presets chuyển đổi chính xác từ FilmCraft `lumetri_presets`.
#[must_use]
pub fn color_grade_presets() -> Vec<PresetCatalogEntry> {
    vec![
        // ---- Cinematic (5)
        color_grade_entry(
            "color.teal_shadows_warm_skin",
            "Teal Shadows, Warm Skin",
            "Cinematic",
            "Cyan-teal shadows and warm highlights with a little more contrast",
            &["teal orange", "cinematic"],
            |n| {
                if let DarkNode::ColorGrade { shadow_tint, highlight_tint, contrast, saturation, .. } = n {
                    *shadow_tint = [0.36, 0.52, 0.6];
                    *highlight_tint = [0.64, 0.53, 0.42];
                    *contrast = 1.20;
                    *saturation = 1.10;
                }
            },
        ),
        color_grade_entry(
            "color.night_exterior",
            "Night Exterior",
            "Cinematic",
            "Day for night: darker, cooler and less saturated",
            &["day for night", "cool", "dark"],
            |n| {
                if let DarkNode::ColorGrade { temperature, exposure, contrast, saturation, shadow_tint, .. } = n {
                    *temperature = -45.0;
                    *exposure = -0.9;
                    *contrast = 1.15;
                    *saturation = 0.70;
                    *shadow_tint = [0.4, 0.45, 0.62];
                }
            },
        ),
        color_grade_entry(
            "color.golden_dusk",
            "Golden Dusk",
            "Cinematic",
            "Warm, soft late-afternoon light",
            &["sunset", "warm", "golden hour"],
            |n| {
                if let DarkNode::ColorGrade { temperature, tint, highlights, vibrance, highlight_tint, .. } = n {
                    *temperature = 35.0;
                    *tint = 8.0;
                    *highlights = -15.0;
                    *vibrance = 20.0;
                    *highlight_tint = [0.66, 0.55, 0.4];
                }
            },
        ),
        color_grade_entry(
            "color.steel_blue",
            "Steel Blue",
            "Cinematic",
            "Cool, desaturated and punchy",
            &["cold", "blue", "punchy"],
            |n| {
                if let DarkNode::ColorGrade { temperature, saturation, contrast, .. } = n {
                    *temperature = -25.0;
                    *saturation = 0.80;
                    *contrast = 1.25;
                }
            },
        ),
        color_grade_entry(
            "color.hard_sun",
            "Hard Sun",
            "Cinematic",
            "High contrast with held highlights and deep shadows",
            &["high contrast", "sun"],
            |n| {
                if let DarkNode::ColorGrade { contrast, shadows, highlights, vibrance, .. } = n {
                    *contrast = 1.45;
                    *shadows = -20.0;
                    *highlights = -25.0;
                    *vibrance = 15.0;
                }
            },
        ),
        // ---- Film Emulation (4)
        color_grade_entry(
            "color.faded_print",
            "Faded Print",
            "Film Emulation",
            "Lifted blacks, softer contrast, muted colour",
            &["film", "matte", "vintage"],
            |n| {
                if let DarkNode::ColorGrade { faded_film, contrast, saturation, .. } = n {
                    *faded_film = 45.0;
                    *contrast = 0.90;
                    *saturation = 0.85;
                }
            },
        ),
        color_grade_entry(
            "color.silver_retention",
            "Silver Retention",
            "Film Emulation",
            "Bleach-bypass style: desaturated with hard contrast",
            &["bleach bypass", "silver"],
            |n| {
                if let DarkNode::ColorGrade { look, look_intensity, .. } = n {
                    *look = 4;
                    *look_intensity = 80.0;
                }
            },
        ),
        color_grade_entry(
            "color.cross_processed",
            "Cross Processed",
            "Film Emulation",
            "Yellow-green highlights and blue-lifted shadows from crossed channel curves",
            &["curves", "rgb curve", "retro"],
            |n| {
                if let DarkNode::ColorGrade { curve_red, curve_green, curve_blue, .. } = n {
                    *curve_red = vec![[0.0, 0.0], [0.5, 0.56], [1.0, 1.0]];
                    *curve_green = vec![[0.0, 0.02], [0.5, 0.54], [1.0, 0.98]];
                    *curve_blue = vec![[0.0, 0.12], [1.0, 0.82]];
                }
            },
        ),
        color_grade_entry(
            "color.warm_negative",
            "Warm Negative",
            "Film Emulation",
            "Warm print stock with gentle roll-off",
            &["warm film", "kodak"],
            |n| {
                if let DarkNode::ColorGrade { look, temperature, .. } = n {
                    *look = 2;
                    *temperature = 10.0;
                }
            },
        ),
        // ---- Monochrome (4)
        color_grade_entry(
            "color.neutral_mono",
            "Neutral Mono",
            "Monochrome",
            "Black and white",
            &["bw", "black and white", "grayscale"],
            |n| {
                if let DarkNode::ColorGrade { saturation, .. } = n {
                    *saturation = 0.0;
                }
            },
        ),
        color_grade_entry(
            "color.hard_mono",
            "Hard Mono",
            "Monochrome",
            "Black and white with crushed blacks and strong contrast",
            &["noir", "bw", "black and white"],
            |n| {
                if let DarkNode::ColorGrade { saturation, contrast, blacks, .. } = n {
                    *saturation = 0.0;
                    *contrast = 1.60;
                    *blacks = -25.0;
                }
            },
        ),
        color_grade_entry(
            "color.sepia_tone",
            "Sepia Tone",
            "Monochrome",
            "Monochrome toned warm brown",
            &["sepia", "brown", "vintage"],
            |n| {
                if let DarkNode::ColorGrade { look, wheel_midtones, wheel_highlights, .. } = n {
                    *look = 6;
                    *wheel_midtones = wheel_vec2(30.0, 0.35);
                    *wheel_highlights = wheel_vec2(45.0, 0.2);
                }
            },
        ),
        color_grade_entry(
            "color.cold_mono",
            "Cold Mono",
            "Monochrome",
            "Monochrome toned cyan-blue",
            &["cyanotype", "cold", "bw"],
            |n| {
                if let DarkNode::ColorGrade { look, wheel_midtones, .. } = n {
                    *look = 6;
                    *wheel_midtones = wheel_vec2(210.0, 0.3);
                }
            },
        ),
        // ---- Technical (5)
        color_grade_entry(
            "color.lift_shadows",
            "Lift Shadows",
            "Technical",
            "Opens up the shadows",
            &["brighten shadows", "recovery"],
            |n| {
                if let DarkNode::ColorGrade { shadows, blacks, .. } = n {
                    *shadows = 40.0;
                    *blacks = 10.0;
                }
            },
        ),
        color_grade_entry(
            "color.protect_highlights",
            "Protect Highlights",
            "Technical",
            "Pulls highlights and whites down",
            &["highlight recovery", "clipped"],
            |n| {
                if let DarkNode::ColorGrade { highlights, whites, .. } = n {
                    *highlights = -40.0;
                    *whites = -15.0;
                }
            },
        ),
        color_grade_entry(
            "color.half_saturation",
            "Half Saturation",
            "Technical",
            "Saturation at 50 %",
            &["desaturate", "muted"],
            |n| {
                if let DarkNode::ColorGrade { saturation, .. } = n {
                    *saturation = 0.50;
                }
            },
        ),
        color_grade_entry(
            "color.boost_vibrance",
            "Boost Vibrance",
            "Technical",
            "More colour in the less saturated areas",
            &["vibrant", "pop"],
            |n| {
                if let DarkNode::ColorGrade { vibrance, .. } = n {
                    *vibrance = 40.0;
                }
            },
        ),
        color_grade_entry(
            "color.legal_range_squeeze",
            "Legal Range Squeeze",
            "Technical",
            "Maps full-range levels into 16–235 (video range) with a luma curve",
            &["broadcast safe", "video limiter", "16-235"],
            |n| {
                if let DarkNode::ColorGrade { curve_luma, .. } = n {
                    *curve_luma = vec![[0.0, 16.0 / 255.0], [1.0, 235.0 / 255.0]];
                }
            },
        ),
    ]
}
