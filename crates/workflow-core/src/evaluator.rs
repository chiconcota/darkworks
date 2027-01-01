//! Kiểm tra tính hợp lệ của Workflow Graph và lập thứ tự topo (Kahn, ổn định theo node id).

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use crate::doc::{WorkflowDoc, WorkflowNodeEntry};
use crate::sockets::WorkflowSocketType;

/// Kế hoạch thực thi: danh sách node id theo thứ tự topo.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkflowPlan {
    pub order: Vec<usize>,
}

/// Lỗi phát sinh khi nối dây hoặc kiểm tra tính hợp lệ của Workflow Graph.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum WorkflowError {
    #[error("workflow has no nodes")]
    Empty,
    #[error("duplicate node id {0}")]
    DuplicateNodeId(usize),
    #[error("wire references unknown node {0}")]
    UnknownNode(usize),
    #[error("node {node} has no {dir} pin {pin}")]
    UnknownPin {
        node: usize,
        pin: usize,
        dir: &'static str,
    },
    #[error(
        "socket type mismatch on wire {out_node}.{out_pin} ({out_ty:?}) -> {in_node}.{in_pin} ({in_ty:?})"
    )]
    TypeMismatch {
        out_node: usize,
        out_pin: usize,
        in_node: usize,
        in_pin: usize,
        out_ty: WorkflowSocketType,
        in_ty: WorkflowSocketType,
    },
    #[error("input pin {node}.{pin} is connected more than once")]
    DuplicateInput { node: usize, pin: usize },
    #[error("node {node} input `{name}` is not connected")]
    MissingInput {
        node: usize,
        pin: usize,
        name: &'static str,
    },
    #[error("workflow has a cycle")]
    Cycle,
    #[error("workflow has no writer node (cut/apply/add on the timeline)")]
    NoWriter,
    #[error("cannot connect a node to itself")]
    SelfLoop,
}

/// Kiểm tra đồ thị hợp lệ và trả về thứ tự topo của toàn bộ node.
///
/// Quy tắc: node id duy nhất; wire trỏ node/pin tồn tại; kiểu output == kiểu input;
/// mỗi input pin tối đa 1 dây; mọi input pin không optional phải được nối; không có cycle
/// (Kahn, thứ tự ổn định theo id khi cùng bậc); phải có ít nhất 1 node writer.
pub fn validate_workflow(doc: &WorkflowDoc) -> Result<WorkflowPlan, WorkflowError> {
    if doc.nodes.is_empty() {
        return Err(WorkflowError::Empty);
    }

    let mut by_id: BTreeMap<usize, &WorkflowNodeEntry> = BTreeMap::new();
    for entry in &doc.nodes {
        if by_id.insert(entry.id, entry).is_some() {
            return Err(WorkflowError::DuplicateNodeId(entry.id));
        }
    }

    let mut connected_inputs: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut edges: Vec<(usize, usize)> = Vec::with_capacity(doc.wires.len());

    for wire in &doc.wires {
        let out_entry = by_id
            .get(&wire.out_node)
            .copied()
            .ok_or(WorkflowError::UnknownNode(wire.out_node))?;
        let in_entry = by_id
            .get(&wire.in_node)
            .copied()
            .ok_or(WorkflowError::UnknownNode(wire.in_node))?;

        let out_pin =
            out_entry
                .node
                .outputs()
                .get(wire.out_pin)
                .ok_or(WorkflowError::UnknownPin {
                    node: wire.out_node,
                    pin: wire.out_pin,
                    dir: "output",
                })?;
        let in_pin = in_entry
            .node
            .inputs()
            .get(wire.in_pin)
            .ok_or(WorkflowError::UnknownPin {
                node: wire.in_node,
                pin: wire.in_pin,
                dir: "input",
            })?;

        if out_pin.ty != in_pin.ty {
            return Err(WorkflowError::TypeMismatch {
                out_node: wire.out_node,
                out_pin: wire.out_pin,
                in_node: wire.in_node,
                in_pin: wire.in_pin,
                out_ty: out_pin.ty,
                in_ty: in_pin.ty,
            });
        }
        if !connected_inputs.insert((wire.in_node, wire.in_pin)) {
            return Err(WorkflowError::DuplicateInput {
                node: wire.in_node,
                pin: wire.in_pin,
            });
        }
        edges.push((wire.out_node, wire.in_node));
    }

    for entry in by_id.values() {
        for (pin_idx, pin) in entry.node.inputs().iter().enumerate() {
            if !pin.optional && !connected_inputs.contains(&(entry.id, pin_idx)) {
                return Err(WorkflowError::MissingInput {
                    node: entry.id,
                    pin: pin_idx,
                    name: pin.name,
                });
            }
        }
    }

    let node_ids: Vec<usize> = by_id.keys().copied().collect();
    let order = kahn_order(node_ids, &edges).ok_or(WorkflowError::Cycle)?;

    if !by_id.values().any(|entry| entry.node.is_writer()) {
        return Err(WorkflowError::NoWriter);
    }

    Ok(WorkflowPlan { order })
}

/// Sắp xếp topo bằng Kahn; khi cùng bậc ưu tiên node id nhỏ hơn. `None` nếu có cycle.
pub(crate) fn kahn_order(node_ids: Vec<usize>, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut indegree: BTreeMap<usize, usize> = node_ids.iter().map(|&id| (id, 0)).collect();
    let mut outgoing: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &(from, to) in edges {
        if let Some(d) = indegree.get_mut(&to) {
            *d += 1;
        }
        outgoing.entry(from).or_default().push(to);
    }

    let mut ready: BTreeSet<usize> = indegree
        .iter()
        .filter(|entry| *entry.1 == 0)
        .map(|(&id, _)| id)
        .collect();
    let mut order: Vec<usize> = Vec::with_capacity(node_ids.len());

    while let Some(&id) = ready.iter().next() {
        ready.remove(&id);
        order.push(id);
        if let Some(nexts) = outgoing.get(&id) {
            for &next in nexts {
                if let Some(d) = indegree.get_mut(&next) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        ready.insert(next);
                    }
                }
            }
        }
    }

    if order.len() == node_ids.len() {
        Some(order)
    } else {
        None
    }
}
