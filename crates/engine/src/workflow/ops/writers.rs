//! Writer nodes of the Workflow Graph: apply timeline edits through the engine's own commands
//! (so each edit keeps its usual validation, journal and undo behaviour).

use darkworks_node_graph_core::preset_library::{PresetCatalogEntry, system_presets};
use darkworks_workflow_core::RangeEditMode;
use filmcraft_project::ClipId;
use filmcraft_time::{Tick, TimeRange};
use serde_json::{Value, json};

use crate::commands::bad;
use crate::{Result, Session};

fn ranges_to_json(ranges: &[TimeRange]) -> Vec<Value> {
    ranges
        .iter()
        .map(|r| json!({ "start": r.start.0, "duration": r.duration.0 }))
        .collect()
}

fn resolve_fx_preset(preset_id: &str) -> Result<PresetCatalogEntry> {
    let query = preset_id.trim();
    if query.is_empty() {
        return Err(bad("workflow", "FX preset id is empty (connect an FxPreset node)"));
    }
    let all = system_presets();
    if let Some(p) = all.iter().find(|p| p.id == query) {
        return Ok(p.clone());
    }
    let lower = query.to_ascii_lowercase();
    all.into_iter()
        .find(|p| p.name.to_ascii_lowercase() == lower)
        .ok_or_else(|| bad("workflow", format!("unknown FX preset `{query}`")))
}

fn clip_intersect(s: &Session, clips: &[u64], ranges: &[TimeRange]) -> Vec<TimeRange> {
    let ids: Vec<ClipId> = clips.iter().map(|id| ClipId(*id)).collect();
    crate::timeline_crud::clip_intersect_ranges(s, &ids, ranges)
}

/// `CutRanges { mode }` — ripple delete or lift the ranges (optionally clipped to the Clips input).
pub(crate) fn cut_ranges(
    s: &mut Session,
    clips: Option<&[u64]>,
    ranges: &[TimeRange],
    mode: RangeEditMode,
) -> Result<Value> {
    let ranges = match clips {
        Some(ids) => clip_intersect(s, ids, ranges),
        None => ranges.to_vec(),
    };
    let cmd = match mode {
        RangeEditMode::RippleDelete => "sequence.extractRanges",
        RangeEditMode::Lift => "sequence.liftRanges",
    };
    s.execute(cmd, json!({ "ranges": ranges_to_json(&ranges) }))
}

/// `SplitAtRanges` — split at both boundaries of each range (only the listed clips when given).
pub(crate) fn split_at_ranges(s: &mut Session, clips: Option<&[u64]>, ranges: &[TimeRange]) -> Result<Value> {
    let mut params = json!({ "ranges": ranges_to_json(ranges) });
    if let Some(ids) = clips {
        params["clips"] = json!(ids);
    }
    s.execute("sequence.splitAtRanges", params)
}

/// `CloseGaps` — close every sequence gap; no-op when the sequence has none.
pub(crate) fn close_gaps(s: &mut Session) -> Result<Value> {
    let has_gaps = s
        .active_sequence()
        .map(|q| !crate::sequence_extras::sequence_gaps(q, None).is_empty())
        .unwrap_or(false);
    if !has_gaps {
        return Ok(json!({ "gaps": 0, "closed": 0 }));
    }
    s.execute("sequence.closeGap", json!({}))
}

/// `ApplyFxPreset { chain }` — apply a resolved FX preset onto the listed clips.
pub(crate) fn apply_fx_preset(s: &mut Session, clips: &[u64], preset_id: &str, chain: bool) -> Result<Value> {
    if clips.is_empty() {
        return Err(bad("workflow", "ApplyFxPreset needs at least one clip"));
    }
    let preset = resolve_fx_preset(preset_id)?;
    let doc = serde_json::to_value(&preset.doc).map_err(|e| bad("workflow", format!("cannot serialize preset: {e}")))?;
    s.execute(
        "nodeGraph.applyPresetToClip",
        json!({ "clips": clips, "doc": doc, "chain": chain, "name": preset.name }),
    )
}

/// `ClearClipFx` — remove all FX from the listed clips.
pub(crate) fn clear_clip_fx(s: &mut Session, clips: &[u64]) -> Result<Value> {
    if clips.is_empty() {
        return Err(bad("workflow", "ClearClipFx needs at least one clip"));
    }
    s.execute("nodeGraph.clearFromClip", json!({ "clips": clips }))
}

/// `AddOverlayFxClip { name, duration_sec }` — add an overlay clip carrying the FX preset graph.
pub(crate) fn add_overlay_fx_clip(s: &mut Session, preset_id: &str, name: &str, duration_sec: f32) -> Result<Value> {
    let preset = resolve_fx_preset(preset_id)?;
    let doc = serde_json::to_value(&preset.doc).map_err(|e| bad("workflow", format!("cannot serialize preset: {e}")))?;
    s.execute(
        "nodeGraph.createOverlayClip",
        json!({
            "name": name,
            "seconds": f64::from(duration_sec),
            "useMarkInOut": false,
            "graph": doc,
        }),
    )
}

/// `AddTextClip { text, start_sec, duration_sec }` — add a new graphic text clip.
pub(crate) fn add_text_clip(s: &mut Session, text: &str, start_sec: f64, duration_sec: f64) -> Result<Value> {
    let ticks = Tick::from_seconds_f64(start_sec).max(Tick::ZERO);
    s.execute(
        "graphics.newText",
        json!({
            "text": text,
            "time": ticks.0,
            "seconds": duration_sec,
            "newClip": true,
        }),
    )
}

/// `AddMarkers { name }` — markers at each clip start and each range start.
pub(crate) fn add_markers(
    s: &mut Session,
    name: &str,
    clips: Option<&[u64]>,
    ranges: Option<&[TimeRange]>,
) -> Result<Value> {
    let mut times: Vec<i64> = Vec::new();
    if let Some(ids) = clips {
        let Some(seq) = s.active_sequence() else {
            return Err(bad("workflow", "AddMarkers needs an open sequence"));
        };
        for id in ids {
            if let Some((_, it)) = seq.find_item(ClipId(*id)) {
                times.push(it.start.0);
            }
        }
    }
    if let Some(rs) = ranges {
        for r in rs {
            times.push(r.start.0);
        }
    }
    if times.is_empty() {
        return Err(bad("workflow", "AddMarkers has no times (connect Clips or Ranges)"));
    }
    s.execute("timeline.addMarkers", json!({ "name": name, "times": times }))
}

/// `BatchClipProps` — update only the properties that are set.
#[allow(clippy::too_many_arguments)]
pub(crate) fn batch_clip_props(
    s: &mut Session,
    clips: &[u64],
    enabled: Option<bool>,
    speed: Option<f64>,
    name: Option<&str>,
    gain_db: Option<f64>,
) -> Result<Value> {
    if clips.is_empty() {
        return Err(bad("workflow", "BatchClipProps needs at least one clip"));
    }
    let mut params = json!({ "clips": clips });
    if let Some(v) = enabled {
        params["enabled"] = json!(v);
    }
    if let Some(v) = speed {
        params["speed"] = json!(v);
    }
    if let Some(v) = name {
        params["name"] = json!(v);
    }
    if let Some(v) = gain_db {
        params["gainDb"] = json!(v);
    }
    s.execute("timeline.batchClipProps", params)
}
