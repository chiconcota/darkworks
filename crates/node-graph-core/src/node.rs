//! Định nghĩa toàn bộ 18 Node Nguyên Tử Đa Năng trong hệ sinh thái Darkworks Node Graph.

use serde::{Deserialize, Serialize};
use crate::canvas::CanvasScene;
use crate::node_fx_types::{
    default_audio_track, default_black_color, default_blur_threshold, default_distort_feather,
    default_half, default_half_center, default_keyer_desaturate, default_keyer_highlight,
    default_keyer_luma_cutoff, default_keyer_luma_threshold, default_keyer_pedestal,
    default_keyer_shadow, default_keyer_spill_luma, default_look_intensity,
    default_neutral_split_tint, default_one, default_stroke_color, default_time_vec2_axis,
    default_tint_color, default_true,
};
use crate::types::NodeDataType;

pub use crate::keyframe::{KeyframeCurveMode, KeyframeInterpolation, KeyframePoint, KeyframeTrack};
pub use crate::node_fx_types::{
    ActionScope, AudioBand, BlendMode, BlurDimensions, BlurType, COLOR_LOOK_NAMES,
    ColorGradeExtra, DistortType, KeyerMode, KeyerOutput, ShapeType, TextAlign, TimeMode,
    TransitionDirection, TransitionType,
};

/// Enum đại diện cho mọi Node trên Canvas Darkworks (Hệ sinh thái 18 Atomic Nodes + Final Output).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DarkNode {
    // === NHÓM 1: NGUỒN PHÁT (GENERATORS - 4 NODES) ===
    VideoInput {
        track_name: String,
    },
    TextGenerator {
        text: String,
        font_size: f32,
        color: [f32; 4],
        tracking: f32,
        line_spacing: f32,
        #[serde(default)]
        position: [f32; 2],
        #[serde(default)]
        align: TextAlign,
        #[serde(default)]
        font_family: String,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        italic: bool,
        #[serde(default = "default_stroke_color")]
        stroke_color: [f32; 4],
        #[serde(default)]
        stroke_width: f32,
    },
    ShapeGenerator {
        shape_type: ShapeType,
        size: [f32; 2],
        corner_radius: f32,
        color: [f32; 4],
        #[serde(default)]
        position: [f32; 2],
        #[serde(default)]
        stroke_width: f32,
        #[serde(default = "default_tint_color")]
        stroke_color: [f32; 4],
        #[serde(default)]
        feather: f32,
        #[serde(default = "default_black_color")]
        color_2: [f32; 4],
        #[serde(default = "default_tint_color")]
        color_3: [f32; 4],
        #[serde(default = "default_black_color")]
        color_4: [f32; 4],
        #[serde(default)]
        gradient_angle: f32,
        #[serde(default = "default_half")]
        gradient_midpoint: f32,
    },
    TimeDriver {
        speed: f32,
        mode: TimeMode,
        #[serde(default = "default_one")]
        amplitude: f32,
        #[serde(default)]
        offset: f32,
        #[serde(default = "default_time_vec2_axis")]
        vec2_axis: [f32; 2],
    },

    // === NHÓM 2: CHỈNH MÀU & QUANG HỌC (COLOR & OPTICS - 4 NODES) ===
    ColorGrade {
        exposure: f32,
        contrast: f32,
        saturation: f32,
        temperature: f32,
        tint: f32,
        gamma: f32,
        invert: bool,
        black_and_white: bool,
        #[serde(default = "default_tint_color")]
        tint_color: [f32; 4],
        #[serde(default)]
        tint_amount: f32,
        #[serde(default)]
        highlights: f32,
        #[serde(default)]
        shadows: f32,
        #[serde(default)]
        whites: f32,
        #[serde(default)]
        blacks: f32,
        #[serde(default)]
        vibrance: f32,
        #[serde(default)]
        faded_film: f32,
        #[serde(default = "default_neutral_split_tint")]
        shadow_tint: [f32; 3],
        #[serde(default = "default_neutral_split_tint")]
        highlight_tint: [f32; 3],
        #[serde(default)]
        look: u8,
        #[serde(default = "default_look_intensity")]
        look_intensity: f32,
        #[serde(default)]
        wheel_shadows: [f32; 2],
        #[serde(default)]
        wheel_midtones: [f32; 2],
        #[serde(default)]
        wheel_highlights: [f32; 2],
        #[serde(default)]
        curve_luma: Vec<[f32; 2]>,
        #[serde(default)]
        curve_red: Vec<[f32; 2]>,
        #[serde(default)]
        curve_green: Vec<[f32; 2]>,
        #[serde(default)]
        curve_blue: Vec<[f32; 2]>,
        #[serde(default)]
        extra: Box<ColorGradeExtra>,
    },
    BlurSharpen {
        blur_type: BlurType,
        radius: f32,
        angle_deg: f32,
        highlight_boost: f32,
        #[serde(default = "default_blur_threshold")]
        threshold: f32,
        #[serde(default)]
        dimensions: BlurDimensions,
        #[serde(default = "default_true")]
        repeat_edge: bool,
        #[serde(default)]
        bokeh_sides: u8,
        #[serde(default)]
        center: [f32; 2],
        #[serde(default)]
        channel_radii: [f32; 4],
    },
    DistortLens {
        distort_type: DistortType,
        intensity: f32,
        radius: f32,
        center: [f32; 2],
        #[serde(default = "default_distort_feather")]
        feather: f32,
        #[serde(default = "default_tint_color")]
        color: [f32; 4],
        #[serde(default)]
        angle_deg: f32,
        #[serde(default)]
        secondary: bool,
    },
    Keyer {
        key_color: [f32; 3],
        similarity: f32,
        smoothness: f32,
        spill_suppress: f32,
        #[serde(default)]
        mode: KeyerMode,
        #[serde(default)]
        output: KeyerOutput,
        #[serde(default = "default_keyer_pedestal")]
        pedestal: f32,
        #[serde(default = "default_keyer_highlight")]
        highlight: f32,
        #[serde(default = "default_keyer_shadow")]
        shadow: f32,
        #[serde(default)]
        choke: f32,
        #[serde(default)]
        soften: f32,
        #[serde(default)]
        matte_contrast: f32,
        #[serde(default)]
        invert_matte: bool,
        #[serde(default = "default_keyer_desaturate")]
        desaturate: f32,
        #[serde(default = "default_keyer_spill_luma")]
        spill_luma: f32,
        #[serde(default = "default_keyer_luma_threshold")]
        luma_threshold: f32,
        #[serde(default = "default_keyer_luma_cutoff")]
        luma_cutoff: f32,
    },

    // === NHÓM 3: BIẾN HÌNH & HÒA TRỘN (TRANSFORM & COMPOSITING - 3 NODES) ===
    Transform2D {
        position: [f32; 2],
        scale: [f32; 2],
        rotation_deg: f32,
        anchor: [f32; 2],
        opacity: f32,
        flip_h: bool,
        flip_v: bool,
        #[serde(default)]
        uniform_scale: bool,
        #[serde(default)]
        skew: f32,
        #[serde(default)]
        skew_axis: f32,
    },
    CropMask {
        top: f32,
        bottom: f32,
        left: f32,
        right: f32,
        feather: f32,
        #[serde(default)]
        corner_radius: f32,
        #[serde(default = "default_one")]
        alpha_opacity: f32,
        #[serde(default)]
        invert_alpha: bool,
        #[serde(default)]
        mask_only: bool,
    },
    /// Pen Mask: đa giác tự do vẽ trên clip, xuất ra alpha matte (Task 4.7).
    PenMask {
        #[serde(default)]
        points: Vec<[f32; 2]>,
        #[serde(default)]
        feather: f32,
        #[serde(default = "default_one")]
        opacity: f32,
        #[serde(default)]
        invert: bool,
        #[serde(default = "default_true")]
        closed: bool,
    },
    /// Canvas 2D: Generator Node vẽ vector/infographic/karaoke bằng Vello + cosmic-text (Phase 4.1–4.4).
    Canvas2D {
        #[serde(default)]
        scene: CanvasScene,
    },
    Blend {
        mode: BlendMode,
        opacity: f32,
    },

    // === NHÓM 4: CHUYỂN CẢNH (TRANSITIONS - 1 NODE) ===
    Transition {
        transition_type: TransitionType,
        progress: f32,
        feather: f32,
        #[serde(default)]
        direction: TransitionDirection,
        #[serde(default = "default_black_color")]
        color: [f32; 4],
        #[serde(default = "default_half_center")]
        center: [f32; 2],
        #[serde(default = "default_one")]
        seed: f32,
    },

    // === NHÓM 5: TÍN HIỆU & TỰ ĐỘNG HÓA (SIGNALS & AUTOMATION - 2 NODES) ===
    AudioReactor {
        band: AudioBand,
        multiplier: f32,
        smooth: f32,
        #[serde(default)]
        vec2_axis: [f32; 2],
        #[serde(default = "default_audio_track")]
        track_name: String,
        #[serde(default)]
        threshold: f32,
        #[serde(default)]
        offset: f32,
        #[serde(default)]
        decay: f32,
        #[serde(default)]
        shake: bool,
    },
    ActionNode {
        name: String,
        scope: ActionScope,
        is_running: bool,
    },
    KeyframeCurve {
        points: Vec<KeyframePoint>,
        #[serde(default)]
        mode: KeyframeCurveMode,
        #[serde(default)]
        loop_repeat: bool,
        #[serde(default)]
        default_value: f32,
    },

    // === NHÓM 6: MỞ RỘNG & TIỆN ÍCH COMFYUI (ADVANCED & ERGONOMICS - 4 NODES) ===
    BlackNode {
        name: String,
        subgraph_id: String,
        exposed_pins: Vec<String>,
    },
    CustomWgsl {
        name: String,
        code: String,
    },
    StickyNote {
        title: String,
        content: String,
        color_idx: usize,
    },
    Reroute {
        data_type: NodeDataType,
    },

    // === KẾT XUẤT CUỐI CÙNG (OUTPUT) ===
    Output,
}

#[cfg(test)]
#[path = "node_tests.rs"]
mod tests;
