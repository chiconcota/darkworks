//! Tiện ích truyền sở hữu Texture giữa các dây nối và đọc tín hiệu điều biến (`Mod` sockets).

use std::collections::HashMap;

use darkworks_node_graph_core::{EvaluationContext, NodeGraphDoc};

use crate::image::Image;

pub(crate) fn parse_track_index(track_name: &str, prefix: char) -> Option<usize> {
    let trimmed = track_name.trim();
    let rest = trimmed
        .strip_prefix(prefix)
        .or_else(|| trimmed.strip_prefix(prefix.to_ascii_lowercase()))?;
    let one_based: usize = rest.parse().ok()?;
    one_based.checked_sub(1)
}

pub(crate) fn count_wire_uses(doc: &NodeGraphDoc) -> HashMap<(usize, usize), usize> {
    let mut counts = HashMap::new();
    for w in &doc.wires {
        *counts.entry((w.out_node, w.out_pin)).or_insert(0) += 1;
    }
    counts
}

pub(crate) fn take_or_clone_texture(
    doc: &NodeGraphDoc,
    textures: &mut HashMap<(usize, usize), Image>,
    use_counts: &mut HashMap<(usize, usize), usize>,
    node_id: usize,
    pin: usize,
    w: usize,
    h: usize,
) -> Image {
    let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin) else {
        return Image::new(w, h);
    };
    let key = (src_id, out_pin);
    if let Some(cnt) = use_counts.get_mut(&key) {
        *cnt = cnt.saturating_sub(1);
        if *cnt == 0
            && let Some(img) = textures.remove(&key)
        {
            return img;
        }
    }
    textures
        .get(&key)
        .cloned()
        .unwrap_or_else(|| Image::new(w, h))
}

fn lookup_scalar(ctx: &EvaluationContext, src_id: usize, out_pin: usize) -> Option<f32> {
    ctx.pin_scalar_outputs
        .get(&(src_id, out_pin))
        .or_else(|| ctx.scalar_outputs.get(&src_id))
        .copied()
}

pub(crate) fn modulated_scalar(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: f32,
) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base * v;
    }
    base
}

pub(crate) fn modulated_scalar_mul(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: f32,
) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base * v.max(0.01);
    }
    base
}

pub(crate) fn modulated_scalar_add(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: f32,
) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base + v * 36.0;
    }
    base
}

pub(crate) fn modulated_scalar_add_scaled(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: f32,
    scale: f32,
) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base + v * scale;
    }
    base
}

pub(crate) fn modulated_scalar_override(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: f32,
) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return v;
    }
    base
}

pub(crate) fn modulated_vec2(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: [f32; 2],
) -> [f32; 2] {
    if let Some((src_id, _)) = doc.source_for_pin(node_id, pin)
        && let Some(&v) = ctx.vec2_outputs.get(&src_id)
    {
        return [base[0] + v[0], base[1] + v[1]];
    }
    base
}

pub(crate) fn modulated_vec2_add(
    doc: &NodeGraphDoc,
    ctx: &EvaluationContext,
    node_id: usize,
    pin: usize,
    base: [f32; 2],
) -> [f32; 2] {
    if let Some((src_id, _)) = doc.source_for_pin(node_id, pin) {
        if let Some(&v) = ctx.vec2_outputs.get(&src_id)
            && (v[0].abs() > 1e-5 || v[1].abs() > 1e-5)
        {
            return [base[0] + v[0], base[1] + v[1]];
        }
        if let Some(&s) = ctx.scalar_outputs.get(&src_id) {
            return [base[0] + s * 60.0, base[1]];
        }
    }
    base
}
