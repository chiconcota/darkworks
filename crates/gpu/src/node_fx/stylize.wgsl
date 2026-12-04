// Nhóm Stylize, Optics, BevelAlpha, RoundedCrop, LensFlare và ChannelBlur cho `NodeFxOp`.

const OP_NODE_SPHERIZE: u32 = 117u;
const OP_NODE_MAGNIFY: u32 = 118u;
const OP_NODE_EMBOSS: u32 = 119u;
const OP_NODE_BEVEL_ALPHA: u32 = 120u;
const OP_NODE_ROUNDED_CROP: u32 = 121u;
const OP_NODE_LENS_FLARE: u32 = 122u;
const OP_NODE_CHANNEL_BLUR_BOX: u32 = 123u;

fn round_rect_sdf_fx(px: f32, py: f32, l: f32, t: f32, r: f32, b: f32, rad: f32) -> f32 {
    let cx = 0.5 * (l + r);
    let cy = 0.5 * (t + b);
    let hx = max(0.5 * (r - l) - rad, 0.0);
    let hy = max(0.5 * (b - t) - rad, 0.0);
    let q = abs(vec2(px - cx, py - cy)) - vec2(hx, hy);
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

fn hash01_flare(a: u32, b: u32) -> f32 {
    var h = (a * 0x9E3779B9u) ^ (b * 0x85EBCA6Bu) ^ (7u * 0xC2B2AE35u);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    return f32(h >> 8u) / 16777216.0;
}

fn eval_node_stylize_op(op: u32, p: vec2<i32>, pc: vec2<f32>) -> NodeFxOut {
    switch op {
        case OP_NODE_SPHERIZE: {
            let r = u.p0.x;
            if r < 0.5 {
                return NodeFxOut(true, ld(p));
            }
            let c = u.p0.yz;
            let dv = pc - c;
            let d = length(dv);
            if d >= r || d < 1e-6 {
                return NodeFxOut(true, ld(p));
            }
            let n = d / r;
            let k = 1.0 - 0.5 * sqrt(max(1.0 - n * n, 0.0));
            return NodeFxOut(true, sample_bilinear(c.x + dv.x * k, c.y + dv.y * k));
        }
        case OP_NODE_MAGNIFY: {
            let c = u.p0.xy;
            let mag = max(u.p0.z, 0.01);
            let rad = u.p0.w;
            let fe = u.p1.x;
            let op_v = u.p1.y;
            let dv = pc - c;
            let d = select(length(dv), max(abs(dv.x), abs(dv.y)), u.i1.x != 0u);
            let k = select(clamp(rad - d + 0.5, 0.0, 1.0), clamp((rad - d) / fe, 0.0, 1.0), fe > 0.0) * op_v;
            let base = ld(p);
            if k <= 0.0 {
                return NodeFxOut(true, base);
            }
            let s = sample_bilinear(c.x + dv.x / mag, c.y + dv.y / mag);
            return NodeFxOut(true, mix(base, s, k));
        }
        case OP_NODE_EMBOSS: {
            let dx = u.p0.x;
            let dy = u.p0.y;
            let contrast = u.p0.z;
            let blend = u.p0.w;
            let a = sample_clamped(pc.x + dx, pc.y + dy);
            let bq = sample_clamped(pc.x - dx, pc.y - dy);
            let o = ld(p);
            if u.i1.x == 0u {
                let la = luma709(max(a.rgb, vec3(0.0)));
                let lb = luma709(max(bq.rgb, vec3(0.0)));
                let v = srgb_to_linear1(clamp(0.5 + (la - lb) * contrast * 2.0, 0.0, 1.0));
                let rgb = vec3(v * o.a) * (1.0 - blend) + o.rgb * blend;
                return NodeFxOut(true, vec4(rgb, o.a));
            }
            if o.a <= 1e-6 {
                return NodeFxOut(true, o);
            }
            let ua = select(vec3(0.0), a.rgb / a.a, a.a > 1e-6);
            let ub = select(vec3(0.0), bq.rgb / bq.a, bq.a > 1e-6);
            let diff = luma709(ua) - luma709(ub);
            let v_enc = enc(o.rgb / o.a);
            let e_col = clamp(v_enc + vec3(diff * contrast * 2.0), vec3(0.0), vec3(1.0));
            let res = dec(mix(e_col, v_enc, blend));
            return NodeFxOut(true, vec4(res * o.a, o.a));
        }
        case OP_NODE_BEVEL_ALPHA: {
            let th = u.p0.x;
            let lx = u.p0.y;
            let ly = u.p0.z;
            let inten = u.p0.w;
            let gx = sample_clamped(pc.x + th, pc.y).a - sample_clamped(pc.x - th, pc.y).a;
            let gy = sample_clamped(pc.x, pc.y + th).a - sample_clamped(pc.x, pc.y - th).a;
            let shade = -(gx * lx + gy * ly) * inten;
            let o = ld(p);
            let rgb = clamp(o.rgb + vec3(shade * o.a), vec3(0.0), vec3(o.a));
            return NodeFxOut(true, vec4(rgb, o.a));
        }
        case OP_NODE_ROUNDED_CROP: {
            let d = round_rect_sdf_fx(pc.x, pc.y, u.p0.x, u.p0.y, u.p0.z, u.p0.w, u.p1.x);
            let fe = u.p1.y;
            let a = select(clamp(0.5 - d, 0.0, 1.0), clamp(-d / fe, 0.0, 1.0), fe > 0.0);
            let o = ld(p);
            return NodeFxOut(true, o * a);
        }
        case OP_NODE_LENS_FLARE: {
            let c = u.p0.xy;
            let br = u.p0.z;
            let blend = u.p0.w;
            let scale = max(u.p1.x, 1e-3);
            let tintc = u.p1.yzw;
            let lens = min(u.i1.x, 3u);
            let ghosts = min(u.i1.y, 8u);
            let s = vec2<f32>(size());
            let mx = s.x * 0.5;
            let my = s.y * 0.5;
            let core_k_arr = array<f32, 4>(18.0, 26.0, 14.0, 22.0);
            let core_k = core_k_arr[lens];
            let d = length(pc - c) / scale;
            let core = 0.35 * exp(-d * core_k) + 0.08 * exp(-d * 3.0);
            var add = vec3(core);
            if lens == 1u || lens == 2u {
                let ring = max(1.0 - abs((d - 0.12) / 0.012), 0.0) * 0.08;
                add += vec3(0.6, 0.8, 1.0) * ring;
            }
            if lens == 3u {
                let st = exp(-(abs(pc.y - c.y) / scale) * 160.0) * exp(-(abs(pc.x - c.x) / scale) * 2.0) * 0.5;
                add += vec3(0.5, 0.7, 1.0) * st;
            }
            let hues = array<vec3<f32>, 4>(
                vec3(0.4, 0.6, 1.0),
                vec3(1.0, 0.5, 0.3),
                vec3(0.4, 1.0, 0.5),
                vec3(0.9, 0.4, 1.0),
            );
            for (var i = 0u; i < ghosts; i++) {
                let t = 0.35 + f32(i) * 0.42 + hash01_flare(i, 0u) * 0.2;
                let rad = 0.02 + hash01_flare(i, 1u) * 0.07;
                let gx = c.x + (mx - c.x) * 2.0 * t;
                let gy = c.y + (my - c.y) * 2.0 * t;
                let dd = length(pc - vec2(gx, gy)) / scale;
                let g = max(1.0 - abs((dd - rad) / 0.01), 0.0) * 0.12 + select(0.0, 0.05, dd < rad);
                add += hues[i % 4u] * g;
            }
            let o = ld(p);
            let k = br * (1.0 - blend);
            let light = max(add * tintc * k, vec3(0.0));
            return NodeFxOut(true, vec4(o.rgb + light * o.a, o.a));
        }
        case OP_NODE_CHANNEL_BLUR_BOX: {
            let ch = u.i1.x;
            let r = i32(u.i1.y);
            let vert = u.i1.z != 0u;
            let rep = u.i1.w != 0u;
            var o = ld(p);
            if r == 0 {
                return NodeFxOut(true, o);
            }
            let dir = select(vec2(1, 0), vec2(0, 1), vert);
            var sum = 0.0;
            for (var i = -r; i <= r; i++) {
                let q = p + dir * i;
                let px = select(ld_or_clear(q), ld_clamped(q), rep);
                sum += px[ch];
            }
            let val = sum / f32(2 * r + 1);
            if ch == 0u { o.x = val; }
            else if ch == 1u { o.y = val; }
            else if ch == 2u { o.z = val; }
            else { o.w = val; }
            return NodeFxOut(true, o);
        }
        default: {
            return NodeFxOut(false, vec4(0.0));
        }
    }
}
