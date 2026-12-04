//! Bộ điều khiển UI cho nhóm `BlurSharpen` (`ChannelBlur`) và `DistortLens` (26 chế độ Optix/Stylize/Shadow/Lights).

use egui::{ComboBox, DragValue, Grid, Ui};
use egui_snarl::NodeId;

use crate::node::{BlurDimensions, BlurType, DarkNode, DistortType};
use crate::node_controls::{check_box, color_picker_rgba_ex, drag_val};

const DISTORT_OPTIONS: &[(DistortType, &str)] = &[
    (DistortType::Vignette, "Vignette"),
    (DistortType::FishEye, "FishEye"),
    (DistortType::LensDistortion, "Lens Distortion"),
    (DistortType::Spherize, "Spherize"),
    (DistortType::Magnify, "Magnify"),
    (DistortType::RippleWave, "Ripple / Wave"),
    (DistortType::Twirl, "Twirl"),
    (DistortType::TurbulentDisplace, "Turbulent Displace"),
    (DistortType::ChromaticAberration, "Chromatic Aberration"),
    (DistortType::Mirror, "Mirror"),
    (DistortType::Offset, "Offset (Wrap)"),
    (DistortType::Posterize, "Posterize"),
    (DistortType::Pixelate, "Pixelate (Mosaic)"),
    (DistortType::FindEdges, "Find Edges"),
    (DistortType::NoiseGrain, "Noise / Grain"),
    (DistortType::Emboss, "Emboss"),
    (DistortType::ColorEmboss, "Color Emboss"),
    (DistortType::DropShadow, "Drop Shadow"),
    (DistortType::LongShadow, "Long Shadow"),
    (DistortType::BevelAlpha, "Bevel Alpha"),
    (DistortType::AlphaStroke, "Alpha Stroke"),
    (DistortType::Glint, "Glint"),
    (DistortType::VolumetricRays, "Volumetric Rays"),
    (DistortType::LensFlare, "Lens Flare"),
    (DistortType::RoughenEdges, "Roughen Edges"),
    (DistortType::BrushStrokes, "Brush Strokes"),
];

pub(super) fn render(node_id: NodeId, node: &mut DarkNode, node_ptr: usize, ui: &mut Ui) -> bool {
    match node {
        DarkNode::BlurSharpen {
            blur_type,
            radius,
            angle_deg,
            highlight_boost,
            threshold,
            dimensions,
            repeat_edge,
            bokeh_sides,
            center,
            channel_radii,
        } => {
            ComboBox::from_id_salt(("blur_type", node_ptr))
                .selected_text(format!("{blur_type:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(blur_type, BlurType::Gaussian, "Gaussian");
                    ui.selectable_value(blur_type, BlurType::Box, "Box");
                    ui.selectable_value(blur_type, BlurType::Directional, "Directional");
                    ui.selectable_value(blur_type, BlurType::BokehBloom, "Bokeh Bloom");
                    ui.selectable_value(blur_type, BlurType::UnsharpMask, "Unsharp Mask");
                    ui.selectable_value(blur_type, BlurType::RadialZoom, "Radial Zoom");
                    ui.selectable_value(blur_type, BlurType::ChannelBlur, "Channel Blur (RGBA)");
                });
            Grid::new(("blur_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                if *blur_type == BlurType::ChannelBlur {
                    for (lbl, ch) in ["Red:", "Green:", "Blue:", "Alpha:"].into_iter().zip(channel_radii.iter_mut()) {
                        ui.label(lbl);
                        drag_val(ui, DragValue::new(ch).range(0.0..=150.0).speed(0.5));
                        ui.end_row();
                    }
                } else {
                    ui.label("Radius:");
                    drag_val(ui, DragValue::new(radius).range(0.0..=150.0).speed(0.5));
                    ui.end_row();
                }
                if matches!(blur_type, BlurType::Gaussian | BlurType::Box | BlurType::ChannelBlur) {
                    ui.label("Dim:");
                    let dim_label = match dimensions {
                        BlurDimensions::Both => "H + V",
                        BlurDimensions::Horizontal => "Horizontal",
                        BlurDimensions::Vertical => "Vertical",
                    };
                    ComboBox::from_id_salt(("blur_dim", node_ptr))
                        .selected_text(dim_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(dimensions, BlurDimensions::Both, "H + V");
                            ui.selectable_value(dimensions, BlurDimensions::Horizontal, "Horizontal");
                            ui.selectable_value(dimensions, BlurDimensions::Vertical, "Vertical");
                        });
                    ui.end_row();
                }
                if matches!(blur_type, BlurType::Directional | BlurType::BokehBloom) {
                    ui.label("Angle:");
                    drag_val(ui, DragValue::new(angle_deg).range(0.0..=360.0).suffix("°"));
                    ui.end_row();
                }
                if matches!(blur_type, BlurType::BokehBloom | BlurType::UnsharpMask) {
                    ui.label(if *blur_type == BlurType::UnsharpMask { "Amount:" } else { "Boost:" });
                    drag_val(ui, DragValue::new(highlight_boost).range(0.0..=5.0).speed(0.05));
                    ui.end_row();
                    ui.label("Thresh:");
                    drag_val(ui, DragValue::new(threshold).range(0.0..=1.0).speed(0.02));
                    ui.end_row();
                }
                if *blur_type == BlurType::BokehBloom {
                    ui.label("Sides:");
                    let mut sides_val = *bokeh_sides;
                    drag_val(ui, DragValue::new(&mut sides_val).range(0..=8));
                    *bokeh_sides = sides_val;
                    ui.end_row();
                }
                if *blur_type == BlurType::RadialZoom {
                    ui.label("Center X:");
                    drag_val(ui, DragValue::new(&mut center[0]).range(-1.5..=1.5).speed(0.02));
                    ui.end_row();
                    ui.label("Center Y:");
                    drag_val(ui, DragValue::new(&mut center[1]).range(-1.5..=1.5).speed(0.02));
                    ui.end_row();
                }
            });
            if matches!(blur_type, BlurType::Gaussian | BlurType::Box | BlurType::ChannelBlur) {
                check_box(ui, repeat_edge, "Repeat Edge");
            }
            true
        }
        DarkNode::DistortLens {
            distort_type,
            intensity,
            radius,
            center,
            feather,
            color,
            angle_deg,
            secondary,
        } => {
            let cur_label = DISTORT_OPTIONS
                .iter()
                .find(|(t, _)| t == distort_type)
                .map_or("Distort", |(_, l)| *l);
            ComboBox::from_id_salt(("dist_type", node_ptr))
                .selected_text(cur_label)
                .show_ui(ui, |ui| {
                    for &(ty, label) in DISTORT_OPTIONS {
                        ui.selectable_value(distort_type, ty, label);
                    }
                });
            Grid::new(("dist_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                if !matches!(distort_type, DistortType::Offset | DistortType::Spherize) {
                    let int_label = match distort_type {
                        DistortType::Mirror | DistortType::Twirl => "Angle:",
                        DistortType::Posterize => "Levels:",
                        DistortType::NoiseGrain | DistortType::BrushStrokes => "Amount:",
                        DistortType::DropShadow | DistortType::LongShadow | DistortType::AlphaStroke => "Opacity:",
                        DistortType::LensFlare => "Bright:",
                        DistortType::RoughenEdges => "Border:",
                        _ => "Intensity:",
                    };
                    ui.label(int_label);
                    drag_val(ui, DragValue::new(intensity).range(-2.0..=4.0).speed(0.02));
                    ui.end_row();
                }
                if matches!(
                    distort_type,
                    DistortType::Vignette
                        | DistortType::RippleWave
                        | DistortType::Pixelate
                        | DistortType::Twirl
                        | DistortType::TurbulentDisplace
                        | DistortType::NoiseGrain
                        | DistortType::Spherize
                        | DistortType::Magnify
                        | DistortType::Emboss
                        | DistortType::ColorEmboss
                        | DistortType::DropShadow
                        | DistortType::LongShadow
                        | DistortType::BevelAlpha
                        | DistortType::AlphaStroke
                        | DistortType::Glint
                        | DistortType::VolumetricRays
                        | DistortType::LensFlare
                        | DistortType::RoughenEdges
                        | DistortType::BrushStrokes
                ) {
                    let r_lbl = match distort_type {
                        DistortType::NoiseGrain => "Grain:",
                        DistortType::Emboss | DistortType::ColorEmboss => "Relief:",
                        DistortType::DropShadow => "Distance:",
                        DistortType::LongShadow | DistortType::Glint | DistortType::VolumetricRays => "Length:",
                        DistortType::BevelAlpha => "Thick:",
                        DistortType::AlphaStroke => "Width:",
                        DistortType::Magnify | DistortType::LensFlare => "Size:",
                        DistortType::RoughenEdges => "Scale:",
                        DistortType::BrushStrokes => "Density:",
                        _ => "Radius:",
                    };
                    ui.label(r_lbl);
                    drag_val(ui, DragValue::new(radius).range(0.0..=5.0).speed(0.02));
                    ui.end_row();
                }
                if matches!(
                    distort_type,
                    DistortType::FishEye
                        | DistortType::LensDistortion
                        | DistortType::Mirror
                        | DistortType::Offset
                        | DistortType::Twirl
                        | DistortType::TurbulentDisplace
                        | DistortType::Spherize
                        | DistortType::Magnify
                        | DistortType::VolumetricRays
                        | DistortType::LensFlare
                ) {
                    ui.label("Center X:");
                    drag_val(ui, DragValue::new(&mut center[0]).range(-2.0..=2.0).speed(0.01));
                    ui.end_row();
                    ui.label("Center Y:");
                    drag_val(ui, DragValue::new(&mut center[1]).range(-2.0..=2.0).speed(0.01));
                    ui.end_row();
                }
                if matches!(
                    distort_type,
                    DistortType::Emboss
                        | DistortType::ColorEmboss
                        | DistortType::DropShadow
                        | DistortType::LongShadow
                        | DistortType::BevelAlpha
                        | DistortType::Glint
                        | DistortType::BrushStrokes
                ) {
                    ui.label("Angle:");
                    drag_val(ui, DragValue::new(angle_deg).range(-360.0..=360.0).suffix("°"));
                    ui.end_row();
                }
                if matches!(
                    distort_type,
                    DistortType::Vignette
                        | DistortType::Offset
                        | DistortType::FindEdges
                        | DistortType::NoiseGrain
                        | DistortType::Magnify
                        | DistortType::Emboss
                        | DistortType::ColorEmboss
                        | DistortType::DropShadow
                        | DistortType::Glint
                        | DistortType::VolumetricRays
                        | DistortType::LensFlare
                        | DistortType::RoughenEdges
                ) {
                    let f_label = match distort_type {
                        DistortType::Offset | DistortType::FindEdges | DistortType::Emboss | DistortType::ColorEmboss => "Blend:",
                        DistortType::NoiseGrain => "Color:",
                        DistortType::DropShadow => "Softness:",
                        DistortType::Glint | DistortType::VolumetricRays => "Thresh:",
                        DistortType::RoughenEdges => "Sharp:",
                        _ => "Feather:",
                    };
                    ui.label(f_label);
                    drag_val(ui, DragValue::new(feather).range(0.0..=1.0).speed(0.02));
                    ui.end_row();
                }
                if matches!(
                    distort_type,
                    DistortType::Vignette
                        | DistortType::DropShadow
                        | DistortType::LongShadow
                        | DistortType::AlphaStroke
                        | DistortType::Glint
                        | DistortType::VolumetricRays
                        | DistortType::LensFlare
                        | DistortType::RoughenEdges
                ) {
                    ui.label("Color:");
                    color_picker_rgba_ex(ui, node_id, "distort.color", color);
                    ui.end_row();
                }
            });
            match distort_type {
                DistortType::DropShadow | DistortType::VolumetricRays => {
                    check_box(ui, secondary, "Shadow / Rays Only");
                }
                DistortType::Magnify => {
                    check_box(ui, secondary, "Square Loupe");
                }
                DistortType::AlphaStroke => {
                    check_box(ui, secondary, "Inside Edge");
                }
                DistortType::LensFlare => {
                    check_box(ui, secondary, "Anamorphic Streak");
                }
                DistortType::RoughenEdges => {
                    check_box(ui, secondary, "Alpha Cut Only");
                }
                _ => {}
            }
            true
        }
        _ => false,
    }
}
