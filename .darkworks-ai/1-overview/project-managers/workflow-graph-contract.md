# CONTRACT: WORKFLOW / AUTOMATION GRAPH (Tách riêng khỏi Effect Node Graph)

@status: ACTIVE — hợp đồng kỹ thuật cho 4 sub-agent (SA1–SA4)
@quy_tắc: Mọi file Darkworks < 700 dòng (`python3 .agents/harness/audit.py`). Không `.unwrap()/.expect()/panic!` trong production (`#![cfg_attr(not(test), deny(...))]`). `cargo clippy -p <crate> --all-targets -- -D warnings` phải sạch. Tên biến/hàm/file/comment code bằng tiếng Anh; RustDoc giải thích bằng tiếng Việt.

---

## 0. RANH GIỚI HAI ĐỒ THỊ

| | Effect Node Graph (GIỮ NGUYÊN) | Workflow / Automation Graph (MỚI) |
|---|---|---|
| Mục đích | Hiệu ứng hình ảnh 60 FPS gắn vào Clip | Tác động Timeline (cắt/thêm/sửa/xóa) chạy 1 lần |
| Crate dữ liệu | `darkworks-node-graph-core` (L0) | `darkworks-workflow-core` (L0, MỚI) |
| Canvas/UI | `darkworks-node-graph` + `panels/node_graph*` | `panels/workflow_graph*` (MỚI, riêng hoàn toàn) |
| File | `.preset.json` | `.workflow.json` |
| Node dùng chung | **KHÔNG CÓ** | **KHÔNG CÓ** |

Chỉ chia sẻ dữ liệu/tiện ích: `ActionScope` (từ `darkworks_node_graph_core`), tham chiếu `FxPreset` (id preset trong `darkworks_node_graph_core::preset_library`), lệnh `Session::execute`.

---

## 1. CRATE `crates/workflow-core` — package `darkworks-workflow-core` (L0)

### 1.1 Cargo.toml
```toml
[package]
name = "darkworks-workflow-core"
description = "Pure data model and DAG validator for the Darkworks Workflow / Automation Graph (no UI dependencies)"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
serde = { workspace = true, features = ["derive"] }
serde_json = { workspace = true }
thiserror = { workspace = true }
filmcraft-time = { workspace = true }
darkworks-node-graph-core = { workspace = true }

[lints]
workspace = true
```
- Root `Cargo.toml`: thêm `darkworks-workflow-core = { path = "crates/workflow-core" }` vào `[workspace.dependencies]`.
- `xtask/src/main.rs`: thêm `("darkworks-workflow-core", 0)` vào `LAYERS` và `"darkworks-workflow-core"` vào `L0_FOUNDATION`.
- `src/lib.rs`: `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]`.
- Module: `lib.rs`, `sockets.rs`, `node.rs`, `doc.rs`, `evaluator.rs`, `preset.rs`, `preset_tests.rs`.

### 1.2 `sockets.rs`
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkflowSocketType { ClipRef, TimeRanges, AudioBuffer, Transcript, FxPreset, Trigger }

impl WorkflowSocketType {
    pub const ALL: [WorkflowSocketType; 6];
    pub fn label(self) -> &'static str;      // "Clips" | "Time Ranges" | "Audio" | "Transcript" | "FX Preset" | "Trigger"
    pub fn color_rgb(self) -> [u8; 3];       // màu pin: ClipRef(255,170,60), TimeRanges(90,200,250), AudioBuffer(120,230,140), Transcript(200,140,255), FxPreset(250,120,190), Trigger(200,200,200)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkflowPin { pub name: &'static str, pub ty: WorkflowSocketType, pub optional: bool }
```

### 1.3 `node.rs`
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RangeEditMode { RippleDelete, Lift }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorkflowNode {
    TimelineSource { scope: ActionScope },
    ReadAudio,
    FxPreset { preset_id: String },
    SilenceDetector { threshold_db: f32, min_silence_sec: f32, padding_sec: f32 },
    CutRanges { mode: RangeEditMode },
    SplitAtRanges,
    CloseGaps,
    ApplyFxPreset { chain: bool },
    ClearClipFx,
    AddOverlayFxClip { name: String, duration_sec: f32 },
    AddTextClip { text: String, start_sec: f64, duration_sec: f64 },
    AddMarkers { name: String },
    BatchClipProps { enabled: Option<bool>, speed: Option<f64>, name: Option<String>, gain_db: Option<f64> },
}
```
`impl WorkflowNode`:
- `pub fn title(&self) -> &'static str`
- `pub fn category(&self) -> WorkflowCategory` (`pub enum WorkflowCategory { Reader, Processor, Writer }`, `label()`)
- `pub fn inputs(&self) -> &'static [WorkflowPin]`
- `pub fn outputs(&self) -> &'static [WorkflowPin]`
- `pub fn is_writer(&self) -> bool`
- `pub fn summary(&self) -> String` (một dòng mô tả ngắn cho UI)
- `pub fn palette() -> Vec<WorkflowNode>` (tất cả node với giá trị mặc định)

Bảng pin (tên pin / kiểu / optional):

| Node | Inputs | Outputs | Category |
|---|---|---|---|
| `TimelineSource` | — | `Clips: ClipRef` | Reader |
| `ReadAudio` | — | `Audio: AudioBuffer` | Reader |
| `FxPreset` | — | `Preset: FxPreset` | Reader |
| `SilenceDetector` | `Audio: AudioBuffer` (req) | `Ranges: TimeRanges` | Processor |
| `CutRanges` | `Clips: ClipRef` (opt), `Ranges: TimeRanges` (req) | — | Writer |
| `SplitAtRanges` | `Clips: ClipRef` (opt), `Ranges: TimeRanges` (req) | — | Writer |
| `CloseGaps` | — | — | Writer |
| `ApplyFxPreset` | `Clips: ClipRef` (req), `Preset: FxPreset` (req) | — | Writer |
| `ClearClipFx` | `Clips: ClipRef` (req) | — | Writer |
| `AddOverlayFxClip` | `Preset: FxPreset` (req) | — | Writer |
| `AddTextClip` | — | — | Writer |
| `AddMarkers` | `Clips: ClipRef` (opt), `Ranges: TimeRanges` (opt) | — | Writer |
| `BatchClipProps` | `Clips: ClipRef` (req) | — | Writer |

`palette()` defaults: `TimelineSource { scope: ActionScope::MarkedInOut }`, `SilenceDetector { threshold_db: -40.0, min_silence_sec: 0.5, padding_sec: 0.1 }`, `CutRanges { mode: RippleDelete }`, `ApplyFxPreset { chain: true }`, `FxPreset { preset_id: "" }`, `AddOverlayFxClip { name: "Workflow FX".into(), duration_sec: 5.0 }`, `AddTextClip { text: "Text".into(), start_sec: 0.0, duration_sec: 5.0 }`, `AddMarkers { name: "Workflow".into() }`, `BatchClipProps { enabled: Some(true), speed: None, name: None, gain_db: None }`.

### 1.4 `doc.rs`
```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkflowDoc {
    #[serde(default)] pub nodes: Vec<WorkflowNodeEntry>,
    #[serde(default)] pub wires: Vec<WorkflowWire>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowNodeEntry {
    pub id: usize,
    #[serde(default)] pub pos: [f32; 2],
    pub node: WorkflowNode,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub custom_title: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowWire { pub out_node: usize, pub out_pin: usize, pub in_node: usize, pub in_pin: usize }
```
Methods on `WorkflowDoc`: `new()`, `is_empty()`, `node(id)`, `node_mut(id)`, `next_node_id()`, `add_node(node, pos) -> usize`, `remove_node(id) -> bool` (xóa kèm wires liên quan), `source_for_pin(in_node, in_pin) -> Option<(usize, usize)>`, `incoming_wires(in_node) -> Vec<WorkflowWire>`, `connect(out_node, out_pin, in_node, in_pin) -> Result<(), WorkflowError>` (kiểm tra node/pin/kiểu, ghi đè wire cũ trên cùng input pin, cấm self-loop), `disconnect(out_node, out_pin, in_node, in_pin) -> bool`.

### 1.5 `evaluator.rs`
```rust
#[derive(Clone, Debug, PartialEq)]
pub struct WorkflowPlan { pub order: Vec<usize> } // node id theo thứ tự topo

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WorkflowError {
    #[error("workflow has no nodes")] Empty,
    #[error("duplicate node id {0}")] DuplicateNodeId(usize),
    #[error("wire references unknown node {0}")] UnknownNode(usize),
    #[error("node {node} has no {dir} pin {pin}")] UnknownPin { node: usize, pin: usize, dir: &'static str },
    #[error("socket type mismatch on wire {out_node}.{out_pin} ({out_ty:?}) -> {in_node}.{in_pin} ({in_ty:?})")]
    TypeMismatch { out_node: usize, out_pin: usize, in_node: usize, in_pin: usize, out_ty: WorkflowSocketType, in_ty: WorkflowSocketType },
    #[error("input pin {node}.{pin} is connected more than once")] DuplicateInput { node: usize, pin: usize },
    #[error("node {node} input `{name}` is not connected")] MissingInput { node: usize, pin: usize, name: &'static str },
    #[error("workflow has a cycle")] Cycle,
    #[error("workflow has no writer node (cut/apply/add on the timeline)")] NoWriter,
}

pub fn validate_workflow(doc: &WorkflowDoc) -> Result<WorkflowPlan, WorkflowError>;
```
Quy tắc validate: node id duy nhất; wire trỏ node/pin tồn tại; kiểu out == kiểu in; mỗi input pin tối đa 1 wire; mọi input pin **không optional** phải có wire; không có cycle (Kahn); phải có ≥ 1 node `is_writer()`. `order` gồm toàn bộ node id theo topo (giữ thứ tự ổn định theo id khi cùng bậc).

### 1.6 `preset.rs` — file `.workflow.json`
```json
{
  "format": "darkworks.workflow",
  "version": 1,
  "id": "auto_cut_silence",
  "name": "Auto Cut Silence",
  "description": "Cắt khoảng lặng theo RMS và ripple delete",
  "doc": { "nodes": [ ... ], "wires": [ ... ] }
}
```
```rust
pub const WORKFLOW_FILE_FORMAT: &str = "darkworks.workflow";
pub const WORKFLOW_FILE_EXTENSION: &str = ".workflow.json";
pub const WORKFLOW_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowPreset {
    #[serde(default = "default_format")] pub format: String,
    #[serde(default = "default_version")] pub version: u32,
    #[serde(default)] pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub description: String,
    pub doc: WorkflowDoc,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PresetError { #[error("io: {0}")] Io(String), #[error("json: {0}")] Json(String), #[error("not a workflow file: {0}")] Format(String), #[error("{0}")] Invalid(#[from] WorkflowError) }

impl WorkflowPreset {
    pub fn new(id: impl Into<String>, name: impl Into<String>, doc: WorkflowDoc) -> Self;
    pub fn from_json(text: &str) -> Result<Self, PresetError>;       // kiểm tra format/version
    pub fn from_file(path: &std::path::Path) -> Result<Self, PresetError>;
    pub fn to_json_pretty(&self) -> String;
    pub fn validate(&self) -> Result<WorkflowPlan, WorkflowError>;
}
pub fn ensure_workflow_extension(name: &str) -> String;
pub fn sanitize_workflow_filename(name: &str) -> String;   // slug an toàn: chữ thường, [a-z0-9_-], gạch nối
pub fn builtin_workflows() -> Vec<WorkflowPreset>;
pub fn builtin_workflow(id_or_name: &str) -> Option<WorkflowPreset>;
```
`build.rs` (giống `crates/node-graph-core/build.rs`): quét `../../assets/workflows/**/*.workflow.json`, sinh `$OUT_DIR/embedded_workflows.rs` chứa `pub static EMBEDDED_WORKFLOWS: &[(&str, &str)]` (rel path, nội dung raw) và `include!` trong `preset.rs`. `builtin_workflows()` parse từng file, bỏ qua file lỗi; test phải assert tất cả parse + validate thành công.

**Builtin assets (SA1 tạo):** `assets/workflows/`
1. `auto_cut_silence.workflow.json` — `TimelineSource(scope=MarkedInOut)`? Không cần: `ReadAudio → SilenceDetector → CutRanges(RippleDelete)`. id `auto_cut_silence`, name "Auto Cut Silence".
2. `close_gaps.workflow.json` — `CloseGaps`. id `close_gaps`, name "Close Gaps".
3. `batch_apply_fx.workflow.json` — `TimelineSource(SelectedClips) → ApplyFxPreset(chain=true)` + `FxPreset(preset_id="color.boost_vibrance")`. id `batch_apply_fx`, name "Batch Apply FX".
4. `add_text_clip.workflow.json` — `AddTextClip(text="Title", start_sec=0.0, duration_sec=5.0)`. id `add_text_clip`, name "Add Text Clip".

---

## 2. ENGINE — `crates/engine/src/workflow/` (thay thế `workflow.rs` placeholder)

Xóa `crates/engine/src/workflow.rs`; tạo thư mục `crates/engine/src/workflow/`:
- `mod.rs` — `pub mod runner; mod value; mod ops; mod commands;` + `pub fn commands() -> Vec<CommandSpec>` (giữ tên để `commands.rs` gọi `v.extend(crate::workflow::commands())`).
- `value.rs` — `RuntimeValue { Clips(Vec<u64>), Ranges(Vec<TimeRange>), Audio(AudioBuffer), Preset(String), Trigger }`; `AudioBuffer { sample_rate: u32, samples: Vec<f32> }` (mono).
- `ops/readers.rs`, `ops/processors.rs`, `ops/writers.rs` (mỗi file < 700 dòng; nhóm nào dài thì tách tiếp `ops/writers/`).
- `runner.rs` — `pub fn run_doc(s: &mut Session, doc: &WorkflowDoc, label: &str) -> Result<Value>`.
- `commands.rs` — registry lệnh `workflow.*`.

### 2.1 Lệnh mới (JSON)
| Lệnh | Params | Trả về | Journal |
|---|---|---|---|
| `workflow.runDoc` | `{"doc":object,"dryRun":bool?}` | `{"steps":[{"node":id,"title":str,"result":value}],"ran":bool}` | true |
| `workflow.runPreset` | `{"id":str?,"name":str?}` | như runDoc | true |
| `workflow.validate` | `{"doc":object}` | `{"valid":bool,"order":[id],"error":str?}` | false |
| `workflow.list` | `{}` | `{"workflows":[{"id","name","description","builtin":bool,"nodes":n}]}` | false |
| `workflow.save` | `{"name":str,"id":str?,"description":str?,"doc":object,"path":str?}` | `{"id":str,"path":str}` | true |
| `workflow.load` | `{"id":str?,"name":str?,"path":str?}` | `{"preset":{format,version,id,name,description,doc}}` | false |
| `workflow.delete` | `{"id":str}` | `{"deleted":bool}` (từ chối builtin) | true |

- `workflow.runDoc`: `validate_workflow` → nếu `dryRun` trả plan không sửa project. Ngược lại bọc toàn bộ trong **một** `s.edit_group("Run Workflow", |s| ...)` để 1 Ctrl+Z hoàn tác sạch; lỗi giữa chừng rollback.
- Lưu file user: `<data_dir>/Workflows/<slug>.workflow.json` với `data_dir = crate::autosave::default_data_dir()` (nếu `None` → lỗi rõ ràng). `workflow.save` với `path` ghi đúng đường dẫn đó. `workflow.load` ưu tiên `path`, rồi builtin theo `id`/`name`, rồi user file.
- `workflow.runPreset` tìm trong `builtin_workflows()` trước, rồi user dir.
- Đăng ký trong `crates/engine/src/commands.rs`: `v.extend(crate::workflow::commands())` (đã có sẵn); thêm `v.extend(crate::timeline_crud::commands())`.
- `crates/engine/Cargo.toml`: thêm `darkworks-workflow-core = { workspace = true }`.

### 2.2 Runner semantics
1. `validate_workflow` → `WorkflowPlan.order`.
2. Trong `edit_group`: với từng node theo `order`, lấy input values từ `values[source_node][source_pin]`; thực thi op; lưu output values. Node reader luôn chạy; processor/writer tiêu thụ input.
3. Reader `TimelineSource { scope }` → clip id video theo scope (giống logic placeholder cũ: `MarkedInOut` = item enabled giao với `[mark_in, mark_out]`; `SelectedClips` = `s.state.selection`; `TrackV1` = `video_tracks[0]` enabled; `TrackV2` = `video_tracks[1]` enabled; `AllTracks` = mọi video track enabled). Scope không có clip → lỗi rõ ràng.
4. Reader `ReadAudio` → mix toàn sequence mono bằng `filmcraft_render::audio::mix_sequence(&s.project, seq, pos, n, &provider)` theo từng chunk (vd 4096 samples), nối vào `AudioBuffer.samples` (sample_rate = `seq.settings.sample_rate.max(1)`).
5. Processor `SilenceDetector` → tính RMS dB theo cửa sổ 10ms từ `AudioBuffer` (dùng `filmcraft_render::nodes::mono_rms_peak` / `linear_rms_to_db`), gom khoảng im lặng dưới `threshold_db` dài ≥ `min_silence_sec`, thêm `padding_sec` hai biên, gộp chồng lấn → `Ranges`. **Tái sử dụng** logic `silence_cuts` của `auto_cut.rs` (refactor thành helper `pub(crate)` nhận mảng dB + tham số; `timeline.autoCutSilence` phải giữ nguyên hành vi + test cũ pass).
6. Writer `CutRanges { mode }`: `RippleDelete` → `s.execute("sequence.extractRanges", {"ranges":[...]})`; `Lift` → `s.execute("sequence.liftRanges", {"ranges":[...]})`. Nếu có input `Clips` → giới hạn ranges về phần giao với union span các clip đó.
7. Writer `SplitAtRanges` → `s.execute("sequence.splitAtRanges", {"ranges":[...]})` (cắt clip tại biên start/end mỗi range; nếu có `Clips` chỉ cắt các clip đó).
8. Writer `CloseGaps` → nếu sequence không có gap nào (dùng `crate::sequence_extras::sequence_gaps(q, None)`) thì no-op thành công; ngược lại `s.execute("sequence.closeGap", {})`.
9. Writer `ApplyFxPreset { chain }` → resolve `preset_id` (từ input `Preset`) qua `darkworks_node_graph_core::preset_library::system_presets()` (khớp `id` hoặc `name` không phân biệt hoa thường; không thấy → lỗi) → `s.execute("nodeGraph.applyPresetToClip", {"clips": ids, "doc": doc, "chain": chain, "name": preset_name})`.
10. Writer `ClearClipFx` → `s.execute("nodeGraph.clearFromClip", {"clips": ids})`.
11. Writer `AddOverlayFxClip { name, duration_sec }` → resolve preset từ input `Preset` → `s.execute("nodeGraph.createOverlayClip", {"name": name, "seconds": duration_sec, "useMarkInOut": false, "graph": doc})`.
12. Writer `AddTextClip { text, start_sec, duration_sec }` → `s.execute("graphics.newText", {"text": text, "time": ticks(start_sec), "seconds": duration_sec, "newClip": true})`.
13. Writer `AddMarkers { name }` → gom thời điểm từ `Clips` (mỗi clip: `item.start`) và `Ranges` (mỗi range: `range.start`); rỗng → lỗi; `s.execute("timeline.addMarkers", {"name": name, "times":[...]})`.
14. Writer `BatchClipProps { enabled, speed, name, gain_db }` → `s.execute("timeline.batchClipProps", {"clips": ids, ...})` (chỉ truyền field `Some`).

### 2.3 Lệnh timeline mới — `crates/engine/src/timeline_crud.rs` (SA2 tạo)
`crates/engine/src/lib.rs`: thêm `pub mod timeline_crud;`; `commands.rs`: `v.extend(crate::timeline_crud::commands());` (một dòng).
| Lệnh | Params | Hành vi |
|---|---|---|
| `sequence.splitAtRanges` | `{"ranges":[{"start":ticks,"duration":ticks}],"clips":[id]?}` | 1 undo step; dùng `edit::razor_items` (nếu có `clips`) / `edit::razor` (không có) tại từng biên `start`, `end` của mỗi range (bỏ biên trùng); trả `{"cuts":n}` |
| `sequence.extractRanges` | `{"ranges":[...],"clips":[id]?}` | 1 undo step; ripple delete các range bằng `filmcraft_edit::transcript::ripple_delete_ranges(q, ranges, ctx)` (nếu `clips` thì lọc/intersect theo span clip); trả `{"removed":ticks,"ranges":n}` |
| `sequence.liftRanges` | `{"ranges":[...],"clips":[id]?}` | 1 undo step; xóa nội dung range nhưng để lại gap (dùng `edit::lift` cho từng range theo thứ tự giảm dần; nếu có `clips` chỉ tác động clip đó); trả `{"lifted":ticks,"ranges":n}` |
| `timeline.addMarkers` | `{"name":str,"times":[ticks],"color":str?,"duration":ticks?}` | 1 undo step; thêm marker vào `q.markers` (struct `Marker` trong `filmcraft_project`); trả `{"added":n}` |
| `timeline.batchClipProps` | `{"clips":[id],"enabled":bool?,"speed":f64?,"name":str?,"gainDb":f64?}` | 1 undo step; cập nhật thuộc tính clip video/audio (bỏ qua track locked; speed kẹp hợp lệ > 0); trả `{"updated":n}` |

- Các lệnh mới phải `journal: true`, `enabled: has_seq`, `named: NamedKeys::CLIPS` nếu params có `"clips":[id]`.
- Test engine: mỗi lệnh mới ≥ 1 test hành vi + undo; `workflow` test: run `auto_cut_silence` builtin qua `workflow.runPreset` trên demo project → timeline đổi, `edit.undo` khôi phục nguyên trạng (1 bước); `workflow.runDoc` với `dryRun` không đổi project; doc lỗi (cycle/thiếu input) trả Err và không đổi project.
- Lưu ý: 4 test `shortcuts_tests::*`/`project_tools` đã fail sẵn từ base — không phải regression.

---

## 3. UI — `crates/ui-egui/src/panels/workflow_graph*` (SA3)

- `crates/ui-egui/Cargo.toml`: thêm `darkworks-workflow-core = { workspace = true }`.
- `crates/ui-egui/src/dock.rs`: thêm `PanelKind::WorkflowGraph` (title `"Workflow Graph"`), cập nhật `ALL` (mảng 31 phần tử), thêm vào workspace `Editing` cạnh `NodeGraph` (`tabs(&[Source, NodeGraph, WorkflowGraph, AudioClipMixer, Metadata], 0)`) và `All Panels`.
- `crates/ui-egui/src/panels.rs`: `pub mod workflow_graph;` + nhánh `PanelKind::WorkflowGraph => workflow_graph::show(app, ui, rect)`.
- Tạo `panels/workflow_graph.rs` (chính) + `panels/workflow_graph/` (viewer.rs, controls.rs, palette.rs, state.rs, doc_io.rs) — **không tái sử dụng** `DarkworksViewer`/`node_controls` của effect graph.
  - `WorkflowGraphState`: `Snarl<WorkflowNode>`, doc đang mở (`WorkflowPreset` metadata), lịch sử undo/redo local, status message, zoom, `last_run: Option<Value>`, `preset_id`.
  - `WorkflowViewer: SnarlViewer<WorkflowNode>`: vẽ node theo `WorkflowNode::title()`, pin màu theo `WorkflowSocketType::color_rgb()`, header category, node controls riêng (dropdown `ActionScope`, `RangeEditMode`, numeric `DragValue`, text `TextEdit`, `FxPreset` chọn preset id từ `darkworks_node_graph_core::system_presets()`), menu chuột phải "➕ Add Node" (palette từ `WorkflowNode::palette()`), xóa node/wire.
  - Chuyển đổi `Snarl<WorkflowNode>` ↔ `WorkflowDoc` (dùng `WorkflowDoc` id tương ứng `NodeId::as_usize()` nếu API `egui_snarl` cho phép; nếu không, map riêng `NodeId ↔ usize`).
  - Toolbar: **▶ RUN WORKFLOW** (`app.session.execute("workflow.runDoc", {"doc": doc_json})`), **✔ Validate** (`workflow.validate`), **💾 Save** (`workflow.save` với `name`, `doc` — dùng dialog lưu file hoặc lưu vào thư viện), **📂 Load** (`workflow.load` — dropdown builtin + user từ `workflow.list`), **Clear**, Undo/Redo local, hiển thị kết quả/ lỗi từ lần chạy.
  - Khi chạy xong: hiển thị `steps` (node title + result) và toast `app.session.events` (engine đã tự log).
- 1-click Timeline: thêm nút/menu `⚙ Workflows` trong thanh công cụ trên của Timeline panel (`panels/timeline/ruler.rs`, hàm `draw_top`, ngay cạnh các toggle 28×28 ở `y = rect.min.y + 26.0`) liệt kê workflow từ `app.session.execute("workflow.list", {})` (cache trong state UI, làm mới khi mở menu), bấm 1 mục → `app.session.execute("workflow.runPreset", {"id": id})`. Không cần mở tab Workflow Graph.
- Không phá vỡ hành vi panel cũ; `cargo check -p filmcraft-ui-egui --all-targets` + clippy `-D warnings` sạch.

---

## 4. DỌN `ActionNode` KHỎI EFFECT GRAPH (SA4)

- Giữ biến thể `DarkNode::ActionNode` trong enum (deprecated, chỉ để deserialize `project.json` cũ; ẩn khỏi UI, không thực thi).
- `crates/ui-egui/src/panels/node_graph_menus.rs` + `node_graph_quick_search.rs`: bỏ mục ActionNode khỏi palette / quick search.
- `crates/node-graph/src/viewer.rs`: bỏ nhánh palette thêm ActionNode (giữ arms hiển thị để project cũ vẫn vẽ được — có thể ghi chú "deprecated").
- `crates/node-graph/src/node_controls/transition.rs`: bỏ nút `▶ RUN WORKFLOW` / trigger `is_running`; chỉ hiển thị nhãn "ActionNode (deprecated) — dùng Workflow Graph riêng".
- `crates/ui-egui/src/panels/node_graph_bridge.rs`: bỏ khối kích hoạt `workflow.runAction` (lệnh placeholder này do SA2 xóa).
- `crates/node-graph-core/src/node_methods.rs`: giữ nguyên nhánh ActionNode (nếu có) để tương thích; không thêm mới.
- Cập nhật `.darkworks-ai/3-modules/node-graph/architecture.md`: ghi rõ ActionNode deprecated; Workflow Graph nằm ở crate `workflow-core` + panel `WorkflowGraph`.

---

## 5. SỞ HỮU FILE (KHÔNG CHỒNG LẤN)

| Sub-agent | Được tạo/sửa |
|---|---|
| SA1 | `crates/workflow-core/**`, `assets/workflows/**`, `Cargo.toml` (root, 1 dòng), `xtask/src/main.rs` |
| SA2 | `crates/engine/src/workflow/**` (xóa `workflow.rs`), `crates/engine/src/timeline_crud.rs`, `crates/engine/src/auto_cut.rs` (refactor helper), `crates/engine/src/lib.rs` (1 dòng mod), `crates/engine/src/commands.rs` (1 dòng extend), `crates/engine/Cargo.toml` |
| SA3 | `crates/ui-egui/src/panels/workflow_graph*`, `crates/ui-egui/src/dock.rs`, `crates/ui-egui/src/panels.rs`, `crates/ui-egui/src/panels/timeline/ruler.rs` (menu toolbar), `crates/ui-egui/Cargo.toml` |
| SA4 | `crates/node-graph-core/src/node_methods.rs` (nếu cần), `crates/node-graph/src/viewer.rs`, `crates/node-graph/src/node_controls.rs`, `crates/node-graph/src/node_controls/transition.rs`, `crates/ui-egui/src/panels/node_graph_bridge.rs`, `node_graph_menus.rs`, `node_graph_quick_search.rs`, `.darkworks-ai/3-modules/node-graph/architecture.md` |

## 6. KIỂM TOÁN
- SA1: `cargo test -p darkworks-workflow-core`; `cargo check -p darkworks-workflow-core`; `cargo clippy -p darkworks-workflow-core --all-targets -- -D warnings`; `cargo xtask layers`; `python3 .agents/harness/audit.py`.
- SA2: `cargo test -p filmcraft-engine --lib workflow`; `cargo test -p filmcraft-engine --lib auto_cut`; `cargo test -p filmcraft-engine --lib timeline_crud`; `cargo check -p filmcraft-engine --all-targets`; `cargo clippy -p filmcraft-engine --all-targets -- -D warnings`; `cargo xtask layers`; `python3 .agents/harness/audit.py`.
- SA3: `cargo check -p filmcraft-ui-egui --all-targets`; `cargo clippy -p filmcraft-ui-egui --all-targets -- -D warnings`; `python3 .agents/harness/audit.py`.
- SA4: `cargo check -p darkworks-node-graph -p darkworks-node-graph-core -p filmcraft-ui-egui --all-targets`; `cargo test -p darkworks-node-graph`; `cargo clippy -p darkworks-node-graph -p darkworks-node-graph-core -p filmcraft-ui-egui --all-targets -- -D warnings`; `python3 .agents/harness/audit.py`.
