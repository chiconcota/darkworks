//! Các phương thức khởi tạo mặc định, tiêu đề và ánh xạ kiểu cổng cắm của [`DarkNode`].

use crate::node::DarkNode;
use crate::node_fx_types::{
    default_audio_track, default_keyer_desaturate, default_keyer_highlight,
    default_keyer_luma_cutoff, default_keyer_luma_threshold, default_keyer_pedestal,
    default_keyer_shadow, default_keyer_spill_luma, AudioBand, BlurDimensions, BlurType,
    DistortType, KeyerMode, KeyerOutput, ShapeType, TextAlign, TimeMode,
    TransitionDirection, TransitionType,
};
use crate::types::NodeDataType;

impl DarkNode {
    /// Khởi tạo `TextGenerator` mặc định.
    #[must_use]
    pub fn default_text(text: impl Into<String>) -> Self {
        Self::TextGenerator {
            text: text.into(),
            font_size: 36.0,
            color: [1.0, 1.0, 1.0, 1.0],
            tracking: 0.0,
            line_spacing: 1.1,
            position: [0.0, 0.0],
            align: TextAlign::Center,
            font_family: String::new(),
            bold: false,
            italic: false,
            stroke_color: [0.0, 0.0, 0.0, 1.0],
            stroke_width: 0.0,
        }
    }

    /// Khởi tạo `ShapeGenerator` mặc định.
    #[must_use]
    pub fn default_shape(
        shape_type: ShapeType,
        size: [f32; 2],
        corner_radius: f32,
        color: [f32; 4],
    ) -> Self {
        Self::ShapeGenerator {
            shape_type,
            size,
            corner_radius,
            color,
            position: [0.0, 0.0],
            stroke_width: 0.0,
            stroke_color: [1.0, 1.0, 1.0, 1.0],
            feather: 0.0,
            color_2: [0.0, 0.0, 0.0, 1.0],
            color_3: [1.0, 1.0, 1.0, 1.0],
            color_4: [0.0, 0.0, 0.0, 1.0],
            gradient_angle: 0.0,
            gradient_midpoint: 0.5,
        }
    }

    /// Khởi tạo `TimeDriver` mặc định.
    #[must_use]
    pub fn default_time_driver(speed: f32, mode: TimeMode) -> Self {
        Self::TimeDriver {
            speed,
            mode,
            amplitude: 1.0,
            offset: 0.0,
            vec2_axis: [60.0, 0.0],
        }
    }

    /// Khởi tạo `ColorGrade` mặc định (tất cả thông số trung tính).
    #[must_use]
    pub fn default_color_grade() -> Self {
        Self::ColorGrade {
            exposure: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            temperature: 0.0,
            tint: 0.0,
            gamma: 1.0,
            invert: false,
            black_and_white: false,
            tint_color: [1.0, 1.0, 1.0, 1.0],
            tint_amount: 0.0,
            highlights: 0.0,
            shadows: 0.0,
            whites: 0.0,
            blacks: 0.0,
            vibrance: 0.0,
            faded_film: 0.0,
            shadow_tint: [0.5, 0.5, 0.5],
            highlight_tint: [0.5, 0.5, 0.5],
            look: 0,
            look_intensity: 100.0,
            wheel_shadows: [0.0, 0.0],
            wheel_midtones: [0.0, 0.0],
            wheel_highlights: [0.0, 0.0],
            curve_luma: Vec::new(),
            curve_red: Vec::new(),
            curve_green: Vec::new(),
            curve_blue: Vec::new(),
            extra: Box::default(),
        }
    }

    /// Khởi tạo `BlurSharpen` mặc định.
    #[must_use]
    pub fn default_blur(
        blur_type: BlurType,
        radius: f32,
        angle_deg: f32,
        highlight_boost: f32,
    ) -> Self {
        Self::BlurSharpen {
            blur_type,
            radius,
            angle_deg,
            highlight_boost,
            threshold: 0.5,
            dimensions: BlurDimensions::Both,
            repeat_edge: true,
            bokeh_sides: 0,
            center: [0.0, 0.0],
            channel_radii: [0.0, 0.0, 0.0, 0.0],
        }
    }

    /// Khởi tạo `DistortLens` mặc định.
    #[must_use]
    pub fn default_distort(
        distort_type: DistortType,
        intensity: f32,
        radius: f32,
        center: [f32; 2],
    ) -> Self {
        Self::DistortLens {
            distort_type,
            intensity,
            radius,
            center,
            feather: 0.4,
            color: [1.0, 1.0, 1.0, 1.0],
            angle_deg: 135.0,
            secondary: false,
        }
    }

    /// Khởi tạo `CropMask` mặc định.
    #[must_use]
    pub fn default_crop_mask() -> Self {
        Self::CropMask {
            top: 0.0,
            bottom: 0.0,
            left: 0.0,
            right: 0.0,
            feather: 0.0,
            corner_radius: 0.0,
            alpha_opacity: 1.0,
            invert_alpha: false,
            mask_only: false,
        }
    }

    /// Khởi tạo `PenMask` mặc định: một hình chữ nhật 4 điểm ở giữa clip.
    #[must_use]
    pub fn default_pen_mask() -> Self {
        Self::PenMask {
            points: vec![
                [0.25, 0.25],
                [0.75, 0.25],
                [0.75, 0.75],
                [0.25, 0.75],
            ],
            feather: 8.0,
            opacity: 1.0,
            invert: false,
            closed: true,
        }
    }

    /// Khởi tạo `Canvas2D` mặc định: nền trong suốt, một dòng karaoke vàng ở đáy.
    #[must_use]
    pub fn default_canvas2d() -> Self {
        Self::Canvas2D {
            scene: crate::canvas::CanvasScene {
                background: None,
                shapes: Vec::new(),
                texts: vec![crate::canvas::CanvasText {
                    text: "DARKWORKS".into(),
                    x: 0.1,
                    y: 0.82,
                    size: 40.0,
                    color: [1.0, 1.0, 0.0, 1.0],
                    weight: 700,
                    align: crate::canvas::CanvasTextAlign::Left,
                }],
            },
        }
    }

    /// Khởi tạo `Transition` mặc định.
    #[must_use]
    pub fn default_transition(
        transition_type: TransitionType,
        progress: f32,
        feather: f32,
    ) -> Self {
        Self::Transition {
            transition_type,
            progress,
            feather,
            direction: TransitionDirection::Left,
            color: [0.0, 0.0, 0.0, 1.0],
            center: [0.5, 0.5],
            seed: 1.0,
        }
    }

    /// Khởi tạo `AudioReactor` mặc định.
    #[must_use]
    pub fn default_audio_reactor(band: AudioBand, multiplier: f32, smooth: f32) -> Self {
        Self::AudioReactor {
            band,
            multiplier,
            smooth,
            vec2_axis: [0.0, 0.0],
            track_name: default_audio_track(),
            threshold: 0.0,
            offset: 0.0,
            decay: 0.2,
            shake: false,
        }
    }

    /// Khởi tạo `KeyframeCurve` mặc định (Phase 4 - Task 4.6).
    #[must_use]
    pub fn default_keyframe_curve() -> Self {
        Self::KeyframeCurve {
            points: vec![
                crate::keyframe::KeyframePoint::new(0.0, 0.0),
                crate::keyframe::KeyframePoint::new(1.0, 1.0),
            ],
            mode: crate::keyframe::KeyframeCurveMode::Absolute,
            loop_repeat: false,
            default_value: 0.0,
        }
    }

    /// Khởi tạo `Keyer` (`Ultra Keyer`) mặc định chuẩn Pro NLE.
    #[must_use]
    pub fn default_keyer() -> Self {
        Self::Keyer {
            key_color: [0.0, 1.0, 0.0],
            similarity: 0.4,
            smoothness: 0.1,
            spill_suppress: 0.5,
            mode: KeyerMode::ChromaKey,
            output: KeyerOutput::Composite,
            pedestal: default_keyer_pedestal(),
            highlight: default_keyer_highlight(),
            shadow: default_keyer_shadow(),
            choke: 0.0,
            soften: 0.0,
            matte_contrast: 0.0,
            invert_matte: false,
            desaturate: default_keyer_desaturate(),
            spill_luma: default_keyer_spill_luma(),
            luma_threshold: default_keyer_luma_threshold(),
            luma_cutoff: default_keyer_luma_cutoff(),
        }
    }

    /// Khởi tạo `Transform2D` mặc định (khóa `Uniform Scale` theo chuẩn dựng phim).
    #[must_use]
    pub fn default_transform() -> Self {
        Self::Transform2D {
            position: [0.0, 0.0],
            scale: [1.0, 1.0],
            rotation_deg: 0.0,
            anchor: [0.5, 0.5],
            opacity: 1.0,
            flip_h: false,
            flip_v: false,
            uniform_scale: true,
            skew: 0.0,
            skew_axis: 0.0,
        }
    }

    /// Tiêu đề hiển thị trên thanh Header của Node Card.
    #[must_use]
    pub fn title(&self) -> String {
        match self {
            Self::VideoInput { track_name } => format!("🎬 Video Input ({track_name})"),
            Self::TextGenerator { .. } => "🔤 Text Generator".to_string(),
            Self::ShapeGenerator { shape_type, .. } => format!("🟩 Shape ({shape_type:?})"),
            Self::TimeDriver { .. } => "⏱️ Time Driver".to_string(),

            Self::ColorGrade { invert, black_and_white, .. } => {
                if *invert {
                    "🎨 Color Grade (Invert)".to_string()
                } else if *black_and_white {
                    "🎨 Color Grade (B&W)".to_string()
                } else {
                    "🎨 Color Grade".to_string()
                }
            }
            Self::BlurSharpen { blur_type, .. } => format!("💧 Blur / Sharpen ({blur_type:?})"),
            Self::DistortLens { distort_type, .. } => {
                format!("🌀 Distort / Lens ({distort_type:?})")
            }
            Self::Keyer { mode, .. } => match mode {
                KeyerMode::ChromaKey => "🟢 Ultra Keyer".to_string(),
                KeyerMode::LumaKey => "◐ Luma Keyer".to_string(),
                KeyerMode::ColorPass => "🎯 Color Pass".to_string(),
                KeyerMode::Extract => "⬜ Extract Matte".to_string(),
                KeyerMode::TrackMatte => "🎭 Track Matte".to_string(),
            },

            Self::Transform2D { .. } => "📐 Transform 2D".to_string(),
            Self::CropMask { .. } => "✂️ Crop / Mask".to_string(),
            Self::PenMask { .. } => "🖊️ Pen Mask".to_string(),
            Self::Canvas2D { .. } => "🎨 Canvas 2D".to_string(),
            Self::Blend { mode, .. } => format!("🎭 Blend ({mode:?})"),
            Self::Transition { transition_type, .. } => {
                format!("⚡ Transition ({})", transition_type.label())
            }

            Self::AudioReactor { band, track_name, .. } => {
                format!("🔊 Audio Reactor ({track_name} · {band:?})")
            }
            Self::ActionNode { name, .. } => format!("⚡ Action: {name}"),
            Self::KeyframeCurve { .. } => "📈 Keyframe Curve".to_string(),

            Self::BlackNode { name, .. } => format!("⬛ Black Box: {name}"),
            Self::CustomWgsl { name, .. } => format!("💻 WGSL: {name}"),
            Self::StickyNote { title, .. } => format!("📝 {title}"),
            Self::Reroute { .. } => "●".to_string(),
            Self::Output => "🖥️ Final Output".to_string(),
        }
    }

    /// Kiểu dữ liệu mong đợi của cổng Input tại vị trí pin.
    #[must_use]
    pub fn input_data_type(&self, pin: usize) -> NodeDataType {
        match self {
            Self::TextGenerator { .. } | Self::ShapeGenerator { .. } => NodeDataType::Vec2,
            Self::Transform2D { .. } => match pin {
                0 => NodeDataType::Texture,
                1 => NodeDataType::Vec2,
                2..=4 => NodeDataType::Scalar,
                _ => NodeDataType::Any,
            },
            Self::ColorGrade { .. } | Self::BlurSharpen { .. } => match pin {
                0 => NodeDataType::Texture,
                _ => NodeDataType::Scalar,
            },
            Self::CropMask { .. } | Self::Keyer { .. } | Self::Output => NodeDataType::Texture,
            Self::PenMask { .. } => NodeDataType::Any, // generator thuần, không input
            Self::Canvas2D { .. } => NodeDataType::Any, // generator thuần, không input

            Self::DistortLens { .. } => match pin {
                0 => NodeDataType::Texture,
                1 => NodeDataType::Scalar, // Intensity Mod
                _ => NodeDataType::Vec2,   // Center Mod
            },

            Self::Blend { .. } => match pin {
                0 | 1 => NodeDataType::Texture,
                _ => NodeDataType::Texture, // Mask
            },

            Self::Transition { .. } => match pin {
                0 | 1 => NodeDataType::Texture, // Input A & Input B
                _ => NodeDataType::Scalar,      // Progress Mod
            },

            Self::AudioReactor { .. } => NodeDataType::AudioFloat,
            Self::ActionNode { .. } => NodeDataType::ActionFlow,
            Self::KeyframeCurve { .. } => NodeDataType::Scalar,
            Self::CustomWgsl { .. } => match pin {
                0 => NodeDataType::Texture,
                _ => NodeDataType::Scalar,
            },
            Self::Reroute { data_type } => *data_type,
            _ => NodeDataType::Any,
        }
    }

    /// Kiểu dữ liệu xuất ra của cổng Output tại vị trí pin.
    #[must_use]
    pub fn output_data_type(&self, pin: usize) -> NodeDataType {
        match self {
            Self::TimeDriver { .. } => match pin {
                0 => NodeDataType::Scalar,
                _ => NodeDataType::Vec2,
            },
            Self::AudioReactor { .. } => match pin {
                0 => NodeDataType::AudioFloat,
                1 => NodeDataType::Vec2,
                _ => NodeDataType::Scalar,
            },
            Self::ActionNode { .. } => NodeDataType::ActionFlow,
            Self::KeyframeCurve { .. } => NodeDataType::Scalar,
            Self::Reroute { data_type } => *data_type,
            Self::Output | Self::StickyNote { .. } => NodeDataType::Any,
            _ => NodeDataType::Texture,
        }
    }
}
