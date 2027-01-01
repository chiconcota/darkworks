//! Định dạng file `.workflow.json` (`WorkflowPreset`) và danh sách workflow builtin nhúng sẵn.

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::doc::WorkflowDoc;
use crate::evaluator::{WorkflowError, WorkflowPlan, validate_workflow};

/// Chuỗi `format` bắt buộc của file `.workflow.json`.
pub const WORKFLOW_FILE_FORMAT: &str = "darkworks.workflow";
/// Phần mở rộng tên file workflow.
pub const WORKFLOW_FILE_EXTENSION: &str = ".workflow.json";
/// Phiên bản schema hiện tại của file `.workflow.json`.
pub const WORKFLOW_SCHEMA_VERSION: u32 = 1;

fn default_format() -> String {
    WORKFLOW_FILE_FORMAT.to_string()
}

fn default_version() -> u32 {
    WORKFLOW_SCHEMA_VERSION
}

/// Định dạng đầy đủ của một file `.workflow.json` (metadata + `WorkflowDoc`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowPreset {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub doc: WorkflowDoc,
}

/// Lỗi đọc/ghi hoặc phân tích file `.workflow.json`.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PresetError {
    #[error("io: {0}")]
    Io(String),
    #[error("json: {0}")]
    Json(String),
    #[error("not a workflow file: {0}")]
    Format(String),
    #[error("{0}")]
    Invalid(#[from] WorkflowError),
}

impl WorkflowPreset {
    /// Tạo preset mới với `format`/`version` mặc định.
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>, doc: WorkflowDoc) -> Self {
        Self {
            format: default_format(),
            version: default_version(),
            id: id.into(),
            name: name.into(),
            description: String::new(),
            doc,
        }
    }

    /// Phân tích JSON, kiểm tra `format` và `version`.
    pub fn from_json(text: &str) -> Result<Self, PresetError> {
        let preset: Self =
            serde_json::from_str(text).map_err(|e| PresetError::Json(e.to_string()))?;
        if preset.format != WORKFLOW_FILE_FORMAT {
            return Err(PresetError::Format(format!(
                "expected format `{WORKFLOW_FILE_FORMAT}`, found `{}`",
                preset.format
            )));
        }
        if preset.version != WORKFLOW_SCHEMA_VERSION {
            return Err(PresetError::Format(format!(
                "unsupported workflow schema version {} (expected {WORKFLOW_SCHEMA_VERSION})",
                preset.version
            )));
        }
        Ok(preset)
    }

    /// Đọc preset từ file trên đĩa.
    pub fn from_file(path: &Path) -> Result<Self, PresetError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| PresetError::Io(format!("{}: {e}", path.display())))?;
        Self::from_json(&text)
    }

    /// Xuất preset sang chuỗi JSON đẹp.
    #[must_use]
    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Kiểm tra tính hợp lệ của đồ thị bên trong preset.
    pub fn validate(&self) -> Result<WorkflowPlan, WorkflowError> {
        validate_workflow(&self.doc)
    }
}

/// Đảm bảo đường dẫn kết thúc bằng `.workflow.json`.
#[must_use]
pub fn ensure_workflow_extension(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(WORKFLOW_FILE_EXTENSION) {
        name.to_string()
    } else if lower.ends_with(".json") {
        let stem = &name[..name.len() - 5];
        format!("{stem}{WORKFLOW_FILE_EXTENSION}")
    } else {
        let trimmed = name.strip_suffix('.').unwrap_or(name);
        format!("{trimmed}{WORKFLOW_FILE_EXTENSION}")
    }
}

/// Tạo tên file an toàn kết thúc bằng `.workflow.json` từ tên workflow người dùng nhập.
///
/// Slug chỉ gồm chữ thường `[a-z0-9]`, `_` và `-` (các ký tự khác gom thành một `-`).
#[must_use]
pub fn sanitize_workflow_filename(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if ch == '_' {
            if !slug.ends_with('_') {
                slug.push('_');
            }
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    while slug.ends_with('-') || slug.ends_with('_') {
        slug.pop();
    }
    if slug.is_empty() {
        slug = "custom_workflow".to_string();
    }
    format!("{slug}{WORKFLOW_FILE_EXTENSION}")
}

include!(concat!(env!("OUT_DIR"), "/embedded_workflows.rs"));

/// Tên file không kèm đuôi `.workflow.json` của một đường dẫn tương đối.
fn workflow_stem(rel_path: &str) -> &str {
    let file = rel_path.rsplit('/').next().unwrap_or(rel_path);
    file.strip_suffix(WORKFLOW_FILE_EXTENSION).unwrap_or(file)
}

/// Tất cả workflow builtin nhúng trong binary; file lỗi bị bỏ qua (không panic).
#[must_use]
pub fn builtin_workflows() -> Vec<WorkflowPreset> {
    EMBEDDED_WORKFLOWS
        .iter()
        .filter_map(|(_, text)| WorkflowPreset::from_json(text).ok())
        .collect()
}

/// Tìm workflow builtin theo `id` (khớp chính xác), rồi `name` (không phân biệt hoa thường),
/// rồi tên file (stem, không phân biệt hoa thường).
#[must_use]
pub fn builtin_workflow(id_or_name: &str) -> Option<WorkflowPreset> {
    let query = id_or_name.trim();
    if query.is_empty() {
        return None;
    }
    let parsed: Vec<(&str, WorkflowPreset)> = EMBEDDED_WORKFLOWS
        .iter()
        .filter_map(|(rel, text)| {
            WorkflowPreset::from_json(text)
                .ok()
                .map(|preset| (*rel, preset))
        })
        .collect();
    if let Some((_, preset)) = parsed.iter().find(|(_, preset)| preset.id == query) {
        return Some(preset.clone());
    }
    if let Some((_, preset)) = parsed
        .iter()
        .find(|(_, preset)| preset.name.eq_ignore_ascii_case(query))
    {
        return Some(preset.clone());
    }
    parsed
        .into_iter()
        .find(|(rel, _)| workflow_stem(rel).eq_ignore_ascii_case(query))
        .map(|(_, preset)| preset)
}
