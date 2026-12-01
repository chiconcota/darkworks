//! Thư viện Preset & Catalog chuẩn L0 (không phụ thuộc `egui`) cho Darkworks Node Graph.

use serde::{Deserialize, Serialize};

use crate::doc::{NodeEntry, NodeGraphDoc, NodeWire};
use crate::node::DarkNode;
pub use crate::preset_catalog_color::color_grade_presets;
pub use crate::preset_catalog_fx::micro_fx_presets;

/// Nguồn gốc của một mục trong Thư viện Preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PresetSource {
    /// 5 Preset mẫu phức hợp dựng sẵn.
    Builtin,
    /// 18 Color Grade Presets chuyển đổi từ FilmCraft `lumetri_presets`.
    ColorLook,
    /// Micro-Presets đóng gói 1–2 Atomic Nodes thay thế Video Effects & Transitions cũ.
    MicroFx,
    /// Preset do người dùng lưu trong `<data_dir>/Node Presets/*.preset.json`.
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
    pub source: PresetSource,
    pub description: String,
    pub aliases: Vec<String>,
    pub doc: NodeGraphDoc,
}

impl PresetCatalogEntry {
    /// Kiểm tra entry có khớp truy vấn tìm kiếm (tên, category, mô tả hoặc alias FilmCraft cũ).
    #[must_use]
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        q.split_whitespace().all(|term| {
            self.name.to_ascii_lowercase().contains(term)
                || self.category.to_ascii_lowercase().contains(term)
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
            LibraryCategory::TransformMotion => c.contains("transform") || c.contains("motion"),
            LibraryCategory::OverlayText => {
                c.contains("overlay") || c.contains("text") || c.contains("graphic")
            }
            LibraryCategory::Transitions => c.contains("transition"),
            LibraryCategory::AudioFx => c.contains("audio"),
        }
    }
}

/// Tạo đồ thị 1 hiệu ứng tuyến tính chuẩn: `VideoInput("Auto") -> fx_node -> Output`.
pub(crate) fn single_filter_doc(fx_node: DarkNode) -> NodeGraphDoc {
    NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [60.0, 140.0],
                node: DarkNode::VideoInput { track_name: "Auto".to_string() },
                custom_title: None,
            },
            NodeEntry { id: 1, pos: [330.0, 140.0], node: fx_node, custom_title: None },
            NodeEntry { id: 2, pos: [620.0, 140.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 0 },
        ],
        groups: Vec::new(),
    }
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
    fn color_presets_cover_all_18_and_validate_dag() {
        let color = color_grade_presets();
        assert_eq!(color.len(), 18, "phải có đủ 18/18 Color Grade presets");
        for entry in system_presets() {
            let plan = DagEvaluator::build_execution_plan(&entry.doc);
            assert!(plan.is_ok(), "preset '{}' bị lỗi DAG: {:?}", entry.name, plan.err());
        }
    }

    #[test]
    fn search_aliases_and_categories_work() {
        let all = system_presets();
        let lumetri_hits: Vec<_> = all.iter().filter(|e| e.matches_query("lumetri")).collect();
        assert_eq!(lumetri_hits.len(), 18);

        let sepia = all.iter().find(|e| e.name == "Sepia Tone").expect("Sepia Tone");
        assert!(sepia.matches_query("vintage"));
        assert!(sepia.matches_category(LibraryCategory::ColorGrade, false));
        assert!(!sepia.matches_category(LibraryCategory::BlurGlow, false));
        assert!(sepia.matches_category(LibraryCategory::Favorites, true));
    }
}
