//! Các loại node nghiệp vụ của Workflow Graph cùng bảng pin tĩnh và palette mặc định.

use serde::{Deserialize, Serialize};

use darkworks_node_graph_core::ActionScope;

use crate::sockets::{WorkflowPin, WorkflowSocketType};

/// Chế độ xử lý các khoảng thời gian (range) trên Timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RangeEditMode {
    /// Xóa và ép các clip phía sau trượt lấp khoảng trống.
    RippleDelete,
    /// Xóa nội dung trong range nhưng để lại khoảng trống (gap).
    Lift,
}

impl RangeEditMode {
    /// Nhãn hiển thị cho dropdown chọn chế độ.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::RippleDelete => "Ripple Delete",
            Self::Lift => "Lift",
        }
    }
}

/// Nhóm phân loại của một node Workflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkflowCategory {
    /// Node đọc dữ liệu nguồn (timeline, audio, preset).
    Reader,
    /// Node xử lý / biến đổi dữ liệu trung gian.
    Processor,
    /// Node ghi kết quả lên Timeline / project.
    Writer,
}

impl WorkflowCategory {
    /// Nhãn hiển thị của nhóm.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Reader => "Reader",
            Self::Processor => "Processor",
            Self::Writer => "Writer",
        }
    }
}

/// Một node trong Workflow / Automation Graph.
///
/// Serialize dạng enum externally-tagged (biến thể đơn vị như `ReadAudio` thành `"ReadAudio"`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorkflowNode {
    TimelineSource {
        scope: ActionScope,
    },
    ReadAudio,
    FxPreset {
        preset_id: String,
    },
    SilenceDetector {
        threshold_db: f32,
        min_silence_sec: f32,
        padding_sec: f32,
    },
    CutRanges {
        mode: RangeEditMode,
    },
    SplitAtRanges,
    CloseGaps,
    ApplyFxPreset {
        chain: bool,
    },
    ClearClipFx,
    AddOverlayFxClip {
        name: String,
        duration_sec: f32,
    },
    AddTextClip {
        text: String,
        start_sec: f64,
        duration_sec: f64,
    },
    AddMarkers {
        name: String,
    },
    BatchClipProps {
        enabled: Option<bool>,
        speed: Option<f64>,
        name: Option<String>,
        gain_db: Option<f64>,
    },
}

const PIN_CLIPS: WorkflowPin = WorkflowPin {
    name: "Clips",
    ty: WorkflowSocketType::ClipRef,
    optional: false,
};

const PIN_CLIPS_OPT: WorkflowPin = WorkflowPin {
    name: "Clips",
    ty: WorkflowSocketType::ClipRef,
    optional: true,
};

const PIN_AUDIO: WorkflowPin = WorkflowPin {
    name: "Audio",
    ty: WorkflowSocketType::AudioBuffer,
    optional: false,
};

const PIN_RANGES: WorkflowPin = WorkflowPin {
    name: "Ranges",
    ty: WorkflowSocketType::TimeRanges,
    optional: false,
};

const PIN_RANGES_OPT: WorkflowPin = WorkflowPin {
    name: "Ranges",
    ty: WorkflowSocketType::TimeRanges,
    optional: true,
};

const PIN_PRESET: WorkflowPin = WorkflowPin {
    name: "Preset",
    ty: WorkflowSocketType::FxPreset,
    optional: false,
};

const PINS_NONE: &[WorkflowPin] = &[];
const PINS_CLIPS_OUT: &[WorkflowPin] = &[WorkflowPin {
    name: "Clips",
    ty: WorkflowSocketType::ClipRef,
    optional: false,
}];
const PINS_AUDIO_OUT: &[WorkflowPin] = &[WorkflowPin {
    name: "Audio",
    ty: WorkflowSocketType::AudioBuffer,
    optional: false,
}];
const PINS_RANGES_OUT: &[WorkflowPin] = &[WorkflowPin {
    name: "Ranges",
    ty: WorkflowSocketType::TimeRanges,
    optional: false,
}];
const PINS_PRESET_OUT: &[WorkflowPin] = &[WorkflowPin {
    name: "Preset",
    ty: WorkflowSocketType::FxPreset,
    optional: false,
}];

const PINS_AUDIO_IN: &[WorkflowPin] = &[PIN_AUDIO];
const PINS_CLIPS_RANGES_IN: &[WorkflowPin] = &[PIN_CLIPS_OPT, PIN_RANGES];
const PINS_CLIPS_PRESET_IN: &[WorkflowPin] = &[PIN_CLIPS, PIN_PRESET];
const PINS_CLIPS_IN: &[WorkflowPin] = &[PIN_CLIPS];
const PINS_PRESET_IN: &[WorkflowPin] = &[PIN_PRESET];
const PINS_CLIPS_RANGES_OPT_IN: &[WorkflowPin] = &[PIN_CLIPS_OPT, PIN_RANGES_OPT];

impl WorkflowNode {
    /// Tên node hiển thị trên header và trong palette.
    #[must_use]
    pub fn title(&self) -> &'static str {
        match self {
            Self::TimelineSource { .. } => "Timeline Source",
            Self::ReadAudio => "Read Audio",
            Self::FxPreset { .. } => "FX Preset",
            Self::SilenceDetector { .. } => "Silence Detector",
            Self::CutRanges { .. } => "Cut Ranges",
            Self::SplitAtRanges => "Split At Ranges",
            Self::CloseGaps => "Close Gaps",
            Self::ApplyFxPreset { .. } => "Apply FX Preset",
            Self::ClearClipFx => "Clear Clip FX",
            Self::AddOverlayFxClip { .. } => "Add Overlay FX Clip",
            Self::AddTextClip { .. } => "Add Text Clip",
            Self::AddMarkers { .. } => "Add Markers",
            Self::BatchClipProps { .. } => "Batch Clip Props",
        }
    }

    /// Nhóm phân loại của node.
    #[must_use]
    pub fn category(&self) -> WorkflowCategory {
        match self {
            Self::TimelineSource { .. } | Self::ReadAudio | Self::FxPreset { .. } => {
                WorkflowCategory::Reader
            }
            Self::SilenceDetector { .. } => WorkflowCategory::Processor,
            Self::CutRanges { .. }
            | Self::SplitAtRanges
            | Self::CloseGaps
            | Self::ApplyFxPreset { .. }
            | Self::ClearClipFx
            | Self::AddOverlayFxClip { .. }
            | Self::AddTextClip { .. }
            | Self::AddMarkers { .. }
            | Self::BatchClipProps { .. } => WorkflowCategory::Writer,
        }
    }

    /// Danh sách input pin theo đúng thứ tự chỉ số.
    #[must_use]
    pub fn inputs(&self) -> &'static [WorkflowPin] {
        match self {
            Self::TimelineSource { .. } | Self::ReadAudio | Self::FxPreset { .. } => PINS_NONE,
            Self::SilenceDetector { .. } => PINS_AUDIO_IN,
            Self::CutRanges { .. } | Self::SplitAtRanges => PINS_CLIPS_RANGES_IN,
            Self::CloseGaps | Self::AddTextClip { .. } => PINS_NONE,
            Self::ApplyFxPreset { .. } => PINS_CLIPS_PRESET_IN,
            Self::ClearClipFx | Self::BatchClipProps { .. } => PINS_CLIPS_IN,
            Self::AddOverlayFxClip { .. } => PINS_PRESET_IN,
            Self::AddMarkers { .. } => PINS_CLIPS_RANGES_OPT_IN,
        }
    }

    /// Danh sách output pin theo đúng thứ tự chỉ số.
    #[must_use]
    pub fn outputs(&self) -> &'static [WorkflowPin] {
        match self {
            Self::TimelineSource { .. } => PINS_CLIPS_OUT,
            Self::ReadAudio => PINS_AUDIO_OUT,
            Self::FxPreset { .. } => PINS_PRESET_OUT,
            Self::SilenceDetector { .. } => PINS_RANGES_OUT,
            Self::CutRanges { .. }
            | Self::SplitAtRanges
            | Self::CloseGaps
            | Self::ApplyFxPreset { .. }
            | Self::ClearClipFx
            | Self::AddOverlayFxClip { .. }
            | Self::AddTextClip { .. }
            | Self::AddMarkers { .. }
            | Self::BatchClipProps { .. } => PINS_NONE,
        }
    }

    /// `true` nếu node ghi thay đổi lên Timeline/project.
    #[must_use]
    pub fn is_writer(&self) -> bool {
        self.category() == WorkflowCategory::Writer
    }

    /// Mô tả ngắn một dòng cho UI.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::TimelineSource { scope } => format!("Collect timeline clips ({scope:?})"),
            Self::ReadAudio => "Mix the sequence audio to a mono buffer".to_string(),
            Self::FxPreset { preset_id } if preset_id.is_empty() => "FX preset source".to_string(),
            Self::FxPreset { preset_id } => format!("FX preset `{preset_id}`"),
            Self::SilenceDetector {
                threshold_db,
                min_silence_sec,
                padding_sec,
            } => format!(
                "Detect silence below {threshold_db} dB for {min_silence_sec}s (+{padding_sec}s pad)"
            ),
            Self::CutRanges { mode } => match mode {
                RangeEditMode::RippleDelete => "Ripple delete the ranges".to_string(),
                RangeEditMode::Lift => "Lift the ranges (leave gaps)".to_string(),
            },
            Self::SplitAtRanges => "Split clips at range boundaries".to_string(),
            Self::CloseGaps => "Close all gaps on the sequence".to_string(),
            Self::ApplyFxPreset { chain } => {
                if *chain {
                    "Apply an FX preset chained onto clips".to_string()
                } else {
                    "Apply an FX preset replacing clip FX".to_string()
                }
            }
            Self::ClearClipFx => "Remove all FX from clips".to_string(),
            Self::AddOverlayFxClip { name, duration_sec } => {
                format!("Add overlay FX clip `{name}` ({duration_sec}s)")
            }
            Self::AddTextClip {
                text,
                start_sec,
                duration_sec,
            } => format!("Add text `{text}` at {start_sec}s for {duration_sec}s"),
            Self::AddMarkers { name } => format!("Add markers named `{name}`"),
            Self::BatchClipProps { .. } => "Batch edit clip properties".to_string(),
        }
    }

    /// Toàn bộ node với giá trị mặc định, dùng cho palette thêm node.
    #[must_use]
    pub fn palette() -> Vec<WorkflowNode> {
        vec![
            Self::TimelineSource {
                scope: ActionScope::MarkedInOut,
            },
            Self::ReadAudio,
            Self::FxPreset {
                preset_id: String::new(),
            },
            Self::SilenceDetector {
                threshold_db: -40.0,
                min_silence_sec: 0.5,
                padding_sec: 0.1,
            },
            Self::CutRanges {
                mode: RangeEditMode::RippleDelete,
            },
            Self::SplitAtRanges,
            Self::CloseGaps,
            Self::ApplyFxPreset { chain: true },
            Self::ClearClipFx,
            Self::AddOverlayFxClip {
                name: "Workflow FX".to_string(),
                duration_sec: 5.0,
            },
            Self::AddTextClip {
                text: "Text".to_string(),
                start_sec: 0.0,
                duration_sec: 5.0,
            },
            Self::AddMarkers {
                name: "Workflow".to_string(),
            },
            Self::BatchClipProps {
                enabled: Some(true),
                speed: None,
                name: None,
                gain_db: None,
            },
        ]
    }
}
