//! Kiểu Socket (màu pin) và mô tả một cổng Pin của node Workflow.

use serde::{Deserialize, Serialize};

/// Loại dữ liệu luân chuyển trên một dây nối của Workflow Graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkflowSocketType {
    ClipRef,
    TimeRanges,
    AudioBuffer,
    Transcript,
    FxPreset,
    Trigger,
}

impl WorkflowSocketType {
    /// Toàn bộ các loại Socket theo thứ tự hiển thị.
    pub const ALL: [WorkflowSocketType; 6] = [
        Self::ClipRef,
        Self::TimeRanges,
        Self::AudioBuffer,
        Self::Transcript,
        Self::FxPreset,
        Self::Trigger,
    ];

    /// Nhãn thân thiện hiển thị cạnh pin trên giao diện.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::ClipRef => "Clips",
            Self::TimeRanges => "Time Ranges",
            Self::AudioBuffer => "Audio",
            Self::Transcript => "Transcript",
            Self::FxPreset => "FX Preset",
            Self::Trigger => "Trigger",
        }
    }

    /// Màu RGB dùng để tô pin và dây nối tương ứng.
    #[must_use]
    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            Self::ClipRef => [255, 170, 60],
            Self::TimeRanges => [90, 200, 250],
            Self::AudioBuffer => [120, 230, 140],
            Self::Transcript => [200, 140, 255],
            Self::FxPreset => [250, 120, 190],
            Self::Trigger => [200, 200, 200],
        }
    }
}

/// Mô tả tĩnh một cổng Pin (tên, kiểu dữ liệu, có bắt buộc nối hay không).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkflowPin {
    /// Tên pin hiển thị (ví dụ `"Clips"`, `"Ranges"`).
    pub name: &'static str,
    /// Kiểu dữ liệu của pin.
    pub ty: WorkflowSocketType,
    /// `true` nếu pin có thể để trống (không bắt buộc phải nối).
    pub optional: bool,
}
