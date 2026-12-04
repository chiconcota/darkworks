//! Xử lý mở rộng cho `ColorGrade` (`Levels`, `ASC CDL`, `Channel Mix`, `Color Balance`, `Leave/Replace Color`, `Video Limiter`, `Hue`)
//! và `Keyer` (`ColorPass`, `Extract`, `TrackMatte`) tái sử dụng trực tiếp các [`FxOp`] GPU của FilmCraft.

use darkworks_node_graph_core::{ColorGradeExtra, KeyerMode};
use filmcraft_color::{luma709, rgb_to_hsl};
use rayon::prelude::*;

use crate::effects::{dec, enc};
use crate::gpufx::FxOp;
use crate::image::Image;
use crate::nodes::color::KeyerProParams;
use crate::nodes::transform_blend::apply_mask_alpha;

/// Đẩy các `FxOp` mở rộng của `ColorGrade` vào chuỗi GPU/CPU.
pub(crate) fn push_color_extra_ops(extra: &ColorGradeExtra, ops: &mut Vec<FxOp>) {
    if extra.hue_shift.abs() > 1e-3 {
        ops.push(FxOp::ProcAmp {
            br: 0.0,
            co: 1.0,
            hue: extra.hue_shift / 360.0,
            sat: 1.0,
        });
    }
    if extra.levels_on {
        let ib = (extra.levels_in_black / 255.0).clamp(0.0, 1.0);
        let iw = (extra.levels_in_white / 255.0).clamp(ib + 1e-3, 1.0);
        let ob = (extra.levels_out_black / 255.0).clamp(0.0, 1.0);
        let ow = (extra.levels_out_white / 255.0).clamp(0.0, 1.0);
        let g = (1.0 / extra.levels_gamma.max(0.05)).clamp(0.1, 10.0);
        ops.push(FxOp::Levels { ib, iw, ob, ow, g });
    }
    if extra.cdl_on {
        ops.push(FxOp::AscCdl {
            slope: extra.cdl_slope,
            offset: extra.cdl_offset,
            power: extra.cdl_power.map(|v| v.max(0.05)),
            sat: extra.cdl_sat.max(0.0),
        });
    }
    if extra.channel_mix_on {
        let s = |r: [f32; 4]| r.map(|v| v / 100.0);
        let mut m = [
            s(extra.channel_mix_r),
            s(extra.channel_mix_g),
            s(extra.channel_mix_b),
        ];
        if extra.channel_mix_mono {
            m = [m[0]; 3];
        }
        ops.push(FxOp::ChannelMix { m });
    }
    if extra.balance_on {
        let g = |v: [f32; 3]| v.map(|x| x / 100.0 * 0.25);
        ops.push(FxOp::ColorBalance {
            sh: g(extra.balance_sh),
            md: g(extra.balance_md),
            hi: g(extra.balance_hi),
            preserve: extra.balance_preserve_luma,
        });
    }
    if extra.leave_color_on && extra.leave_amount > 1e-4 {
        let c = extra.leave_color;
        ops.push(FxOp::LeaveColor {
            amount: extra.leave_amount.clamp(0.0, 1.0),
            key_hue: rgb_to_hsl(c[0], c[1], c[2])[0],
            tol: extra.leave_tol.clamp(0.0, 1.0),
            soft: extra.leave_soft.clamp(0.0, 1.0) + 1e-4,
        });
    }
    if extra.replace_on {
        let t = extra.replace_target;
        let r = extra.replace_to;
        if extra.replace_hue_only {
            ops.push(FxOp::ChangeToColor {
                from_hue: rgb_to_hsl(t[0], t[1], t[2])[0],
                to_hue: rgb_to_hsl(r[0], r[1], r[2])[0],
                tol: extra.replace_sim.clamp(0.0, 1.0),
                soft: extra.replace_soft.clamp(0.0, 1.0) * 0.3 + 1e-4,
            });
        } else {
            ops.push(FxOp::ColorReplace {
                sim: extra.replace_sim.clamp(0.0, 1.0) * 1.2,
                solid: extra.replace_solid,
                target: t,
                replace: r,
                replace_hsl: rgb_to_hsl(r[0], r[1], r[2]),
            });
        }
    }
    if extra.limiter_on {
        ops.push(FxOp::VideoLimiter {
            max: (extra.limiter_clip_ire / 100.0).clamp(0.5, 1.2),
            comp: extra.limiter_comp.clamp(0.0, 0.3),
            axis: extra.limiter_axis.min(3),
            warn: extra.limiter_warn,
            warning_color: dec([1.0, 0.1, 0.8]),
        });
    }
}

pub(crate) fn apply_color_extra(img: &mut Image, extra: &ColorGradeExtra) {
    let mut ops = Vec::new();
    push_color_extra_ops(extra, &mut ops);
    for op in ops {
        op.apply(img);
    }
}

/// Ánh xạ chế độ `ColorPass` / `Extract` của `Keyer` sang [`FxOp`] GPU sẵn có.
pub(crate) fn keyer_extra_fx_op(p: &KeyerProParams, out_code: u8) -> Option<FxOp> {
    match p.mode {
        KeyerMode::ColorPass => Some(FxOp::ColorPass {
            key: p.key_color,
            sim: p.similarity.clamp(0.0, 1.0),
            reverse: p.invert_matte,
        }),
        KeyerMode::Extract => {
            let lo = p.luma_threshold.clamp(0.0, 1.0);
            let hi = (lo + p.luma_cutoff.max(0.01)).min(1.5);
            let soft = if p.soften <= 0.0 {
                0.0
            } else {
                p.soften.clamp(0.0, 1.0) * 0.2 + 1e-4
            };
            let _ = out_code;
            Some(FxOp::Extract {
                lo,
                hi,
                soft,
                invert: p.invert_matte,
            })
        }
        _ => None,
    }
}

/// Cắt lớp hình theo kênh Alpha hoặc Luma của `matte` (`TrackMatte` / `LogoCutout`).
pub(crate) fn apply_track_matte(
    img: &mut Image,
    matte: Option<&Image>,
    invert: bool,
    use_luma: bool,
) -> Image {
    let Some(m) = matte else {
        return Image::filled(img.w, img.h, [1.0, 1.0, 1.0, 1.0]);
    };
    if !use_luma && !invert {
        apply_mask_alpha(img, m);
        return m.clone();
    }
    let w = img.w.min(m.w);
    let h = img.h.min(m.h);
    let mut out_matte = Image::new(img.w, img.h);
    img.px
        .par_chunks_mut(img.w * 4)
        .zip(out_matte.px.par_chunks_mut(img.w * 4))
        .enumerate()
        .for_each(|(y, (row, mrow))| {
            if y >= h {
                return;
            }
            for x in 0..w {
                let mp = m.get(x, y);
                let mut a = if use_luma {
                    // Nhân lại với `ma` để vùng alpha trong suốt / feather không bị chia ngược lên 1.0
                    let ma = mp[3].clamp(0.0, 1.0);
                    if ma <= 1e-5 {
                        0.0
                    } else {
                        let srgb = enc([mp[0] / ma, mp[1] / ma, mp[2] / ma]);
                        (luma709(srgb[0], srgb[1], srgb[2]) * ma).clamp(0.0, 1.0)
                    }
                } else {
                    mp[3].clamp(0.0, 1.0)
                };
                if invert {
                    a = 1.0 - a;
                }
                let p = &mut row[x * 4..x * 4 + 4];
                for v in p.iter_mut() {
                    *v *= a;
                }
                mrow[x * 4..x * 4 + 4].copy_from_slice(&[a, a, a, a]);
            }
        });
    out_matte
}
