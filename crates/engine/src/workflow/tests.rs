//! Tests for the Workflow / Automation Graph engine.

use darkworks_workflow_core::{WorkflowDoc, WorkflowNode, builtin_workflow, RangeEditMode};
use serde_json::{Value, json};

use crate::Session;

fn demo() -> Session {
    let mut s = Session::default();
    s.execute("file.openDemoProject", json!({})).expect("open demo");
    s
}

fn project_json(s: &Session) -> Value {
    serde_json::to_value(&*s.project).expect("serialize project")
}

/// Remove the audio clip of the third shot so the sequence has a real silent gap.
fn demo_with_silence() -> Session {
    let mut s = demo();
    let seq_id = s.state.active_sequence.expect("active sequence");
    s.edit("Setup Silence", |pr, _| {
        let q = pr.sequence_mut(seq_id).ok_or(crate::EngineError::NoSequence)?;
        q.audio_tracks[0].items.remove(2);
        Ok(())
    })
    .expect("remove audio clip");
    s
}

fn preset_doc(id: &str) -> WorkflowDoc {
    builtin_workflow(id).expect("builtin workflow").doc
}

#[test]
fn run_preset_auto_cut_silence_edits_timeline_and_one_undo_restores() {
    let mut s = demo_with_silence();
    let before = project_json(&s);
    let duration_before = s.active_sequence().expect("seq").duration();
    let items_before = s.active_sequence().expect("seq").video_tracks[0].items.len();

    let out = s
        .execute("workflow.runPreset", json!({ "id": "auto_cut_silence" }))
        .expect("run auto_cut_silence");
    assert_eq!(out["ran"], true);
    let steps = out["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0]["title"], "Read Audio");
    assert_eq!(steps[1]["title"], "Silence Detector");
    assert_eq!(steps[2]["title"], "Cut Ranges");
    assert!(steps[1]["result"]["count"].as_u64().unwrap_or(0) >= 1);

    let duration_after = s.active_sequence().expect("seq").duration();
    assert!(duration_after < duration_before, "ripple delete must shorten the sequence");
    let items_after = s.active_sequence().expect("seq").video_tracks[0].items.len();
    assert!(items_after >= items_before, "clips are split around the cut");

    // ONE undo restores the pre-run project exactly.
    s.execute("edit.undo", json!({})).expect("undo");
    assert_eq!(project_json(&s), before);
}

#[test]
fn run_doc_dry_run_does_not_touch_project() {
    let mut s = demo_with_silence();
    let before = project_json(&s);
    let doc = preset_doc("auto_cut_silence");
    let out = s
        .execute("workflow.runDoc", json!({ "doc": doc, "dryRun": true }))
        .expect("dry run");
    assert_eq!(out["ran"], false);
    assert_eq!(out["steps"], json!([]));
    assert_eq!(out["order"], json!([0, 1, 2]));
    assert_eq!(project_json(&s), before);
}

#[test]
fn invalid_docs_return_error_and_leave_project_unchanged() {
    let mut s = demo_with_silence();
    let before = project_json(&s);

    // missing required input: SilenceDetector with no Audio wire
    let missing = json!({
        "nodes": [
            { "id": 0, "pos": [0.0, 0.0], "node": { "SilenceDetector": { "threshold_db": -40.0, "min_silence_sec": 0.5, "padding_sec": 0.1 } } },
            { "id": 1, "pos": [200.0, 0.0], "node": "CloseGaps" }
        ],
        "wires": []
    });
    // no writer: only a reader
    let no_writer = json!({
        "nodes": [{ "id": 0, "pos": [0.0, 0.0], "node": "ReadAudio" }],
        "wires": []
    });
    // type mismatch (a loop through a wrong-typed wire)
    let mismatch = json!({
        "nodes": [
            { "id": 0, "pos": [0.0, 0.0], "node": { "SilenceDetector": { "threshold_db": -40.0, "min_silence_sec": 0.5, "padding_sec": 0.1 } } },
            { "id": 1, "pos": [200.0, 0.0], "node": "CloseGaps" }
        ],
        "wires": [{ "out_node": 0, "out_pin": 0, "in_node": 0, "in_pin": 0 }]
    });
    // empty
    let empty = json!({ "nodes": [], "wires": [] });

    for (name, doc) in [
        ("missing input", missing),
        ("no writer", no_writer),
        ("type mismatch / self wire", mismatch),
        ("empty", empty),
    ] {
        let msg = format!("{name} must fail");
        let err = s
            .execute("workflow.runDoc", json!({ "doc": doc }))
            .expect_err(&msg);
        assert!(!err.to_string().is_empty());
        assert_eq!(project_json(&s), before, "{name} must not touch the project");
    }
    // the same docs are reported invalid by workflow.validate (without erroring)
    let v = s
        .execute(
            "workflow.validate",
            json!({ "doc": { "nodes": [{ "id": 0, "pos": [0.0, 0.0], "node": "ReadAudio" }], "wires": [] } }),
        )
        .expect("validate");
    assert_eq!(v["valid"], false);
    assert!(v["error"].as_str().is_some_and(|e| e.contains("writer")));
    let ok = s
        .execute("workflow.validate", json!({ "doc": preset_doc("auto_cut_silence") }))
        .expect("validate valid");
    assert_eq!(ok["valid"], true);
    assert_eq!(ok["order"], json!([0, 1, 2]));
}

#[test]
fn list_contains_the_four_builtin_workflows() {
    let mut s = demo();
    let out = s.execute("workflow.list", json!({})).expect("list");
    let list = out["workflows"].as_array().expect("workflows");
    for id in ["auto_cut_silence", "close_gaps", "batch_apply_fx", "add_text_clip"] {
        let entry = list.iter().find(|w| w["id"] == id).unwrap_or_else(|| panic!("missing builtin {id}"));
        assert_eq!(entry["builtin"], true);
        assert!(entry["name"].as_str().is_some_and(|n| !n.is_empty()));
        assert!(entry["nodes"].as_u64().unwrap_or(0) >= 1);
    }
}

#[test]
fn save_load_list_delete_roundtrip_in_explicit_dir() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().join("Workflows");
    let preset = builtin_workflow("auto_cut_silence").expect("builtin");
    let doc_val = serde_json::to_value(&preset.doc).expect("doc json");

    let saved = super::commands::save_in(
        &dir,
        &json!({ "name": "My WF", "id": "my_wf", "description": "demo", "doc": doc_val }),
    )
    .expect("save");
    assert_eq!(saved["id"], "my_wf");
    let path = saved["path"].as_str().expect("path").to_string();
    assert!(std::path::Path::new(&path).exists());
    assert!(path.ends_with("my-wf.workflow.json"), "{path}");

    let loaded = super::commands::load_in(&dir, &json!({ "id": "my_wf" })).expect("load by id");
    assert_eq!(loaded["preset"]["name"], "My WF");
    assert_eq!(loaded["preset"]["description"], "demo");
    assert_eq!(loaded["preset"]["doc"], doc_val);
    let loaded_by_name = super::commands::load_in(&dir, &json!({ "name": "my wf" })).expect("load by name");
    assert_eq!(loaded_by_name["preset"]["id"], "my_wf");

    let list = super::commands::list_in_dir(&dir);
    let list = list["workflows"].as_array().expect("list");
    assert!(list.iter().any(|w| w["id"] == "my_wf" && w["builtin"] == false));
    assert!(list.iter().any(|w| w["id"] == "auto_cut_silence" && w["builtin"] == true));

    let deleted = super::commands::delete_in(&dir, "my_wf").expect("delete");
    assert_eq!(deleted["deleted"], true);
    assert!(!std::path::Path::new(&path).exists());
    assert!(super::commands::delete_in(&dir, "auto_cut_silence").is_err(), "builtin cannot be deleted");
    assert!(super::commands::load_in(&dir, &json!({ "id": "my_wf" })).is_err());
}

#[test]
fn save_and_load_commands_accept_explicit_path() {
    let mut s = demo();
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("custom.workflow.json");
    let doc_val = serde_json::to_value(preset_doc("close_gaps")).expect("doc json");
    let saved = s
        .execute(
            "workflow.save",
            json!({ "name": "Custom", "doc": doc_val, "path": path.display().to_string() }),
        )
        .expect("save by path");
    assert_eq!(saved["id"], "custom");
    assert_eq!(saved["path"], path.display().to_string());
    let loaded = s
        .execute("workflow.load", json!({ "path": path.display().to_string() }))
        .expect("load by path");
    assert_eq!(loaded["preset"]["name"], "Custom");
    assert_eq!(loaded["preset"]["format"], "darkworks.workflow");
    assert_eq!(loaded["preset"]["version"], 1);
    assert_eq!(loaded["preset"]["doc"], doc_val);
}

#[test]
fn close_gaps_preset_is_a_noop_when_there_are_no_gaps() {
    let mut s = demo();
    let before = project_json(&s);
    let out = s.execute("workflow.runPreset", json!({ "id": "close_gaps" })).expect("close gaps");
    assert_eq!(out["ran"], true);
    assert_eq!(out["steps"].as_array().map(Vec::len), Some(1));
    assert_eq!(out["steps"][0]["result"]["gaps"], 0);
    assert_eq!(project_json(&s), before);
}

#[test]
fn add_text_clip_preset_adds_a_clip_and_undo_removes_it() {
    let mut s = demo();
    let items_before: usize = s.active_sequence().expect("seq").all_tracks().map(|t| t.items.len()).sum();
    let out = s
        .execute("workflow.runPreset", json!({ "name": "Add Text Clip" }))
        .expect("add text clip");
    assert_eq!(out["ran"], true);
    let items_after: usize = s.active_sequence().expect("seq").all_tracks().map(|t| t.items.len()).sum();
    assert_eq!(items_after, items_before + 1);
    s.execute("edit.undo", json!({})).expect("undo");
    let items_undone: usize = s.active_sequence().expect("seq").all_tracks().map(|t| t.items.len()).sum();
    assert_eq!(items_undone, items_before);
}

#[test]
fn batch_apply_fx_preset_requires_selection_and_undoes() {
    let mut s = demo();
    let clip = s.active_sequence().expect("seq").video_tracks[0].items[0].id;
    // no selection: the scope reader fails and the run rolls back
    let before = project_json(&s);
    assert!(s.execute("workflow.runPreset", json!({ "id": "batch_apply_fx" })).is_err());
    assert_eq!(project_json(&s), before);

    s.state.selection = vec![clip];
    let out = s
        .execute("workflow.runPreset", json!({ "id": "batch_apply_fx" }))
        .expect("batch apply fx");
    assert_eq!(out["ran"], true);
    let graph = s
        .active_sequence()
        .expect("seq")
        .find_item(clip)
        .expect("clip")
        .1
        .node_graph
        .clone();
    assert!(graph.is_some_and(|g| !g.is_empty()));
    s.execute("edit.undo", json!({})).expect("undo");
    assert!(s
        .active_sequence()
        .expect("seq")
        .find_item(clip)
        .expect("clip")
        .1
        .node_graph
        .is_none());
}

#[test]
fn run_doc_writers_batch_props_and_markers_in_one_undo_step() {
    let mut s = demo();
    let clip = s.active_sequence().expect("seq").video_tracks[0].items[0].id;
    s.state.selection = vec![clip];
    let mut doc = WorkflowDoc::new();
    let src = doc.add_node(WorkflowNode::TimelineSource { scope: darkworks_workflow_core::ActionScope::SelectedClips }, [0.0, 0.0]);
    let props = doc.add_node(
        WorkflowNode::BatchClipProps {
            enabled: Some(false),
            speed: Some(2.0),
            name: Some("WF Clip".into()),
            gain_db: None,
        },
        [200.0, 0.0],
    );
    let markers = doc.add_node(WorkflowNode::AddMarkers { name: "WF Mark".into() }, [200.0, 200.0]);
    doc.connect(src, 0, props, 0).expect("connect props");
    doc.connect(src, 0, markers, 0).expect("connect markers");

    let before = project_json(&s);
    let out = s
        .execute("workflow.runDoc", json!({ "doc": doc }))
        .expect("run doc");
    assert_eq!(out["ran"], true);
    assert_eq!(out["steps"].as_array().map(Vec::len), Some(3));
    let (_, it) = s.active_sequence().expect("seq").find_item(clip).expect("clip");
    assert!(!it.enabled);
    assert_eq!(it.speed, 2.0);
    assert_eq!(it.name, "WF Clip");
    assert!(s.active_sequence().expect("seq").markers.iter().any(|m| m.name == "WF Mark"));

    s.execute("edit.undo", json!({})).expect("undo");
    assert_eq!(project_json(&s), before);
}

#[test]
fn cut_ranges_lift_mode_uses_lift_ranges() {
    let mut s = demo_with_silence();
    let mut doc = WorkflowDoc::new();
    let src = doc.add_node(WorkflowNode::ReadAudio, [0.0, 0.0]);
    let det = doc.add_node(
        WorkflowNode::SilenceDetector {
            threshold_db: -40.0,
            min_silence_sec: 0.5,
            padding_sec: 0.1,
        },
        [200.0, 0.0],
    );
    let cut = doc.add_node(WorkflowNode::CutRanges { mode: RangeEditMode::Lift }, [400.0, 0.0]);
    doc.connect(src, 0, det, 0).expect("connect audio");
    doc.connect(det, 0, cut, 1).expect("connect ranges");
    let before = project_json(&s);
    let duration_before = s.active_sequence().expect("seq").duration();
    let out = s.execute("workflow.runDoc", json!({ "doc": doc })).expect("run lift");
    assert_eq!(out["ran"], true);
    assert!(out["steps"][2]["result"]["lifted"].as_u64().unwrap_or(0) > 0);
    // lift leaves the sequence duration unchanged but the content changed
    assert_eq!(s.active_sequence().expect("seq").duration(), duration_before);
    assert_ne!(project_json(&s), before);
    s.execute("edit.undo", json!({})).expect("undo");
    assert_eq!(project_json(&s), before);
}
