//! Hệ thống Keyframe cho Darkworks Node Graph (Phase 4 - Task 4.5 & 4.6).
//!
//! Lưu mốc giá trị theo thời gian (giây, khớp `EvaluationContext::timeline_time_sec`
//! của bộ duyệt đồ thị hiện có) với các chế độ nội suy chuẩn NLE: `Hold`, `Linear`,
//! `EaseIn`, `EaseOut`, `EaseInOut` và `Smooth` (Catmull-Rom xuyên qua các điểm kề).
//!
//! Hai lớp sử dụng:
//! - **`KeyframeCurve` Node** (Task 4.6): xuất tín hiệu `Scalar` theo thời gian, cắm
//!   vào các socket `Mod` (`Pos Mod`, `Scale Mod`, `Rot Mod`, `Opacity Mod`, ...).
//! - **Keyframe tham số `DarkNode`** (Task 4.5): lưu trong `NodeGraphDoc.keyframes`
//!   (map `node_id -> NodeKeyframeSet`), bộ thực thi áp lên tham số khi đánh giá.

use serde::{Deserialize, Serialize};

/// Chế độ nội suy giữa hai mốc keyframe kề nhau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyframeInterpolation {
    /// Giữ nguyên giá trị mốc trước cho tới mốc sau (step).
    Hold,
    /// Nội suy tuyến tính.
    #[default]
    Linear,
    /// Tăng tốc dần (quadratic ease-in).
    EaseIn,
    /// Giảm tốc dần (quadratic ease-out).
    EaseOut,
    /// Tăng rồi giảm tốc (smoothstep).
    EaseInOut,
    /// Catmull-Rom mượt xuyên qua các điểm kề.
    Smooth,
}

/// Một mốc keyframe: thời điểm (`time_sec`) và giá trị (`value`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KeyframePoint {
    pub time_sec: f64,
    pub value: f32,
    #[serde(default)]
    pub interpolation: KeyframeInterpolation,
}

impl KeyframePoint {
    #[must_use]
    pub fn new(time_sec: f64, value: f32) -> Self {
        Self { time_sec, value, interpolation: KeyframeInterpolation::default() }
    }
}

/// Một đường keyframe: danh sách mốc sắp xếp theo `time_sec`, tự đánh giá tại thời điểm bất kỳ.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyframeTrack {
    pub points: Vec<KeyframePoint>,
}

impl KeyframeTrack {
    #[must_use]
    pub fn new(points: Vec<KeyframePoint>) -> Self {
        let mut track = Self { points };
        track.sort();
        track
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Sắp xếp lại các mốc theo `time_sec` tăng dần (ổn định cho mốc trùng thời gian).
    pub fn sort(&mut self) {
        self.points.sort_by(|a, b| {
            a.time_sec
                .partial_cmp(&b.time_sec)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    /// Đặt (thêm hoặc thay thế) một mốc tại `time_sec`. Trả về `true` nếu có mốc bị thay thế.
    pub fn set_point(&mut self, time_sec: f64, value: f32) -> bool {
        if let Some(p) = self.points.iter_mut().find(|p| (p.time_sec - time_sec).abs() < 1e-9) {
            p.value = value;
            true
        } else {
            self.points.push(KeyframePoint::new(time_sec, value));
            self.sort();
            false
        }
    }

    /// Xóa mốc tại `time_sec`. Trả về `true` nếu có mốc bị xóa.
    pub fn remove_point(&mut self, time_sec: f64) -> bool {
        let before = self.points.len();
        self.points.retain(|p| (p.time_sec - time_sec).abs() >= 1e-9);
        self.points.len() != before
    }

    /// Tìm mốc gần nhất với `time_sec` (dùng cho UI `◀ ◆ ▶` nhảy giữa các keyframe).
    #[must_use]
    pub fn nearest_point(&self, time_sec: f64) -> Option<&KeyframePoint> {
        self.points.iter().min_by(|a, b| {
            let da = (a.time_sec - time_sec).abs();
            let db = (b.time_sec - time_sec).abs();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// Mốc kế tiếp sau `time_sec` (chạy tới) hoặc `None` nếu đứng sau mốc cuối.
    #[must_use]
    pub fn next_point_after(&self, time_sec: f64) -> Option<&KeyframePoint> {
        self.points.iter().find(|p| p.time_sec > time_sec + 1e-9)
    }

    /// Mốc trước `time_sec` (chạy lui) hoặc `None` nếu đứng trước mốc đầu.
    #[must_use]
    pub fn prev_point_before(&self, time_sec: f64) -> Option<&KeyframePoint> {
        self.points.iter().rev().find(|p| p.time_sec < time_sec - 1e-9)
    }

    /// Đánh giá giá trị tại `time_sec` theo nội suy của từng mốc (dùng nội suy của mốc trái).
    #[must_use]
    pub fn evaluate(&self, time_sec: f64) -> f32 {
        let Some(first) = self.points.first() else {
            return 0.0;
        };
        if time_sec <= first.time_sec {
            return first.value;
        }
        let Some(last) = self.points.last() else {
            return 0.0;
        };
        if time_sec >= last.time_sec {
            return last.value;
        }

        // Tìm đoạn [p0, p1] chứa time_sec.
        let mut idx = 0;
        while idx + 1 < self.points.len() && self.points[idx + 1].time_sec < time_sec {
            idx += 1;
        }
        let p0 = self.points[idx];
        let p1 = self.points[idx + 1];
        let span = p1.time_sec - p0.time_sec;
        if span.abs() < 1e-12 {
            return p1.value;
        }
        let t = ((time_sec - p0.time_sec) / span).clamp(0.0, 1.0) as f32;
        let eased = match p0.interpolation {
            KeyframeInterpolation::Hold => 0.0,
            KeyframeInterpolation::Linear => t,
            KeyframeInterpolation::EaseIn => t * t,
            KeyframeInterpolation::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            KeyframeInterpolation::EaseInOut => t * t * (3.0 - 2.0 * t),
            KeyframeInterpolation::Smooth => {
                // Catmull-Rom một chiều dùng 4 điểm kề.
                let v_prev = if idx > 0 { self.points[idx - 1].value } else { p0.value };
                let v_next = if idx + 2 < self.points.len() {
                    self.points[idx + 2].value
                } else {
                    p1.value
                };
                catmull_rom(p0.value, p1.value, v_prev, v_next, t)
            }
        };
        p0.value + (p1.value - p0.value) * eased
    }

    /// Đánh giá với tùy chọn lặp (`loop_repeat`) và giá trị mặc định khi rỗng.
    #[must_use]
    pub fn evaluate_with(&self, time_sec: f64, loop_repeat: bool, default_value: f32) -> f32 {
        let Some(first) = self.points.first() else {
            return default_value;
        };
        let Some(last) = self.points.last() else {
            return default_value;
        };
        if loop_repeat && last.time_sec - first.time_sec > 1e-9 {
            let period = last.time_sec - first.time_sec;
            let mut t = (time_sec - first.time_sec) % period;
            if t < 0.0 {
                t += period;
            }
            self.evaluate(first.time_sec + t)
        } else {
            self.evaluate(time_sec)
        }
    }
}

/// Nội suy Catmull-Rom giữa `p1` và `p2` (các điểm kề `p0`, `p3`).
fn catmull_rom(p1: f32, p2: f32, p0: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5
        * ((2.0 * p1)
            + (-p0 + p2) * t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Chế độ thời gian của `KeyframeCurve` Node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyframeCurveMode {
    /// Thời gian tuyệt đối theo Playhead (giây) — dùng khi áp lên Timeline.
    #[default]
    Absolute,
    /// Chuẩn hóa `0% -> 100%` theo độ dài Clip — dùng khi đóng gói `.preset.json`.
    Normalized01,
}

/// Bộ keyframe cho một Node (`node_id -> NodeKeyframeSet` trong `NodeGraphDoc`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NodeKeyframeSet {
    /// Map tên tham số (ví dụ `"position"`, `"scale"`, `"opacity"`) -> đường keyframe.
    pub tracks: std::collections::BTreeMap<String, KeyframeTrack>,
}

impl NodeKeyframeSet {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tracks.values().all(KeyframeTrack::is_empty)
    }

    pub fn track_mut(&mut self, param: &str) -> &mut KeyframeTrack {
        self.tracks.entry(param.to_string()).or_default()
    }

    #[must_use]
    pub fn track(&self, param: &str) -> Option<&KeyframeTrack> {
        self.tracks.get(param).filter(|t| !t.is_empty())
    }
}

/// Áp keyframe tham số lên một [`DarkNode`] tại `time_sec` (giây, clip-relative).
///
/// Quy ước tên track (khớp chú thích `NodeGraphDoc::keyframes`):
/// - Vec2: `position.x`, `position.y`, `scale.x`, `scale.y` (kênh riêng).
/// - Uniform `scale`: giá trị đặt cho cả hai trục `x`/`y` (thường dùng cho ảnh vuông).
/// - Scalar: `rotation_deg`, `opacity`, `top`, `bottom`, `left`, `right`, `feather`,
///   `alpha_opacity`, `radius`, `intensity`, `exposure`, `contrast`, `saturation`,
///   `temperature`, `tint`, `gamma`, `blur_radius`, `corner_radius`, `stroke_width`.
///
/// Trả về `true` nếu có ít nhất một tham số bị ghi đè.
#[must_use]
pub fn apply_keyframe_overrides(
    node: &mut crate::node::DarkNode,
    set: &NodeKeyframeSet,
    time_sec: f64,
) -> bool {
    if set.is_empty() {
        return false;
    }
    let mut applied = false;
    // Đọc một track scalar theo tên; nếu có thì ghi đè giá trị trường.
    macro_rules! ovr_scalar {
        ($field:expr, $name:literal) => {
            if let Some(v) = set.track($name).map(|t| t.evaluate(time_sec)) {
                *$field = v;
                applied = true;
            }
        };
    }
    // Đọc một kênh vec2 (`name.x` / `name.y`); nếu track `name` (uniform) tồn tại thì áp cả hai trục.
    macro_rules! ovr_vec2_channel {
        ($vec:expr, $name:literal) => {{
            if let Some(v) = set.track($name).map(|t| t.evaluate(time_sec)) {
                $vec[0] = v;
                $vec[1] = v;
                applied = true;
            }
            let xk = concat!($name, ".x");
            let yk = concat!($name, ".y");
            if let Some(v) = set.track(xk).map(|t| t.evaluate(time_sec)) {
                $vec[0] = v;
                applied = true;
            }
            if let Some(v) = set.track(yk).map(|t| t.evaluate(time_sec)) {
                $vec[1] = v;
                applied = true;
            }
        }};
    }

    match node {
        crate::node::DarkNode::Transform2D {
            position,
            scale,
            rotation_deg,
            opacity,
            ..
        } => {
            ovr_vec2_channel!(position, "position");
            ovr_vec2_channel!(scale, "scale");
            ovr_scalar!(rotation_deg, "rotation_deg");
            ovr_scalar!(opacity, "opacity");
        }
        crate::node::DarkNode::TextGenerator { position, .. } => {
            ovr_vec2_channel!(position, "position");
        }
        crate::node::DarkNode::ShapeGenerator {
            position,
            corner_radius,
            stroke_width,
            feather,
            ..
        } => {
            ovr_vec2_channel!(position, "position");
            ovr_scalar!(corner_radius, "corner_radius");
            ovr_scalar!(stroke_width, "stroke_width");
            ovr_scalar!(feather, "feather");
        }
        crate::node::DarkNode::Blend { opacity, .. } => {
            ovr_scalar!(opacity, "opacity");
        }
        crate::node::DarkNode::CropMask {
            top,
            bottom,
            left,
            right,
            feather,
            alpha_opacity,
            ..
        } => {
            ovr_scalar!(top, "top");
            ovr_scalar!(bottom, "bottom");
            ovr_scalar!(left, "left");
            ovr_scalar!(right, "right");
            ovr_scalar!(feather, "feather");
            ovr_scalar!(alpha_opacity, "alpha_opacity");
        }
        crate::node::DarkNode::BlurSharpen {
            radius,
            angle_deg,
            ..
        } => {
            ovr_scalar!(radius, "radius");
            ovr_scalar!(angle_deg, "angle_deg");
        }
        crate::node::DarkNode::ColorGrade {
            exposure,
            contrast,
            saturation,
            temperature,
            tint,
            gamma,
            ..
        } => {
            ovr_scalar!(exposure, "exposure");
            ovr_scalar!(contrast, "contrast");
            ovr_scalar!(saturation, "saturation");
            ovr_scalar!(temperature, "temperature");
            ovr_scalar!(tint, "tint");
            ovr_scalar!(gamma, "gamma");
        }
        crate::node::DarkNode::DistortLens {
            intensity,
            radius,
            angle_deg,
            ..
        } => {
            ovr_scalar!(intensity, "intensity");
            ovr_scalar!(radius, "radius");
            ovr_scalar!(angle_deg, "angle_deg");
        }
        _ => {}
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_track_interpolates_between_points() {
        let track = KeyframeTrack::new(vec![
            KeyframePoint::new(0.0, 0.0),
            KeyframePoint::new(2.0, 10.0),
        ]);
        assert!((track.evaluate(1.0) - 5.0).abs() < 1e-5);
        assert!((track.evaluate(0.0) - 0.0).abs() < 1e-5);
        assert!((track.evaluate(2.0) - 10.0).abs() < 1e-5);
        assert!((track.evaluate(5.0) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn hold_interpolation_steps_to_left_value() {
        let mut track = KeyframeTrack::new(vec![KeyframePoint::new(0.0, 1.0)]);
        track.set_point(2.0, 5.0);
        track.points[0].interpolation = KeyframeInterpolation::Hold;
        assert!((track.evaluate(1.0) - 1.0).abs() < 1e-5);
        assert!((track.evaluate(1.999) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn set_and_remove_points_are_idempotent() {
        let mut track = KeyframeTrack::default();
        assert!(!track.set_point(1.0, 4.0));
        assert!(track.set_point(1.0, 6.0));
        assert_eq!(track.points.len(), 1);
        assert!((track.evaluate(1.0) - 6.0).abs() < 1e-5);
        assert!(track.remove_point(1.0));
        assert!(track.is_empty());
    }

    #[test]
    fn loop_repeat_wraps_within_period() {
        let track = KeyframeTrack::new(vec![
            KeyframePoint::new(0.0, 0.0),
            KeyframePoint::new(1.0, 100.0),
        ]);
        assert!((track.evaluate_with(0.5, true, 0.0) - 50.0).abs() < 1e-4);
        assert!((track.evaluate_with(1.5, true, 0.0) - 50.0).abs() < 1e-4);
        assert!((track.evaluate_with(2.5, true, 0.0) - 50.0).abs() < 1e-4);
    }

    #[test]
    fn empty_track_uses_default_value() {
        let track = KeyframeTrack::default();
        assert!((track.evaluate_with(3.0, false, 0.7) - 0.7).abs() < 1e-5);
    }

    #[test]
    fn nearest_and_navigation_points_work() {
        let track = KeyframeTrack::new(vec![
            KeyframePoint::new(0.0, 0.0),
            KeyframePoint::new(2.0, 1.0),
            KeyframePoint::new(5.0, 2.0),
        ]);
        assert!((track.nearest_point(1.9).unwrap().time_sec - 2.0).abs() < 1e-9);
        assert!((track.prev_point_before(2.0).unwrap().time_sec - 0.0).abs() < 1e-9);
        assert!((track.next_point_after(2.0).unwrap().time_sec - 5.0).abs() < 1e-9);
        assert!(track.next_point_after(5.0).is_none());
    }

    #[test]
    fn apply_overrides_transform_position_scale_and_opacity() {
        let mut set = NodeKeyframeSet::default();
        set.track_mut("position.x").set_point(0.0, 100.0);
        set.track_mut("position.x").set_point(2.0, 200.0);
        set.track_mut("position.y").set_point(0.0, 50.0);
        set.track_mut("scale").set_point(0.0, 1.5);
        set.track_mut("opacity").set_point(0.0, 0.8);
        let mut tf = crate::node::DarkNode::Transform2D {
            position: [0.0, 0.0],
            scale: [1.0, 1.0],
            rotation_deg: 0.0,
            anchor: [0.0, 0.0],
            opacity: 1.0,
            flip_h: false,
            flip_v: false,
            uniform_scale: false,
            skew: 0.0,
            skew_axis: 0.0,
        };
        assert!(apply_keyframe_overrides(&mut tf, &set, 1.0));
        match &tf {
            crate::node::DarkNode::Transform2D { position, scale, opacity, .. } => {
                assert!((position[0] - 150.0).abs() < 1e-4);
                assert!((position[1] - 50.0).abs() < 1e-4);
                assert!((scale[0] - 1.5).abs() < 1e-4);
                assert!((scale[1] - 1.5).abs() < 1e-4);
                assert!((*opacity - 0.8).abs() < 1e-4);
            }
            _ => panic!("expected Transform2D"),
        }
        // Empty set must not touch the node.
        let mut untouched = crate::node::DarkNode::default_keyframe_curve();
        assert!(!apply_keyframe_overrides(&mut untouched, &NodeKeyframeSet::default(), 1.0));
    }
}
