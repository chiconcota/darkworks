//! Quản lý lưu và nạp cấu trúc đồ thị sang file `.preset.json` và kho Built-in Presets.

use egui_snarl::Snarl;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::doc::snarl_from_doc;
use crate::group::VisualGroup;
use crate::node::DarkNode;

#[derive(Debug, Error)]
pub enum PresetError {
    #[error("Lỗi tuần tự hóa JSON: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Lỗi I/O tập tin: {0}")]
    IoError(#[from] std::io::Error),
}

/// Loại Preset mẫu dựng sẵn trong hệ thống Darkworks (`assets/presets/builtin/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuiltinPresetKind {
    /// 1. Dải tin tức News Ticker nền xanh chữ đen
    NewsTickerBanner,
    /// 2. Đường sóng âm liên tục theo nhạc 60 FPS (Continuous Waveform Line)
    ContinuousAudioWaveform,
    /// 3. Mặt nạ tròn đảo âm bản (Spotlight Invert)
    SpotlightInvert,
    /// 4. Chớp giật âm bản theo nhịp Bass (Audio Beat Invert Flash)
    AudioBeatFlash,
    /// 5. Phát sáng điện ảnh mềm mại (Cinematic Soft Glow)
    CinematicSoftGlow,
}

impl BuiltinPresetKind {
    #[must_use]
    pub const fn preset_id(self) -> &'static str {
        match self {
            Self::NewsTickerBanner => "builtin.news_ticker",
            Self::ContinuousAudioWaveform => "builtin.audio_waveform",
            Self::SpotlightInvert => "builtin.spotlight_invert",
            Self::AudioBeatFlash => "builtin.audio_beat_flash",
            Self::CinematicSoftGlow => "builtin.cinematic_glow",
        }
    }
}

/// Cấu trúc lưu trữ hoàn chỉnh của một file preset đồ thị (.preset.json) bản cũ.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeGraphPreset {
    pub name: String,
    pub version: String,
    pub description: String,
    pub nodes: Vec<DarkNode>,
    pub groups: Vec<VisualGroup>,
}

impl NodeGraphPreset {
    /// Xuất đồ thị sang chuỗi JSON đẹp (Pretty JSON).
    pub fn to_json_string(&self) -> Result<String, PresetError> {
        serde_json::to_string_pretty(self).map_err(PresetError::JsonError)
    }

    /// Nạp cấu trúc đồ thị từ chuỗi JSON.
    pub fn from_json_str(json: &str) -> Result<Self, PresetError> {
        serde_json::from_str(json).map_err(PresetError::JsonError)
    }

    /// Tạo Preset từ đồ thị Snarl hiện có.
    #[must_use]
    pub fn from_snarl(name: impl Into<String>, snarl: &Snarl<DarkNode>) -> Self {
        let nodes = snarl.node_ids().map(|(_id, node)| node.clone()).collect();
        Self {
            name: name.into(),
            version: "1.0.0".to_string(),
            description: "Exported Node Graph Preset".to_string(),
            nodes,
            groups: Vec::new(),
        }
    }

    /// Áp dụng các Node từ Preset vào Snarl.
    pub fn apply_to_snarl(&self, snarl: &mut Snarl<DarkNode>) {
        for (i, node) in self.nodes.iter().enumerate() {
            snarl.insert_node(
                egui::Pos2::new(100.0 + (i as f32) * 60.0, 100.0 + (i as f32) * 60.0),
                node.clone(),
            );
        }
    }

    /// Nạp nhanh preset theo phân loại `BuiltinPresetKind` từ `assets/presets/builtin/*.preset.json`.
    #[must_use]
    pub fn load_builtin(kind: BuiltinPresetKind) -> (Snarl<DarkNode>, Vec<VisualGroup>) {
        let doc = Self::builtin_doc(kind);
        let (snarl, groups, _) = snarl_from_doc(&doc);
        (snarl, groups)
    }

    /// Trả về [`darkworks_node_graph_core::NodeGraphDoc`] của Preset mẫu để hỗ trợ Replace/Chain.
    #[must_use]
    pub fn builtin_doc(kind: BuiltinPresetKind) -> darkworks_node_graph_core::NodeGraphDoc {
        let target_id = kind.preset_id();
        darkworks_node_graph_core::builtin_presets()
            .into_iter()
            .find(|e| e.id == target_id)
            .map(|e| e.doc)
            .unwrap_or_default()
    }
}
