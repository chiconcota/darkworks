//! Timeline CRUD commands used by the Workflow / Automation Graph: split / extract / lift time
//! ranges, batch-add markers and batch-edit clip properties. Every command is one undo step.

use filmcraft_project::{ClipId, Label, Marker, MarkerId, MarkerKind, TrackId};
use filmcraft_time::{Tick, TimeRange};
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, bad, has_seq, marker_color_p, str_p, target_clips_p, tick_or_time_p};
use crate::Result;
use crate::Session;

/// Parse `ranges`: a list of `{start, duration}` in ticks (or time objects). Non-positive
/// durations are dropped; negative starts are refused.
fn ranges_p(s: &Session, p: &Value, cmd: &str) -> Result<Vec<TimeRange>> {
    let raw = p
        .get("ranges")
        .and_then(Value::as_array)
        .ok_or_else(|| bad(cmd, "need `ranges` (a list of {start, duration} in ticks)"))?;
    let rate = s.sequence_rate();
    let df = s.active_sequence().map(|q| q.settings.drop_frame).unwrap_or(false);
    let mut out = Vec::with_capacity(raw.len());
    for r in raw {
        let start = tick_or_time_p(r, "start", rate, df, cmd)?.ok_or_else(|| bad(cmd, "each range needs `start`"))?;
        let duration = tick_or_time_p(r, "duration", rate, df, cmd)?.ok_or_else(|| bad(cmd, "each range needs `duration`"))?;
        if start < Tick::ZERO {
            return Err(bad(cmd, "range start must not be negative"));
        }
        if duration <= Tick::ZERO {
            continue;
        }
        out.push(TimeRange::new(start, duration));
    }
    Ok(out)
}

/// Sort and merge overlapping / adjacent ranges.
fn merge_ranges(ranges: &mut Vec<TimeRange>) -> Vec<TimeRange> {
    ranges.sort_by_key(|r| r.start);
    let mut merged: Vec<TimeRange> = Vec::with_capacity(ranges.len());
    for r in ranges.drain(..) {
        if let Some(last) = merged.last_mut()
            && r.start <= last.end()
        {
            if r.end() > last.end() {
                last.duration = r.end() - last.start;
            }
            continue;
        }
        merged.push(r);
    }
    merged
}

/// Intersect `ranges` with the union of the timeline spans of the clips `ids`.
pub(crate) fn clip_intersect_ranges(s: &Session, ids: &[ClipId], ranges: &[TimeRange]) -> Vec<TimeRange> {
    let Some(seq) = s.active_sequence() else {
        return Vec::new();
    };
    let spans: Vec<TimeRange> = ids.iter().filter_map(|c| seq.find_item(*c).map(|(_, it)| it.range())).collect();
    let mut out = Vec::new();
    for r in ranges {
        for sp in &spans {
            let a = r.start.max(sp.start);
            let b = r.end().min(sp.end());
            if b > a {
                out.push(TimeRange::new(a, b - a));
            }
        }
    }
    merge_ranges(&mut out)
}

/// `sequence.splitAtRanges`: razor every boundary (`start`, `end`) of each range.
fn split_at_ranges(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "sequence.splitAtRanges";
    let ranges = ranges_p(s, p, CMD)?;
    let clips = target_clips_p(s, p, CMD)?;
    if ranges.is_empty() {
        return Ok(json!({ "cuts": 0 }));
    }
    let mut bounds: Vec<Tick> = Vec::with_capacity(ranges.len() * 2);
    for r in &ranges {
        bounds.push(r.start);
        bounds.push(r.end());
    }
    bounds.sort();
    bounds.dedup();
    let cuts = s.edit_sequence("Split At Ranges", |q, ctx, _| {
        let mut n = 0usize;
        let mut targets: Vec<ClipId> = clips.clone().unwrap_or_default();
        for t in &bounds {
            if clips.is_some() {
                // newly created right pieces become targets for the next boundary
                let made = filmcraft_edit::razor_items(q, &targets, *t, ctx);
                n += made.len();
                targets.extend(made);
            } else {
                n += filmcraft_edit::razor(q, &[], *t, ctx).len();
            }
        }
        Ok(n)
    })?;
    Ok(json!({ "cuts": cuts }))
}

/// `sequence.extractRanges`: ripple delete the ranges (optionally clipped to the given clips).
fn extract_ranges(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "sequence.extractRanges";
    let ranges = ranges_p(s, p, CMD)?;
    let clips = target_clips_p(s, p, CMD)?;
    let ranges = match &clips {
        Some(ids) => clip_intersect_ranges(s, ids, &ranges),
        None => ranges,
    };
    if ranges.is_empty() {
        return Ok(json!({ "removed": 0, "ranges": 0 }));
    }
    let count = ranges.len();
    let removed = s.edit_sequence("Extract Ranges", |q, ctx, _| {
        Ok(filmcraft_edit::transcript::ripple_delete_ranges(q, ranges, ctx))
    })?;
    Ok(json!({ "removed": removed.0, "ranges": count }))
}

/// `sequence.liftRanges`: clear the ranges leaving gaps (descending order, optionally one track
/// per listed clip).
fn lift_ranges(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "sequence.liftRanges";
    let ranges = ranges_p(s, p, CMD)?;
    let clips = target_clips_p(s, p, CMD)?;
    if ranges.is_empty() {
        return Ok(json!({ "lifted": 0, "ranges": 0 }));
    }
    let count = ranges.len();
    let lifted = s.edit_sequence("Lift Ranges", |q, ctx, _| {
        let tracks: Vec<TrackId> = match &clips {
            Some(ids) => ids.iter().filter_map(|c| q.find_item(*c).map(|(tid, _)| tid)).collect(),
            None => q.all_tracks().filter(|t| !t.locked).map(|t| t.id).collect(),
        };
        let content = |q: &filmcraft_project::Sequence| -> Tick {
            let mut total = Tick::ZERO;
            for t in q.all_tracks() {
                for it in &t.items {
                    total += it.duration;
                }
            }
            total
        };
        let before = content(q);
        let mut sorted = ranges.clone();
        sorted.sort_by_key(|r| std::cmp::Reverse(r.start));
        for r in sorted {
            filmcraft_edit::lift(q, &tracks, r, ctx);
        }
        Ok((before - content(q)).max(Tick::ZERO))
    })?;
    Ok(json!({ "lifted": lifted.0, "ranges": count }))
}

/// `timeline.addMarkers`: add markers at `times` in one undo step.
fn add_markers(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "timeline.addMarkers";
    let name = str_p(p, "name").unwrap_or("Marker").to_string();
    let (color, custom_color) = marker_color_p(p, CMD)?.unwrap_or((Label::Green, None));
    let rate = s.sequence_rate();
    let df = s.active_sequence().map(|q| q.settings.drop_frame).unwrap_or(false);
    let raw = p
        .get("times")
        .and_then(Value::as_array)
        .ok_or_else(|| bad(CMD, "need `times` (a list of ticks)"))?;
    let mut times: Vec<Tick> = Vec::with_capacity(raw.len());
    for v in raw {
        let t = if let Some(t) = v.as_i64() {
            Tick(t)
        } else if v.is_object() {
            crate::commands::time_p_at(v, "", rate, df, Tick::ZERO)
                .ok_or_else(|| bad(CMD, "each time must be ticks or a time object"))?
        } else {
            return Err(bad(CMD, "each time must be ticks or a time object"));
        };
        if t < Tick::ZERO {
            return Err(bad(CMD, "time must not be negative"));
        }
        times.push(t);
    }
    let duration = match p.get("duration") {
        None | Some(Value::Null) => Tick::ZERO,
        Some(v) => {
            let d = v.as_i64().ok_or_else(|| bad(CMD, "`duration` must be ticks"))?;
            if d < 0 {
                return Err(bad(CMD, "`duration` must not be negative"));
            }
            Tick(d)
        }
    };
    if times.is_empty() {
        return Ok(json!({ "added": 0 }));
    }
    let count = times.len();
    s.edit_sequence("Add Markers", |q, ctx, _| {
        for t in times {
            let id = MarkerId(ctx.alloc());
            q.markers.push(Marker {
                url: String::new(),
                author: String::new(),
                custom_color,
                id,
                start: t,
                duration,
                name: name.clone(),
                comment: String::new(),
                kind: MarkerKind::Comment,
                color,
            });
        }
        q.markers.sort_by_key(|m| m.start);
        Ok(())
    })?;
    Ok(json!({ "added": count }))
}

fn opt_bool(p: &Value, k: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_bool().map(Some).ok_or_else(|| bad(cmd, format!("`{k}` must be a boolean"))),
    }
}

fn opt_f64(p: &Value, k: &str, cmd: &str) -> Result<Option<f64>> {
    match p.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().map(Some).ok_or_else(|| bad(cmd, format!("`{k}` must be a number"))),
    }
}

fn opt_str(p: &Value, k: &str, cmd: &str) -> Result<Option<String>> {
    match p.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_str().map(|s| Some(s.to_string())).ok_or_else(|| bad(cmd, format!("`{k}` must be text"))),
    }
}

/// `timeline.batchClipProps`: update enabled / speed / name / gain on the listed clips.
fn batch_clip_props(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "timeline.batchClipProps";
    let clips = target_clips_p(s, p, CMD)?.ok_or_else(|| bad(CMD, "need `clips`"))?;
    let enabled = opt_bool(p, "enabled", CMD)?;
    let speed = opt_f64(p, "speed", CMD)?;
    let name = opt_str(p, "name", CMD)?;
    let gain_db = opt_f64(p, "gainDb", CMD)?;
    if enabled.is_none() && speed.is_none() && name.is_none() && gain_db.is_none() {
        return Err(bad(CMD, "no properties to update (give `enabled`, `speed`, `name` or `gainDb`)"));
    }
    let speed = match speed {
        Some(v) if !v.is_finite() => return Err(bad(CMD, "`speed` must be a finite number")),
        Some(v) => Some(v.clamp(0.01, 100.0)),
        None => None,
    };
    if gain_db.is_some_and(|g| !g.is_finite()) {
        return Err(bad(CMD, "`gainDb` must be a finite number"));
    }
    let updated = s.edit_sequence("Batch Clip Properties", |q, _, _| {
        let mut count = 0usize;
        for tr in q.all_tracks_mut() {
            if tr.locked {
                continue;
            }
            for it in &mut tr.items {
                if !clips.contains(&it.id) {
                    continue;
                }
                if let Some(e) = enabled {
                    it.enabled = e;
                }
                if let Some(sp) = speed {
                    it.speed = sp;
                }
                if let Some(n) = &name {
                    it.name = n.clone();
                }
                if let Some(g) = gain_db {
                    it.gain_db = g;
                }
                count += 1;
            }
        }
        Ok(count)
    })?;
    Ok(json!({ "updated": updated }))
}

pub(crate) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "sequence.splitAtRanges",
            label: "Split At Ranges",
            menu: &[],
            shortcut: None,
            params: r#"{"ranges":[{"start":ticks,"duration":ticks}],"clips":[id]?}"#,
            enabled: has_seq,
            run: split_at_ranges,
            journal: true,
            named: NamedKeys::CLIPS,
        },
        CommandSpec {
            id: "sequence.extractRanges",
            label: "Extract Ranges",
            menu: &[],
            shortcut: None,
            params: r#"{"ranges":[{"start":ticks,"duration":ticks}],"clips":[id]?}"#,
            enabled: has_seq,
            run: extract_ranges,
            journal: true,
            named: NamedKeys::CLIPS,
        },
        CommandSpec {
            id: "sequence.liftRanges",
            label: "Lift Ranges",
            menu: &[],
            shortcut: None,
            params: r#"{"ranges":[{"start":ticks,"duration":ticks}],"clips":[id]?}"#,
            enabled: has_seq,
            run: lift_ranges,
            journal: true,
            named: NamedKeys::CLIPS,
        },
        CommandSpec {
            id: "timeline.addMarkers",
            label: "Add Markers",
            menu: &[],
            shortcut: None,
            params: r#"{"name":str,"times":[ticks],"color":str?,"duration":ticks?}"#,
            enabled: has_seq,
            run: add_markers,
            journal: true,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "timeline.batchClipProps",
            label: "Batch Clip Properties",
            menu: &[],
            shortcut: None,
            params: r#"{"clips":[id],"enabled":bool?,"speed":f64?,"name":str?,"gainDb":f64?}"#,
            enabled: has_seq,
            run: batch_clip_props,
            journal: true,
            named: NamedKeys::CLIPS,
        },
    ]
}

#[cfg(test)]
mod tests {
    use filmcraft_time::Tick;
    use serde_json::json;

    use crate::Session;

    fn demo() -> Session {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).expect("open demo");
        s
    }

    fn secs(t: f64) -> i64 {
        Tick::from_seconds_f64(t).0
    }

    fn v1_count(s: &Session) -> usize {
        s.active_sequence().map(|q| q.video_tracks[0].items.len()).unwrap_or(0)
    }

    #[test]
    fn split_at_ranges_cuts_and_undoes_in_one_step() {
        let mut s = demo();
        let before = v1_count(&s);
        let clip0 = s.active_sequence().expect("seq").video_tracks[0].items[0].id.0;
        let out = s
            .execute(
                "sequence.splitAtRanges",
                json!({"ranges": [{"start": secs(1.0), "duration": secs(2.0)}]}),
            )
            .expect("split");
        assert!(out["cuts"].as_u64().unwrap_or(0) >= 2, "{out}");
        assert_eq!(v1_count(&s), before + 2);
        assert!(s.active_sequence().expect("seq").find_item(filmcraft_project::ClipId(clip0)).is_some());
        s.execute("edit.undo", json!({})).expect("undo");
        assert_eq!(v1_count(&s), before);
    }

    #[test]
    fn split_at_ranges_restricts_to_listed_clips() {
        let mut s = demo();
        let overlay = {
            let q = s.active_sequence().expect("seq");
            q.video_tracks
                .get(1)
                .and_then(|t| t.items.first())
                .map(|i| (i.id.0, i.start.0, i.end().0))
                .expect("overlay clip on V2")
        };
        let (id, start, end) = overlay;
        let v1_before = v1_count(&s);
        let mid = (start + end) / 2;
        let out = s
            .execute(
                "sequence.splitAtRanges",
                json!({"ranges": [{"start": mid - secs(0.2), "duration": secs(0.4)}], "clips": [id]}),
            )
            .expect("split overlay");
        assert_eq!(out["cuts"], 2);
        assert_eq!(v1_count(&s), v1_before, "V1 must not be touched");
        let v2_count = s.active_sequence().expect("seq").video_tracks[1].items.len();
        assert_eq!(v2_count, 3);
        s.execute("edit.undo", json!({})).expect("undo");
        assert_eq!(s.active_sequence().expect("seq").video_tracks[1].items.len(), 1);
    }

    #[test]
    fn extract_ranges_ripples_and_undoes() {
        let mut s = demo();
        let before = s.active_sequence().expect("seq").duration();
        let items_before = v1_count(&s);
        let out = s
            .execute(
                "sequence.extractRanges",
                json!({"ranges": [{"start": secs(2.0), "duration": secs(2.0)}]}),
            )
            .expect("extract");
        assert_eq!(out["removed"], secs(2.0));
        assert_eq!(out["ranges"], 1);
        let after = s.active_sequence().expect("seq").duration();
        assert_eq!(before - after, Tick::from_seconds_f64(2.0));
        s.execute("edit.undo", json!({})).expect("undo");
        assert_eq!(s.active_sequence().expect("seq").duration(), before);
        assert_eq!(v1_count(&s), items_before);
    }

    #[test]
    fn extract_ranges_clipped_to_clip_span() {
        let mut s = demo();
        let clip0 = s.active_sequence().expect("seq").video_tracks[0].items[0].id.0;
        let end = s.active_sequence().expect("seq").video_tracks[0].items[0].end();
        // range straddles the end of clip 0 by 0.1s
        let start = end - Tick::from_seconds_f64(0.1);
        let out = s
            .execute(
                "sequence.extractRanges",
                json!({"ranges": [{"start": start.0, "duration": secs(1.0)}], "clips": [clip0]}),
            )
            .expect("extract");
        assert_eq!(out["removed"], secs(0.1));
        s.execute("edit.undo", json!({})).expect("undo");
    }

    #[test]
    fn lift_ranges_leaves_gap_and_undoes() {
        let mut s = demo();
        let dur_before = s.active_sequence().expect("seq").duration();
        let items_before = v1_count(&s);
        let out = s
            .execute(
                "sequence.liftRanges",
                json!({"ranges": [{"start": secs(2.0), "duration": secs(2.0)}]}),
            )
            .expect("lift");
        // the range spans V1 clip, its linked A1 clip and the A2 music bed: 3 x 2s lifted
        assert_eq!(out["lifted"], secs(6.0));
        assert_eq!(s.active_sequence().expect("seq").duration(), dur_before);
        // V1 now has a gap: the clip count grew by one (the clip was split in two around the gap)
        assert_eq!(v1_count(&s), items_before + 1);
        s.execute("edit.undo", json!({})).expect("undo");
        assert_eq!(v1_count(&s), items_before);
        assert_eq!(s.active_sequence().expect("seq").duration(), dur_before);
    }

    #[test]
    fn add_markers_batches_times_and_undoes() {
        let mut s = demo();
        let before = s.active_sequence().expect("seq").markers.len();
        let out = s
            .execute(
                "timeline.addMarkers",
                json!({"name": "Cue", "times": [secs(1.0), secs(3.0)], "color": "Red", "duration": secs(0.5)}),
            )
            .expect("markers");
        assert_eq!(out["added"], 2);
        let seq = s.active_sequence().expect("seq");
        assert_eq!(seq.markers.len(), before + 2);
        let m = seq.markers.iter().find(|m| m.start == Tick::from_seconds_f64(1.0)).expect("marker at 1s");
        assert_eq!(m.name, "Cue");
        assert_eq!(m.duration, Tick::from_seconds_f64(0.5));
        s.execute("edit.undo", json!({})).expect("undo");
        assert_eq!(s.active_sequence().expect("seq").markers.len(), before);
    }

    #[test]
    fn batch_clip_props_updates_and_clamps_and_undoes() {
        let mut s = demo();
        let clip = s.active_sequence().expect("seq").video_tracks[0].items[0].id;
        let out = s
            .execute(
                "timeline.batchClipProps",
                json!({"clips": [clip.0], "enabled": false, "speed": 1000.0, "name": "Renamed", "gainDb": -6.0}),
            )
            .expect("batch props");
        assert_eq!(out["updated"], 1);
        let (_, it) = s.active_sequence().expect("seq").find_item(clip).expect("clip");
        assert!(!it.enabled);
        assert_eq!(it.speed, 100.0);
        assert_eq!(it.name, "Renamed");
        assert_eq!(it.gain_db, -6.0);
        // speed below the floor is clamped up
        let out = s
            .execute("timeline.batchClipProps", json!({"clips": [clip.0], "speed": 0.0}))
            .expect("batch props 2");
        assert_eq!(out["updated"], 1);
        let (_, it) = s.active_sequence().expect("seq").find_item(clip).expect("clip");
        assert_eq!(it.speed, 0.01);
        s.execute("edit.undo", json!({})).expect("undo 2");
        s.execute("edit.undo", json!({})).expect("undo 1");
        let (_, it) = s.active_sequence().expect("seq").find_item(clip).expect("clip");
        assert!(it.enabled);
        assert_eq!(it.speed, 1.0);
        assert_eq!(it.gain_db, 0.0);
    }

    #[test]
    fn batch_clip_props_refuses_empty_request() {
        let mut s = demo();
        let clip = s.active_sequence().expect("seq").video_tracks[0].items[0].id.0;
        assert!(s.execute("timeline.batchClipProps", json!({"clips": [clip]})).is_err());
    }
}
