// Nhóm Color (`ColorLookWheels` & `ColorCurve1D`).

const OP_NODE_COLOR_LOOK_WHEELS: u32 = 115u;
const OP_NODE_COLOR_CURVE_1D: u32 = 116u;

fn s_curve_look(v: f32, k: f32) -> f32 {
    let x = clamp(v, 0.0, 1.0);
    return x + (x * x * (3.0 - 2.0 * x) - x) * k;
}

fn apply_look_rgb(look: u32, c: vec3<f32>) -> vec3<f32> {
    let l = luma709(c);
    switch look {
        case 1u: {
            let sh = vec3(0.0, 0.08, 0.1);
            let hi = vec3(0.1, 0.04, -0.06);
            let d = c + sh * (1.0 - l) + hi * l;
            return vec3(s_curve_look(d.x, 0.35), s_curve_look(d.y, 0.35), s_curve_look(d.z, 0.35));
        }
        case 2u: {
            let d = vec3(c.x * 1.06 + 0.02, c.y * 1.0 + 0.01, c.z * 0.9);
            return mix(d, vec3(l), 0.15) * 0.94 + vec3(0.04);
        }
        case 3u: {
            let d = vec3(c.x * 0.9, c.y * 0.98, c.z * 1.1 + 0.02);
            return vec3(s_curve_look(d.x, 0.2), s_curve_look(d.y, 0.2), s_curve_look(d.z, 0.2));
        }
        case 4u: {
            let d = mix(c, vec3(l), 0.55);
            return vec3(s_curve_look(d.x, 0.6), s_curve_look(d.y, 0.6), s_curve_look(d.z, 0.6));
        }
        case 5u: {
            return vec3(0.08) + mix(c, vec3(l), 0.25) * 0.84;
        }
        case 6u: {
            return vec3(s_curve_look(l, 0.3));
        }
        case 7u: {
            let d = vec3(c.x * 1.1 + 0.03, c.y * 1.02 + 0.01, c.z * 0.82);
            return vec3(s_curve_look(d.x, 0.15), s_curve_look(d.y, 0.15), s_curve_look(d.z, 0.15));
        }
        case 8u: {
            return vec3(c.x * 0.75, c.y * 0.85, c.z * 1.15) * 0.8;
        }
        default: {
            return c;
        }
    }
}

fn sample_lut_24(x: f32) -> f32 {
    let lut = array<f32, 24>(
        u.p0.x, u.p0.y, u.p0.z, u.p0.w,
        u.p1.x, u.p1.y, u.p1.z, u.p1.w,
        u.p2.x, u.p2.y, u.p2.z, u.p2.w,
        u.p3.x, u.p3.y, u.p3.z, u.p3.w,
        u.p4.x, u.p4.y, u.p4.z, u.p4.w,
        u.p5.x, u.p5.y, u.p5.z, u.p5.w,
    );
    let p = clamp(x, 0.0, 1.0) * 23.0;
    let i = i32(p);
    let j = min(i + 1, 23);
    return lut[i] + (lut[j] - lut[i]) * (p - f32(i));
}

fn eval_node_color_op(op: u32, p: vec2<i32>, pc: vec2<f32>) -> NodeFxOut {
    let _unused_pc = pc;
    switch op {
        case OP_NODE_COLOR_LOOK_WHEELS: {
            let o = ld(p);
            if o.a <= 1e-6 {
                return NodeFxOut(true, o);
            }
            var v = enc(o.rgb / o.a);
            let look = u.i1.x;
            let look_k = u.p0.w;
            if look > 0u && abs(look_k) > 1e-5 {
                let lk = apply_look_rgb(look, v);
                v = v + (lk - v) * look_k;
            }
            let ws = u.p0.xyz;
            let wm = u.p1.xyz;
            let wh = u.p2.xyz;
            let l = clamp(luma709(v), 0.0, 1.0);
            let wsh = (1.0 - l) * (1.0 - l);
            let whi = l * l;
            let wmid = max(1.0 - wsh - whi, 0.0);
            v = v + ws * (0.3 * wsh) + wm * (0.3 * wmid);
            v = v * (vec3(1.0) + wh * (0.5 * whi));
            return NodeFxOut(true, vec4(dec(v) * o.a, o.a));
        }
        case OP_NODE_COLOR_CURVE_1D: {
            let o = ld(p);
            if o.a <= 1e-6 {
                return NodeFxOut(true, o);
            }
            var v = enc(o.rgb / o.a);
            let ch = u.i1.x;
            if ch == 0u {
                v = vec3(sample_lut_24(v.x), sample_lut_24(v.y), sample_lut_24(v.z));
            } else if ch == 1u {
                v.x = sample_lut_24(v.x);
            } else if ch == 2u {
                v.y = sample_lut_24(v.y);
            } else if ch == 3u {
                v.z = sample_lut_24(v.z);
            }
            return NodeFxOut(true, vec4(dec(v) * o.a, o.a));
        }
        default: {
            return NodeFxOut(false, vec4(0.0));
        }
    }
}
