//! Quản lý Favorites, Recent, Disk Cache PNG và Lazy Thumbnail Texture cho Preset Library Browser.

use std::collections::{HashSet, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use darkworks_node_graph::{BuiltinPresetKind, NodeGraphPreset};
use darkworks_node_graph_core::{
    NodeGraphDoc, PresetCatalogEntry, PresetSource, color_grade_presets, micro_fx_presets,
};
use filmcraft_render::nodes::preview_node_graph_thumbnail;
use serde::{Deserialize, Serialize};

use super::node_graph::{self, NodeGraphState};
use super::node_graph_presets;
use crate::FilmcraftApp;
use crate::frames::{FrameKey, Rgba, Target};

pub const THUMB_W: usize = 160;
pub const THUMB_H: usize = 90;
const MAX_RENDERS_PER_FRAME: usize = 2;
const MAX_RECENT: usize = 16;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresetLibraryPrefs {
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub recent: Vec<String>,
}

pub fn prefs_file_path(app: &FilmcraftApp) -> Option<PathBuf> {
    app.session
        .presets
        .data_dir()
        .map(|d| d.join("node_preset_prefs.json"))
        .or_else(|| {
            filmcraft_engine::autosave::default_data_dir().map(|d| d.join("node_preset_prefs.json"))
        })
}

pub fn thumb_cache_dir(app: &FilmcraftApp) -> Option<PathBuf> {
    super::node_graph_presets::user_presets_dir(app).map(|d| d.join(".cache"))
}

pub fn load_library_prefs(app: &FilmcraftApp) -> (HashSet<String>, Vec<String>) {
    let Some(path) = prefs_file_path(app) else {
        return (HashSet::new(), Vec::new());
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return (HashSet::new(), Vec::new());
    };
    let parsed: PresetLibraryPrefs = serde_json::from_slice(&bytes).unwrap_or_default();
    let favs = parsed.favorites.into_iter().collect();
    let recent = parsed.recent.into_iter().take(MAX_RECENT).collect();
    (favs, recent)
}

pub fn save_library_prefs(app: &FilmcraftApp, favorites: &HashSet<String>, recent: &[String]) {
    let Some(path) = prefs_file_path(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut fav_vec: Vec<String> = favorites.iter().cloned().collect();
    fav_vec.sort();
    let data = PresetLibraryPrefs {
        favorites: fav_vec,
        recent: recent.iter().take(MAX_RECENT).cloned().collect(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        let _ = std::fs::write(path, json);
    }
}

pub fn record_recent(recent: &mut Vec<String>, id: &str) {
    recent.retain(|r| r != id);
    recent.insert(0, id.to_string());
    if recent.len() > MAX_RECENT {
        recent.truncate(MAX_RECENT);
    }
}

pub fn doc_content_hash(doc: &NodeGraphDoc) -> u64 {
    let mut hasher = DefaultHasher::new();
    if let Ok(s) = serde_json::to_string(doc) {
        s.hash(&mut hasher);
    }
    hasher.finish()
}

fn load_cached_png(path: &Path) -> Option<Rgba> {
    let dyn_img = image::open(path).ok()?;
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(Rgba {
        w: w as usize,
        h: h as usize,
        px: rgba.into_raw(),
    })
}

fn save_cached_png(path: &Path, rgba: &Rgba) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = image::save_buffer(
        path,
        &rgba.px,
        rgba.w as u32,
        rgba.h as u32,
        image::ColorType::Rgba8,
    );
}

/// Lấy `TextureId` đã cache hoặc nạp/render lười tối đa `MAX_RENDERS_PER_FRAME` ảnh mỗi frame.
pub fn get_or_render_thumb(
    app: &mut FilmcraftApp,
    ctx: &egui::Context,
    preset_id: &str,
    doc: &NodeGraphDoc,
    renders_this_frame: &mut usize,
) -> Option<egui::TextureId> {
    let hash = doc_content_hash(doc);
    let tex_name = format!("dw-preset-thumb-{preset_id}-{hash:016x}");
    if let Some((id, _)) = app.texture_existing(&tex_name) {
        return Some(id);
    }

    let key = FrameKey {
        target: Target::Item(filmcraft_project::ItemId(u64::MAX - 1)),
        frame: hash as i64,
        size: THUMB_W as u32,
        revision: 0,
        draft: false,
    };

    if let Some(cache_dir) = thumb_cache_dir(app) {
        let png_path = cache_dir.join(format!("{hash:016x}.png"));
        if png_path.exists()
            && let Some(rgba) = load_cached_png(&png_path)
        {
            return Some(app.texture_for(ctx, &tex_name, key, &rgba));
        }
    }

    if *renders_this_frame >= MAX_RENDERS_PER_FRAME {
        ctx.request_repaint();
        return None;
    }

    *renders_this_frame += 1;
    let img = preview_node_graph_thumbnail(doc, THUMB_W, THUMB_H);
    let rgba = Rgba {
        w: img.w,
        h: img.h,
        px: img.over_black_rgba8(),
    };
    if let Some(cache_dir) = thumb_cache_dir(app) {
        let png_path = cache_dir.join(format!("{hash:016x}.png"));
        save_cached_png(&png_path, &rgba);
    }
    Some(app.texture_for(ctx, &tex_name, key, &rgba))
}

fn push_system_presets(out: &mut Vec<PresetCatalogEntry>) {
    const BUILTINS: &[(&str, BuiltinPresetKind, &str, &str)] = &[
        (
            "builtin.news_ticker",
            BuiltinPresetKind::NewsTickerBanner,
            "News Ticker Banner",
            "Dải tin tức nền xanh bo góc + Text chạy ngang",
        ),
        (
            "builtin.audio_waveform",
            BuiltinPresetKind::ContinuousAudioWaveform,
            "Audio Waveform Line (60 FPS)",
            "Sóng nhạc liên tục 60 FPS kết hợp AudioReactor",
        ),
        (
            "builtin.spotlight_invert",
            BuiltinPresetKind::SpotlightInvert,
            "Spotlight Invert",
            "Vùng tròn đảo âm bản theo mặt nạ Shape",
        ),
        (
            "builtin.audio_beat_flash",
            BuiltinPresetKind::AudioBeatFlash,
            "Audio Beat Invert Flash",
            "Chớp sáng theo nhịp trống Bass bằng AudioReactor",
        ),
        (
            "builtin.cinematic_glow",
            BuiltinPresetKind::CinematicSoftGlow,
            "Cinematic Soft Glow",
            "Tỏa sáng điện ảnh Bokeh + Blend Screen",
        ),
    ];
    for &(id, kind, name, desc) in BUILTINS {
        out.push(PresetCatalogEntry {
            id: id.to_string(),
            name: name.to_string(),
            category: "Built-in / FX".to_string(),
            source: PresetSource::Builtin,
            description: desc.to_string(),
            aliases: vec!["builtin".to_string(), "template".to_string()],
            doc: NodeGraphPreset::builtin_doc(kind),
        });
    }
    out.extend(color_grade_presets());
    out.extend(micro_fx_presets());
}

/// Gom toàn bộ Preset khi đã có sẵn `&mut NodeGraphState` đang khóa (tránh self-deadlock Mutex).
pub fn collect_all_presets_with_state(
    app: &mut FilmcraftApp,
    ng: &mut NodeGraphState,
) -> Vec<PresetCatalogEntry> {
    let mut out = Vec::new();
    push_system_presets(&mut out);
    if !ng.preset_ui.presets_loaded {
        node_graph_presets::refresh_user_presets(app, &mut ng.preset_ui);
    }
    for entry in &ng.preset_ui.user_presets {
        let fname = entry
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&entry.doc.name);
        out.push(PresetCatalogEntry {
            id: format!("user:{fname}"),
            name: entry.doc.name.clone(),
            category: entry.doc.category.clone(),
            source: PresetSource::User,
            description: entry.doc.description.clone(),
            aliases: vec!["user".to_string(), "custom".to_string()],
            doc: entry.doc.graph.clone(),
        });
    }
    out
}

/// Gom toàn bộ Built-in (5), ColorGrade (18/18), Micro-FX (26) và User Presets (tự khóa `NodeGraphState`).
pub fn collect_all_presets(app: &mut FilmcraftApp, ctx: &egui::Context) -> Vec<PresetCatalogEntry> {
    let mut out = Vec::new();
    node_graph::with_state(ctx, |ng| {
        out = collect_all_presets_with_state(app, ng);
    });
    out
}
