//! Transform Handles cho Node Graph `Transform2D` (Task 4.7).
//!
//! Khi clip được chọn có `node_graph` chứa `DarkNode::Transform2D`, vẽ box quanh clip trên
//! Program monitor và cho phép kéo (Position / Scale / Rotation / Anchor) giống như legacy
//! `EffectInstance` "transform", nhưng ghi thẳng vào node qua `nodeGraph.setParam` (kèm keyframe
//! tại playhead nếu track tương ứng đang bật). Đây là đường dữ liệu chính của Darkworks — node
//! graph thay thế hoàn toàn effect legacy.

use egui::{Color32, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use filmcraft_geom::{Affine, Vec2};
use filmcraft_project::ClipId;
use serde_json::{Value, json};

use crate::FilmcraftApp;
use crate::panels::graphics::{frame_to_screen, handle_points, unscale};

/// How close (in points) the pointer must be to a handle or the anchor point to grab it.
const GRAB: f32 = 8.0;
const CORNER: f32 = 5.0;
const EDGE: f32 = 4.0;
const ANCHOR_RADIUS: f32 = 7.0;
const ANCHOR_ARM: f32 = ANCHOR_RADIUS;
const ANCHOR_GRAB: f32 = 11.0;
const ROTATE_REACH: f32 = 24.0;
const REACH_INSET: f32 = 12.0 + CORNER;
const MERGE: &str = "programTransformNode";

/// What a press on the box takes hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    Move,
    Handle(usize),
    Rotate,
    Anchor,
}

/// The node's box on the monitor and the values it is drawn from.
#[derive(Clone, Copy, Debug)]
struct Placement {
    outer: Affine,
    to_screen: Affine,
    quad: [Pos2; 4],
    handles: [Pos2; 8],
    anchor_at: Pos2,
    position: Vec2,
    anchor: Vec2,
    height: f64,
    width: f64,
    rotation: f64,
    uniform: bool,
    /// The node id in the clip's graph (`nodeGraph.setParam` addresses it).
    node: usize,
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    node: usize,
    grab: Grab,
    start: Pos2,
    from: Placement,
    angle: f64,
    turned: f64,
}

fn sp(m: &Affine, v: Vec2) -> Pos2 {
    let q = m.apply(v);
    pos2(q.x as f32, q.y as f32)
}

fn quad_of(m: &Affine, size: (u32, u32)) -> [Pos2; 4] {
    let (w, h) = (f64::from(size.0), f64::from(size.1));
    [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|(x, y)| sp(m, Vec2::new(x, y)))
}

fn inside(quad: &[Pos2; 4], p: Pos2) -> bool {
    let sides = quad.iter().zip(quad.iter().cycle().skip(1)).map(|(a, b)| (*b - *a).x * (p - *a).y - (*b - *a).y * (p - *a).x);
    let (mut pos, mut neg) = (false, false);
    for s in sides {
        pos |= s > 0.0;
        neg |= s < 0.0;
    }
    pos != neg
}

fn within<const N: usize>(points: [Pos2; N], view: Rect) -> [Pos2; N] {
    if !(view.is_finite() && view.is_positive()) {
        return points;
    }
    points.map(|p| pos2(p.x.max(view.min.x).min(view.max.x), p.y.max(view.min.y).min(view.max.y)))
}

fn seg_dist(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let l2 = ab.length_sq();
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + ab * t)).length()
}

fn grab_at(pl: &Placement, p: Pos2) -> Option<Grab> {
    if (pl.anchor_at - p).length() <= ANCHOR_GRAB {
        return Some(Grab::Anchor);
    }
    if let Some(n) = pl.handles.iter().position(|h| (*h - p).length() <= GRAB) {
        return Some(Grab::Handle(n));
    }
    if inside(&pl.quad, p) {
        return Some(Grab::Move);
    }
    let n = pl.quad.len();
    let near = (0..n).filter_map(|i| Some(seg_dist(p, *pl.quad.get(i)?, *pl.quad.get((i + 1) % n)?))).any(|d| d <= ROTATE_REACH);
    near.then_some(Grab::Rotate)
}

fn centre(quad: &[Pos2; 4]) -> Pos2 {
    let [tl, _, br, _] = *quad;
    tl + (br - tl) * 0.5
}

fn angle_deg(v: egui::Vec2) -> f64 {
    f64::from(v.y.atan2(v.x).to_degrees())
}

fn scale_factors(pl: &Placement, n: usize, start: Pos2, cur: Pos2) -> (f64, f64) {
    let [tl, tr, _, bl] = pl.quad;
    let (ux, uy) = ((tr - tl).normalized(), (bl - tl).normalized());
    let (from, to) = (start - pl.anchor_at, cur - pl.anchor_at);
    let along = |dir: egui::Vec2| {
        let a = from.dot(dir);
        if a.abs() < 1.0 { 1.0 } else { f64::from((to.dot(dir) / a).max(0.0)) }
    };
    match (n, pl.uniform) {
        (0..=3, true) => {
            let f = along(from.normalized());
            (f, f)
        }
        (0..=3, false) => (along(ux), along(uy)),
        (4 | 6, true) => (along(uy), along(uy)),
        (4 | 6, false) => (1.0, along(uy)),
        (_, true) => (along(ux), along(ux)),
        (_, false) => (along(ux), 1.0),
    }
}

/// The node `Transform2D` of the selected clip (first in its graph).
pub(crate) fn node_transform2d(app: &FilmcraftApp, clip: ClipId) -> Option<(usize, filmcraft_project::node_graph::DarkNode)> {
    let seq = app.session.active_sequence()?;
    let (_, it) = seq.find_item(clip)?;
    let doc = it.node_graph.as_ref()?;
    doc.nodes
        .iter()
        .find(|n| matches!(n.node, filmcraft_project::node_graph::DarkNode::Transform2D { .. }))
        .map(|n| (n.id, n.node.clone()))
}

/// The box of the clip's `Transform2D` node on the monitor, with handles kept inside `reach`.
fn placement(app: &FilmcraftApp, clip: ClipId, pic: Rect, reach: Rect, frame: (u32, u32)) -> Option<Placement> {
    let (node_id, node) = node_transform2d(app, clip)?;
    let seq = app.session.active_sequence()?;
    let project = &app.session.project;
    let (_, it) = seq.find_item(clip)?;
    let size = filmcraft_render::source_size(project, it.item).unwrap_or(frame);
    let view = frame_to_screen(pic, frame);
    // node graph thay thế motion legacy: outer = motion (identity nếu không có motion enabled)
    let motion = filmcraft_render::motion_matrix(seq, it, size, filmcraft_render::source_par(project, it.item), it.effect_time_at(app.session.playhead()));
    let outer = view.then_apply(&motion);
    let filmcraft_project::node_graph::DarkNode::Transform2D {
        position,
        scale,
        rotation_deg,
        anchor,
        uniform_scale,
        skew,
        skew_axis,
        ..
    } = &node
    else {
        return None;
    };
    let (anchor, position) = (
        Vec2::new(f64::from(anchor[0]), f64::from(anchor[1])),
        Vec2::new(f64::from(position[0]), f64::from(position[1])),
    );
    // node Transform2D: scale là [w, h] trực tiếp (không phải phần trăm như legacy Motion)
    let (width, height) = (f64::from(scale[0]), f64::from(scale[1]));
    let (sh, sw) = (height, width);
    let axis = f64::from(*skew_axis);
    let shear = Affine { c: f64::from(*skew).to_radians().tan(), ..Affine::IDENTITY };
    let skew = Affine::rotate_deg(axis).then_apply(&shear).then_apply(&Affine::rotate_deg(-axis));
    let own = Affine::translate(position.x, position.y)
        .then_apply(&Affine::rotate_deg(f64::from(*rotation_deg)))
        .then_apply(&skew)
        .then_apply(&Affine::scale(sw, sh))
        .then_apply(&Affine::translate(-anchor.x, -anchor.y));
    let to_screen = outer.then_apply(&own);
    let quad = quad_of(&to_screen, size);
    let anchor_at = sp(&to_screen, anchor);
    quad.iter().chain([&anchor_at]).all(|p| p.x.is_finite() && p.y.is_finite()).then_some(Placement {
        outer,
        to_screen,
        quad,
        handles: within(handle_points(&quad), reach),
        anchor_at,
        position,
        anchor,
        height,
        width,
        rotation: f64::from(*rotation_deg),
        uniform: *uniform_scale,
        node: node_id,
    })
}

/// The parameter values a drag sets with the pointer at `cur`.
fn changes(d: &Drag, cur: Pos2, moved: egui::Vec2) -> Vec<(&'static str, Value)> {
    let pl = &d.from;
    let point = |v: Vec2| (v.x.is_finite() && v.y.is_finite()).then(|| json!([v.x.clamp(-100_000.0, 100_000.0), v.y.clamp(-100_000.0, 100_000.0)]));
    let number = |v: f64, max: f64| v.is_finite().then(|| json!(v.clamp(-max, max)));
    let scale = |v: f64| v.is_finite().then(|| json!(v.clamp(0.0, 10_000.0)));
    let out = match d.grab {
        Grab::Move => vec![("position", point(pl.position + unscale(&pl.outer, moved)))],
        Grab::Anchor => vec![("anchor", point(pl.anchor + unscale(&pl.to_screen, moved))), ("position", point(pl.position + unscale(&pl.outer, moved)))],
        Grab::Handle(n) => {
            let (fx, fy) = scale_factors(pl, n, d.start, cur);
            let height = if pl.uniform { "scale" } else { "scale.y" };
            let width = "scale.x";
            match n {
                _ if pl.uniform => vec![(height, scale(pl.height * fy))],
                4 | 6 => vec![(height, scale(pl.height * fy))],
                5 | 7 => vec![(width, scale(pl.width * fx))],
                _ => vec![(height, scale(pl.height * fy)), (width, scale(pl.width * fx))],
            }
        }
        Grab::Rotate => vec![("rotation_deg", number(pl.rotation + d.turned, 36_000.0))],
    };
    out.into_iter().filter_map(|(param, v)| Some((param, v?))).collect()
}

/// The pointer for what it would take hold of.
fn cursor(ui: &egui::Ui, pl: &Placement, grab: Grab) {
    let icon = match grab {
        Grab::Move => CursorIcon::Move,
        Grab::Anchor => CursorIcon::Crosshair,
        Grab::Handle(n) => handle_points(&pl.quad).get(n).map_or(CursorIcon::Move, |h| {
            let v = *h - centre(&pl.quad);
            let deg = v.y.atan2(v.x).to_degrees().rem_euclid(180.0);
            if !(22.5..157.5).contains(&deg) { CursorIcon::ResizeHorizontal }
            else if deg < 67.5 { CursorIcon::ResizeNwSe }
            else if deg < 112.5 { CursorIcon::ResizeVertical }
            else { CursorIcon::ResizeNeSw }
        }),
        Grab::Rotate => CursorIcon::Default,
    };
    ui.ctx().set_cursor_icon(icon);
}

/// The node's box on the Program monitor picture `pic`, with drag wired to `nodeGraph.setParam`.
pub(crate) fn monitor_overlay(app: &mut FilmcraftApp, ui: &mut egui::Ui, pic: Rect, frame: (u32, u32)) {
    if app.ui.tool != crate::state::Tool::Selection || app.ui.mask_pen.is_some() {
        return;
    }
    let Some(&clip) = app.session.state.selection.first() else { return };
    let reach = ui.clip_rect().shrink(REACH_INSET);
    let Some(pl) = placement(app, clip, pic, reach, frame) else { return };

    let accent = app.tokens.accent;
    let painter = ui.painter();
    painter.add(egui::Shape::closed_line(pl.quad.to_vec(), Stroke::new(1.0, accent)));
    let mid = centre(&pl.quad);
    let grab = vec2(GRAB, GRAB) * std::f32::consts::SQRT_2;
    for (n, (q, c)) in pl.quad.iter().zip(&pl.handles).enumerate() {
        let hr = Rect::from_center_size(*c, vec2(CORNER, CORNER));
        painter.rect_filled(hr, 0.0, Color32::WHITE);
        painter.rect_stroke(hr, 0.0, Stroke::new(1.0, accent), StrokeKind::Middle);
        let out = (*q - mid).normalized();
        app.auto.add(&format!("program.nodeTransform.handle.{n}"), Rect::from_center_size(*c, grab), "scale handle");
        app.auto.add(&format!("program.nodeTransform.rotate.{n}"), Rect::from_center_size(*q + out * 14.0, vec2(10.0, 10.0)), "rotate");
    }
    for (n, m) in pl.handles.iter().enumerate().skip(4) {
        painter.rect_filled(Rect::from_center_size(*m, vec2(EDGE, EDGE)), 0.0, Color32::WHITE);
        app.auto.add(&format!("program.nodeTransform.handle.{n}"), Rect::from_center_size(*m, grab), "scale handle");
    }
    let a = pl.anchor_at;
    painter.circle_stroke(a, ANCHOR_RADIUS, Stroke::new(1.0, accent));
    painter.line_segment([a - vec2(ANCHOR_ARM, 0.0), a + vec2(ANCHOR_ARM, 0.0)], Stroke::new(1.0, accent));
    painter.line_segment([a - vec2(0.0, ANCHOR_ARM), a + vec2(0.0, ANCHOR_ARM)], Stroke::new(1.0, accent));
    app.auto.add("program.nodeTransform.anchor", Rect::from_center_size(a, vec2(ANCHOR_GRAB, ANCHOR_GRAB) * std::f32::consts::SQRT_2), "anchor point");

    let id = egui::Id::unique("program-node-transform");
    let drag_id = id.with("drag");
    let area = Rect::from_points(&pl.quad).union(Rect::from_points(&pl.handles));
    let resp = ui.interact(area.expand(ROTATE_REACH * 2.0), id, Sense::click_and_drag());
    let left = egui::PointerButton::Primary;
    let mut actions: Vec<(String, Value)> = Vec::new();
    if resp.drag_started_by(left) {
        let p = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos()).unwrap_or(pl.anchor_at);
        match grab_at(&pl, p) {
            Some(grab) => {
                let angle = angle_deg(p - pl.anchor_at);
                ui.data_mut(|d| d.insert_temp(drag_id, Drag { node: pl.node, grab, start: p, from: pl, angle, turned: 0.0 }));
            }
            None => ui.data_mut(|d| d.remove::<Drag>(drag_id)),
        }
    }
    let drag: Option<Drag> = ui.data(|d| d.get_temp(drag_id)).filter(|d: &Drag| d.node == pl.node);
    if let Some(mut d) = drag
        && resp.dragged_by(left)
    {
        let cur = resp.interact_pointer_pos().unwrap_or(d.start);
        let off = cur - d.from.anchor_at;
        if d.grab == Grab::Rotate && off.length() >= 1.0 {
            let a2 = angle_deg(off);
            d.turned += (a2 - d.angle + 180.0).rem_euclid(360.0) - 180.0;
            d.angle = a2;
            ui.data_mut(|m| m.insert_temp(drag_id, d));
        }
        let mut moved = cur - d.start;
        if d.grab == Grab::Move && !ui.input(|i| i.modifiers.command) {
            let (snapped, lines) = crate::panels::monitor_view::snap_move(app, pic, frame, Rect::from_points(&d.from.quad), moved);
            moved = snapped;
            crate::panels::monitor_view::draw_snap_lines(ui.painter(), pic, &lines);
        }
        let moved_id = id.with("moved");
        let last: Option<egui::Vec2> = ui.data(|m| m.get_temp(moved_id));
        if resp.drag_started_by(left) || resp.drag_delta() != egui::Vec2::ZERO || last.is_some_and(|l| l != moved) {
            ui.data_mut(|m| m.insert_temp(moved_id, moved));
            for (param, value) in changes(&d, cur, moved) {
                actions.push((
                    "nodeGraph.setParam".into(),
                    json!({ "clip": clip.0, "node": d.node, "param": param, "value": value, "merge": MERGE }),
                ));
            }
        }
        cursor(ui, &pl, d.grab);
    } else if let Some(p) = resp.hover_pos()
        && let Some(grab) = grab_at(&pl, p)
    {
        cursor(ui, &pl, grab);
    }
    if resp.drag_stopped() {
        ui.data_mut(|d| {
            d.remove::<Drag>(drag_id);
            d.remove::<egui::Vec2>(id.with("moved"));
        });
    }
    crate::panels::effect_controls::run(app, ui.ctx(), actions);
}
