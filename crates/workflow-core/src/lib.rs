//! # Darkworks Workflow Core (`darkworks-workflow-core`)
//!
//! Lõi dữ liệu thuần (không phụ thuộc UI/`egui`) cho **Workflow / Automation Graph** của Darkworks:
//! đồ thị DAG tác động lên Timeline (cắt / thêm / sửa / xóa clip), tách biệt hoàn toàn khỏi
//! Effect Node Graph (`darkworks-node-graph-core`). Chỉ dùng chung kiểu `ActionScope`.
//!
//! - `sockets`: kiểu Socket (`WorkflowSocketType`) và mô tả Pin (`WorkflowPin`).
//! - `node`: các loại node nghiệp vụ (`WorkflowNode`) cùng bảng pin tĩnh.
//! - `doc`: tài liệu đồ thị (`WorkflowDoc`) và thao tác thêm/xóa/nối dây.
//! - `evaluator`: kiểm tra tính hợp lệ (`validate_workflow`) và thứ tự topo (`WorkflowPlan`).
//! - `preset`: định dạng file `.workflow.json` và danh sách workflow builtin nhúng sẵn.

#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod doc;
pub mod evaluator;
pub mod node;
pub mod preset;
pub mod sockets;

#[cfg(test)]
#[path = "preset_tests.rs"]
mod preset_tests;

pub use darkworks_node_graph_core::ActionScope;
pub use doc::{WorkflowDoc, WorkflowNodeEntry, WorkflowWire};
pub use evaluator::{WorkflowError, WorkflowPlan, validate_workflow};
pub use node::{RangeEditMode, WorkflowCategory, WorkflowNode};
pub use preset::{
    PresetError, WORKFLOW_FILE_EXTENSION, WORKFLOW_FILE_FORMAT, WORKFLOW_SCHEMA_VERSION,
    WorkflowPreset, builtin_workflow, builtin_workflows, ensure_workflow_extension,
    sanitize_workflow_filename,
};
pub use sockets::{WorkflowPin, WorkflowSocketType};
