//! Lệnh Engine áp dụng (Replace/Chain) Node Graph Preset lên Clip trên Timeline với Undo/Redo.

use darkworks_node_graph_core::{
    DagEvaluator, NodeGraphDoc, chain_node_graphs_with_label, ensure_preset_visual_group,
};
use filmcraft_project::ClipId;
use serde_json::{Value, json};

use crate::commands::{CommandSpec, bad, bool_p, has_seq, str_p, target_clips_p};
use crate::{EngineError, Result, Session};

fn parse_preset_doc(p: &Value, cmd: &str) -> Result<NodeGraphDoc> {
    let raw = p
        .get("doc")
        .or_else(|| p.get("graph"))
        .ok_or_else(|| bad(cmd, "thiếu tham số `doc` hoặc `graph`"))?;
    let doc: NodeGraphDoc = serde_json::from_value(raw.clone())
        .map_err(|e| bad(cmd, format!("đồ thị preset không hợp lệ: {e}")))?;
    DagEvaluator::build_execution_plan(&doc)
        .map_err(|e| bad(cmd, format!("DAG preset lỗi: {e}")))?;
    Ok(doc)
}

fn apply_preset_to_clip(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "nodeGraph.applyPresetToClip";
    let seq_id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
    let doc = parse_preset_doc(p, cmd)?;
    let chain = bool_p(p, "chain").unwrap_or(true);
    let name = str_p(p, "name").unwrap_or("Preset").to_string();
    let targets: Vec<ClipId> = if let Some(ids) = target_clips_p(s, p, cmd)? {
        ids
    } else if !s.state.selection.is_empty() {
        s.state.selection.clone()
    } else {
        return Err(bad(cmd, "hãy chọn hoặc thả vào ít nhất một clip"));
    };

    let updated = s.edit(&format!("Apply Preset: {name}"), |pr, _| {
        let q = pr.sequence_mut(seq_id).ok_or(EngineError::NoSequence)?;
        let mut count = 0usize;
        for tr in &mut q.video_tracks {
            if tr.locked {
                continue;
            }
            for it in &mut tr.items {
                if targets.contains(&it.id) {
                    let next_doc = match (chain, it.node_graph.as_deref()) {
                        (true, Some(existing)) if !existing.is_empty() => {
                            chain_node_graphs_with_label(existing, &doc, Some(&name))
                        }
                        _ => ensure_preset_visual_group(&doc, &name, 0),
                    };
                    it.node_graph = Some(Box::new(next_doc));
                    count += 1;
                }
            }
        }
        if count == 0 {
            return Err(bad(
                cmd,
                "không có video clip hợp lệ nào được cập nhật (kiểm tra khóa track)",
            ));
        }
        Ok(count)
    })?;

    Ok(json!({ "updated": updated, "chain": chain }))
}

pub fn command() -> CommandSpec {
    CommandSpec {
        id: "nodeGraph.applyPresetToClip",
        label: "Apply Node Preset to Clip",
        menu: &[],
        shortcut: None,
        params: r#"{"clip":id?,"clips":[id]?,"doc":object,"chain":bool?,"name":str?}"#,
        enabled: has_seq,
        run: apply_preset_to_clip,
        journal: true,
        named: crate::commands::NamedKeys::NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use darkworks_node_graph_core::{DarkNode, color_grade_presets, micro_fx_presets};
    use serde_json::json;

    #[test]
    fn apply_preset_to_clip_chains_and_undoes_cleanly() {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("demo project");
        let seq = s.active_sequence().expect("seq");
        let clip_id = seq.video_tracks[0].items[0].id;

        let color_doc = color_grade_presets().into_iter().next().expect("color preset").doc;
        let blur_doc = micro_fx_presets()
            .into_iter()
            .find(|p| p.id == "fx.gaussian_blur")
            .expect("blur preset")
            .doc;

        // 1. Áp preset đầu tiên
        s.execute(
            "nodeGraph.applyPresetToClip",
            json!({ "clip": clip_id.0, "doc": color_doc, "chain": true, "name": "Teal" }),
        )
        .expect("apply color preset");
        let g1 = s
            .active_sequence()
            .expect("seq")
            .find_item(clip_id)
            .expect("item")
            .1
            .node_graph
            .as_deref()
            .expect("graph")
            .clone();
        assert_eq!(g1.nodes.len(), 3);

        // 2. Thả thêm preset thứ hai với chain=true -> nối tiếp vào trước Output
        s.execute(
            "nodeGraph.applyPresetToClip",
            json!({ "clip": clip_id.0, "doc": blur_doc, "chain": true, "name": "Blur" }),
        )
        .expect("chain blur preset");
        let g2 = s
            .active_sequence()
            .expect("seq")
            .find_item(clip_id)
            .expect("item")
            .1
            .node_graph
            .as_deref()
            .expect("graph2");
        assert!(g2.nodes.iter().any(|n| matches!(n.node, DarkNode::ColorGrade { .. })));
        assert!(g2.nodes.iter().any(|n| matches!(n.node, DarkNode::BlurSharpen { .. })));

        // 3. Undo hoàn tác về đúng g1
        s.execute("edit.undo", json!({})).expect("undo");
        let g_undo = s
            .active_sequence()
            .expect("seq")
            .find_item(clip_id)
            .expect("item")
            .1
            .node_graph
            .as_deref()
            .expect("graph undo");
        assert_eq!(g_undo.nodes.len(), 3);
    }
}
