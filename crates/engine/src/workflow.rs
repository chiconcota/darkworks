//! Workflow Graph (Task 5.6): thực thi `DarkNode::ActionNode` trong Node Graph.
//!
//! Một `ActionNode` gắn trên clip có `scope` (MarkedInOut / SelectedClips / TrackV1 / TrackV2 /
//! AllTracks) và khi được kích hoạt (qua UI "RUN WORKFLOW" hoặc MCP `workflow.runAction`) nó
//! chạy một hành động lên tập clip con theo scope. Hành động mặc định là bật clip (enable) —
//! dùng làm nền tảng để mở rộng thành preset / automation sau này.

use darkworks_node_graph_core::{ActionScope, DarkNode};
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, bad, has_seq, u64_p};
use crate::{EngineError, Result, Session};

/// Clip IDs mà một `ActionScope` chọn ra từ sequence đang mở.
fn scope_clip_ids(s: &Session, scope: ActionScope) -> Vec<u64> {
    let Some(seq) = s.active_sequence() else {
        return Vec::new();
    };
    match scope {
        ActionScope::MarkedInOut => {
            let (Some(a), Some(b)) = (seq.mark_in, seq.mark_out) else {
                return Vec::new();
            };
            let mut ids = Vec::new();
            for it in seq.video_tracks.iter().flat_map(|t| &t.items) {
                if it.enabled && it.start < b && it.end() > a {
                    ids.push(it.id.0);
                }
            }
            ids
        }
        ActionScope::SelectedClips => s.state.selection.iter().map(|c| c.0).collect(),
        ActionScope::TrackV1 => track_clips(seq, 0),
        ActionScope::TrackV2 => track_clips(seq, 1),
        ActionScope::AllTracks => seq
            .video_tracks
            .iter()
            .flat_map(|t| t.items.iter().filter(|i| i.enabled).map(|i| i.id.0))
            .collect(),
    }
}

fn track_clips(seq: &filmcraft_project::Sequence, track_index: usize) -> Vec<u64> {
    seq.video_tracks
        .get(track_index)
        .map(|t| t.items.iter().filter(|i| i.enabled).map(|i| i.id.0).collect())
        .unwrap_or_default()
}

/// Tìm `ActionNode` trong node graph của clip theo id node.
fn find_action_node(s: &Session, clip_id: u64, node_id: usize) -> Result<DarkNode> {
    let seq = s.active_sequence().ok_or_else(|| bad("workflow.runAction", "không có sequence mở"))?;
    let (_, it) = seq
        .find_item(filmcraft_project::ClipId(clip_id))
        .ok_or_else(|| bad("workflow.runAction", "không có clip"))?;
    let doc = it
        .node_graph
        .as_deref()
        .ok_or_else(|| bad("workflow.runAction", "clip chưa có Node Graph"))?;
    doc.nodes
        .iter()
        .find(|n| n.id == node_id)
        .map(|n| n.node.clone())
        .ok_or_else(|| bad("workflow.runAction", format!("không có node id {node_id} trong Node Graph")))
}

/// Thực thi một `ActionNode`: chọn clip theo scope rồi bật clip hàng loạt.
fn run_action(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "workflow.runAction";
    let clip_id = u64_p(p, "clip").ok_or_else(|| bad(cmd, "cần clip (id clip chứa ActionNode)"))?;
    let node_id = p
        .get("node")
        .and_then(Value::as_u64)
        .ok_or_else(|| bad(cmd, "cần node (id ActionNode)"))? as usize;

    let node = find_action_node(s, clip_id, node_id)?;
    let DarkNode::ActionNode { name, scope, is_running } = &node else {
        return Err(bad(cmd, "node không phải ActionNode"));
    };
    // Cho phép ghi đè scope qua tham số (MCP có thể chỉ định rõ).
    let scope = match p.get("scope").and_then(Value::as_str) {
        Some("MarkedInOut") => ActionScope::MarkedInOut,
        Some("SelectedClips") => ActionScope::SelectedClips,
        Some("TrackV1") => ActionScope::TrackV1,
        Some("TrackV2") => ActionScope::TrackV2,
        Some("AllTracks") => ActionScope::AllTracks,
        _ => *scope,
    };

    let targets = scope_clip_ids(s, scope);
    if targets.is_empty() {
        return Err(bad(cmd, "scope không chọn clip nào"));
    }

    let seq_id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
    let applied = s.edit("Run Workflow Action", |pr, _| {
        let q = pr.sequence_mut(seq_id).ok_or(EngineError::NoSequence)?;
        let mut count = 0usize;
        for tr in &mut q.video_tracks {
            if tr.locked {
                continue;
            }
            for it in &mut tr.items {
                if targets.contains(&it.id.0) {
                    // Hành động mẫu: bật clip (enable). Mở rộng thành preset/automation sau.
                    it.enabled = true;
                    count += 1;
                }
            }
        }
        Ok(count)
    })?;

    Ok(json!({
        "action": name,
        "scope": format!("{scope:?}"),
        "targets": targets.len(),
        "applied": applied,
        "running": is_running,
    }))
}

pub(crate) fn commands() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: "workflow.runAction",
        label: "Run Workflow Action",
        menu: &["Edit"],
        shortcut: None,
        params: r#"{"clip":u64,"node":u64,"scope":"MarkedInOut"|"SelectedClips"|"TrackV1"|"TrackV2"|"AllTracks"?}"#,
        enabled: has_seq,
        run: run_action,
        journal: true,
        named: NamedKeys::NONE,
    }]
}

#[cfg(test)]
mod tests {
    use darkworks_node_graph_core::{ActionScope, DarkNode, NodeEntry, NodeGraphDoc};
    use serde_json::json;

    use crate::Session;

    fn action_doc(name: &str, scope: ActionScope) -> NodeGraphDoc {
        NodeGraphDoc {
            nodes: vec![
                NodeEntry {
                    id: 0,
                    pos: [0.0, 0.0],
                    node: DarkNode::ActionNode {
                        name: name.into(),
                        scope,
                        is_running: false,
                    },
                    custom_title: None,
                },
                NodeEntry {
                    id: 1,
                    pos: [100.0, 0.0],
                    node: DarkNode::Output,
                    custom_title: None,
                },
            ],
            wires: Vec::new(),
            groups: Vec::new(),
            keyframes: Default::default(),
        }
    }

    #[test]
    fn run_action_scoped_to_selected_clips() {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("open demo");
        let graph = serde_json::to_value(action_doc("Enable", ActionScope::SelectedClips)).expect("graph");
        let res = s
            .execute(
                "nodeGraph.createOverlayClip",
                json!({ "name": "W", "seconds": 2.0, "useMarkInOut": false, "graph": graph }),
            )
            .expect("create overlay");
        let clip_id = res["clip"].as_u64().expect("clip id");
        s.state.selection = vec![filmcraft_project::ClipId(clip_id)];

        let out = s
            .execute("workflow.runAction", json!({ "clip": clip_id, "node": 0 }))
            .expect("run action");
        assert_eq!(out["scope"], "SelectedClips");
        assert!(out["targets"].as_u64().unwrap_or(0) >= 1);
    }

    #[test]
    fn run_action_rejects_non_action_node() {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("open demo");
        let doc = NodeGraphDoc {
            nodes: vec![
                NodeEntry {
                    id: 0,
                    pos: [0.0, 0.0],
                    node: DarkNode::Reroute { data_type: darkworks_node_graph_core::NodeDataType::Any },
                    custom_title: None,
                },
                NodeEntry {
                    id: 1,
                    pos: [100.0, 0.0],
                    node: DarkNode::Output,
                    custom_title: None,
                },
            ],
            wires: Vec::new(),
            groups: Vec::new(),
            keyframes: Default::default(),
        };
        let graph = serde_json::to_value(doc).expect("graph");
        let res = s
            .execute(
                "nodeGraph.createOverlayClip",
                json!({ "name": "R", "seconds": 2.0, "useMarkInOut": false, "graph": graph }),
            )
            .expect("create overlay");
        let clip_id = res["clip"].as_u64().expect("clip id");
        let err = s
            .execute("workflow.runAction", json!({ "clip": clip_id, "node": 0 }))
            .expect_err("reroute must be refused");
        assert!(err.to_string().contains("ActionNode"), "{err}");
    }
}
