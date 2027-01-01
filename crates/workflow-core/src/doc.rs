//! Tài liệu đồ thị Workflow (`WorkflowDoc`) thuần dữ liệu, serialize trong `.workflow.json`.

use serde::{Deserialize, Serialize};

use crate::evaluator::WorkflowError;
use crate::node::WorkflowNode;

/// Một node đã đặt lên đồ thị Workflow cùng tọa độ và tên tùy chỉnh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowNodeEntry {
    pub id: usize,
    #[serde(default)]
    pub pos: [f32; 2],
    pub node: WorkflowNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}

/// Một dây nối có hướng giữa output pin của node nguồn và input pin của node đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowWire {
    pub out_node: usize,
    pub out_pin: usize,
    pub in_node: usize,
    pub in_pin: usize,
}

/// Toàn bộ đồ thị Workflow: danh sách node và dây nối.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkflowDoc {
    #[serde(default)]
    pub nodes: Vec<WorkflowNodeEntry>,
    #[serde(default)]
    pub wires: Vec<WorkflowWire>,
}

impl WorkflowDoc {
    /// Tạo tài liệu đồ thị rỗng.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Kiểm tra đồ thị không có node nào.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Tìm node theo `id`.
    #[must_use]
    pub fn node(&self, id: usize) -> Option<&WorkflowNodeEntry> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Tìm node theo `id` (mutable).
    #[must_use]
    pub fn node_mut(&mut self, id: usize) -> Option<&mut WorkflowNodeEntry> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    /// ID kế tiếp chưa dùng (nhỏ nhất lớn hơn mọi ID hiện có, hoặc `0` nếu rỗng).
    #[must_use]
    pub fn next_node_id(&self) -> usize {
        self.nodes
            .iter()
            .map(|n| n.id)
            .max()
            .map_or(0, |max_id| max_id.saturating_add(1))
    }

    /// Thêm một node mới vào cuối danh sách, trả về ID được cấp.
    pub fn add_node(&mut self, node: WorkflowNode, pos: [f32; 2]) -> usize {
        let id = self.next_node_id();
        self.nodes.push(WorkflowNodeEntry {
            id,
            pos,
            node,
            custom_title: None,
        });
        id
    }

    /// Xóa node theo `id` cùng toàn bộ dây nối liên quan. Trả về `true` nếu có xóa.
    pub fn remove_node(&mut self, id: usize) -> bool {
        let before = self.nodes.len();
        self.nodes.retain(|n| n.id != id);
        if self.nodes.len() == before {
            return false;
        }
        self.wires.retain(|w| w.out_node != id && w.in_node != id);
        true
    }

    /// Tìm nguồn `(out_node, out_pin)` nối vào input pin `(in_node, in_pin)`.
    #[must_use]
    pub fn source_for_pin(&self, in_node: usize, in_pin: usize) -> Option<(usize, usize)> {
        self.wires
            .iter()
            .find(|w| w.in_node == in_node && w.in_pin == in_pin)
            .map(|w| (w.out_node, w.out_pin))
    }

    /// Tất cả dây nối đi vào `in_node`, sắp xếp theo `in_pin`.
    #[must_use]
    pub fn incoming_wires(&self, in_node: usize) -> Vec<WorkflowWire> {
        let mut list: Vec<WorkflowWire> = self
            .wires
            .iter()
            .copied()
            .filter(|w| w.in_node == in_node)
            .collect();
        list.sort_by_key(|w| w.in_pin);
        list
    }

    /// Nối output pin `(out_node, out_pin)` vào input pin `(in_node, in_pin)`.
    ///
    /// - Kiểm tra node tồn tại, pin tồn tại, kiểu Socket khớp nhau.
    /// - Cấm self-loop (node tự nối vào chính mình).
    /// - Ghi đè dây cũ đang chiếm input pin này (mỗi input pin tối đa 1 dây).
    pub fn connect(
        &mut self,
        out_node: usize,
        out_pin: usize,
        in_node: usize,
        in_pin: usize,
    ) -> Result<(), WorkflowError> {
        let out_entry = self
            .node(out_node)
            .ok_or(WorkflowError::UnknownNode(out_node))?;
        let in_entry = self
            .node(in_node)
            .ok_or(WorkflowError::UnknownNode(in_node))?;
        if out_node == in_node {
            return Err(WorkflowError::SelfLoop);
        }

        let out_pin_ref =
            out_entry
                .node
                .outputs()
                .get(out_pin)
                .ok_or(WorkflowError::UnknownPin {
                    node: out_node,
                    pin: out_pin,
                    dir: "output",
                })?;
        let in_pin_ref = in_entry
            .node
            .inputs()
            .get(in_pin)
            .ok_or(WorkflowError::UnknownPin {
                node: in_node,
                pin: in_pin,
                dir: "input",
            })?;
        let (out_ty, in_ty) = (out_pin_ref.ty, in_pin_ref.ty);
        if out_ty != in_ty {
            return Err(WorkflowError::TypeMismatch {
                out_node,
                out_pin,
                in_node,
                in_pin,
                out_ty,
                in_ty,
            });
        }

        self.wires
            .retain(|w| !(w.in_node == in_node && w.in_pin == in_pin));
        self.wires.push(WorkflowWire {
            out_node,
            out_pin,
            in_node,
            in_pin,
        });
        Ok(())
    }

    /// Ngắt đúng dây nối `(out_node, out_pin) -> (in_node, in_pin)`. Trả về `true` nếu có xóa.
    pub fn disconnect(
        &mut self,
        out_node: usize,
        out_pin: usize,
        in_node: usize,
        in_pin: usize,
    ) -> bool {
        let before = self.wires.len();
        self.wires.retain(|w| {
            !(w.out_node == out_node
                && w.out_pin == out_pin
                && w.in_node == in_node
                && w.in_pin == in_pin)
        });
        self.wires.len() != before
    }
}
