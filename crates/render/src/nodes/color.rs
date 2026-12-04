//! Xử lý chỉnh màu & tách phông cho `ColorGrade` và `Keyer` Nodes.

use darkworks_node_graph_core::{
    ColorGradeExtra, DarkNode, EvaluationContext, KeyerMode, KeyerOutput, NodeGraphDoc,
};

use filmcraft_color::luma709;
use filmcraft_geom::Vec2;

use crate::effects::{apply_look, curve_lut, dec, enc, is_identity_curve, wheel_rgb};
use crate::gpufx::FxOp;
use crate::image::Image;
use crate::nodes::color_extra::{
    apply_color_extra, apply_track_matte, keyer_extra_fx_op, push_color_extra_ops,
};
use crate::nodes::node_fx_ops::{KEYER_OUT_ALPHA, KEYER_OUT_COMPOSITE, NodeFxOp, keyer_output_code};
use crate::nodes::signals::modulated_scalar_add_scaled;
use crate::nodes::transform_blend::apply_mask_alpha;

/// Tham số chỉnh màu mở rộng của `ColorGrade` Node (đầy đủ 18/18 Lumetri Presets).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ColorGradeParams<'a> {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
    pub gamma: f32,
    pub invert: bool,
    pub black_and_white: bool,
    pub tint_color: [f32; 4],
    pub tint_amount: f32,
    pub highlights: f32,
    pub shadows: f32,
    pub whites: f32,
    pub blacks: f32,
    pub vibrance: f32,
    pub faded_film: f32,
    pub shadow_tint: [f32; 3],
    pub highlight_tint: [f32; 3],
    pub look: u8,
    pub look_intensity: f32,
    pub wheel_shadows: [f32; 2],
    pub wheel_midtones: [f32; 2],
    pub wheel_highlights: [f32; 2],
    pub curve_luma: &'a [[f32; 2]],
    pub curve_red: &'a [[f32; 2]],
    pub curve_green: &'a [[f32; 2]],
    pub curve_blue: &'a [[f32; 2]],
    pub extra: &'a ColorGradeExtra,
}

fn lumetri_grade_op(p: &ColorGradeParams<'_>, size: [usize; 2], creative_on: bool) -> FxOp {
    let temp = (p.temperature / 100.0).clamp(-1.5, 1.5);
    let tint = (p.tint / 100.0).clamp(-1.5, 1.5);
    let aspect = if size[1] > 0 { (size[0] as f32 / size[1] as f32).max(1e-4) } else { 1.0 };
    FxOp::Lumetri {
        gains: [1.0 + 0.35 * temp, 1.0 - 0.3 * tint, 1.0 - 0.35 * temp],
        exposure: 2.0_f32.powf(p.exposure.clamp(-5.0, 5.0)),
        contrast: (p.contrast - 1.0).clamp(-1.0, 2.0),
        hl: p.highlights / 100.0,
        sh: p.shadows / 100.0,
        wh: p.whites / 100.0,
        bl: p.blacks / 100.0,
        sat: p.saturation.max(0.0),
        creative_on,
        faded: (p.faded_film / 100.0).clamp(0.0, 1.0),
        vib: p.vibrance / 100.0,
        st: p.shadow_tint,
        ht: p.highlight_tint,
        vignette_on: false,
        va: 0.0,
        vmid: 0.5,
        vround: 0.0,
        vfeather: 0.5,
        aspect,
        gpu_capable: true,
    }
}

fn to_wheel_rgb(v: [f32; 2]) -> [f32; 3] {
    wheel_rgb(Vec2::new(v[0] as f64, v[1] as f64))
}

fn build_lut_24(pts: &[[f32; 2]]) -> Option<[f32; 24]> {
    if pts.len() < 2 || is_identity_curve(pts) {
        return None;
    }
    let samples = curve_lut(pts, 24);
    let mut lut = [0.0f32; 24];
    for (dst, src) in lut.iter_mut().zip(samples.iter()) {
        *dst = *src;
    }
    Some(lut)
}

#[inline]
fn sample_lut_24(lut: &[f32; 24], x: f32) -> f32 {
    let p = x.clamp(0.0, 1.0) * 23.0;
    let i = p as usize;
    let j = (i + 1).min(23);
    lut[i] + (lut[j] - lut[i]) * (p - i as f32)
}

pub(crate) fn color_look_wheels_cpu(
    img: &mut Image,
    look: u8,
    look_k: f32,
    ws: [f32; 3],
    wm: [f32; 3],
    wh: [f32; 3],
) {
    let has_wheels = ws.iter().chain(&wm).chain(&wh).any(|v| v.abs() > 1e-5);
    if (look == 0 || look_k.abs() <= 1e-5) && !has_wheels {
        return;
    }
    for px in img.px.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a <= 1e-6 {
            continue;
        }
        let mut v = enc([px[0] / a, px[1] / a, px[2] / a]);
        if look > 0 && look_k.abs() > 1e-5 {
            let lk = apply_look(u32::from(look), v);
            v = [
                v[0] + (lk[0] - v[0]) * look_k,
                v[1] + (lk[1] - v[1]) * look_k,
                v[2] + (lk[2] - v[2]) * look_k,
            ];
        }
        if has_wheels {
            let l = luma709(v[0], v[1], v[2]).clamp(0.0, 1.0);
            let wsh = (1.0 - l).powi(2);
            let whi = l * l;
            let wmid = (1.0 - wsh - whi).max(0.0);
            for k in 0..3 {
                v[k] += ws[k] * 0.3 * wsh;
                v[k] += wm[k] * 0.3 * wmid;
                v[k] *= 1.0 + wh[k] * 0.5 * whi;
            }
        }
        let res = dec(v);
        px[0] = res[0] * a;
        px[1] = res[1] * a;
        px[2] = res[2] * a;
    }
}

pub(crate) fn color_curve_1d_cpu(img: &mut Image, channel: u8, lut: &[f32; 24]) {
    for px in img.px.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a <= 1e-6 {
            continue;
        }
        let mut v = enc([px[0] / a, px[1] / a, px[2] / a]);
        match channel {
            0 => v = v.map(|q| sample_lut_24(lut, q)),
            1 => v[0] = sample_lut_24(lut, v[0]),
            2 => v[1] = sample_lut_24(lut, v[1]),
            3 => v[2] = sample_lut_24(lut, v[2]),
            _ => {}
        }
        let res = dec(v);
        px[0] = res[0] * a;
        px[1] = res[1] * a;
        px[2] = res[2] * a;
    }
}

fn push_advanced_color_ops(p: &ColorGradeParams<'_>, ops: &mut Vec<FxOp>) {
    let ws = to_wheel_rgb(p.wheel_shadows);
    let wm = to_wheel_rgb(p.wheel_midtones);
    let wh = to_wheel_rgb(p.wheel_highlights);
    let look_k = (p.look_intensity / 100.0).clamp(0.0, 2.0);
    let has_wheels = ws.iter().chain(&wm).chain(&wh).any(|v| v.abs() > 1e-5);
    if (p.look > 0 && look_k.abs() > 1e-5) || has_wheels {
        ops.push(FxOp::Node(NodeFxOp::ColorLookWheels {
            look: p.look,
            look_k,
            ws,
            wm,
            wh,
        }));
    }
    for (ch, pts) in [
        (0u8, p.curve_luma),
        (1u8, p.curve_red),
        (2u8, p.curve_green),
        (3u8, p.curve_blue),
    ] {
        if let Some(lut) = build_lut_24(pts) {
            ops.push(FxOp::Node(NodeFxOp::ColorCurve1D { channel: ch, lut }));
        }
    }
}

pub(crate) fn apply_color_grade(img: &mut Image, p: &ColorGradeParams<'_>) {
    if p.black_and_white {
        FxOp::BlackWhite.apply(img);
    }
    if p.invert {
        FxOp::Invert { channel: 0, blend: 0.0 }.apply(img);
    }

    let has_split_tone = p.shadow_tint.iter().any(|&v| (v - 0.5).abs() > 1e-3)
        || p.highlight_tint.iter().any(|&v| (v - 0.5).abs() > 1e-3);
    let creative_on = has_split_tone || p.faded_film.abs() > 1e-3 || p.vibrance.abs() > 1e-3;
    let use_lumetri = p.exposure.abs() > 1e-4
        || (p.contrast - 1.0).abs() > 1e-4
        || (p.saturation - 1.0).abs() > 1e-4
        || p.temperature.abs() > 1e-4
        || p.tint.abs() > 1e-4
        || p.highlights.abs() > 1e-3
        || p.shadows.abs() > 1e-3
        || p.whites.abs() > 1e-3
        || p.blacks.abs() > 1e-3
        || creative_on;

    if use_lumetri {
        lumetri_grade_op(p, [img.w, img.h], creative_on).apply(img);
    }

    if (p.gamma - 1.0).abs() > 1e-4 {
        FxOp::Gamma { g: p.gamma.clamp(0.1, 5.0) }.apply(img);
    }
    if p.tint_amount > 1e-4 {
        FxOp::Tint {
            black: [0.0, 0.0, 0.0],
            white: [p.tint_color[0], p.tint_color[1], p.tint_color[2]],
            amount: p.tint_amount.clamp(0.0, 1.0),
        }
        .apply(img);
    }

    let mut adv = Vec::new();
    push_advanced_color_ops(p, &mut adv);
    for op in adv {
        op.apply(img);
    }
    apply_color_extra(img, p.extra);
}

/// Biên dịch `DarkNode::ColorGrade` thành chuỗi [`FxOp`] chạy GPU.
pub(crate) fn push_color_grade_gpu_ops(
    doc: &NodeGraphDoc,
    sig_ctx: &EvaluationContext,
    id: usize,
    node: &DarkNode,
    size: [usize; 2],
    ops: &mut Vec<FxOp>,
) {
    let DarkNode::ColorGrade {
        exposure,
        contrast,
        saturation,
        temperature,
        tint,
        gamma,
        invert,
        black_and_white,
        tint_color,
        tint_amount,
        highlights,
        shadows,
        whites,
        blacks,
        vibrance,
        faded_film,
        shadow_tint,
        highlight_tint,
        look,
        look_intensity,
        wheel_shadows,
        wheel_midtones,
        wheel_highlights,
        curve_luma,
        curve_red,
        curve_green,
        curve_blue,
        extra,
    } = node
    else {
        return;
    };
    if *black_and_white {
        ops.push(FxOp::BlackWhite);
    }
    if *invert {
        ops.push(FxOp::Invert { channel: 0, blend: 0.0 });
    }
    let eff_exp = modulated_scalar_add_scaled(doc, sig_ctx, id, 1, *exposure, 2.5);
    let has_split = shadow_tint.iter().any(|&v| (v - 0.5).abs() > 1e-3)
        || highlight_tint.iter().any(|&v| (v - 0.5).abs() > 1e-3);
    let creative_on = has_split || faded_film.abs() > 1e-3 || vibrance.abs() > 1e-3;
    let p = ColorGradeParams {
        exposure: eff_exp,
        contrast: *contrast,
        saturation: *saturation,
        temperature: *temperature,
        tint: *tint,
        gamma: *gamma,
        invert: *invert,
        black_and_white: *black_and_white,
        tint_color: *tint_color,
        tint_amount: *tint_amount,
        highlights: *highlights,
        shadows: *shadows,
        whites: *whites,
        blacks: *blacks,
        vibrance: *vibrance,
        faded_film: *faded_film,
        shadow_tint: *shadow_tint,
        highlight_tint: *highlight_tint,
        look: *look,
        look_intensity: *look_intensity,
        wheel_shadows: *wheel_shadows,
        wheel_midtones: *wheel_midtones,
        wheel_highlights: *wheel_highlights,
        curve_luma,
        curve_red,
        curve_green,
        curve_blue,
        extra,
    };
    let use_lum = eff_exp.abs() > 1e-4
        || (*contrast - 1.0).abs() > 1e-4
        || (*saturation - 1.0).abs() > 1e-4
        || temperature.abs() > 1e-4
        || tint.abs() > 1e-4
        || highlights.abs() > 1e-3
        || shadows.abs() > 1e-3
        || whites.abs() > 1e-3
        || blacks.abs() > 1e-3
        || creative_on;
    if use_lum {
        ops.push(lumetri_grade_op(&p, size, creative_on));
    }
    if (*gamma - 1.0).abs() > 1e-4 {
        ops.push(FxOp::Gamma { g: gamma.clamp(0.1, 5.0) });
    }
    if *tint_amount > 1e-4 {
        ops.push(FxOp::Tint {
            black: [0.0, 0.0, 0.0],
            white: [tint_color[0], tint_color[1], tint_color[2]],
            amount: tint_amount.clamp(0.0, 1.0),
        });
    }
    push_advanced_color_ops(&p, ops);
    push_color_extra_ops(extra, ops);
}

/// Tham số tách phông Pro của `Keyer` (`Ultra Keyer`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct KeyerProParams {
    pub key_color: [f32; 3],
    pub similarity: f32,
    pub smoothness: f32,
    pub spill_suppress: f32,
    pub mode: KeyerMode,
    pub output: KeyerOutput,
    pub pedestal: f32,
    pub highlight: f32,
    pub shadow: f32,
    pub choke: f32,
    pub soften: f32,
    pub matte_contrast: f32,
    pub invert_matte: bool,
    pub desaturate: f32,
    pub spill_luma: f32,
    pub luma_threshold: f32,
    pub luma_cutoff: f32,
    pub px_scale: f32,
}

fn keyer_fx_op(p: &KeyerProParams, out_code: u8) -> FxOp {
    if let Some(op) = keyer_extra_fx_op(p, out_code) {
        return op;
    }
    match p.mode {
        KeyerMode::LumaKey => FxOp::Node(NodeFxOp::LumaKey {
            threshold: p.luma_threshold,
            cutoff: p.luma_cutoff,
            choke: p.choke,
            soften: p.soften,
            matte_contrast: p.matte_contrast,
            invert_matte: p.invert_matte,
            output: out_code,
            px_scale: p.px_scale,
        }),
        _ => FxOp::Node(NodeFxOp::ChromaKeyPro {
            key_color: p.key_color,
            similarity: p.similarity,
            smoothness: p.smoothness,
            spill_suppress: p.spill_suppress,
            pedestal: p.pedestal,
            highlight: p.highlight,
            shadow: p.shadow,
            choke: p.choke,
            soften: p.soften,
            matte_contrast: p.matte_contrast,
            invert_matte: p.invert_matte,
            desaturate: p.desaturate,
            spill_luma: p.spill_luma,
            output: out_code,
            px_scale: p.px_scale,
        }),
    }
}

/// Biên dịch `DarkNode::Keyer` thành [`FxOp`] chạy GPU (trả `None` với `TrackMatte` 2 đầu vào).
pub(crate) fn push_keyer_gpu_op(node: &DarkNode, px_scale: f32, ops: &mut Vec<FxOp>) -> Option<()> {
    let DarkNode::Keyer {
        key_color,
        similarity,
        smoothness,
        spill_suppress,
        mode,
        output,
        pedestal,
        highlight,
        shadow,
        choke,
        soften,
        matte_contrast,
        invert_matte,
        desaturate,
        spill_luma,
        luma_threshold,
        luma_cutoff,
    } = node
    else {
        return Some(());
    };
    if matches!(mode, KeyerMode::TrackMatte) {
        return None;
    }
    let p = KeyerProParams {
        key_color: *key_color,
        similarity: *similarity,
        smoothness: *smoothness,
        spill_suppress: *spill_suppress,
        mode: *mode,
        output: *output,
        pedestal: *pedestal,
        highlight: *highlight,
        shadow: *shadow,
        choke: *choke,
        soften: *soften,
        matte_contrast: *matte_contrast,
        invert_matte: *invert_matte,
        desaturate: *desaturate,
        spill_luma: *spill_luma,
        luma_threshold: *luma_threshold,
        luma_cutoff: *luma_cutoff,
        px_scale,
    };
    ops.push(keyer_fx_op(&p, keyer_output_code(*output)));
    Some(())
}

pub(crate) fn apply_keyer(
    img: &mut Image,
    p: &KeyerProParams,
    garbage_matte: Option<&Image>,
    need_matte_out: bool,
) -> Option<Image> {
    if matches!(p.mode, KeyerMode::TrackMatte) {
        let m = apply_track_matte(img, garbage_matte, p.invert_matte, p.spill_suppress >= 0.5);
        return need_matte_out.then_some(m);
    }
    let matte_out = if need_matte_out {
        let mut m = img.clone();
        keyer_fx_op(p, KEYER_OUT_ALPHA).apply(&mut m);
        if let Some(gm) = garbage_matte {
            apply_mask_alpha(&mut m, gm);
        }
        // Đồng bộ alpha theo giá trị matte để Matte Out cắm thẳng được vào Blend Mask / Garbage Matte.
        for px in m.px.as_chunks_mut::<4>().0 {
            let a = px[0].clamp(0.0, 1.0);
            px[3] *= a;
        }
        Some(m)
    } else {
        None
    };

    keyer_fx_op(p, keyer_output_code(p.output)).apply(img);
    if let Some(gm) = garbage_matte
        && keyer_output_code(p.output) == KEYER_OUT_COMPOSITE
    {
        apply_mask_alpha(img, gm);
    }
    matte_out
}
