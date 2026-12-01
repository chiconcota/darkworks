//! Kết xuất ảnh Thumbnail xem trước cho bất kỳ [`NodeGraphDoc`] nào dựa trên ảnh mẫu `preview_image`.

use std::collections::HashMap;

use darkworks_node_graph_core::{DagEvaluator, DarkNode, NodeGraphDoc};

use crate::blend::{Blend, composite};
use crate::image::Image;
use crate::lumetri_presets::preview_image;
use crate::node_graph::{eval_doc_with_video_input, graph_has_video_input};

/// Kết xuất ảnh thumbnail xem trước cho một [`NodeGraphDoc`] trên ảnh mẫu `preview_image(w, h)`.
///
/// - Nếu đồ thị có `VideoInput`, ảnh mẫu được bơm trực tiếp làm nguồn khung hình.
/// - Nếu đồ thị chỉ là overlay (ví dụ `News Ticker`, `Lower Third` không có `VideoInput`),
///   kết quả được hòa trộn đè lên ảnh mẫu để người dùng thấy rõ bố cục thực tế.
#[must_use]
pub fn preview_node_graph_thumbnail(doc: &NodeGraphDoc, w: usize, h: usize) -> Image {
    let w = w.max(8);
    let h = h.max(8);
    let mut base = preview_image(w, h);
    if doc.is_empty() {
        return base;
    }
    let Ok(plan) = DagEvaluator::build_execution_plan(doc) else {
        return base;
    };

    let mut audio_map = HashMap::new();
    for entry in &doc.nodes {
        if matches!(entry.node, DarkNode::AudioReactor { .. }) {
            audio_map.insert(entry.id, 0.65);
        }
    }
    let sig_ctx = DagEvaluator::evaluate_signals_for_clip(&plan, 0.5, 2.0, 0.65, &audio_map);
    let px_scale = w as f32 / 1920.0;
    let scale_xy = (w as f32 / 1920.0, h as f32 / 1080.0);
    let has_video_in = graph_has_video_input(doc);

    let Some(rendered) = eval_doc_with_video_input(
        doc,
        &plan,
        &sig_ctx,
        w,
        h,
        scale_xy,
        px_scale,
        0.5,
        false,
        |track_name| {
            if track_name == "All Below" {
                let mut alt = base.clone();
                for px in alt.px.as_chunks_mut::<4>().0 {
                    px[0] *= 0.45;
                    px[1] *= 0.55;
                    px[2] *= 0.85;
                }
                alt
            } else {
                base.clone()
            }
        },
    ) else {
        return base;
    };

    if has_video_in {
        rendered
    } else {
        composite(&mut base, &rendered, 1.0, Blend::Normal);
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use darkworks_node_graph_core::{color_grade_presets, micro_fx_presets};

    #[test]
    fn all_18_color_grade_presets_match_lumetri_thumbnails() {
        let lp_all = crate::lumetri_presets::presets();
        let cg_all = color_grade_presets();
        assert_eq!(cg_all.len(), lp_all.len());

        for cg in &cg_all {
            let lp = lp_all
                .iter()
                .find(|p| p.name == cg.name)
                .unwrap_or_else(|| panic!("thiếu lumetri preset '{}'", cg.name));
            let expected = crate::lumetri_presets::thumbnail(lp, 64, 36);
            let actual = preview_node_graph_thumbnail(&cg.doc, 64, 36);
            assert!(actual.px.iter().all(|v| v.is_finite()), "NaN/Inf ở '{}'", cg.name);

            let max_diff = expected
                .px
                .iter()
                .zip(&actual.px)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(
                max_diff < 2e-3,
                "ColorGrade '{}' lệch quá ngưỡng so với Lumetri gốc (max_diff={max_diff:.5})",
                cg.name
            );
        }
    }

    #[test]
    fn micro_fx_thumbnails_render_cleanly_and_differ_from_base() {
        let base = preview_image(160, 90);
        for entry in micro_fx_presets() {
            let img = preview_node_graph_thumbnail(&entry.doc, 160, 90);
            assert_eq!((img.w, img.h), (160, 90));
            assert!(img.px.iter().all(|v| v.is_finite()), "NaN/Inf ở '{}'", entry.name);
            let diff: f32 = img
                .px
                .iter()
                .zip(&base.px)
                .map(|(a, b)| (a - b).abs())
                .sum::<f32>()
                / base.px.len() as f32;
            assert!(diff > 1e-4, "Micro-FX '{}' không làm thay đổi ảnh mẫu ({diff})", entry.name);
        }
    }
}
