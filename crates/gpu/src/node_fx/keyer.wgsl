// Nhóm Keyer (`Ultra Keyer` Pro 3-pass & `LumaKey`).

const OP_NODE_CHROMA_KEY_PRO: u32 = 100u;
const OP_NODE_KEYER_MATTE: u32 = 101u;
const OP_NODE_KEYER_CHOKE: u32 = 102u;
const OP_NODE_KEYER_FINISH: u32 = 103u;
const OP_NODE_LUMA_KEY: u32 = 104u;

fn chroma_pro_matte(px: vec4<f32>) -> f32 {
    if px.a <= 1e-6 {
        return 0.0;
    }
    let v = enc(px.rgb / px.a);
    let kr = 0.2126;
    let kb = 0.0722;
    let kg = 1.0 - kr - kb;
    let y = kr * v.x + kg * v.y + kb * v.z;
    let cb = (v.z - y) / (2.0 * (1.0 - kb));
    let cr = (v.x - y) / (2.0 * (1.0 - kr));
    let k_cbcr = u.p0.xy;
    let kmag2 = u.p0.z;
    let tol = u.p0.w;
    let gain = u.p1.x;
    let ped = u.p1.y;
    let hl = u.p1.z;
    let sh = u.p1.w;
    let k_y = u.p2.x;
    let proj = (cb * k_cbcr.x + cr * k_cbcr.y) / kmag2;
    let d_cb = cb - proj * k_cbcr.x;
    let d_cr = cr - proj * k_cbcr.y;
    let perp = sqrt(d_cb * d_cb + d_cr * d_cr) / sqrt(kmag2);
    let keyness = clamp(proj, 0.0, 1.5) * (1.0 - smoothstep_fx(0.0, tol, perp));
    var m = clamp(1.0 - keyness * gain, 0.0, 1.0);
    m += max(y - k_y, 0.0) * hl * 2.0 * min(keyness, 1.0);
    m += max(k_y - y, 0.0) * sh * 2.0 * min(keyness, 1.0);
    return clamp((clamp(m, 0.0, 1.0) - ped) / (1.0 - ped), 0.0, 1.0);
}

fn luma_matte(px: vec4<f32>) -> f32 {
    if px.a <= 1e-6 {
        return 0.0;
    }
    let v = enc(px.rgb / px.a);
    let y = luma709(v);
    return smoothstep_fx(u.p3.z, u.p3.w, y);
}

fn finish_keyer(o: vec4<f32>, raw_a: f32) -> vec4<f32> {
    if o.a <= 1e-6 {
        return o;
    }
    var a = raw_a;
    let m_contrast = u.p3.x;
    if m_contrast > 1e-4 {
        let g = 1.0 + m_contrast * 4.0;
        a = clamp((a - 0.5) * g + 0.5, 0.0, 1.0);
    }
    if u.i1.w != 0u {
        a = 1.0 - a;
    }
    let out_mode = u.i1.z;
    if u.i1.x == 0u {
        let dom = u.i1.y;
        let spill = u.p2.y;
        let desat = u.p2.z;
        let sluma = u.p2.w;
        var v = enc(o.rgb / o.a);
        let limit = select(select(max(v.x, v.y), max(v.x, v.z), dom == 1u), max(v.y, v.z), dom == 0u);
        let dom_val = select(select(v.z, v.y, dom == 1u), v.x, dom == 0u);
        let excess = max(dom_val - limit, 0.0);
        if excess > 0.0 && spill > 0.0 {
            let l0 = luma709(v);
            if dom == 0u { v.x -= excess * spill; }
            else if dom == 1u { v.y -= excess * spill; }
            else { v.z -= excess * spill; }
            let l1 = luma709(v);
            let k_desat = desat * min(excess * 4.0, 1.0);
            v = mix(v, vec3(l1), k_desat);
            v = v + vec3((l0 - l1) * sluma);
        }
        if a < 0.98 && spill > 0.0 {
            let lm = luma709(v);
            let k_edge = (1.0 - a) * spill * (0.35 + desat * 0.45);
            v = mix(v, vec3(lm), k_edge);
        }
        let res = dec(v);
        if out_mode == 1u {
            let g = srgb_to_linear1(a);
            return vec4(vec3(g * o.a), o.a);
        } else if out_mode == 2u {
            return vec4(res * o.a, o.a);
        } else {
            let na = o.a * a;
            return vec4(res * na, na);
        }
    } else {
        if out_mode == 1u {
            let g = srgb_to_linear1(a);
            return vec4(vec3(g * o.a), o.a);
        } else if out_mode == 2u {
            return o;
        } else {
            return vec4(o.rgb * a, o.a * a);
        }
    }
}

fn eval_node_keyer_op(op: u32, p: vec2<i32>, pc: vec2<f32>) -> NodeFxOut {
    let _unused_pc = pc;
    switch op {
        case OP_NODE_CHROMA_KEY_PRO: {
            let o = ld(p);
            if o.a <= 1e-6 {
                return NodeFxOut(true, o);
            }
            var a = chroma_pro_matte(o);
            if a > 0.0 && a < 0.98 {
                let hi = size() - vec2(1, 1);
                let n0 = chroma_pro_matte(ld(clamp(p + vec2(-1, 0), vec2(0), hi)));
                let n1 = chroma_pro_matte(ld(clamp(p + vec2(1, 0), vec2(0), hi)));
                let n2 = chroma_pro_matte(ld(clamp(p + vec2(0, -1), vec2(0), hi)));
                let n3 = chroma_pro_matte(ld(clamp(p + vec2(0, 1), vec2(0), hi)));
                let nb_min = min(min(n0, n1), min(n2, n3));
                if nb_min < 0.05 {
                    a = min(a, 0.5 * (a + nb_min));
                }
            }
            return NodeFxOut(true, finish_keyer(o, a));
        }
        case OP_NODE_LUMA_KEY: {
            let o = ld(p);
            return NodeFxOut(true, finish_keyer(o, luma_matte(o)));
        }
        case OP_NODE_KEYER_MATTE: {
            let o = ld(p);
            let a = select(luma_matte(o), chroma_pro_matte(o), u.i1.x == 0u);
            return NodeFxOut(true, vec4(a, a, a, 1.0));
        }
        case OP_NODE_KEYER_CHOKE: {
            let o = ld_aux(p);
            let raw_a = select(luma_matte(o), chroma_pro_matte(o), u.i1.x == 0u);
            let bb = ld(p).r;
            let c = u.p3.y;
            let choked = clamp((bb - c) / (1.0 - c), 0.0, 1.0);
            let a = min(raw_a, choked);
            return NodeFxOut(true, vec4(a, a, a, 1.0));
        }
        case OP_NODE_KEYER_FINISH: {
            let o = ld_aux(p);
            let a = clamp(ld(p).r, 0.0, 1.0);
            return NodeFxOut(true, finish_keyer(o, a));
        }
        default: {
            return NodeFxOut(false, vec4(0.0));
        }
    }
}
