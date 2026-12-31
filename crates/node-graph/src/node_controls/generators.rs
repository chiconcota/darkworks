//! Bộ điều khiển UI cho nhóm Generator & Driver (`VideoInput`, `TextGenerator`, `ShapeGenerator`, `TimeDriver`).

use std::sync::OnceLock;

use egui::{ComboBox, DragValue, Grid, Ui};
use egui_snarl::NodeId;

use crate::node::{
    DarkNode, KeyframeCurveMode, KeyframeInterpolation, ShapeType, TextAlign, TimeMode,
};
use crate::node_controls::{btn, check_box, color_picker_rgba_ex, drag_val, text_edit_multi};

fn font_family_names() -> &'static [String] {
    static FAMILIES: OnceLock<Vec<String>> = OnceLock::new();
    FAMILIES.get_or_init(|| {
        filmcraft_text::fonts::families()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    })
}

pub(super) fn render(node_id: NodeId, node: &mut DarkNode, node_ptr: usize, ui: &mut Ui) -> bool {
    match node {
        DarkNode::VideoInput { track_name } => {
            Grid::new(("vin_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Track:");
                let display = match track_name.as_str() {
                    "Auto" | "Clip" => "Auto (Clip)",
                    "All Below" => "All Below",
                    other => other,
                };
                ComboBox::from_id_salt(("vin_track", node_ptr))
                    .selected_text(display)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(track_name, "Auto".to_string(), "Auto (Clip)");
                        ui.selectable_value(track_name, "All Below".to_string(), "All Below");
                        for t in ["V1", "V2", "V3", "V4"] {
                            ui.selectable_value(track_name, t.to_string(), t);
                        }
                    });
                ui.end_row();
            });
            true
        }
        DarkNode::TextGenerator {
            text,
            font_size,
            color,
            tracking,
            line_spacing,
            position,
            align,
            font_family,
            bold,
            italic,
            stroke_color,
            stroke_width,
        } => {
            ui.label("Text:");
            text_edit_multi(ui, text);
            Grid::new(("txt_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Color:");
                color_picker_rgba_ex(ui, node_id, "text.color", color);
                ui.end_row();
                ui.label("Size:");
                drag_val(ui, DragValue::new(font_size).range(8.0..=200.0));
                ui.end_row();
                ui.label("Font:");
                let font_label = if font_family.trim().is_empty() {
                    "Default"
                } else {
                    font_family.as_str()
                };
                ComboBox::from_id_salt(("txt_font", node_ptr))
                    .width(120.0)
                    .selected_text(font_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(font_family, String::new(), "Default");
                        for fam in font_family_names() {
                            ui.selectable_value(font_family, fam.clone(), fam);
                        }
                    });
                ui.end_row();
                ui.label("Align:");
                ComboBox::from_id_salt(("txt_align", node_ptr))
                    .selected_text(format!("{align:?}"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(align, TextAlign::Left, "Left");
                        ui.selectable_value(align, TextAlign::Center, "Center");
                        ui.selectable_value(align, TextAlign::Right, "Right");
                    });
                ui.end_row();
                ui.label("Pos X/Y:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut position[0]).speed(1.0));
                    drag_val(ui, DragValue::new(&mut position[1]).speed(1.0));
                });
                ui.end_row();
                ui.label("Track:");
                drag_val(ui, DragValue::new(tracking).range(-10.0..=50.0).speed(0.1));
                ui.end_row();
                ui.label("Line:");
                drag_val(ui, DragValue::new(line_spacing).range(0.5..=3.0).speed(0.05));
                ui.end_row();
                ui.label("Stroke:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(stroke_width).range(0.0..=20.0).speed(0.2));
                    color_picker_rgba_ex(ui, node_id, "text.stroke_color", stroke_color);
                });
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, bold, "Bold");
                check_box(ui, italic, "Italic");
            });
            true
        }
        DarkNode::ShapeGenerator {
            shape_type,
            size,
            corner_radius,
            color,
            position,
            stroke_width,
            stroke_color,
            feather,
            color_2,
            color_3,
            color_4,
            gradient_angle,
            gradient_midpoint,
        } => {
            let is_grad = matches!(
                shape_type,
                ShapeType::LinearGradient | ShapeType::RadialGradient | ShapeType::FourColorGradient
            );
            let shape_label = match shape_type {
                ShapeType::Rectangle => "Rectangle",
                ShapeType::RoundedRectangle => "Rounded Rect",
                ShapeType::Circle => "Circle",
                ShapeType::SolidMatte => "Solid Matte",
                ShapeType::LinearGradient => "Linear Gradient",
                ShapeType::RadialGradient => "Radial Gradient",
                ShapeType::FourColorGradient => "4-Color Gradient",
            };
            Grid::new(("shp_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Shape:");
                ComboBox::from_id_salt(("shp_type", node_ptr))
                    .selected_text(shape_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(shape_type, ShapeType::Rectangle, "Rectangle");
                        ui.selectable_value(shape_type, ShapeType::RoundedRectangle, "Rounded Rect");
                        ui.selectable_value(shape_type, ShapeType::Circle, "Circle");
                        ui.selectable_value(shape_type, ShapeType::SolidMatte, "Solid Matte");
                        ui.selectable_value(shape_type, ShapeType::LinearGradient, "Linear Gradient");
                        ui.selectable_value(shape_type, ShapeType::RadialGradient, "Radial Gradient");
                        ui.selectable_value(shape_type, ShapeType::FourColorGradient, "4-Color Gradient");
                    });
                ui.end_row();
                ui.label(if is_grad { "Color 1:" } else { "Color:" });
                color_picker_rgba_ex(ui, node_id, "shape.color", color);
                ui.end_row();
                if is_grad {
                    ui.label("Color 2:");
                    color_picker_rgba_ex(ui, node_id, "shape.color_2", color_2);
                    ui.end_row();
                }
                if *shape_type == ShapeType::FourColorGradient {
                    ui.label("Color 3:");
                    color_picker_rgba_ex(ui, node_id, "shape.color_3", color_3);
                    ui.end_row();
                    ui.label("Color 4:");
                    color_picker_rgba_ex(ui, node_id, "shape.color_4", color_4);
                    ui.end_row();
                }
                if matches!(shape_type, ShapeType::LinearGradient | ShapeType::RadialGradient) {
                    if *shape_type == ShapeType::LinearGradient {
                        ui.label("Angle:");
                        drag_val(ui, DragValue::new(gradient_angle).range(-360.0..=360.0).suffix("°"));
                        ui.end_row();
                    }
                    ui.label("Midpoint:");
                    drag_val(ui, DragValue::new(gradient_midpoint).range(0.05..=0.95).speed(0.01));
                    ui.end_row();
                }
                ui.label("Pos X/Y:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut position[0]).speed(1.0));
                    drag_val(ui, DragValue::new(&mut position[1]).speed(1.0));
                });
                ui.end_row();
                ui.label("Width:");
                drag_val(ui, DragValue::new(&mut size[0]).range(0.0..=3840.0));
                ui.end_row();
                ui.label("Height:");
                drag_val(ui, DragValue::new(&mut size[1]).range(0.0..=2160.0));
                ui.end_row();
                if *shape_type == ShapeType::RoundedRectangle {
                    ui.label("Radius:");
                    drag_val(ui, DragValue::new(corner_radius).range(0.0..=100.0));
                    ui.end_row();
                }
                ui.label("Feather:");
                drag_val(ui, DragValue::new(feather).range(0.0..=200.0).speed(0.5));
                ui.end_row();
                if !is_grad {
                    ui.label("Stroke:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(stroke_width).range(0.0..=50.0).speed(0.2));
                        color_picker_rgba_ex(ui, node_id, "shape.stroke_color", stroke_color);
                    });
                    ui.end_row();
                }
            });
            true
        }
        DarkNode::TimeDriver {
            speed,
            mode,
            amplitude,
            offset,
            vec2_axis,
        } => {
            Grid::new(("tm_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                let mode_label = match mode {
                    TimeMode::Linear => "Linear",
                    TimeMode::SineLoop => "SineLoop",
                    TimeMode::PingPong => "PingPong",
                    TimeMode::Clip01 => "Clip 0→1",
                };
                ui.label("Mode:");
                ComboBox::from_id_salt(("tm_mode", node_ptr))
                    .selected_text(mode_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(mode, TimeMode::Linear, "Linear (giây)");
                        ui.selectable_value(mode, TimeMode::Clip01, "Clip 0→1 (theo Clip)");
                        ui.selectable_value(mode, TimeMode::SineLoop, "SineLoop");
                        ui.selectable_value(mode, TimeMode::PingPong, "PingPong");
                    });
                ui.end_row();
                if *mode == TimeMode::Clip01 {
                    ui.label("Range:");
                    ui.weak("0.0 → 1.0 (theo Clip)");
                    ui.end_row();
                } else {
                    let mut dur_s = if *speed > 1e-4 { 1.0 / *speed } else { 1.0 };
                    ui.label("Duration (s):");
                    if drag_val(
                        ui,
                        DragValue::new(&mut dur_s).range(0.05..=600.0).speed(0.05).suffix("s"),
                    )
                    .changed()
                    {
                        *speed = (1.0 / dur_s.max(0.05)).clamp(0.001, 200.0);
                    }
                    ui.end_row();
                    ui.label("Speed:");
                    drag_val(ui, DragValue::new(speed).range(0.001..=200.0).speed(0.05));
                    ui.end_row();
                }
                ui.label("Amp:");
                drag_val(ui, DragValue::new(amplitude).speed(0.05));
                ui.end_row();
                ui.label("Offset:");
                drag_val(ui, DragValue::new(offset).speed(0.05));
                ui.end_row();
                ui.label("Vec2 X/Y:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut vec2_axis[0]).speed(1.0));
                    drag_val(ui, DragValue::new(&mut vec2_axis[1]).speed(1.0));
                });
                ui.end_row();
            });
            true
        }
        DarkNode::KeyframeCurve { points, mode, loop_repeat, default_value } => {
            Grid::new(("kf_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                let mode_label = match mode {
                    KeyframeCurveMode::Absolute => "Absolute (giây)",
                    KeyframeCurveMode::Normalized01 => "Normalized 0→1",
                };
                ui.label("Time:");
                ComboBox::from_id_salt(("kf_mode", node_ptr))
                    .selected_text(mode_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(mode, KeyframeCurveMode::Absolute, "Absolute (giây)");
                        ui.selectable_value(mode, KeyframeCurveMode::Normalized01, "Normalized 0→1");
                    });
                ui.end_row();
                ui.label("Default:");
                drag_val(ui, DragValue::new(default_value).speed(0.05));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, loop_repeat, "Loop");
                if btn(ui, "➕ Add Point").clicked() {
                    let last_t = points.last().map_or(0.0, |p| p.time_sec + 1.0);
                    points.push(crate::node::KeyframePoint::new(last_t, 0.0));
                    points.sort_by(|a, b| a.time_sec.partial_cmp(&b.time_sec).unwrap_or(std::cmp::Ordering::Equal));
                }
            });
            ui.separator();
            let mut remove_at: Option<usize> = None;
            for (i, p) in points.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let mut t = p.time_sec as f32;
                    ui.label("t:");
                    if drag_val(ui, DragValue::new(&mut t).range(0.0..=3600.0).speed(0.1).suffix("s")).changed() {
                        p.time_sec = f64::from(t);
                    }
                    ui.label("v:");
                    drag_val(ui, DragValue::new(&mut p.value).speed(0.05));
                    let interp_label = match p.interpolation {
                        KeyframeInterpolation::Hold => "Hold",
                        KeyframeInterpolation::Linear => "Lin",
                        KeyframeInterpolation::EaseIn => "In",
                        KeyframeInterpolation::EaseOut => "Out",
                        KeyframeInterpolation::EaseInOut => "InOut",
                        KeyframeInterpolation::Smooth => "Smooth",
                    };
                    ComboBox::from_id_salt(("kf_interp", node_ptr, i))
                        .width(62.0)
                        .selected_text(interp_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::Hold, "Hold");
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::Linear, "Linear");
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::EaseIn, "EaseIn");
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::EaseOut, "EaseOut");
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::EaseInOut, "EaseInOut");
                            ui.selectable_value(&mut p.interpolation, KeyframeInterpolation::Smooth, "Smooth");
                        });
                    if ui.small_button("🗑").clicked() {
                        remove_at = Some(i);
                    }
                });
            }
            if let Some(i) = remove_at {
                points.remove(i);
            }
            true
        }
        _ => false,
    }
}
