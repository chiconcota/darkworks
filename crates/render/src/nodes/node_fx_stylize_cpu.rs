//! Hàm tham chiếu CPU 1:1 cho các [`NodeFxOp`] nhóm Stylize, Optics, Crop bo góc, LensFlare & ChannelBlur.

use filmcraft_color::{luma709, srgb_to_linear};
use rayon::prelude::*;

use crate::effects::{dec, enc};
use crate::image::Image;

pub(crate) fn spherize_cpu(img: &mut Image, r: f32, cx: f32, cy: f32) {
    if r < 0.5 {
        return;
    }
    let src = img.clone();
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let (dx, dy) = (px - cx, py - cy);
            let d = dx.hypot(dy);
            if d >= r || d < 1e-6 {
                row[x * 4..x * 4 + 4].copy_from_slice(&src.get(x, y));
                continue;
            }
            let n = d / r;
            let k = 1.0 - 0.5 * (1.0 - n * n).max(0.0).sqrt();
            let s = src.sample_bilinear(cx + dx * k, cy + dy * k);
            row[x * 4..x * 4 + 4].copy_from_slice(&s);
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn magnify_cpu(
    img: &mut Image,
    cx: f32,
    cy: f32,
    mag: f32,
    size: f32,
    feather: f32,
    opacity: f32,
    square: bool,
) {
    let m = mag.max(0.01);
    let src = img.clone();
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = if square { dx.abs().max(dy.abs()) } else { dx.hypot(dy) };
            let k = if feather > 0.0 {
                ((size - d) / feather).clamp(0.0, 1.0)
            } else {
                (size - d + 0.5).clamp(0.0, 1.0)
            } * opacity;
            if k <= 0.0 {
                continue;
            }
            let s = src.sample_bilinear(cx + dx / m, cy + dy / m);
            let p = &mut row[x * 4..x * 4 + 4];
            for i in 0..4 {
                p[i] += (s[i] - p[i]) * k;
            }
        }
    });
}

pub(crate) fn emboss_cpu(
    img: &mut Image,
    dx: f32,
    dy: f32,
    contrast: f32,
    blend: f32,
    keep_color: bool,
) {
    let src = img.clone();
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let a = src.sample_bilinear_clamped(px + dx, py + dy);
            let b = src.sample_bilinear_clamped(px - dx, py - dy);
            let o = src.get(x, y);
            let p = &mut row[x * 4..x * 4 + 4];
            if !keep_color {
                let la = luma709(a[0].max(0.0), a[1].max(0.0), a[2].max(0.0));
                let lb = luma709(b[0].max(0.0), b[1].max(0.0), b[2].max(0.0));
                let v = srgb_to_linear((0.5 + (la - lb) * contrast * 2.0).clamp(0.0, 1.0));
                for k in 0..3 {
                    p[k] = v * o[3] * (1.0 - blend) + o[k] * blend;
                }
            } else if o[3] > 1e-6 {
                let ua = if a[3] > 1e-6 { [a[0] / a[3], a[1] / a[3], a[2] / a[3]] } else { [0.0; 3] };
                let ub = if b[3] > 1e-6 { [b[0] / b[3], b[1] / b[3], b[2] / b[3]] } else { [0.0; 3] };
                let diff = luma709(ua[0], ua[1], ua[2]) - luma709(ub[0], ub[1], ub[2]);
                let v_enc = enc([o[0] / o[3], o[1] / o[3], o[2] / o[3]]);
                let e_col = v_enc.map(|q| (q + diff * contrast * 2.0).clamp(0.0, 1.0));
                let res = dec([
                    e_col[0] + (v_enc[0] - e_col[0]) * blend,
                    e_col[1] + (v_enc[1] - e_col[1]) * blend,
                    e_col[2] + (v_enc[2] - e_col[2]) * blend,
                ]);
                for k in 0..3 {
                    p[k] = res[k] * o[3];
                }
            }
        }
    });
}

pub(crate) fn bevel_alpha_cpu(img: &mut Image, th: f32, lx: f32, ly: f32, inten: f32) {
    let src = img.clone();
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let gx = src.sample_bilinear_clamped(px + th, py)[3]
                - src.sample_bilinear_clamped(px - th, py)[3];
            let gy = src.sample_bilinear_clamped(px, py + th)[3]
                - src.sample_bilinear_clamped(px, py - th)[3];
            let shade = -(gx * lx + gy * ly) * inten;
            let p = &mut row[x * 4..x * 4 + 4];
            for k in 0..3 {
                p[k] = (p[k] + shade * p[3]).clamp(0.0, p[3]);
            }
        }
    });
}

pub(crate) fn rounded_crop_cpu(
    img: &mut Image,
    l: f32,
    t: f32,
    r: f32,
    b: f32,
    rad: f32,
    feather: f32,
) {
    let w = img.w;
    let cx = 0.5 * (l + r);
    let cy = 0.5 * (t + b);
    let hx = (0.5 * (r - l) - rad).max(0.0);
    let hy = (0.5 * (b - t) - rad).max(0.0);
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let qx = (x as f32 + 0.5 - cx).abs() - hx;
            let qy = (y as f32 + 0.5 - cy).abs() - hy;
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad;
            let a = if feather > 0.0 {
                (-d / feather).clamp(0.0, 1.0)
            } else {
                (0.5 - d).clamp(0.0, 1.0)
            };
            if a < 1.0 {
                let p = &mut row[x * 4..x * 4 + 4];
                for v in p.iter_mut() {
                    *v *= a;
                }
            }
        }
    });
}

fn hash01_flare(a: u32, b: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B9)
        ^ b.wrapping_mul(0x85EB_CA6B)
        ^ 7u32.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn lens_flare_cpu(
    img: &mut Image,
    cx: f32,
    cy: f32,
    br: f32,
    blend: f32,
    size: f32,
    tintc: [f32; 3],
    lens: u32,
    ghosts: u32,
) {
    let scale = size.max(1e-3);
    let lens = lens.min(3);
    let ghosts = ghosts.min(8);
    let core_k = [18.0f32, 26.0, 14.0, 22.0][lens as usize];
    let (w, h) = (img.w, img.h);
    let (mx, my) = (w as f32 * 0.5, h as f32 * 0.5);
    let hues = [
        [0.4f32, 0.6, 1.0],
        [1.0, 0.5, 0.3],
        [0.4, 1.0, 0.5],
        [0.9, 0.4, 1.0],
    ];
    let k = br * (1.0 - blend);
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = (px - cx).hypot(py - cy) / scale;
            let core = 0.35 * (-d * core_k).exp() + 0.08 * (-d * 3.0).exp();
            let mut add = [core; 3];
            if lens == 1 || lens == 2 {
                let ring = (1.0 - ((d - 0.12) / 0.012).abs()).max(0.0) * 0.08;
                add[0] += 0.6 * ring;
                add[1] += 0.8 * ring;
                add[2] += 1.0 * ring;
            }
            if lens == 3 {
                let st = (-((py - cy).abs() / scale) * 160.0).exp()
                    * (-((px - cx).abs() / scale) * 2.0).exp()
                    * 0.5;
                add[0] += 0.5 * st;
                add[1] += 0.7 * st;
                add[2] += st;
            }
            for i in 0..ghosts {
                let t = 0.35 + i as f32 * 0.42 + hash01_flare(i, 0) * 0.2;
                let rad = 0.02 + hash01_flare(i, 1) * 0.07;
                let gx = cx + (mx - cx) * 2.0 * t;
                let gy = cy + (my - cy) * 2.0 * t;
                let dd = (px - gx).hypot(py - gy) / scale;
                let g = (1.0 - ((dd - rad) / 0.01).abs()).max(0.0) * 0.12
                    + if dd < rad { 0.05 } else { 0.0 };
                let hue = hues[(i % 4) as usize];
                for c in 0..3 {
                    add[c] += hue[c] * g;
                }
            }
            let p = &mut row[x * 4..x * 4 + 4];
            for c in 0..3 {
                p[c] += (add[c] * tintc[c] * k).max(0.0) * p[3];
            }
        }
    });
}

pub(crate) fn channel_blur_box_cpu(
    img: &mut Image,
    ch: usize,
    r: u32,
    vertical: bool,
    repeat: bool,
) {
    if r == 0 || ch >= 4 {
        return;
    }
    let src = img.clone();
    let (w, h) = (img.w, img.h);
    let ri = r as i32;
    let denom = (2 * ri + 1) as f32;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let mut sum = 0.0f32;
            for i in -ri..=ri {
                let (qx, qy) = if vertical {
                    (x as i32, y as i32 + i)
                } else {
                    (x as i32 + i, y as i32)
                };
                if repeat {
                    let sx = qx.clamp(0, w as i32 - 1) as usize;
                    let sy = qy.clamp(0, h as i32 - 1) as usize;
                    sum += src.get(sx, sy)[ch];
                } else if qx >= 0 && qy >= 0 && (qx as usize) < w && (qy as usize) < h {
                    sum += src.get(qx as usize, qy as usize)[ch];
                }
            }
            row[x * 4 + ch] = sum / denom;
        }
    });
}
