//! Bộ điều khiển UI cho nhóm `ColorGrade` (+ `ColorGradeExtra`) và `Keyer` (`ChromaKey`, `LumaKey`, `ColorPass`, `Extract`, `TrackMatte`).

use egui::{ComboBox, DragValue, Grid, Ui};
use egui_snarl::NodeId;

use crate::node::{COLOR_LOOK_NAMES, ColorGradeExtra, DarkNode, KeyerMode, KeyerOutput};
use crate::node_controls::{check_box, color_picker_rgb_ex, color_picker_rgba_ex, drag_val};

fn render_color_extra(
    node_id: NodeId,
    node_ptr: usize,
    extra: &mut ColorGradeExtra,
    ui: &mut Ui,
) {
    ui.collapsing("🧪 Pro Grade (Levels / CDL / Replace)", |ui| {
        Grid::new(("cg_ext_hue", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.label("Hue Shift:");
            drag_val(ui, DragValue::new(&mut extra.hue_shift).range(-180.0..=180.0).suffix("°"));
            ui.end_row();
        });
        check_box(ui, &mut extra.levels_on, "Levels (Black/White/Gamma)");
        if extra.levels_on {
            Grid::new(("cg_lvl", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                ui.label("In B/W:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut extra.levels_in_black).range(0.0..=255.0));
                    drag_val(ui, DragValue::new(&mut extra.levels_in_white).range(0.0..=255.0));
                });
                ui.end_row();
                ui.label("Out B/W:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut extra.levels_out_black).range(0.0..=255.0));
                    drag_val(ui, DragValue::new(&mut extra.levels_out_white).range(0.0..=255.0));
                });
                ui.end_row();
                ui.label("Gamma:");
                drag_val(ui, DragValue::new(&mut extra.levels_gamma).range(0.1..=5.0).speed(0.05));
                ui.end_row();
            });
        }
        check_box(ui, &mut extra.cdl_on, "ASC CDL (Slope/Offset/Power)");
        if extra.cdl_on {
            Grid::new(("cg_cdl", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                ui.label("Slope:");
                ui.horizontal(|ui| {
                    for c in &mut extra.cdl_slope {
                        drag_val(ui, DragValue::new(c).range(0.0..=4.0).speed(0.02));
                    }
                });
                ui.end_row();
                ui.label("Offset:");
                ui.horizontal(|ui| {
                    for c in &mut extra.cdl_offset {
                        drag_val(ui, DragValue::new(c).range(-1.0..=1.0).speed(0.01));
                    }
                });
                ui.end_row();
                ui.label("Power:");
                ui.horizontal(|ui| {
                    for c in &mut extra.cdl_power {
                        drag_val(ui, DragValue::new(c).range(0.1..=4.0).speed(0.02));
                    }
                });
                ui.end_row();
                ui.label("CDL Sat:");
                drag_val(ui, DragValue::new(&mut extra.cdl_sat).range(0.0..=3.0).speed(0.02));
                ui.end_row();
            });
        }
        check_box(ui, &mut extra.channel_mix_on, "Channel Mixer");
        if extra.channel_mix_on {
            check_box(ui, &mut extra.channel_mix_mono, "Monochrome (from Red)");
            Grid::new(("cg_cmix", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                for (lbl, row) in [
                    ("R Out:", &mut extra.channel_mix_r),
                    ("G Out:", &mut extra.channel_mix_g),
                    ("B Out:", &mut extra.channel_mix_b),
                ] {
                    ui.label(lbl);
                    ui.horizontal(|ui| {
                        for v in row.iter_mut().take(3) {
                            drag_val(ui, DragValue::new(v).range(-200.0..=200.0).speed(1.0));
                        }
                    });
                    ui.end_row();
                }
            });
        }
        check_box(ui, &mut extra.balance_on, "Color Balance (S/M/H)");
        if extra.balance_on {
            check_box(ui, &mut extra.balance_preserve_luma, "Preserve Luma");
            Grid::new(("cg_bal", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                for (lbl, v) in [
                    ("Shad:", &mut extra.balance_sh),
                    ("Mid:", &mut extra.balance_md),
                    ("High:", &mut extra.balance_hi),
                ] {
                    ui.label(lbl);
                    ui.horizontal(|ui| {
                        for c in v {
                            drag_val(ui, DragValue::new(c).range(-100.0..=100.0).speed(1.0));
                        }
                    });
                    ui.end_row();
                }
            });
        }
        check_box(ui, &mut extra.leave_color_on, "Leave Color (Giữ 1 màu)");
        if extra.leave_color_on {
            Grid::new(("cg_leave", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                ui.label("Keep:");
                color_picker_rgb_ex(ui, node_id, "color.leave_color", &mut extra.leave_color);
                ui.end_row();
                ui.label("Amount:");
                drag_val(ui, DragValue::new(&mut extra.leave_amount).range(0.0..=1.0).speed(0.02));
                ui.end_row();
                ui.label("Tol/Soft:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut extra.leave_tol).range(0.0..=1.0).speed(0.02));
                    drag_val(ui, DragValue::new(&mut extra.leave_soft).range(0.0..=1.0).speed(0.02));
                });
                ui.end_row();
            });
        }
        check_box(ui, &mut extra.replace_on, "Color Replace / Change Color");
        if extra.replace_on {
            Grid::new(("cg_rep", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                ui.label("From:");
                color_picker_rgb_ex(ui, node_id, "color.replace_target", &mut extra.replace_target);
                ui.end_row();
                ui.label("To:");
                color_picker_rgb_ex(ui, node_id, "color.replace_to", &mut extra.replace_to);
                ui.end_row();
                ui.label("Sim/Soft:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut extra.replace_sim).range(0.0..=1.0).speed(0.02));
                    drag_val(ui, DragValue::new(&mut extra.replace_soft).range(0.0..=1.0).speed(0.02));
                });
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, &mut extra.replace_hue_only, "Hue Only");
                check_box(ui, &mut extra.replace_solid, "Solid");
            });
        }
        check_box(ui, &mut extra.limiter_on, "Video Limiter (Broadcast)");
        if extra.limiter_on {
            Grid::new(("cg_lim", node_ptr)).num_columns(2).spacing([6.0, 3.0]).show(ui, |ui| {
                ui.label("Clip IRE:");
                drag_val(ui, DragValue::new(&mut extra.limiter_clip_ire).range(50.0..=120.0).speed(1.0));
                ui.end_row();
                ui.label("Comp:");
                drag_val(ui, DragValue::new(&mut extra.limiter_comp).range(0.0..=0.25).speed(0.01));
                ui.end_row();
            });
            check_box(ui, &mut extra.limiter_warn, "Gamut Warning");
        }
    });
}

pub(super) fn render(node_id: NodeId, node: &mut DarkNode, node_ptr: usize, ui: &mut Ui) -> bool {
    match node {
        DarkNode::ColorGrade {
            exposure,
            contrast,
            saturation,
            temperature,
            tint,
            gamma,
            invert,
            black_and_white,
            tint_color,
            tint_amount,
            highlights,
            shadows,
            whites,
            blacks,
            vibrance,
            faded_film,
            shadow_tint,
            highlight_tint,
            look,
            look_intensity,
            wheel_shadows,
            wheel_midtones,
            wheel_highlights,
            curve_luma,
            curve_red,
            curve_green,
            curve_blue,
            extra,
        } => {
            Grid::new(("cg_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Exp:");
                drag_val(ui, DragValue::new(exposure).range(-5.0..=5.0).speed(0.05));
                ui.end_row();
                ui.label("Contrast:");
                drag_val(ui, DragValue::new(contrast).range(0.0..=3.0).speed(0.05));
                ui.end_row();
                ui.label("Sat:");
                drag_val(ui, DragValue::new(saturation).range(0.0..=3.0).speed(0.05));
                ui.end_row();
                ui.label("Temp:");
                drag_val(ui, DragValue::new(temperature).range(-100.0..=100.0).speed(0.5));
                ui.end_row();
                ui.label("Tint:");
                drag_val(ui, DragValue::new(tint).range(-100.0..=100.0).speed(0.5));
                ui.end_row();
                ui.label("Gamma:");
                drag_val(ui, DragValue::new(gamma).range(0.1..=4.0).speed(0.05));
                ui.end_row();
                ui.label("Tint Color:");
                color_picker_rgba_ex(ui, node_id, "color.tint_color", tint_color);
                ui.end_row();
                ui.label("Tint Mix:");
                drag_val(ui, DragValue::new(tint_amount).range(0.0..=1.0).speed(0.02));
                ui.end_row();
            });
            ui.collapsing("🎛 Tonal & Split Tone", |ui| {
                Grid::new(("cg_lum_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("High:");
                    drag_val(ui, DragValue::new(highlights).range(-100.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Shad:");
                    drag_val(ui, DragValue::new(shadows).range(-100.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Whites:");
                    drag_val(ui, DragValue::new(whites).range(-100.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Blacks:");
                    drag_val(ui, DragValue::new(blacks).range(-100.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Vibrance:");
                    drag_val(ui, DragValue::new(vibrance).range(-100.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Faded:");
                    drag_val(ui, DragValue::new(faded_film).range(0.0..=100.0).speed(0.5));
                    ui.end_row();
                    ui.label("Shad Tint:");
                    color_picker_rgb_ex(ui, node_id, "color.shadow_tint", shadow_tint);
                    ui.end_row();
                    ui.label("High Tint:");
                    color_picker_rgb_ex(ui, node_id, "color.highlight_tint", highlight_tint);
                    ui.end_row();
                });
            });
            ui.collapsing("🎞 Look, Wheels & Curves", |ui| {
                let look_idx = (*look as usize).min(COLOR_LOOK_NAMES.len() - 1);
                Grid::new(("cg_adv_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Look:");
                    ComboBox::from_id_salt(("cg_look", node_ptr))
                        .selected_text(COLOR_LOOK_NAMES[look_idx])
                        .show_ui(ui, |ui| {
                            for (i, label) in COLOR_LOOK_NAMES.iter().enumerate() {
                                ui.selectable_value(look, i as u8, *label);
                            }
                        });
                    ui.end_row();
                    ui.label("Look %:");
                    drag_val(ui, DragValue::new(look_intensity).range(0.0..=200.0).speed(1.0));
                    ui.end_row();
                    ui.label("Wh Shad:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(&mut wheel_shadows[0]).range(-1.0..=1.0).speed(0.02));
                        drag_val(ui, DragValue::new(&mut wheel_shadows[1]).range(-1.0..=1.0).speed(0.02));
                    });
                    ui.end_row();
                    ui.label("Wh Mid:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(&mut wheel_midtones[0]).range(-1.0..=1.0).speed(0.02));
                        drag_val(ui, DragValue::new(&mut wheel_midtones[1]).range(-1.0..=1.0).speed(0.02));
                    });
                    ui.end_row();
                    ui.label("Wh High:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(&mut wheel_highlights[0]).range(-1.0..=1.0).speed(0.02));
                        drag_val(ui, DragValue::new(&mut wheel_highlights[1]).range(-1.0..=1.0).speed(0.02));
                    });
                    ui.end_row();
                });
                let active_curves = [
                    (!curve_luma.is_empty(), "Luma"),
                    (!curve_red.is_empty(), "R"),
                    (!curve_green.is_empty(), "G"),
                    (!curve_blue.is_empty(), "B"),
                ]
                .into_iter()
                .filter_map(|(on, name)| on.then_some(name))
                .collect::<Vec<_>>();
                ui.horizontal(|ui| {
                    let msg = if active_curves.is_empty() {
                        "Curves: Linear".to_string()
                    } else {
                        format!("Curves: {}", active_curves.join(", "))
                    };
                    ui.label(egui::RichText::new(msg).small().weak());
                    if !active_curves.is_empty() && ui.small_button("Reset").clicked() {
                        curve_luma.clear();
                        curve_red.clear();
                        curve_green.clear();
                        curve_blue.clear();
                    }
                });
            });
            render_color_extra(node_id, node_ptr, extra, ui);
            check_box(ui, invert, "⚡ Invert Colors");
            check_box(ui, black_and_white, "⬛ B&W");
            true
        }
        DarkNode::Keyer {
            key_color,
            similarity,
            smoothness,
            spill_suppress,
            mode,
            output,
            pedestal,
            highlight,
            shadow,
            choke,
            soften,
            matte_contrast,
            invert_matte,
            desaturate,
            spill_luma,
            luma_threshold,
            luma_cutoff,
        } => {
            let mode_label = match mode {
                KeyerMode::ChromaKey => "Chroma Key",
                KeyerMode::LumaKey => "Luma Key",
                KeyerMode::ColorPass => "Color Pass",
                KeyerMode::Extract => "Extract (Luma)",
                KeyerMode::TrackMatte => "Track Matte",
            };
            Grid::new(("ky_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Mode:");
                ComboBox::from_id_salt(("ky_mode", node_ptr))
                    .selected_text(mode_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(mode, KeyerMode::ChromaKey, "Chroma Key");
                        ui.selectable_value(mode, KeyerMode::LumaKey, "Luma Key");
                        ui.selectable_value(mode, KeyerMode::ColorPass, "Color Pass");
                        ui.selectable_value(mode, KeyerMode::Extract, "Extract (Luma)");
                        ui.selectable_value(mode, KeyerMode::TrackMatte, "Track Matte");
                    });
                ui.end_row();
                if matches!(mode, KeyerMode::ChromaKey | KeyerMode::LumaKey) {
                    ui.label("Output:");
                    ComboBox::from_id_salt(("ky_out", node_ptr))
                        .selected_text(match output {
                            KeyerOutput::Composite => "Composite",
                            KeyerOutput::AlphaChannel => "Alpha Channel",
                            KeyerOutput::ColorChannel => "Color Channel",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(output, KeyerOutput::Composite, "Composite");
                            ui.selectable_value(output, KeyerOutput::AlphaChannel, "Alpha Channel");
                            ui.selectable_value(output, KeyerOutput::ColorChannel, "Color Channel");
                        });
                    ui.end_row();
                }
                match mode {
                    KeyerMode::ChromaKey => {
                        ui.label("Key Color:");
                        color_picker_rgb_ex(ui, node_id, "keyer.key_color", key_color);
                        ui.end_row();
                        ui.label("Similarity:");
                        drag_val(ui, DragValue::new(similarity).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Smooth:");
                        drag_val(ui, DragValue::new(smoothness).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Pedestal:");
                        drag_val(ui, DragValue::new(pedestal).range(0.0..=0.9).speed(0.01));
                        ui.end_row();
                        ui.label("Highlight:");
                        drag_val(ui, DragValue::new(highlight).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Shadow:");
                        drag_val(ui, DragValue::new(shadow).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                    }
                    KeyerMode::ColorPass => {
                        ui.label("Keep Color:");
                        color_picker_rgb_ex(ui, node_id, "keyer.key_color", key_color);
                        ui.end_row();
                        ui.label("Similarity:");
                        drag_val(ui, DragValue::new(similarity).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        check_box(ui, invert_matte, "Reverse");
                        ui.end_row();
                    }
                    KeyerMode::LumaKey | KeyerMode::Extract => {
                        ui.label("Threshold:");
                        drag_val(ui, DragValue::new(luma_threshold).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Cutoff:");
                        drag_val(ui, DragValue::new(luma_cutoff).range(0.01..=1.0).speed(0.01));
                        ui.end_row();
                        if *mode == KeyerMode::Extract {
                            ui.label("Soften:");
                            drag_val(ui, DragValue::new(soften).range(0.0..=1.0).speed(0.01));
                            ui.end_row();
                            check_box(ui, invert_matte, "Invert");
                            ui.end_row();
                        }
                    }
                    KeyerMode::TrackMatte => {
                        let mut use_luma = *spill_suppress >= 0.5;
                        ui.label("Matte Src:");
                        if check_box(ui, &mut use_luma, "Use Luma (else Alpha)").changed() {
                            *spill_suppress = if use_luma { 1.0 } else { 0.0 };
                        }
                        ui.end_row();
                        check_box(ui, invert_matte, "Reverse Matte");
                        ui.end_row();
                    }
                }
            });
            if matches!(mode, KeyerMode::ChromaKey | KeyerMode::LumaKey) {
                ui.collapsing("🧹 Matte Cleanup", |ui| {
                    Grid::new(("ky_clean_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label("Choke:");
                        drag_val(ui, DragValue::new(choke).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Soften:");
                        drag_val(ui, DragValue::new(soften).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Contrast:");
                        drag_val(ui, DragValue::new(matte_contrast).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                    });
                    check_box(ui, invert_matte, "Invert Matte");
                });
            }
            if *mode == KeyerMode::ChromaKey {
                ui.collapsing("💧 Spill Suppression", |ui| {
                    Grid::new(("ky_spill_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label("Spill:");
                        drag_val(ui, DragValue::new(spill_suppress).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Desat:");
                        drag_val(ui, DragValue::new(desaturate).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                        ui.label("Luma Boost:");
                        drag_val(ui, DragValue::new(spill_luma).range(0.0..=1.0).speed(0.01));
                        ui.end_row();
                    });
                });
            }
            true
        }
        _ => false,
    }
}
