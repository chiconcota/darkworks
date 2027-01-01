//! Reader nodes of the Workflow Graph: select timeline clips by scope, mix the sequence audio
//! to a mono buffer, or provide an FX preset id.

use darkworks_workflow_core::ActionScope;
use filmcraft_project::Sequence;

use crate::commands::bad;
use crate::{EngineError, Result, Session};

use super::super::value::{AudioBuffer, RuntimeValue};

/// Number of samples mixed per call when reading the sequence audio.
const AUDIO_CHUNK: usize = 4096;

fn track_clips(seq: &Sequence, track_index: usize) -> Vec<u64> {
    seq.video_tracks
        .get(track_index)
        .map(|t| t.items.iter().filter(|i| i.enabled).map(|i| i.id.0).collect())
        .unwrap_or_default()
}

/// Clip IDs that an `ActionScope` selects from the active sequence.
pub(crate) fn scope_clip_ids(s: &Session, scope: ActionScope) -> Vec<u64> {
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

/// `TimelineSource { scope }` — clip ids picked by the scope; empty is an error.
pub(crate) fn timeline_source(s: &Session, scope: ActionScope) -> Result<RuntimeValue> {
    let ids = scope_clip_ids(s, scope);
    if ids.is_empty() {
        return Err(bad("workflow", format!("scope {scope:?} selects no clip")));
    }
    Ok(RuntimeValue::Clips(ids))
}

/// `ReadAudio` — mix the whole active sequence to a mono buffer, in chunks.
pub(crate) fn read_audio(s: &Session) -> Result<RuntimeValue> {
    let seq_id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
    let seq = s.project.sequence(seq_id).ok_or(EngineError::NoSequence)?;
    let sample_rate = seq.settings.sample_rate.max(1);
    let total_samples = seq.duration().to_units_floor(i64::from(sample_rate)).max(0);
    let provider = s.media.provider(s.project.clone(), s.services.clone());
    let capacity = usize::try_from(total_samples).unwrap_or(0).min(1 << 26);
    let mut samples: Vec<f32> = Vec::with_capacity(capacity);
    let mut pos: i64 = 0;
    while pos < total_samples {
        let n = ((total_samples - pos) as usize).min(AUDIO_CHUNK);
        let buf = filmcraft_render::audio::mix_sequence(&s.project, seq, pos, n, &provider);
        let frames = buf.frames();
        if let Some(ch0) = buf.channels.first() {
            let ch1 = buf.channels.get(1);
            for i in 0..frames {
                let v = match ch1 {
                    Some(c1) => 0.5 * (ch0[i] + c1.get(i).copied().unwrap_or(0.0)),
                    None => ch0[i],
                };
                samples.push(v);
            }
        }
        pos += i64::try_from(n).unwrap_or(0).max(1);
    }
    Ok(RuntimeValue::Audio(AudioBuffer { sample_rate, samples }))
}

/// `FxPreset { preset_id }` — a reference to an FX preset (resolved by the writer).
pub(crate) fn fx_preset(preset_id: &str) -> RuntimeValue {
    RuntimeValue::Preset(preset_id.to_string())
}
