//! Giao diện tương thích cho kho Micro-FX Presets (dữ liệu đọc từ `assets/presets/*/*.preset.json`).

use crate::preset_library::{PresetCatalogEntry, PresetSource, presets_by_source};

/// Trả về toàn bộ Micro-Presets FX & Transitions được nạp từ `assets/presets/`.
#[must_use]
pub fn micro_fx_presets() -> Vec<PresetCatalogEntry> {
    presets_by_source(PresetSource::MicroFx)
}
