//! Trạng thái lưu trữ của panel Workflow Graph và chuyển đổi `Snarl<WorkflowNode>` ↔ `WorkflowDoc`.
//!
//! State được giữ trong bộ nhớ tạm của `egui::Context` (giống `NodeGraphState` của Effect Graph),
//! nên panel có thể được kéo thả tự do mà không mất đồ thị.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use darkworks_workflow_core::{WorkflowDoc, WorkflowNode, WorkflowNodeEntry, WorkflowPreset, WorkflowWire};
use egui::Pos2;
use egui_snarl::{InPinId, NodeId, OutPinId, Snarl};
use serde_json::Value;

use crate::FilmcraftApp;

/// Số bước Undo/Redo cục bộ tối đa.
pub const MAX_UNDO: usize = 50;

/// Hành động zoom từ thanh công cụ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomAction {
    ZoomIn,
    ZoomOut,
    Reset100,
    FitAll,
}

/// Ảnh chụp đồ thị tại một thời điểm (dùng cho Undo/Redo cục bộ).
#[derive(Clone)]
pub struct WorkflowSnapshot {
    pub snarl: Snarl<WorkflowNode>,
    pub titles: HashMap<NodeId, Option<String>>,
}

/// Một dòng trong danh sách workflow (`workflow.list`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkflowListItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
    pub nodes: usize,
}

/// Trạng thái toàn bộ panel Workflow Graph.
pub struct WorkflowGraphState {
    pub snarl: Snarl<WorkflowNode>,
    pub titles: HashMap<NodeId, Option<String>>,
    /// `false` khi chưa nạp đồ thị nào (hiển thị màn hình hướng dẫn).
    pub loaded: bool,
    pub preset_id: String,
    pub preset_name: String,
    pub preset_description: String,
    pub status_message: String,
    pub zoom_action: Option<ZoomAction>,
    pub current_zoom: f32,
    pub current_to_global: egui::emath::TSTransform,
    pub undo_stack: Vec<WorkflowSnapshot>,
    pub redo_stack: Vec<WorkflowSnapshot>,
    pub last_run: Option<Value>,
    pub workflows: Vec<WorkflowListItem>,
    pub workflows_loaded: bool,
}

impl Default for WorkflowGraphState {
    fn default() -> Self {
        Self {
            snarl: Snarl::new(),
            titles: HashMap::new(),
            loaded: false,
            preset_id: String::new(),
            preset_name: String::new(),
            preset_description: String::new(),
            status_message: "Workflow Graph — chọn workflow mẫu hoặc tạo đồ thị trống".to_string(),
            zoom_action: None,
            current_zoom: 1.0,
            current_to_global: egui::emath::TSTransform::IDENTITY,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_run: None,
            workflows: Vec::new(),
            workflows_loaded: false,
        }
    }
}

impl WorkflowGraphState {
    /// Ảnh chụp hiện tại của đồ thị.
    pub fn snapshot(&self) -> WorkflowSnapshot {
        WorkflowSnapshot { snarl: self.snarl.clone(), titles: self.titles.clone() }
    }

    /// Khôi phục đồ thị từ ảnh chụp.
    pub fn restore(&mut self, snap: WorkflowSnapshot) {
        self.snarl = snap.snarl;
        self.titles = snap.titles;
    }

    /// Lưu ảnh chụp hiện tại vào Undo stack trước khi sửa đồ thị.
    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.snapshot());
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    /// Đẩy các ảnh chụp do viewer tạo (trước mỗi thao tác kéo dây / xóa / sửa control).
    pub fn push_viewer_undos(&mut self, snaps: impl IntoIterator<Item = WorkflowSnapshot>) {
        let mut any = false;
        for snap in snaps {
            any = true;
            self.undo_stack.push(snap);
        }
        if any {
            while self.undo_stack.len() > MAX_UNDO {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
    }

    /// Hoàn tác một bước; trả về `true` nếu có thay đổi.
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else { return false };
        let current = self.snapshot();
        self.redo_stack.push(current);
        self.restore(prev);
        true
    }

    /// Làm lại một bước; trả về `true` nếu có thay đổi.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else { return false };
        let current = self.snapshot();
        self.undo_stack.push(current);
        self.restore(next);
        true
    }

    /// Dựng `WorkflowDoc` từ đồ thị đang hiển thị (node id = `NodeId.0`).
    pub fn doc(&self) -> WorkflowDoc {
        doc_from_snarl(&self.snarl, &self.titles)
    }

    /// Dựng `WorkflowDoc` rồi chuyển sang JSON để gửi engine.
    pub fn doc_json(&self) -> Result<Value, serde_json::Error> {
        serde_json::to_value(self.doc())
    }

    /// Nạp một preset (builtin hoặc user) vào đồ thị và xóa lịch sử Undo.
    pub fn load_preset(&mut self, preset: &WorkflowPreset) {
        self.titles.clear();
        self.snarl = load_doc_into_snarl(&preset.doc, &mut self.titles);
        self.loaded = true;
        self.preset_id = preset.id.clone();
        self.preset_name = preset.name.clone();
        self.preset_description = preset.description.clone();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_run = None;
    }

    /// Xóa sạch đồ thị (vẫn giữ panel ở trạng thái chỉnh sửa).
    pub fn clear_doc(&mut self) {
        self.push_undo();
        self.snarl = Snarl::new();
        self.titles.clear();
        self.loaded = true;
        self.preset_id.clear();
        self.preset_name.clear();
        self.preset_description.clear();
        self.last_run = None;
        self.status_message = "Đã dọn sạch đồ thị Workflow".to_string();
    }

    /// Thêm node vào cuối bên phải đồ thị (dùng cho menu toolbar).
    pub fn insert_node(&mut self, node: WorkflowNode, pos: Pos2) -> NodeId {
        self.push_undo();
        self.loaded = true;
        self.snarl.insert_node(pos, node)
    }

    /// Vị trí chèn gợi ý cho node mới từ toolbar.
    pub fn next_insert_pos(&self) -> Pos2 {
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut count = 0usize;
        for (_, pos, _) in self.snarl.nodes_pos_ids() {
            max_x = max_x.max(pos.x);
            min_y = min_y.min(pos.y);
            count += 1;
        }
        if count == 0 {
            Pos2::new(80.0, 80.0)
        } else {
            Pos2::new(max_x + 260.0, min_y + 40.0 * ((count % 3) as f32))
        }
    }
}

/// Chuyển `Snarl<WorkflowNode>` → `WorkflowDoc` (id node = `NodeId.0`).
pub fn doc_from_snarl(snarl: &Snarl<WorkflowNode>, titles: &HashMap<NodeId, Option<String>>) -> WorkflowDoc {
    let mut nodes: Vec<WorkflowNodeEntry> = snarl
        .nodes_pos_ids()
        .map(|(id, pos, node)| WorkflowNodeEntry {
            id: id.0,
            pos: [pos.x, pos.y],
            node: node.clone(),
            custom_title: titles
                .get(&id)
                .and_then(|t| t.as_deref())
                .filter(|t| !t.is_empty())
                .map(str::to_string),
        })
        .collect();
    nodes.sort_by_key(|entry| entry.id);
    let wires: Vec<WorkflowWire> = snarl
        .wires()
        .map(|(out, inp)| WorkflowWire { out_node: out.node.0, out_pin: out.output, in_node: inp.node.0, in_pin: inp.input })
        .collect();
    WorkflowDoc { nodes, wires }
}

/// Dựng lại `Snarl<WorkflowNode>` từ `WorkflowDoc`; id node được ánh xạ qua bảng tạm vì
/// `Snarl::insert_node` cấp id slab tuần tự.
pub fn load_doc_into_snarl(doc: &WorkflowDoc, titles: &mut HashMap<NodeId, Option<String>>) -> Snarl<WorkflowNode> {
    let mut snarl = Snarl::new();
    let mut map: HashMap<usize, NodeId> = HashMap::new();
    let mut entries: Vec<&WorkflowNodeEntry> = doc.nodes.iter().collect();
    entries.sort_by_key(|entry| entry.id);
    for entry in entries {
        let node_id = snarl.insert_node(Pos2::new(entry.pos[0], entry.pos[1]), entry.node.clone());
        map.insert(entry.id, node_id);
        if let Some(title) = &entry.custom_title {
            titles.insert(node_id, Some(title.clone()));
        }
    }
    for wire in &doc.wires {
        if let (Some(&out_node), Some(&in_node)) = (map.get(&wire.out_node), map.get(&wire.in_node)) {
            snarl.connect(OutPinId { node: out_node, output: wire.out_pin }, InPinId { node: in_node, input: wire.in_pin });
        }
    }
    snarl
}

/// Đọc danh sách workflow từ JSON trả về của `workflow.list`.
pub fn parse_list(value: &Value) -> Vec<WorkflowListItem> {
    value["workflows"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item["id"].as_str()?.to_string();
                    let name = item["name"].as_str().unwrap_or(&id).to_string();
                    Some(WorkflowListItem {
                        id,
                        name,
                        description: item["description"].as_str().unwrap_or("").to_string(),
                        builtin: item["builtin"].as_bool().unwrap_or(false),
                        nodes: item["nodes"].as_u64().unwrap_or(0) as usize,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Gọi engine `workflow.list` và trả về danh sách workflow.
pub fn list_from_engine(app: &mut FilmcraftApp) -> Result<Vec<WorkflowListItem>, String> {
    let value = app.session.execute("workflow.list", serde_json::json!({})).map_err(|e| e.to_string())?;
    Ok(parse_list(&value))
}

fn list_cache_id() -> egui::Id {
    egui::Id::unique("darkworks-workflow-list-cache")
}

/// Ghi danh sách workflow vào bộ nhớ tạm để thanh công cụ Timeline dùng chung.
pub fn write_cached_list(ctx: &egui::Context, list: &[WorkflowListItem]) {
    ctx.data_mut(|d| d.insert_temp(list_cache_id(), list.to_vec()));
}

/// Đọc danh sách workflow đã cache.
pub fn cached_list(ctx: &egui::Context) -> Vec<WorkflowListItem> {
    ctx.data(|d| d.get_temp::<Vec<WorkflowListItem>>(list_cache_id())).unwrap_or_default()
}

/// Làm mới danh sách workflow trong state panel + cache dùng chung.
pub fn refresh_list(app: &mut FilmcraftApp, ctx: &egui::Context, state: &mut WorkflowGraphState) {
    match list_from_engine(app) {
        Ok(list) => {
            write_cached_list(ctx, &list);
            state.workflows = list;
        }
        Err(e) => {
            state.status_message = format!("✖ Không đọc được danh sách workflow: {e}");
        }
    }
    state.workflows_loaded = true;
}

/// Làm mới danh sách workflow cho menu 1-click trên thanh công cụ Timeline.
pub fn refresh_toolbar_list(app: &mut FilmcraftApp, ctx: &egui::Context) -> Vec<WorkflowListItem> {
    match list_from_engine(app) {
        Ok(list) => {
            write_cached_list(ctx, &list);
            list
        }
        Err(e) => {
            app.ui.status = format!("✖ Không đọc được danh sách workflow: {e}");
            cached_list(ctx)
        }
    }
}

pub const WORKFLOW_STATE_ID: &str = "darkworks-workflowgraph-state";

pub fn state_id() -> egui::Id {
    egui::Id::unique(WORKFLOW_STATE_ID)
}

/// Lấy hoặc khởi tạo `WorkflowGraphState` từ egui memory.
pub fn get_or_init_state(ctx: &egui::Context) -> Arc<Mutex<WorkflowGraphState>> {
    let id = state_id();
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(id, || Arc::new(Mutex::new(WorkflowGraphState::default())))
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snarl_doc_round_trip_keeps_nodes_and_wires() {
        let mut titles = HashMap::new();
        let mut snarl = Snarl::new();
        let a = snarl.insert_node(Pos2::new(10.0, 20.0), WorkflowNode::ReadAudio);
        let b = snarl.insert_node(
            Pos2::new(300.0, 20.0),
            WorkflowNode::SilenceDetector { threshold_db: -40.0, min_silence_sec: 0.5, padding_sec: 0.1 },
        );
        snarl.connect(OutPinId { node: a, output: 0 }, InPinId { node: b, input: 0 });
        let doc = doc_from_snarl(&snarl, &titles);
        assert_eq!(doc.nodes.len(), 2);
        assert_eq!(doc.wires.len(), 1);
        let restored = load_doc_into_snarl(&doc, &mut titles);
        let doc2 = doc_from_snarl(&restored, &titles);
        assert_eq!(doc, doc2);
    }

    #[test]
    fn non_sequential_doc_ids_are_remapped() {
        let doc = WorkflowDoc {
            nodes: vec![
                WorkflowNodeEntry { id: 7, pos: [0.0, 0.0], node: WorkflowNode::ReadAudio, custom_title: None },
                WorkflowNodeEntry {
                    id: 12,
                    pos: [100.0, 0.0],
                    node: WorkflowNode::CutRanges { mode: darkworks_workflow_core::RangeEditMode::Lift },
                    custom_title: None,
                },
            ],
            wires: vec![WorkflowWire { out_node: 7, out_pin: 0, in_node: 12, in_pin: 1 }],
        };
        let mut titles = HashMap::new();
        let snarl = load_doc_into_snarl(&doc, &mut titles);
        let back = doc_from_snarl(&snarl, &titles);
        assert_eq!(back.wires.len(), 1);
        let wire = back.wires[0];
        assert!(back.node(wire.out_node).is_some());
        assert!(back.node(wire.in_node).is_some());
    }
}
