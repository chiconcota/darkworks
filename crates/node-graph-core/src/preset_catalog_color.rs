//! Giao diện tương thích cho kho Color Grade Presets (dữ liệu đọc từ `assets/presets/color-grade/*.preset.json`).

use crate::preset_library::{PresetCatalogEntry, PresetSource, presets_by_source};

/// Trả về toàn bộ 18/18 Color Grade Presets chuyển đổi từ FilmCraft `lumetri_presets`.
#[must_use]
pub fn color_grade_presets() -> Vec<PresetCatalogEntry> {
    presets_by_source(PresetSource::ColorLook)
}
