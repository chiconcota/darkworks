//! Bộ giải quyết nguồn Video (`VideoInput`: `Auto`/`Clip`, `All Below`, `V1..V4` và tách kênh `Transition`).

use std::collections::HashSet;

use darkworks_node_graph_core::{DarkNode, NodeGraphDoc};
use filmcraft_geom::Affine;
use filmcraft_project::{ClipId, Project, Sequence, Track, TrackItem};
use filmcraft_time::Tick;

use crate::blend::{Blend, composite};
use crate::image::Image;
use crate::node_graph::eval_item_graph_inner;
use crate::nodes::signals::parse_track_index;
use crate::{LayerWant, RenderOptions, SourceProvider, is_adjustment, item_layer_ex};

const MAX_VIDEO_INPUT_DEPTH: u8 = 4;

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
            && seq.video_tracks[..ci]
                .iter()
                .filter(|tr| tr.enabled && tr.item_at(t).is_some_and(|it| it.enabled))
                .count()
                == 1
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
