//! Kiểu và danh mục 49 hiệu ứng chuyển cảnh 2D cho `DarkNode::Transition` (Phase 3 — Tầng B2).

use serde::{Deserialize, Serialize};

/// Hướng chuyển cảnh cho `Transition`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TransitionDirection {
    #[default]
    Left,
    Right,
    Up,
    Down,
}

/// Thuật toán chuyển cảnh 2D của `DarkNode::Transition` (dùng chung `transitions::apply_scaled` của FilmCraft).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransitionType {
    // 8 chuyển cảnh cốt lõi (Tầng A)
    CrossDissolve,
    LinearWipe,
    Slide,
    Iris,
    ZoomPush,
    DipBlack,
    DipWhite,
    BlurDissolve,
    // 41 chuyển cảnh 2D mở rộng (Tầng B2)
    AdditiveDissolve,
    DipToColor,
    LumaFade,
    Whip,
    Split,
    CrossZoom,
    Stretch,
    Roll,
    FilmRoll,
    RadialWipe,
    ClockWipe,
    Slice,
    Stripe,
    Louver,
    Frame,
    Wave,
    Flash,
    Glow,
    Flare,
    LightLeak,
    LightSweep,
    BurnChroma,
    ChromaLeak,
    DirectionalBlurTransition,
    LensBlur,
    RadialBlur,
    Ray,
    Glitch,
    VhsDamage,
    TvPower,
    Flicker,
    Earthquake,
    Chaos,
    Glass,
    Grunge,
    Kaleidoscope,
    LiquidDistortion,
    MosaicTransition,
    Phosphor,
    Solarize,
    ZoomBlur,
}

impl TransitionType {
    /// Toàn bộ 49 chuyển cảnh 2D theo thứ tự nhóm logic cho UI ComboBox.
    pub const ALL: &'static [Self] = &[
        Self::CrossDissolve,
        Self::AdditiveDissolve,
        Self::BlurDissolve,
        Self::DipBlack,
        Self::DipWhite,
        Self::DipToColor,
        Self::LumaFade,
        Self::LinearWipe,
        Self::RadialWipe,
        Self::ClockWipe,
        Self::Iris,
        Self::Slide,
        Self::Whip,
        Self::Split,
        Self::Stretch,
        Self::Roll,
        Self::FilmRoll,
        Self::ZoomPush,
        Self::CrossZoom,
        Self::Slice,
        Self::Stripe,
        Self::Louver,
        Self::Frame,
        Self::Wave,
        Self::Flash,
        Self::Glow,
        Self::Flare,
        Self::LightLeak,
        Self::LightSweep,
        Self::BurnChroma,
        Self::ChromaLeak,
        Self::DirectionalBlurTransition,
        Self::LensBlur,
        Self::RadialBlur,
        Self::Ray,
        Self::Glitch,
        Self::VhsDamage,
        Self::TvPower,
        Self::Flicker,
        Self::Earthquake,
        Self::Chaos,
        Self::Glass,
        Self::Grunge,
        Self::Kaleidoscope,
        Self::LiquidDistortion,
        Self::MosaicTransition,
        Self::Phosphor,
        Self::Solarize,
        Self::ZoomBlur,
    ];

    /// Ánh xạ sang `id` trong `filmcraft_project::vtransition`.
    #[must_use]
    pub const fn effect_id(self) -> &'static str {
        match self {
            Self::CrossDissolve => "film_dissolve",
            Self::LinearWipe => "linear_wipe",
            Self::Slide => "push",
            Self::Iris => "iris_round",
            Self::ZoomPush => "motion_camera",
            Self::DipBlack | Self::DipWhite | Self::DipToColor => "dip_to_color",
            Self::BlurDissolve => "blur_dissolve",
            Self::AdditiveDissolve => "additive_dissolve",
            Self::LumaFade => "luma_fade",
            Self::Whip => "whip",
            Self::Split => "split",
            Self::CrossZoom => "cross_zoom",
            Self::Stretch => "stretch",
            Self::Roll => "roll",
            Self::FilmRoll => "film_roll",
            Self::RadialWipe => "radial_wipe",
            Self::ClockWipe => "clock_wipe",
            Self::Slice => "slice",
            Self::Stripe => "stripe",
            Self::Louver => "louver",
            Self::Frame => "frame",
            Self::Wave => "wave",
            Self::Flash => "flash",
            Self::Glow => "glow",
            Self::Flare => "flare",
            Self::LightLeak => "light_leak",
            Self::LightSweep => "light_sweep",
            Self::BurnChroma => "burn_chroma",
            Self::ChromaLeak => "chroma_leak",
            Self::DirectionalBlurTransition => "directional_blur_transition",
            Self::LensBlur => "lens_blur",
            Self::RadialBlur => "radial_blur",
            Self::Ray => "ray",
            Self::Glitch => "glitch",
            Self::VhsDamage => "vhs_damage",
            Self::TvPower => "tv_power",
            Self::Flicker => "flicker",
            Self::Earthquake => "earthquake",
            Self::Chaos => "chaos",
            Self::Glass => "glass",
            Self::Grunge => "grunge",
            Self::Kaleidoscope => "kaleidoscope",
            Self::LiquidDistortion => "liquid_distortion",
            Self::MosaicTransition => "mosaic_transition",
            Self::Phosphor => "phosphor",
            Self::Solarize => "solarize",
            Self::ZoomBlur => "zoom_blur",
        }
    }

    /// Nhãn hiển thị trên UI Inspector.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CrossDissolve => "Cross Dissolve",
            Self::LinearWipe => "Linear Wipe",
            Self::Slide => "Slide / Push",
            Self::Iris => "Iris Round",
            Self::ZoomPush => "Zoom Push",
            Self::DipBlack => "Dip to Black",
            Self::DipWhite => "Dip to White",
            Self::BlurDissolve => "Blur Dissolve",
            Self::AdditiveDissolve => "Additive Dissolve",
            Self::DipToColor => "Dip to Color",
            Self::LumaFade => "Luma Fade",
            Self::Whip => "Whip",
            Self::Split => "Split",
            Self::CrossZoom => "Cross Zoom",
            Self::Stretch => "Stretch",
            Self::Roll => "Roll",
            Self::FilmRoll => "Film Roll",
            Self::RadialWipe => "Radial Wipe",
            Self::ClockWipe => "Clock Wipe",
            Self::Slice => "Slice",
            Self::Stripe => "Stripe",
            Self::Louver => "Louver",
            Self::Frame => "Frame",
            Self::Wave => "Wave",
            Self::Flash => "Flash",
            Self::Glow => "Glow",
            Self::Flare => "Flare",
            Self::LightLeak => "Light Leak",
            Self::LightSweep => "Light Sweep",
            Self::BurnChroma => "Burn Chroma",
            Self::ChromaLeak => "Chroma Leak",
            Self::DirectionalBlurTransition => "Directional Blur",
            Self::LensBlur => "Lens Blur",
            Self::RadialBlur => "Radial Blur",
            Self::Ray => "Ray",
            Self::Glitch => "Glitch",
            Self::VhsDamage => "VHS Damage",
            Self::TvPower => "TV Power",
            Self::Flicker => "Flicker",
            Self::Earthquake => "Earthquake",
            Self::Chaos => "Chaos",
            Self::Glass => "Glass",
            Self::Grunge => "Grunge",
            Self::Kaleidoscope => "Kaleidoscope",
            Self::LiquidDistortion => "Liquid Distortion",
            Self::MosaicTransition => "Mosaic",
            Self::Phosphor => "Phosphor",
            Self::Solarize => "Solarize",
            Self::ZoomBlur => "Zoom Blur",
        }
    }

    /// Có dùng tham số `color` tùy chỉnh hay không.
    #[must_use]
    pub const fn uses_color(self) -> bool {
        matches!(
            self,
            Self::DipToColor
                | Self::Flash
                | Self::Flare
                | Self::LightLeak
                | Self::LightSweep
                | Self::Phosphor
                | Self::Stripe
                | Self::TvPower
                | Self::Frame
                | Self::Grunge
        )
    }

    /// Có dùng tham số `center` `[0..1, 0..1]` hay không.
    #[must_use]
    pub const fn uses_center(self) -> bool {
        matches!(
            self,
            Self::ClockWipe | Self::CrossZoom | Self::RadialBlur | Self::Ray | Self::ZoomPush | Self::ZoomBlur
        )
    }

    /// Có dùng tham số `seed` hay không.
    #[must_use]
    pub const fn uses_seed(self) -> bool {
        matches!(
            self,
            Self::Glitch
                | Self::Chaos
                | Self::Earthquake
                | Self::Flicker
                | Self::Glass
                | Self::Grunge
                | Self::LiquidDistortion
                | Self::VhsDamage
                | Self::LightLeak
                | Self::ChromaLeak
        )
    }

    /// Có dùng tham số hướng `direction` hay không.
    #[must_use]
    pub const fn uses_direction(self) -> bool {
        matches!(
            self,
            Self::LinearWipe
                | Self::Slide
                | Self::Whip
                | Self::Split
                | Self::Stretch
                | Self::Roll
                | Self::FilmRoll
                | Self::Wave
                | Self::RadialWipe
                | Self::DirectionalBlurTransition
                | Self::LightSweep
                | Self::Flare
                | Self::Stripe
                | Self::Slice
                | Self::Louver
        )
    }
}
