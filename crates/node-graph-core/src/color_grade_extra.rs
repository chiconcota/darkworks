//! Tham số chỉnh màu mở rộng của `DarkNode::ColorGrade` (tái sử dụng `FxOp` GPU của FilmCraft).

use serde::{Deserialize, Serialize};

fn default_one() -> f32 {
    1.0
}
fn default_white_255() -> f32 {
    255.0
}
fn default_one_rgb() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}
fn default_red() -> [f32; 3] {
    [1.0, 0.0, 0.0]
}
fn default_blue() -> [f32; 3] {
    [0.0, 0.0, 1.0]
}
fn default_mix_r() -> [f32; 4] {
    [100.0, 0.0, 0.0, 0.0]
}
fn default_mix_g() -> [f32; 4] {
    [0.0, 100.0, 0.0, 0.0]
}
fn default_mix_b() -> [f32; 4] {
    [0.0, 0.0, 100.0, 0.0]
}
fn default_tol() -> f32 {
    0.20
}
fn default_soft() -> f32 {
    0.10
}
fn default_limiter_clip() -> f32 {
    100.0
}
fn default_limiter_axis() -> u32 {
    3
}

/// Nhóm tham số mở rộng (Levels, ASC CDL, Channel Mix, Color Balance, Leave/Replace Color, Limiter, Hue).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorGradeExtra {
    /// Dịch pha màu Hue toàn khung (`-180.0..=180.0` độ, dùng qua `FxOp::ProcAmp`).
    pub hue_shift: f32,

    // --- Levels (0..255) ---
    pub levels_on: bool,
    pub levels_in_black: f32,
    pub levels_in_white: f32,
    pub levels_out_black: f32,
    pub levels_out_white: f32,
    #[serde(default = "default_one")]
    pub levels_gamma: f32,

    // --- ASC CDL ---
    pub cdl_on: bool,
    #[serde(default = "default_one_rgb")]
    pub cdl_slope: [f32; 3],
    pub cdl_offset: [f32; 3],
    #[serde(default = "default_one_rgb")]
    pub cdl_power: [f32; 3],
    #[serde(default = "default_one")]
    pub cdl_sat: f32,

    // --- Channel Mix (%) ---
    pub channel_mix_on: bool,
    #[serde(default = "default_mix_r")]
    pub channel_mix_r: [f32; 4],
    #[serde(default = "default_mix_g")]
    pub channel_mix_g: [f32; 4],
    #[serde(default = "default_mix_b")]
    pub channel_mix_b: [f32; 4],
    pub channel_mix_mono: bool,

    // --- Color Balance RGB (-100..100%) ---
    pub balance_on: bool,
    pub balance_sh: [f32; 3],
    pub balance_md: [f32; 3],
    pub balance_hi: [f32; 3],
    pub balance_preserve_luma: bool,

    // --- Leave Color (Selective Desaturate) ---
    pub leave_color_on: bool,
    #[serde(default = "default_red")]
    pub leave_color: [f32; 3],
    pub leave_amount: f32,
    #[serde(default = "default_tol")]
    pub leave_tol: f32,
    #[serde(default = "default_soft")]
    pub leave_soft: f32,

    // --- Color Replace / Change To Color ---
    pub replace_on: bool,
    #[serde(default = "default_red")]
    pub replace_target: [f32; 3],
    #[serde(default = "default_blue")]
    pub replace_to: [f32; 3],
    #[serde(default = "default_tol")]
    pub replace_sim: f32,
    #[serde(default = "default_soft")]
    pub replace_soft: f32,
    pub replace_solid: bool,
    pub replace_hue_only: bool,

    // --- Video Limiter (Broadcast Safe) ---
    pub limiter_on: bool,
    #[serde(default = "default_limiter_clip")]
    pub limiter_clip_ire: f32,
    pub limiter_comp: f32,
    #[serde(default = "default_limiter_axis")]
    pub limiter_axis: u32,
    pub limiter_warn: bool,
}

impl Default for ColorGradeExtra {
    fn default() -> Self {
        Self {
            hue_shift: 0.0,
            levels_on: false,
            levels_in_black: 0.0,
            levels_in_white: default_white_255(),
            levels_out_black: 0.0,
            levels_out_white: default_white_255(),
            levels_gamma: 1.0,
            cdl_on: false,
            cdl_slope: [1.0, 1.0, 1.0],
            cdl_offset: [0.0, 0.0, 0.0],
            cdl_power: [1.0, 1.0, 1.0],
            cdl_sat: 1.0,
            channel_mix_on: false,
            channel_mix_r: default_mix_r(),
            channel_mix_g: default_mix_g(),
            channel_mix_b: default_mix_b(),
            channel_mix_mono: false,
            balance_on: false,
            balance_sh: [0.0, 0.0, 0.0],
            balance_md: [0.0, 0.0, 0.0],
            balance_hi: [0.0, 0.0, 0.0],
            balance_preserve_luma: true,
            leave_color_on: false,
            leave_color: default_red(),
            leave_amount: 1.0,
            leave_tol: 0.20,
            leave_soft: 0.10,
            replace_on: false,
            replace_target: default_red(),
            replace_to: default_blue(),
            replace_sim: 0.20,
            replace_soft: 0.10,
            replace_solid: false,
            replace_hue_only: false,
            limiter_on: false,
            limiter_clip_ire: 100.0,
            limiter_comp: 0.03,
            limiter_axis: 3,
            limiter_warn: false,
        }
    }
}
