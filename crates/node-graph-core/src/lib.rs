//! # Darkworks Node Graph Core (`darkworks-node-graph-core`)
//!
//! Lõi dữ liệu thuần (không phụ thuộc UI/`egui`) cho hệ thống đồ thị DAG của Darkworks.
//! Được chia sẻ an toàn giữa `crates/project` (L1), `crates/render` (L3), `crates/engine` (L4)
//! và `crates/node-graph` (L5).

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod color_grade_extra;
pub mod canvas;
pub mod custom_shader;
pub mod doc;
pub mod evaluator;
pub mod keyframe;
pub mod node;
pub mod node_fx_types;
mod node_methods;
pub mod preset;
pub mod preset_catalog_color;
pub mod preset_catalog_fx;
pub mod preset_library;
pub mod transition_types;
pub mod types;

pub use color_grade_extra::ColorGradeExtra;
pub use canvas::{CanvasScene, CanvasShape, CanvasText, CanvasTextAlign};
pub use custom_shader::{WgslError, WgslParser, WgslUniform};
pub use doc::{NodeEntry, NodeGraphDoc, NodeWire, OverlayPlacementHint, VisualGroupDoc};
pub use evaluator::{DagDocPlan, DagDocStep, DagError, DagEvaluator, EvaluationContext};
pub use keyframe::{
    apply_keyframe_overrides, KeyframeCurveMode, KeyframeInterpolation, KeyframePoint,
    KeyframeTrack, NodeKeyframeSet,
};
pub use node::{
    ActionScope, AudioBand, BlendMode, BlurDimensions, BlurType, COLOR_LOOK_NAMES, DarkNode,
    DistortType, KeyerMode, KeyerOutput, ShapeType, TextAlign, TimeMode, TransitionDirection,
    TransitionType,
};
pub use preset::{
    NodeGraphPresetDoc, PresetDocError, chain_node_graphs, chain_node_graphs_with_label,
    ensure_preset_extension, ensure_preset_visual_group, sanitize_preset_filename,
};
pub use preset_library::{
    LibraryCategory, PresetCatalogEntry, PresetSource, builtin_presets, color_grade_presets,
    micro_fx_presets, system_presets,
};
pub use types::NodeDataType;
