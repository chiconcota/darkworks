//! Runtime values that flow along the wires of a Workflow / Automation Graph.

use darkworks_workflow_core::WorkflowSocketType;
use filmcraft_time::TimeRange;
use serde_json::{Value, json};

/// Mono PCM buffer captured from the sequence audio mix.
#[derive(Clone, Debug, PartialEq)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

impl AudioBuffer {
    /// Duration of the buffer in seconds (0 when empty).
    #[must_use]
    pub fn seconds(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.samples.len() as f64 / f64::from(self.sample_rate)
        }
    }
}

/// A value produced by a node output pin.
#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeValue {
    Clips(Vec<u64>),
    Ranges(Vec<TimeRange>),
    Audio(AudioBuffer),
    Preset(String),
    /// Reserved for trigger wires; no node produces it yet.
    #[allow(dead_code)]
    Trigger,
}

impl RuntimeValue {
    /// Socket type this value travels on (must match the pin type).
    #[must_use]
    pub fn socket_type(&self) -> WorkflowSocketType {
        match self {
            Self::Clips(_) => WorkflowSocketType::ClipRef,
            Self::Ranges(_) => WorkflowSocketType::TimeRanges,
            Self::Audio(_) => WorkflowSocketType::AudioBuffer,
            Self::Preset(_) => WorkflowSocketType::FxPreset,
            Self::Trigger => WorkflowSocketType::Trigger,
        }
    }

    /// Compact JSON summary reported in the workflow run steps.
    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            Self::Clips(ids) => json!({ "clips": ids, "count": ids.len() }),
            Self::Ranges(ranges) => {
                let list: Vec<Value> = ranges
                    .iter()
                    .map(|r| json!({ "start": r.start.0, "duration": r.duration.0 }))
                    .collect();
                json!({ "ranges": list, "count": ranges.len() })
            }
            Self::Audio(audio) => json!({
                "sampleRate": audio.sample_rate,
                "samples": audio.samples.len(),
                "seconds": audio.seconds(),
            }),
            Self::Preset(id) => json!({ "preset": id }),
            Self::Trigger => Value::Null,
        }
    }
}
