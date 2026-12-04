//! Thư viện Preset & Catalog chuẩn L0 (không phụ thuộc `egui`) cho Darkworks Node Graph.
//!
//! Toàn bộ System Presets được lưu thành từng file `.preset.json` độc lập trong `assets/presets/`
//! và nhúng tự động lúc biên dịch qua `build.rs` để tránh phình file Rust và dễ mở rộng gói Preset.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::doc::NodeGraphDoc;
use crate::preset::NodeGraphPresetDoc;

include!(concat!(env!("OUT_DIR"), "/embedded_presets.rs"));

/// Nguồn gốc của một mục trong Thư viện Preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PresetSource {
    /// Preset mẫu phức hợp dựng sẵn (`assets/presets/builtin/`).
    Builtin,
    /// 18 Color Grade Presets chuyển đổi từ FilmCraft `lumetri_presets` (`assets/presets/color-grade/`).
    ColorLook,
    /// Micro-Presets đóng gói Atomic Nodes thay thế Video Effects & Transitions cũ.
    MicroFx,
    /// Preset hoặc Pack thương mại do người dùng cài trong `<data_dir>/Node Presets/`.
    User,
}

/// Nhóm danh mục hiển thị trên Sidebar / Category Chips của Preset Library Browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LibraryCategory {
    All,
    Favorites,
    ColorGrade,
    BlurGlow,
    DistortStylize,
    KeyerMatte,
    TransformMotion,
    OverlayText,
    Transitions,
    AudioFx,
    UserPresets,
}

impl LibraryCategory {
    pub const SIDEBAR: [Self; 11] = [
        Self::All,
        Self::Favorites,
        Self::ColorGrade,
        Self::BlurGlow,
        Self::DistortStylize,
        Self::KeyerMatte,
        Self::TransformMotion,
        Self::OverlayText,
        Self::Transitions,
        Self::AudioFx,
        Self::UserPresets,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả (All)",
            Self::Favorites => "Yêu thích (Favorites)",
            Self::ColorGrade => "Color Grade",
            Self::BlurGlow => "Blur & Glow",
            Self::DistortStylize => "Distort & Stylize",
            Self::KeyerMatte => "Keyer & Matte",
            Self::TransformMotion => "Transform & Motion",
            Self::OverlayText => "Overlay & Text",
            Self::Transitions => "Transitions",
            Self::AudioFx => "Audio Reactive FX",
            Self::UserPresets => "User Presets",
        }
    }

    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Favorites => "★ Fav",
            Self::ColorGrade => "Color",
            Self::BlurGlow => "Blur & Glow",
            Self::DistortStylize => "Distort",
            Self::KeyerMatte => "Keyer",
            Self::TransformMotion => "Transform",
            Self::OverlayText => "Overlay",
            Self::Transitions => "Transitions",
            Self::AudioFx => "Audio FX",
            Self::UserPresets => "User",
        }
    }
}

/// Một mục Preset chuẩn hóa dùng chung cho Library Drawer, Pop-out Gallery và Quick Search.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetCatalogEntry {
    pub id: String,
    pub name: String,
    pub category: String,
    pub pack: String,
    pub source: PresetSource,
    pub description: String,
    pub aliases: Vec<String>,
    pub doc: NodeGraphDoc,
}

impl PresetCatalogEntry {
    /// Kiểm tra entry có khớp truy vấn tìm kiếm (tên, category, pack, mô tả hoặc alias FilmCraft cũ).
    #[must_use]
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        q.split_whitespace().all(|term| {
            self.name.to_ascii_lowercase().contains(term)
                || self.category.to_ascii_lowercase().contains(term)
                || self.pack.to_ascii_lowercase().contains(term)
                || self.description.to_ascii_lowercase().contains(term)
                || self
                    .aliases
                    .iter()
                    .any(|a| a.to_ascii_lowercase().contains(term))
        })
    }

    /// Kiểm tra entry có thuộc [`LibraryCategory`] được chọn không.
    #[must_use]
    pub fn matches_category(&self, cat: LibraryCategory, is_favorite: bool) -> bool {
        let c = self.category.to_ascii_lowercase();
        match cat {
            LibraryCategory::All => true,
            LibraryCategory::Favorites => is_favorite,
            LibraryCategory::UserPresets => self.source == PresetSource::User,
            LibraryCategory::ColorGrade => {
                self.source == PresetSource::ColorLook || c.contains("color")
            }
            LibraryCategory::BlurGlow => c.contains("blur") || c.contains("glow"),
            LibraryCategory::DistortStylize => {
                c.contains("distort") || c.contains("stylize") || c.contains("lens")
            }
            LibraryCategory::KeyerMatte => c.contains("keyer") || c.contains("matte"),
            LibraryCategory::TransformMotion => {
                c.contains("transform") || c.contains("motion") || c.contains("crop")
            }
            LibraryCategory::OverlayText => {
                c.contains("overlay") || c.contains("text") || c.contains("graphic")
            }
            LibraryCategory::Transitions => c.contains("transition"),
            LibraryCategory::AudioFx => c.contains("audio"),
        }
    }
}

fn source_from_rel_path(rel: &str) -> PresetSource {
    if rel.starts_with("builtin/") {
        PresetSource::Builtin
    } else if rel.starts_with("color-grade/") {
        PresetSource::ColorLook
    } else {
        PresetSource::MicroFx
    }
}

fn load_embedded_catalog() -> Vec<PresetCatalogEntry> {
    let mut entries = Vec::with_capacity(EMBEDDED_PRESETS.len());
    for &(rel, json_src) in EMBEDDED_PRESETS {
        let Ok(parsed) = NodeGraphPresetDoc::from_json_str(json_src) else {
            continue;
        };
        let fallback_id = rel
            .strip_suffix(".preset.json")
            .unwrap_or(rel)
            .replace('/', ".");
        let id = if parsed.id.trim().is_empty() {
            fallback_id
        } else {
            parsed.id
        };
        entries.push(PresetCatalogEntry {
            id,
            name: parsed.name,
            category: parsed.category,
            pack: parsed.pack,
            source: source_from_rel_path(rel),
            description: parsed.description,
            aliases: parsed.aliases,
            doc: parsed.graph,
        });
    }
    entries
}

fn cached_embedded() -> &'static [PresetCatalogEntry] {
    static CACHE: OnceLock<Vec<PresetCatalogEntry>> = OnceLock::new();
    CACHE.get_or_init(load_embedded_catalog)
}

pub(crate) fn presets_by_source(source: PresetSource) -> Vec<PresetCatalogEntry> {
    cached_embedded()
        .iter()
        .filter(|e| e.source == source)
        .cloned()
        .collect()
}

/// Trả về các Preset mẫu phức hợp (`assets/presets/builtin/*.preset.json`).
#[must_use]
pub fn builtin_presets() -> Vec<PresetCatalogEntry> {
    presets_by_source(PresetSource::Builtin)
}

/// Trả về toàn bộ Preset Color Grade (`assets/presets/color-grade/*.preset.json`).
#[must_use]
pub fn color_grade_presets() -> Vec<PresetCatalogEntry> {
    presets_by_source(PresetSource::ColorLook)
}

/// Trả về toàn bộ Micro-Presets FX (`assets/presets/<category>/*.preset.json`).
#[must_use]
pub fn micro_fx_presets() -> Vec<PresetCatalogEntry> {
    presets_by_source(PresetSource::MicroFx)
}

/// Trả về tất cả Preset hệ thống (`ColorGrade 18/18` + `Micro-FX`).
#[must_use]
pub fn system_presets() -> Vec<PresetCatalogEntry> {
    let mut all = color_grade_presets();
    all.extend(micro_fx_presets());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluator::DagEvaluator;

    #[test]
    fn all_embedded_presets_parse_and_validate_dag() {
        let all_embedded = cached_embedded();
        assert_eq!(
            all_embedded.len(),
            EMBEDDED_PRESETS.len(),
            "Mọi file .preset.json trong assets/presets phải parse thành công"
        );
        assert_eq!(builtin_presets().len(), 5, "Phải có 5 Built-in presets");
        assert_eq!(color_grade_presets().len(), 18, "Phải có đủ 18/18 Color Grade presets");
        assert!(!micro_fx_presets().is_empty());

        let mut ids = std::collections::HashSet::new();
        let mut tr_types = std::collections::HashSet::new();
        for entry in all_embedded {
            assert!(ids.insert(entry.id.clone()), "Trùng ID preset: {}", entry.id);
            let plan = DagEvaluator::build_execution_plan(&entry.doc);
            assert!(plan.is_ok(), "Preset '{}' bị lỗi DAG: {:?}", entry.name, plan.err());
            for n in &entry.doc.nodes {
                if let crate::node::DarkNode::Transition { transition_type, .. } = n.node {
                    tr_types.insert(std::mem::discriminant(&transition_type));
                }
            }
        }
        for ty in crate::node_fx_types::TransitionType::ALL {
            assert!(
                tr_types.contains(&std::mem::discriminant(ty)),
                "Thiếu Transition preset cho {:?}",
                ty
            );
        }
        assert_eq!(EMBEDDED_PRESETS.len(), 149, "Tổng số preset nhúng phải là 149");
    }

    #[test]
    fn search_aliases_and_categories_work() {
        let all = system_presets();
        let color_lumetri_hits = color_grade_presets()
            .into_iter()
            .filter(|e| e.matches_query("lumetri"))
            .count();
        assert_eq!(color_lumetri_hits, 18);
        assert!(all.iter().filter(|e| e.matches_query("lumetri")).count() >= 18);

        let sepia = all.iter().find(|e| e.name == "Sepia Tone").expect("Sepia Tone");
        assert!(sepia.matches_query("vintage"));
        assert!(sepia.matches_category(LibraryCategory::ColorGrade, false));
        assert!(!sepia.matches_category(LibraryCategory::BlurGlow, false));
        assert!(sepia.matches_category(LibraryCategory::Favorites, true));
    }
}
