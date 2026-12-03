//! Bộ giải quyết nguồn tín hiệu Video (`VideoInput`), Âm thanh (`AudioReactor`) và `Mod` sockets.

use std::collections::{HashMap, HashSet};

use darkworks_node_graph_core::{AudioBand, DagDocPlan, DarkNode, EvaluationContext, NodeGraphDoc};
use filmcraft_frame::AudioBuffer;
use filmcraft_geom::Affine;
use filmcraft_project::{ClipId, Project, Sequence, Track, TrackItem};
use filmcraft_time::Tick;

use crate::blend::{Blend, composite};
use crate::image::Image;
use crate::node_graph::eval_item_graph_inner;
use crate::{LayerWant, RenderOptions, SourceProvider, is_adjustment, item_layer_ex};

const MAX_VIDEO_INPUT_DEPTH: u8 = 4;

fn parse_track_index(track_name: &str, prefix: char) -> Option<usize> {
    let trimmed = track_name.trim();
    let rest = trimmed
        .strip_prefix(prefix)
        .or_else(|| trimmed.strip_prefix(prefix.to_ascii_lowercase()))?;
    let one_based: usize = rest.parse().ok()?;
    one_based.checked_sub(1)
}

fn find_video_track<'a>(seq: &'a Sequence, track_name: &str) -> Option<(usize, &'a Track)> {
    if let Some(idx) = parse_track_index(track_name, 'V')
        && let Some(tr) = seq.video_tracks.get(idx)
    {
        return Some((idx, tr));
    }
    seq.video_tracks
        .iter()
        .enumerate()
        .find(|(_, tr)| tr.name.eq_ignore_ascii_case(track_name.trim()))
}

fn find_audio_track<'a>(seq: &'a Sequence, track_name: &str) -> Option<&'a Track> {
    if let Some(idx) = parse_track_index(track_name, 'A')
        && let Some(tr) = seq.audio_tracks.get(idx)
    {
        return Some(tr);
    }
    seq.audio_tracks
        .iter()
        .find(|tr| tr.name.eq_ignore_ascii_case(track_name.trim()))
}

pub(crate) fn fit_image(img: &Image, w: usize, h: usize) -> Image {
    if img.w == w && img.h == h {
        img.clone()
    } else {
        img.transformed(
            w,
            h,
            &Affine::scale(
                w as f64 / img.w.max(1) as f64,
                h as f64 / img.h.max(1) as f64,
            ),
        )
    }
}

fn is_auto_track_key(key: &str) -> bool {
    key.is_empty() || key.eq_ignore_ascii_case("Auto") || key.eq_ignore_ascii_case("Clip")
}

fn is_below_track_key(key: &str) -> bool {
    key.eq_ignore_ascii_case("All Below") || key.eq_ignore_ascii_case("Below")
}

fn doc_has_dual_below_and_auto(doc: &NodeGraphDoc) -> bool {
    let mut has_auto = false;
    let mut has_below = false;
    for entry in &doc.nodes {
        if let DarkNode::VideoInput { track_name } = &entry.node {
            let k = track_name.trim();
            if is_auto_track_key(k) {
                has_auto = true;
            } else if is_below_track_key(k) {
                has_below = true;
            }
        }
    }
    has_auto && has_below
}

fn active_video_tracks_below(seq: &Sequence, current_item: &TrackItem, t: Tick) -> Vec<usize> {
    let Some(cur_idx) = seq
        .video_tracks
        .iter()
        .position(|tr| tr.items.iter().any(|it| it.id == current_item.id))
    else {
        return Vec::new();
    };
    seq.video_tracks[..cur_idx]
        .iter()
        .enumerate()
        .filter(|(_, tr)| tr.enabled && tr.item_at(t).is_some_and(|it| it.enabled))
        .map(|(i, _)| i)
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn render_target_item_image(
    project: &Project,
    seq: &Sequence,
    target: &TrackItem,
    t: Tick,
    opts: RenderOptions,
    sources: &dyn SourceProvider,
    below_image: Option<&Image>,
    w: usize,
    h: usize,
    depth: u8,
    visited: &mut HashSet<ClipId>,
) -> Image {
    if !target.enabled || depth >= MAX_VIDEO_INPUT_DEPTH || visited.contains(&target.id) {
        return Image::new(w, h);
    }

    if is_adjustment(project, target) {
        if target.node_graph.is_some()
            && let Some(adj) = eval_item_graph_inner(
                project,
                seq,
                target,
                t,
                opts,
                sources,
                None,
                below_image,
                depth + 1,
                visited,
            )
        {
            return fit_image(&adj, w, h);
        }
        return Image::new(w, h);
    }

    let raw = item_layer_ex(
        project,
        seq,
        target,
        t,
        opts,
        sources,
        LayerWant {
            tc: "",
            allow_region: false,
        },
    )
    .map(|l| l.into_full(w, h).0);

    if target.node_graph.is_some()
        && let Some(graded) = eval_item_graph_inner(
            project,
            seq,
            target,
            t,
            opts,
            sources,
            raw.as_ref(),
            below_image,
            depth + 1,
            visited,
        )
    {
        return fit_image(&graded, w, h);
    }

    raw.map_or_else(|| Image::new(w, h), |img| fit_image(&img, w, h))
}

#[allow(clippy::too_many_arguments)]
fn render_tracks_composite(
    project: &Project,
    seq: &Sequence,
    track_indices: &[usize],
    t: Tick,
    opts: RenderOptions,
    sources: &dyn SourceProvider,
    w: usize,
    h: usize,
    depth: u8,
    visited: &mut HashSet<ClipId>,
) -> Image {
    let mut canvas = Image::new(w, h);
    for &idx in track_indices {
        let Some(track) = seq.video_tracks.get(idx) else {
            continue;
        };
        let Some(target) = track.item_at(t) else {
            continue;
        };
        if !target.enabled {
            continue;
        }
        let below_snap = canvas.clone();
        let layer = render_target_item_image(
            project,
            seq,
            target,
            t,
            opts,
            sources,
            Some(&below_snap),
            w,
            h,
            depth,
            visited,
        );
        composite(&mut canvas, &layer, 1.0, Blend::Normal);
    }
    canvas
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_video_input(
    doc: &NodeGraphDoc,
    track_name: &str,
    project: &Project,
    seq: &Sequence,
    current_item: &TrackItem,
    t: Tick,
    opts: RenderOptions,
    sources: &dyn SourceProvider,
    clip_image: Option<&Image>,
    below_image: Option<&Image>,
    w: usize,
    h: usize,
    depth: u8,
    visited: &mut HashSet<ClipId>,
) -> Image {
    let key = track_name.trim();
    if is_adjustment(project, current_item) && doc_has_dual_below_and_auto(doc) {
        let active_below = active_video_tracks_below(seq, current_item, t);
        if active_below.len() >= 2 {
            let split = active_below.len() - 1;
            if is_auto_track_key(key) {
                return render_tracks_composite(
                    project,
                    seq,
                    &active_below[split..],
                    t,
                    opts,
                    sources,
                    w,
                    h,
                    depth,
                    visited,
                );
            }
            if is_below_track_key(key) {
                return render_tracks_composite(
                    project,
                    seq,
                    &active_below[..split],
                    t,
                    opts,
                    sources,
                    w,
                    h,
                    depth,
                    visited,
                );
            }
        } else {
            if is_auto_track_key(key) {
                return Image::new(w, h);
            }
            if is_below_track_key(key) {
                return below_image.map_or_else(|| Image::new(w, h), |img| fit_image(img, w, h));
            }
        }
    }

    if is_auto_track_key(key) {
        return clip_image
            .or(below_image)
            .map_or_else(|| Image::new(w, h), |img| fit_image(img, w, h));
    }
    if is_below_track_key(key) {
        return below_image.map_or_else(|| Image::new(w, h), |img| fit_image(img, w, h));
    }

    let Some((target_idx, track)) = find_video_track(seq, key) else {
        return Image::new(w, h);
    };

    // Nếu `current_item` nằm ngay trên track được chọn và đã giải mã sẵn `clip_image`
    if track.items.iter().any(|it| it.id == current_item.id)
        && let Some(img) = clip_image
    {
        return fit_image(img, w, h);
    }

    // Tái sử dụng `below_image` đã render sẵn nếu `track` là track Video duy nhất nằm dưới `current_item`
    if let Some(below) = below_image {
        let cur_idx = seq
            .video_tracks
            .iter()
            .position(|tr| tr.items.iter().any(|it| it.id == current_item.id));
        if let Some(ci) = cur_idx
            && target_idx < ci
            && seq.video_tracks[..ci].iter().filter(|tr| tr.enabled && tr.item_at(t).is_some_and(|it| it.enabled)).count() == 1
        {
            return fit_image(below, w, h);
        }
    }

    let Some(target) = track.item_at(t) else {
        return Image::new(w, h);
    };
    render_target_item_image(
        project,
        seq,
        target,
        t,
        opts,
        sources,
        below_image,
        w,
        h,
        depth,
        visited,
    )
}

#[derive(Clone, Copy)]
struct AudioWin {
    start: i64,
    frames: usize,
    sr: u32,
}

fn resolve_audio_buffer(
    track_name: &str,
    project: &Project,
    seq: &Sequence,
    current_item: &TrackItem,
    t: Tick,
    win: AudioWin,
    sources: &dyn SourceProvider,
) -> AudioBuffer {
    let key = track_name.trim();
    if key.is_empty() || key.eq_ignore_ascii_case("Master") || key.eq_ignore_ascii_case("Master Mix") {
        return crate::audio::mix_sequence(project, seq, win.start, win.frames, sources);
    }
    if key.eq_ignore_ascii_case("Linked") {
        if let Some(link_id) = current_item.link {
            let linked_track = seq
                .audio_tracks
                .iter()
                .find(|tr| tr.items.iter().any(|it| it.link == Some(link_id) && it.range().contains(t)))
                .or_else(|| {
                    seq.audio_tracks
                        .iter()
                        .find(|tr| tr.items.iter().any(|it| it.link == Some(link_id)))
                });
            if let Some(tr) = linked_track {
                return crate::audio::track_input(project, tr, win.start, win.frames, win.sr, sources);
            }
        }
        return crate::audio::mix_sequence(project, seq, win.start, win.frames, sources);
    }
    if let Some(tr) = find_audio_track(seq, key) {
        return crate::audio::track_input(project, tr, win.start, win.frames, win.sr, sources);
    }
    AudioBuffer {
        sample_rate: win.sr,
        channels: Vec::new(),
    }
}

/// Quy đổi biên độ RMS tuyến tính `[0.0..=1.0]` sang dBFS (`-120.0..=0.0`), dùng chung cho `AudioReactor` & Auto Cut Silence.
#[must_use]
pub fn linear_rms_to_db(rms: f32) -> f32 {
    if rms <= 1e-6 {
        -120.0
    } else {
        (20.0 * rms.log10()).clamp(-120.0, 0.0)
    }
}

/// Đo `(rms, peak)` gộp mono trên lát `[start..end]` của [`AudioBuffer`], dùng chung cho `AudioReactor` & Auto Cut Silence.
#[must_use]
pub fn mono_rms_peak(buf: &AudioBuffer, start: usize, end: usize) -> (f32, f32) {
    let Some(ch0) = buf.channels.first() else {
        return (0.0, 0.0);
    };
    let hi = end.min(ch0.len());
    let lo = start.min(hi);
    if lo >= hi {
        return (0.0, 0.0);
    }
    let ch1 = buf.channels.get(1);
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    for (i, &c0) in ch0.iter().enumerate().take(hi).skip(lo) {
        let s = ch1.map_or(c0, |c1| 0.5 * (c0 + c1[i]));
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += (s as f64) * (s as f64);
    }
    let rms = (sum_sq / (hi - lo) as f64).sqrt() as f32;
    (rms, peak)
}

fn measure_band_envelope(
    buf: &AudioBuffer,
    band: AudioBand,
    smooth: f32,
    decay: f32,
    warmup: usize,
) -> f32 {
    let Some(ch0) = buf.channels.first() else {
        return 0.0;
    };
    let n = ch0.len();
    if n == 0 {
        return 0.0;
    }
    let sr = buf.sample_rate.max(8000) as f32;
    let dt = 1.0 / sr;
    let rc_alpha = |hz: f32| -> f32 {
        let rc = 1.0 / (std::f32::consts::TAU * hz.max(1.0));
        dt / (rc + dt)
    };
    let a_sub = rc_alpha(85.0);
    let a_bass = rc_alpha(160.0);
    let a_lmid = rc_alpha(450.0);
    let a_hmid = rc_alpha(2400.0);

    let ch1 = buf.channels.get(1);
    let measure_start = warmup.min(n.saturating_sub(1));
    let hop = 256usize;
    let tau_att = 0.002 + smooth.clamp(0.0, 1.0) * 0.120;
    let tau_dec = 0.015 + decay.clamp(0.0, 1.0).max(smooth.clamp(0.0, 1.0) * 0.4) * 0.450;

    let mut env = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    let mut count = 0usize;
    let mut lp1 = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut lp_low = 0.0f32;

    for (i, &c0) in ch0.iter().enumerate() {
        let s = ch1.map_or(c0, |c1| 0.5 * (c0 + c1[i]));
        let val = match band {
            AudioBand::MasterPeak => s,
            AudioBand::SubBass => {
                lp1 += a_sub * (s - lp1);
                lp2 += a_sub * (lp1 - lp2);
                lp2
            }
            AudioBand::Bass => {
                lp1 += a_bass * (s - lp1);
                lp2 += a_bass * (lp1 - lp2);
                lp2
            }
            AudioBand::LowMid => {
                lp1 += a_lmid * (s - lp1);
                lp_low += a_bass * (s - lp_low);
                lp1 - lp_low
            }
            AudioBand::HighMid => {
                lp1 += a_hmid * (s - lp1);
                lp_low += a_lmid * (s - lp_low);
                lp1 - lp_low
            }
            AudioBand::Treble => {
                lp1 += a_hmid * (s - lp1);
                s - lp1
            }
        };
        if i >= measure_start {
            let abs_v = val.abs();
            if abs_v > peak {
                peak = abs_v;
            }
            sum_sq += (val as f64) * (val as f64);
            count += 1;
            if count >= hop || i + 1 == n {
                let rms = (sum_sq / count.max(1) as f64).sqrt() as f32;
                let energy = 0.55 * rms + 0.45 * peak;
                let level = (energy * 2.4).powf(0.85).clamp(0.0, 1.0);
                let dt_block = count as f32 / sr;
                let tau = if level > env { tau_att } else { tau_dec };
                let alpha = 1.0 - (-dt_block / tau).exp();
                env += alpha * (level - env);
                sum_sq = 0.0;
                peak = 0.0;
                count = 0;
            }
        }
    }
    env.clamp(0.0, 1.0)
}

/// Tính RMS/Envelope nhân quả riêng cho từng `AudioReactor` node theo nguồn track, `band`, `smooth` và `decay`.
pub(crate) fn compute_audio_rms_map(
    project: &Project,
    seq: &Sequence,
    current_item: &TrackItem,
    t: Tick,
    plan: &DagDocPlan,
    sources: &dyn SourceProvider,
) -> HashMap<usize, f32> {
    let mut reactors: Vec<(usize, AudioBand, f32, f32, String)> = Vec::new();
    let mut max_lookback_sec = 0.08f32;
    for s in &plan.steps {
        if let DarkNode::AudioReactor {
            band,
            smooth,
            decay,
            track_name,
            ..
        } = &s.node
        {
            let sm = smooth.clamp(0.0, 1.0);
            let dc = decay.clamp(0.0, 1.0);
            max_lookback_sec = max_lookback_sec.max(0.08 + dc.max(sm * 0.4) * 0.48);
            reactors.push((s.node_id, *band, sm, dc, track_name.clone()));
        }
    }
    let mut result = HashMap::new();
    if reactors.is_empty() {
        return result;
    }

    let sr = seq.settings.sample_rate.max(8000);
    let lookback_frames = (max_lookback_sec * sr as f32).round() as usize;
    let lookahead_frames = 256usize;
    let warmup = 2048usize;
    let total_frames = warmup + lookback_frames + lookahead_frames;
    let start = ((t.seconds() * sr as f64).round() as i64)
        .saturating_sub(lookback_frames as i64)
        .saturating_sub(warmup as i64);
    let win = AudioWin { start, frames: total_frames, sr };

    let mut buffers: HashMap<String, AudioBuffer> = HashMap::new();
    for (id, band, smooth, decay, track_name) in reactors {
        let cache_key = track_name.trim().to_ascii_lowercase();
        let buf = buffers.entry(cache_key).or_insert_with(|| {
            resolve_audio_buffer(&track_name, project, seq, current_item, t, win, sources)
        });
        if buf.channels.is_empty() || buf.channels[0].is_empty() {
            result.insert(id, 0.0);
            continue;
        }
        let level = measure_band_envelope(buf, band, smooth, decay, warmup);
        result.insert(id, level);
    }
    result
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

pub(crate) fn modulated_scalar(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: f32) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base * v;
    }
    base
}

pub(crate) fn modulated_scalar_mul(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: f32) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return base * v.max(0.01);
    }
    base
}

pub(crate) fn modulated_scalar_add(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: f32) -> f32 {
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

pub(crate) fn modulated_scalar_override(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: f32) -> f32 {
    if let Some((src_id, out_pin)) = doc.source_for_pin(node_id, pin)
        && let Some(v) = lookup_scalar(ctx, src_id, out_pin)
    {
        return v;
    }
    base
}

pub(crate) fn modulated_vec2(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: [f32; 2]) -> [f32; 2] {
    if let Some((src_id, _)) = doc.source_for_pin(node_id, pin)
        && let Some(&v) = ctx.vec2_outputs.get(&src_id)
    {
        return [base[0] + v[0], base[1] + v[1]];
    }
    base
}

pub(crate) fn modulated_vec2_add(doc: &NodeGraphDoc, ctx: &EvaluationContext, node_id: usize, pin: usize, base: [f32; 2]) -> [f32; 2] {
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
