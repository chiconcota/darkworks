//! Lệnh `nodeGraph.setParam` — ghi tham số `DarkNode` của một clip (Task 4.7).
//!
//! Nối Transform Handles / UI node vào Node Graph: thay vì `effects.setParam` (chỉ chạy
//! `EffectInstance` legacy của FilmCraft), lệnh này ghi trực tiếp vào `DarkNode` trong
//! `TrackItem::node_graph`, với keyframe chèn vào `NodeGraphDoc::keyframes` tại thời điểm
//! clip-relative (giây) nếu `keyframe` được yêu cầu — mirror đúng `effects.setParam` về
//! merge/undo-step và thời gian.

use darkworks_node_graph_core::{DarkNode, NodeGraphDoc};
use filmcraft_project::ClipId;
use serde_json::{Value, json};

use crate::commands::{CommandSpec, bad, bool_p, has_seq, str_p, u64_p};
use crate::{Result, Session};

/// Tìm node `Transform2D` trong `doc`: theo `index` (nếu có), hoặc node Transform2D đầu tiên.
fn find_transform_node<'a>(
    doc: &'a NodeGraphDoc,
    index: Option<usize>,
    cmd: &str,
) -> Result<(usize, &'a DarkNode)> {
    if let Some(i) = index {
        let entry = doc
            .nodes
            .iter()
            .find(|n| n.id == i)
            .ok_or_else(|| bad(cmd, format!("không có node id {i} trong đồ thị")))?;
        if !matches!(entry.node, DarkNode::Transform2D { .. }) {
            return Err(bad(cmd, format!("node id {i} không phải Transform2D")));
        }
        return Ok((entry.id, &entry.node));
    }
    let (id, entry) = doc
        .nodes
        .iter()
        .find(|n| matches!(n.node, DarkNode::Transform2D { .. }))
        .map(|n| (n.id, n))
        .ok_or_else(|| bad(cmd, "clip không có node Transform2D (dùng `node` để chỉ rõ id)"))?;
    Ok((id, &entry.node))
}

/// Áp giá trị `value` (number hoặc [x,y]) lên `Transform2D` theo `param` dot-notation.
/// Trả về `true` nếu có thay đổi.
fn apply_param(node: &mut DarkNode, param: &str, value: &Value, cmd: &str) -> Result<bool> {
    let DarkNode::Transform2D {
        position,
        scale,
        rotation_deg,
        anchor,
        opacity,
        ..
    } = node
    else {
        return Err(bad(cmd, "node không phải Transform2D"));
    };
    let num = |v: &Value| -> Result<f32> { v.as_f64().map(|x| x as f32).ok_or_else(|| bad(cmd, "value phải là số")) };
    let vec2 = |v: &Value| -> Result<[f32; 2]> {
        let arr = v
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| bad(cmd, "value phải là [x, y]"))?;
        Ok([num(&arr[0])?, num(&arr[1])?])
    };
    match param {
        "position" => *position = vec2(value)?,
        "position.x" => position[0] = num(value)?,
        "position.y" => position[1] = num(value)?,
        // "scale" (uniform) hoặc "scale.x"/"scale.y"
        "scale" => {
            let v = num(value)?;
            scale[0] = v;
            scale[1] = v;
        }
        "scale.x" => scale[0] = num(value)?,
        "scale.y" => scale[1] = num(value)?,
        "rotation_deg" => *rotation_deg = num(value)?,
        "anchor" => *anchor = vec2(value)?,
        "anchor.x" => anchor[0] = num(value)?,
        "anchor.y" => anchor[1] = num(value)?,
        "opacity" => *opacity = num(value)?.clamp(0.0, 1.0),
        _ => return Err(bad(cmd, format!("Transform2D không có param `{param}`"))),
    }
    Ok(true)
}

/// Ghi một keyframe (hoặc giá trị tĩnh) cho `param` trên node `node_id`.
/// Thời gian `time_sec` là clip-relative giây.
fn write_keyframe(
    doc: &mut NodeGraphDoc,
    node_id: usize,
    param: &str,
    value: &Value,
    time_sec: f64,
) -> Result<bool> {
    let set = doc.keyframes.entry(node_id).or_default();
    let track = set.track_mut(param);
    let v = value
        .as_f64()
        .ok_or_else(|| bad("nodeGraph.setParam", "keyframe value phải là số"))? as f32;
    Ok(track.set_point(time_sec, v))
}

/// Thân lệnh `nodeGraph.setParam`: ghi param node của một clip, có keyframe tại playhead.
fn set_param(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "nodeGraph.setParam";
    let cid = u64_p(p, "clip")
        .map(ClipId)
        .ok_or_else(|| bad(cmd, "cần `clip`"))?;
    let param = str_p(p, "param")
        .ok_or_else(|| bad(cmd, "cần `param`"))?
        .to_string();
    let value = p
        .get("value")
        .cloned()
        .ok_or_else(|| bad(cmd, "cần `value`"))?;
    let node_idx = u64_p(p, "node").map(|n| n as usize);
    let keyframe = bool_p(p, "keyframe").unwrap_or(false);
    // thời gian clip-relative (giây); mặc định playhead, pin trong clip
    let ph = s.playhead();
    let merge = bool_p(p, "merge").unwrap_or(false).then(|| format!("setParam:{}:{param}:{node_idx:?}", cid.0));

    s.edit_sequence_as("Change Node Parameter", merge.as_deref(), |q, _, _| {
        let (_, it) = q
            .find_item_mut(cid)
            .ok_or(filmcraft_edit::EditError::NoItem(cid))?;
        // thời gian clip-relative tính từ start của clip (trước khi mượn doc mutable)
        let mt = ph.clamp(it.start, (it.end() - filmcraft_time::Tick(1)).max(it.start));
        let time_sec = (mt - it.start).seconds().max(0.0);
        let doc = it
            .node_graph
            .as_mut()
            .ok_or_else(|| bad(cmd, "clip chưa có Node Graph (dùng nodeGraph.setOnClip trước)"))?;
        let (node_id, _) = find_transform_node(doc, node_idx, cmd)?;
        // áp param trước (mượn mutable ngắn), rồi keyframe (mượn lại doc) — tránh borrow kép
        {
            let node_entry = doc
                .nodes
                .iter_mut()
                .find(|n| n.id == node_id)
                .ok_or_else(|| bad(cmd, format!("không có node id {node_id}")))?;
            apply_param(&mut node_entry.node, &param, &value, cmd)?;
        }
        if keyframe {
            write_keyframe(doc, node_id, &param, &value, time_sec)
        } else {
            Ok(false)
        }
    })?;

    Ok(json!({ "keyframes": if keyframe { 1 } else { 0 }, "param": param, "value": value }))
}

/// Đăng ký command `nodeGraph.setParam` trong danh sách lệnh node graph.
pub fn command() -> CommandSpec {
    CommandSpec {
        id: "nodeGraph.setParam",
        label: "Set Node Graph Parameter",
        menu: &[],
        shortcut: None,
        params: r#"{"clip":id,"node":usize?,"param":str,"value":num|[x,y],"time":sec?,"keyframe":bool?,"merge":bool|key?}"#,
        enabled: has_seq,
        run: set_param,
        journal: true,
        named: crate::commands::NamedKeys::NONE,
    }
}

#[cfg(test)]
mod tests {
    use darkworks_node_graph_core::{DarkNode, NodeEntry, NodeGraphDoc, NodeWire};
    use serde_json::json;

    use crate::Session;

    /// Một đồ thị gồm một node `Transform2D` → `Output`.
    fn transform_doc() -> NodeGraphDoc {
        NodeGraphDoc {
            nodes: vec![
                NodeEntry {
                    id: 0,
                    pos: [0.0, 0.0],
                    node: DarkNode::Transform2D {
                        position: [100.0, 50.0],
                        scale: [1.0, 1.0],
                        rotation_deg: 0.0,
                        anchor: [960.0, 540.0],
                        opacity: 1.0,
                        flip_h: false,
                        flip_v: false,
                        uniform_scale: true,
                        skew: 0.0,
                        skew_axis: 0.0,
                    },
                    custom_title: None,
                },
                NodeEntry {
                    id: 1,
                    pos: [200.0, 0.0],
                    node: DarkNode::Output,
                    custom_title: None,
                },
            ],
            wires: vec![NodeWire {
                out_node: 0,
                out_pin: 0,
                in_node: 1,
                in_pin: 0,
            }],
            groups: Vec::new(),
            keyframes: Default::default(),
        }
    }

    fn transform_node(s: &Session, clip_id: u64) -> DarkNode {
        let seq = s.active_sequence().expect("seq");
        let (_, it) = seq
            .find_item(filmcraft_project::ClipId(clip_id))
            .expect("item");
        it.node_graph
            .as_ref()
            .expect("node graph")
            .nodes
            .iter()
            .find(|n| matches!(n.node, DarkNode::Transform2D { .. }))
            .expect("transform node")
            .node
            .clone()
    }

    #[test]
    fn set_param_updates_transform_node_and_writes_keyframe() {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("open demo");
        let graph = serde_json::to_value(transform_doc()).expect("serialize");
        let res = s
            .execute(
                "nodeGraph.createOverlayClip",
                json!({ "name": "T", "seconds": 3.0, "useMarkInOut": false, "graph": graph }),
            )
            .expect("create overlay");
        let clip_id = res["clip"].as_u64().expect("clip id");

        // giá trị tĩnh: position.x
        s.execute(
            "nodeGraph.setParam",
            json!({ "clip": clip_id, "node": 0, "param": "position.x", "value": 320.0 }),
        )
        .expect("set position.x");
        let n = transform_node(&s, clip_id);
        let DarkNode::Transform2D { position, .. } = n else { panic!("not transform") };
        assert_eq!(position[0], 320.0);

        // value dạng [x,y] cho position
        s.execute(
            "nodeGraph.setParam",
            json!({ "clip": clip_id, "node": 0, "param": "position", "value": [10.0, 20.0] }),
        )
        .expect("set position");
        let n = transform_node(&s, clip_id);
        let DarkNode::Transform2D { position, .. } = n else { panic!("not transform") };
        assert_eq!(position, [10.0, 20.0]);

        // keyframe tại playhead (clip-relative)
        s.execute(
            "nodeGraph.setParam",
            json!({ "clip": clip_id, "node": 0, "param": "opacity", "value": 0.5, "keyframe": true }),
        )
        .expect("set opacity keyframe");
        let seq = s.active_sequence().expect("seq");
        let (_, it) = seq.find_item(filmcraft_project::ClipId(clip_id)).expect("item");
        let set = it
            .node_graph
            .as_ref()
            .expect("graph")
            .keyframes
            .get(&0)
            .expect("keyframes for node 0");
        assert!(set.track("opacity").is_some(), "opacity track written");
    }

    #[test]
    fn set_param_requires_a_transform_node() {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("open demo");
        // overlay với node không phải Transform2D → lỗi rõ ràng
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
                    pos: [200.0, 0.0],
                    node: DarkNode::Output,
                    custom_title: None,
                },
            ],
            wires: vec![NodeWire {
                out_node: 0,
                out_pin: 0,
                in_node: 1,
                in_pin: 0,
            }],
            groups: Vec::new(),
            keyframes: Default::default(),
        };
        let graph = serde_json::to_value(doc).expect("serialize");
        let res = s
            .execute(
                "nodeGraph.createOverlayClip",
                json!({ "name": "B", "seconds": 2.0, "useMarkInOut": false, "graph": graph }),
            )
            .expect("create overlay");
        let clip_id = res["clip"].as_u64().expect("clip id");
        let err = s
            .execute(
                "nodeGraph.setParam",
                json!({ "clip": clip_id, "node": 0, "param": "position.x", "value": 1.0 }),
            )
            .expect_err("a non-transform node must be refused");
        assert!(err.to_string().contains("Transform2D"), "{err}");
    }
}
