//! Execute a validated Workflow / Automation Graph against the active session.
//!
//! Every node runs in topological order inside ONE [`Session::edit_group`], so a successful run
//! is a single undo step and any failing node rolls the whole project back.

use std::collections::HashMap;

use darkworks_workflow_core::{WorkflowDoc, WorkflowNode, WorkflowNodeEntry, validate_workflow};
use filmcraft_time::TimeRange;
use serde_json::{Value, json};

use crate::commands::bad;
use crate::{Result, Session};

use super::ops;
use super::value::RuntimeValue;

type ValueKey = (usize, usize);

enum NodeResult {
    /// Reader / processor output on pin 0.
    Output(RuntimeValue),
    /// Writer command result.
    Writer(Value),
}

fn input<'a>(doc: &WorkflowDoc, values: &'a HashMap<ValueKey, RuntimeValue>, node_id: usize, pin: usize) -> Result<Option<&'a RuntimeValue>> {
    let Some((src_node, src_pin)) = doc.source_for_pin(node_id, pin) else {
        return Ok(None);
    };
    values
        .get(&(src_node, src_pin))
        .map(Some)
        .ok_or_else(|| bad("workflow", format!("node {node_id} input pin {pin} has no value")))
}

fn clips_input<'a>(doc: &WorkflowDoc, values: &'a HashMap<ValueKey, RuntimeValue>, node_id: usize, pin: usize) -> Result<Option<&'a [u64]>> {
    match input(doc, values, node_id, pin)? {
        None => Ok(None),
        Some(RuntimeValue::Clips(ids)) => Ok(Some(ids.as_slice())),
        Some(other) => Err(bad(
            "workflow",
            format!("node {node_id} pin {pin} expects Clips, got {:?}", other.socket_type()),
        )),
    }
}

fn ranges_input<'a>(doc: &WorkflowDoc, values: &'a HashMap<ValueKey, RuntimeValue>, node_id: usize, pin: usize) -> Result<Option<&'a [TimeRange]>> {
    match input(doc, values, node_id, pin)? {
        None => Ok(None),
        Some(RuntimeValue::Ranges(ranges)) => Ok(Some(ranges.as_slice())),
        Some(other) => Err(bad(
            "workflow",
            format!("node {node_id} pin {pin} expects Ranges, got {:?}", other.socket_type()),
        )),
    }
}

fn preset_input<'a>(doc: &WorkflowDoc, values: &'a HashMap<ValueKey, RuntimeValue>, node_id: usize, pin: usize) -> Result<&'a str> {
    match input(doc, values, node_id, pin)? {
        Some(RuntimeValue::Preset(id)) => Ok(id.as_str()),
        Some(other) => Err(bad(
            "workflow",
            format!("node {node_id} pin {pin} expects Preset, got {:?}", other.socket_type()),
        )),
        None => Err(bad("workflow", format!("node {node_id} pin {pin} expects a Preset input"))),
    }
}

fn run_node(s: &mut Session, doc: &WorkflowDoc, values: &mut HashMap<ValueKey, RuntimeValue>, entry: &WorkflowNodeEntry) -> Result<Value> {
    let id = entry.id;
    let result = match &entry.node {
        WorkflowNode::TimelineSource { scope } => NodeResult::Output(ops::readers::timeline_source(s, *scope)?),
        WorkflowNode::ReadAudio => NodeResult::Output(ops::readers::read_audio(s)?),
        WorkflowNode::FxPreset { preset_id } => NodeResult::Output(ops::readers::fx_preset(preset_id)),
        WorkflowNode::SilenceDetector {
            threshold_db,
            min_silence_sec,
            padding_sec,
        } => {
            let audio = match input(doc, values, id, 0)? {
                Some(RuntimeValue::Audio(audio)) => audio,
                Some(other) => {
                    return Err(bad(
                        "workflow",
                        format!("node {id} expects Audio, got {:?}", other.socket_type()),
                    ));
                }
                None => return Err(bad("workflow", format!("node {id} has no Audio input"))),
            };
            NodeResult::Output(ops::processors::silence_detector(
                audio,
                *threshold_db,
                *min_silence_sec,
                *padding_sec,
            )?)
        }
        WorkflowNode::CutRanges { mode } => {
            let clips = clips_input(doc, values, id, 0)?;
            let ranges = ranges_input(doc, values, id, 1)?.unwrap_or(&[]);
            NodeResult::Writer(ops::writers::cut_ranges(s, clips, ranges, *mode)?)
        }
        WorkflowNode::SplitAtRanges => {
            let clips = clips_input(doc, values, id, 0)?;
            let ranges = ranges_input(doc, values, id, 1)?.unwrap_or(&[]);
            NodeResult::Writer(ops::writers::split_at_ranges(s, clips, ranges)?)
        }
        WorkflowNode::CloseGaps => NodeResult::Writer(ops::writers::close_gaps(s)?),
        WorkflowNode::ApplyFxPreset { chain } => {
            let clips = clips_input(doc, values, id, 0)?.unwrap_or(&[]);
            let preset = preset_input(doc, values, id, 1)?;
            NodeResult::Writer(ops::writers::apply_fx_preset(s, clips, preset, *chain)?)
        }
        WorkflowNode::ClearClipFx => {
            let clips = clips_input(doc, values, id, 0)?.unwrap_or(&[]);
            NodeResult::Writer(ops::writers::clear_clip_fx(s, clips)?)
        }
        WorkflowNode::AddOverlayFxClip { name, duration_sec } => {
            let preset = preset_input(doc, values, id, 0)?;
            NodeResult::Writer(ops::writers::add_overlay_fx_clip(s, preset, name, *duration_sec)?)
        }
        WorkflowNode::AddTextClip {
            text,
            start_sec,
            duration_sec,
        } => NodeResult::Writer(ops::writers::add_text_clip(s, text, *start_sec, *duration_sec)?),
        WorkflowNode::AddMarkers { name } => {
            let clips = clips_input(doc, values, id, 0)?;
            let ranges = ranges_input(doc, values, id, 1)?;
            NodeResult::Writer(ops::writers::add_markers(s, name, clips, ranges)?)
        }
        WorkflowNode::BatchClipProps {
            enabled,
            speed,
            name,
            gain_db,
        } => {
            let clips = clips_input(doc, values, id, 0)?.unwrap_or(&[]);
            NodeResult::Writer(ops::writers::batch_clip_props(s, clips, *enabled, *speed, name.as_deref(), *gain_db)?)
        }
    };
    match result {
        NodeResult::Output(value) => {
            let json = value.to_json();
            values.insert((id, 0), value);
            Ok(json)
        }
        NodeResult::Writer(value) => Ok(value),
    }
}

/// Validate and run `doc` on `s`. The whole run is one undo step labelled `label`; an invalid
/// graph or a failing node returns `Err` and leaves the project untouched.
pub fn run_doc(s: &mut Session, doc: &WorkflowDoc, label: &str) -> Result<Value> {
    let plan = validate_workflow(doc).map_err(|e| bad("workflow", e.to_string()))?;
    let steps = s.edit_group(label, |s| {
        let mut values: HashMap<ValueKey, RuntimeValue> = HashMap::new();
        let mut steps: Vec<Value> = Vec::with_capacity(plan.order.len());
        for &node_id in &plan.order {
            let entry = doc
                .node(node_id)
                .ok_or_else(|| bad("workflow", format!("missing node {node_id}")))?;
            let title = entry
                .custom_title
                .clone()
                .unwrap_or_else(|| entry.node.title().to_string());
            let result = run_node(s, doc, &mut values, entry)?;
            steps.push(json!({ "node": node_id, "title": title, "result": result }));
        }
        Ok(steps)
    })?;
    Ok(json!({ "steps": steps, "ran": true }))
}
