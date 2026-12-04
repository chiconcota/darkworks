// Nhóm Distort / Blur / Transform (`RadialZoom`, `DistortLens`, `ResampleArea`).

const OP_NODE_RADIAL_ZOOM: u32 = 105u;
const OP_NODE_PIXELATE: u32 = 106u;
const OP_NODE_CHROMATIC_ABERRATION: u32 = 107u;
const OP_NODE_RIPPLE_WAVE: u32 = 108u;
const OP_NODE_LENS_DISTORT: u32 = 109u;
const OP_NODE_TWIRL: u32 = 110u;
const OP_NODE_FIND_EDGES: u32 = 111u;
const OP_NODE_NOISE_GRAIN: u32 = 112u;
const OP_NODE_TURBULENT_DISPLACE: u32 = 113u;
const OP_NODE_RESAMPLE_AREA: u32 = 114u;

fn hash3_u32(x: u32, y: u32, z: u32) -> f32 {
    var h = (x * 0x9E3779B9u) ^ (y * 0x85EBCA6Bu) ^ (z * 0xC2B2AE35u);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    h ^= h >> 16u;
    return f32(h >> 8u) / 16777216.0;
}

fn fade(t: f32) -> f32 {
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

fn hash_u32(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    var h = (u32(x) * 0x9E3779B9u) ^ (u32(y) * 0x85EBCA6Bu) ^ (u32(z) * 0xC2B2AE35u) ^ (seed * 0x27D4EB2Fu);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    return h;
}

fn grad3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    let idx = h & 15u;
    var u0 = x;
    var v0 = y;
    if idx == 1u { u0 = -x; v0 = y; }
    else if idx == 2u { u0 = x; v0 = -y; }
    else if idx == 3u { u0 = -x; v0 = -y; }
    else if idx == 4u { u0 = x; v0 = z; }
    else if idx == 5u { u0 = -x; v0 = z; }
    else if idx == 6u { u0 = x; v0 = -z; }
    else if idx == 7u { u0 = -x; v0 = -z; }
    else if idx == 8u { u0 = y; v0 = z; }
    else if idx == 9u { u0 = -y; v0 = z; }
    else if idx == 10u { u0 = y; v0 = -z; }
    else if idx == 11u { u0 = -y; v0 = -z; }
    else if idx == 12u { u0 = y; v0 = x; }
    else if idx == 13u { u0 = -y; v0 = z; }
    else if idx == 14u { u0 = y; v0 = -x; }
    else if idx == 15u { u0 = -y; v0 = -z; }
    let s1 = select(-u0, u0, (h & 1u) == 0u);
    let s2 = select(-v0, v0, (h & 2u) == 0u);
    return s1 + s2;
}

fn noise3_u32(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let xi = floor(x);
    let yi = floor(y);
    let zi = floor(z);
    let xf = x - xi;
    let yf = y - yi;
    let zf = z - zi;
    let ix = i32(xi);
    let iy = i32(yi);
    let iz = i32(zi);
    let fu = fade(xf);
    let fv = fade(yf);
    let fw = fade(zf);
    let x00 = mix(
        grad3(hash_u32(ix, iy, iz, seed), xf, yf, zf),
        grad3(hash_u32(ix + 1, iy, iz, seed), xf - 1.0, yf, zf),
        fu,
    );
    let x10 = mix(
        grad3(hash_u32(ix, iy + 1, iz, seed), xf, yf - 1.0, zf),
        grad3(hash_u32(ix + 1, iy + 1, iz, seed), xf - 1.0, yf - 1.0, zf),
        fu,
    );
    let x01 = mix(
        grad3(hash_u32(ix, iy, iz + 1, seed), xf, yf, zf - 1.0),
        grad3(hash_u32(ix + 1, iy, iz + 1, seed), xf - 1.0, yf, zf - 1.0),
        fu,
    );
    let x11 = mix(
        grad3(hash_u32(ix, iy + 1, iz + 1, seed), xf, yf - 1.0, zf - 1.0),
        grad3(hash_u32(ix + 1, iy + 1, iz + 1, seed), xf - 1.0, yf - 1.0, zf - 1.0),
        fu,
    );
    return mix(mix(x00, x10, fv), mix(x01, x11, fv), fw) * 0.9;
}

fn fbm3(x: f32, y: f32, z: f32) -> f32 {
    var sum = 0.0;
    var amp = 1.0;
    var freq = 1.0;
    var norm = 0.0;
    for (var i = 0u; i < 3u; i++) {
        sum += noise3_u32(x * freq, y * freq, z * freq + f32(i) * 17.13, 17u + i) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    return sum / norm;
}

fn eval_node_distort_op(op: u32, p: vec2<i32>, pc: vec2<f32>) -> NodeFxOut {
    switch op {
        case OP_NODE_RADIAL_ZOOM: {
            let strength = u.p0.x;
            let c = u.p0.yz;
            let taps = u.i1.x;
            if abs(strength) < 1e-4 || taps < 2u {
                return NodeFxOut(true, ld(p));
            }
            let d = c - pc;
            var acc = vec4(0.0);
            let denom = f32(taps - 1u);
            for (var i = 0u; i < taps; i++) {
                let frac = f32(i) / denom * strength;
                acc += sample_clamped(pc.x + d.x * frac, pc.y + d.y * frac);
            }
            return NodeFxOut(true, acc / f32(taps));
        }
        case OP_NODE_PIXELATE: {
            let s = vec2<f32>(size());
            let bw = max(s.x / f32(max(u.i1.x, 1u)), 1.0);
            let bh = max(s.y / f32(max(u.i1.y, 1u)), 1.0);
            let cxp = (floor((f32(p.x) + 1e-4) / bw) + 0.5) * bw;
            let cyp = (floor((f32(p.y) + 1e-4) / bh) + 0.5) * bh;
            return NodeFxOut(true, sample_clamped(cxp, cyp));
        }
        case OP_NODE_CHROMATIC_ABERRATION: {
            let shift = u.p0.x;
            if abs(shift) < 0.1 {
                return NodeFxOut(true, ld(p));
            }
            let r = sample_clamped(pc.x + shift, pc.y).r;
            let ga = ld(p);
            let b = sample_clamped(pc.x - shift, pc.y).b;
            return NodeFxOut(true, vec4(r, ga.g, b, ga.a));
        }
        case OP_NODE_RIPPLE_WAVE: {
            let off_y = u.p0.x * sin(pc.x * u.p0.y - u.p0.z);
            return NodeFxOut(true, sample_bilinear(pc.x, pc.y + off_y));
        }
        case OP_NODE_LENS_DISTORT: {
            let k = u.p0.x;
            let c = u.p0.yz;
            let norm = u.p0.w;
            let inv_norm = 1.0 / max(norm, 1e-4);
            let d = (pc - c) * inv_norm;
            let r2 = dot(d, d);
            let s = 1.0 - k * r2;
            return NodeFxOut(true, sample_bilinear(c.x + d.x * s * norm, c.y + d.y * s * norm));
        }
        case OP_NODE_TWIRL: {
            let ang = u.p0.x;
            let rad = max(u.p0.y, 1e-4);
            let c = u.p0.zw;
            let d = pc - c;
            let dist = length(d);
            if dist >= rad {
                return NodeFxOut(true, sample_bilinear(pc.x, pc.y));
            }
            let k = 1.0 - dist / rad;
            let a = ang * k * k;
            let sn = sin(a);
            let cs = cos(a);
            return NodeFxOut(true, sample_bilinear(c.x + d.x * cs - d.y * sn, c.y + d.x * sn + d.y * cs));
        }
        case OP_NODE_FIND_EDGES: {
            let l_nw = luma709(ld_clamped(p + vec2(-1, -1)).rgb);
            let l_n  = luma709(ld_clamped(p + vec2(0, -1)).rgb);
            let l_ne = luma709(ld_clamped(p + vec2(1, -1)).rgb);
            let l_w  = luma709(ld_clamped(p + vec2(-1, 0)).rgb);
            let l_e  = luma709(ld_clamped(p + vec2(1, 0)).rgb);
            let l_sw = luma709(ld_clamped(p + vec2(-1, 1)).rgb);
            let l_s  = luma709(ld_clamped(p + vec2(0, 1)).rgb);
            let l_se = luma709(ld_clamped(p + vec2(1, 1)).rgb);
            let gx = l_ne + 2.0 * l_e + l_se - l_nw - 2.0 * l_w - l_sw;
            let gy = l_sw + 2.0 * l_s + l_se - l_nw - 2.0 * l_n - l_ne;
            var m = min(sqrt(gx * gx + gy * gy), 1.0);
            if u.i1.x == 0u {
                m = 1.0 - m;
            }
            let o = ld(p);
            let blend = clamp(u.p0.x, 0.0, 1.0);
            return NodeFxOut(true, vec4(vec3(m * o.a) * (1.0 - blend) + o.rgb * blend, o.a));
        }
        case OP_NODE_NOISE_GRAIN: {
            let o = ld(p);
            let amt = u.p0.x;
            if o.a <= 1e-6 || amt < 1e-4 {
                return NodeFxOut(true, o);
            }
            let grain = max(u.p0.y, 1.0);
            let color_mix = clamp(u.p0.z, 0.0, 1.0);
            let seed = u.i1.x;
            let gx = u32(f32(p.x) / grain);
            let gy = u32(f32(p.y) / grain);
            let n0 = hash3_u32(gx, gy, seed) - 0.5;
            let n1 = n0 + (hash3_u32(gx, gy, seed + 7777u) - 0.5 - n0) * color_mix;
            let n2 = n0 + (hash3_u32(gx, gy, seed + 99991u) - 0.5 - n0) * color_mix;
            let c = enc(o.rgb / o.a);
            let res = dec(clamp(c + vec3(n0, n1, n2) * amt, vec3(0.0), vec3(1.0)));
            return NodeFxOut(true, vec4(res * o.a, o.a));
        }
        case OP_NODE_TURBULENT_DISPLACE: {
            let amt = u.p0.x;
            if abs(amt) < 0.05 {
                return NodeFxOut(true, ld(p));
            }
            let inv_size = 1.0 / max(u.p0.y, 1.0);
            let cu = pc.x * inv_size + u.p0.z;
            let cv = pc.y * inv_size + u.p0.w;
            let evo = u.p1.x;
            let nx = fbm3(cu, cv, evo);
            let ny = fbm3(cu + 31.7, cv + 12.3, evo + 3.1);
            return NodeFxOut(true, sample_bilinear(pc.x + nx * amt, pc.y + ny * amt));
        }
        case OP_NODE_RESAMPLE_AREA: {
            if u32(p.x) < u.i1.x || u32(p.x) >= u.i1.y || u32(p.y) < u.i1.z || u32(p.y) >= u.i1.w {
                return NodeFxOut(true, vec4(0.0));
            }
            let s = size();
            let taps = clamp(i32(u.p1.w + 0.5), 2, 8);
            let inv_n = 1.0 / f32(taps);
            var acc = vec4(0.0);
            for (var iy: i32 = 0; iy < taps; iy++) {
                let py = pc.y + (f32(iy) + 0.5) * inv_n - 0.5;
                for (var ix: i32 = 0; ix < taps; ix++) {
                    let px = pc.x + (f32(ix) + 0.5) * inv_n - 0.5;
                    let uu = u.p0.x * px + u.p0.z * py + u.p1.x;
                    let vv = u.p0.y * px + u.p0.w * py + u.p1.y;
                    if uu >= -1.0 && vv >= -1.0 && uu <= f32(s.x) + 1.0 && vv <= f32(s.y) + 1.0 {
                        acc = acc + sample_bilinear(uu, vv);
                    }
                }
            }
            return NodeFxOut(true, (acc * (inv_n * inv_n)) * u.p1.z);
        }
        default: {
            return NodeFxOut(false, vec4(0.0));
        }
    }
}
