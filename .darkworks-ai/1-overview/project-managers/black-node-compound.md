# KẾ HOẠCH TRIỂN KHAI & KIỂM THỬ: BLACK NODE COMPOUND (black-node-compound.md)
@project: DARKWORKS | @module: Black Node (`DarkNode::BlackNode` + Subgraph + Dynamic Exposed Ports + Render/GPU Flatten) | @status: ⚪ ĐỂ DÀNH PHASE 7 (SAU PRODUCTION)
@parent_task: `Task 7.3` (Phase 7 — Post-Milestone) trong [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md#L208-L210)

> **Mục tiêu:** Biến **`⬛ BlackNode`** từ khung stub hiện tại thành **Compound Subgraph hoàn chỉnh**:
> 1. **Chống rối thật (Anti-Spaghetti 2 chiều):** Thu gọn (`Collapse`) cụm node đang chọn hoặc `VisualGroup` thành 1 `BlackNode` ngay tại chỗ, và nạp `.preset.json` trực tiếp thành 1 `BlackNode` gọn gàng (`Import as Black Box`).
> 2. **Cổng cắm động theo từng Preset (`Dynamic Exposed Ports`):** Mỗi `BlackNode` mang số lượng, tên nhãn, kiểu dữ liệu (`Texture`, `Scalar`, `Vec2`, `AudioFloat`) Input/Output riêng và ánh xạ chính xác vào node nội bộ.
> 3. **Drill-down + Render Parity + GPU:** Nhấp đúp chui vào đồ thị con chỉnh sửa, thoát qua Breadcrumb, xuất/nạp `.preset.json` độc lập, và thực thi 100% đúng pixel trên Viewport (ưu tiên flatten sang GPU nếu tuyến tính).

---

## 1. HIỆN TRẠNG NỀN TẢNG & KHOẢNG TRỐNG CẦN XỬ LÝ

### Đã có trong Codebase
- **Enum biến thể L0:** `DarkNode::BlackNode { name, subgraph_id, exposed_pins: Vec<String> }` tại [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs#L221-L225).
- **Prototype L5:** `BlackNodeSubgraph` & `ExposedPin` tại [compound.rs](file:///mnt/Data/darkworks/crates/node-graph/src/compound.rs#L16-L134) cùng unit test tại [graph_tests.rs](file:///mnt/Data/darkworks/crates/node-graph/tests/graph_tests.rs#L276-L302).
- **Menu thêm node:** Nút `⬛ Black Box (Compound)` tại [node_graph_menus.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_menus.rs#L116-L124).

### Khoảng trống còn lại (Phạm vi cần tạo & sửa)
1. **Thiếu lưu trữ đồ thị con ở L0:** `NodeGraphDoc` ([doc.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/doc.rs#L52-L57)) và `DarkNode::BlackNode` chưa chứa `subgraph` thật mà `crates/render` (L2, cấm phụ thuộc `egui`) đọc được.
2. **Cổng cắm chưa động theo từng Preset:** `exposed_pins: Vec<String>` mới chỉ có tên Input dạng chuỗi, thiếu `ExposedPort` cho cả Input & Output kèm `NodeDataType` + `(internal_node_id, internal_pin)`. [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs#L431-L566) hiện hard-code `1` Output và nhãn chung `"In"` / `"Out"` (`Any`).
3. **Chưa có 2 chiều Anti-Spaghetti trên UI:** Chưa có nút **Collapse / Pack to Black Box** (từ node đang chọn hoặc `VisualGroup`), **Unpack**, và **Import Preset as Black Box**.
4. **Chưa có Drill-down & Exposed Pin Editor:** Chưa nhấp đúp mở subgraph, chưa có thanh Breadcrumb `Root > Black Box`, và chưa có UI đánh dấu/đặt tên chân cắm bộc lộ ra vỏ.
5. **Render chưa thực thi `BlackNode`:** [node_graph.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs#L456) hiện trả `None` cho `DarkNode::BlackNode`; [gpu_plan.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan.rs) chưa hỗ trợ trải phẳng (flatten) subgraph tuyến tính lên GPU.

### Kiểm soát Trần 700 Dòng Trước Khi Đụng Code
| File hiện hữu | Số dòng | Trạng thái | Chiến lược tách module |
| :--- | :---: | :---: | :--- |
| [node_graph.rs (ui-egui)](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs) | `661` | 🟡 Sát trần | Tách toàn bộ Drill-down/Breadcrumb/Pack/Unpack sang `crates/ui-egui/src/panels/node_graph_blackbox.rs` |
| [preset.rs (core)](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset.rs) | `613` | 🟢 Cẩn trọng | Thêm helper nhỏ hoặc đặt logic Pack/Unpack/Subgraph ở `crates/node-graph-core/src/compound.rs` |
| [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs) | `599` | 🟢 Cẩn trọng | Đọc thẳng `exposed_inputs` / `exposed_outputs` từ `DarkNode::BlackNode`, giữ diff tối thiểu |
| [node.rs (core)](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs) | `589` | 🟢 Cẩn trọng | Đặt `ExposedPort` & `BlackBoxData` sang `crates/node-graph-core/src/compound.rs` |
| [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs) | `579` | 🟢 Cẩn trọng | Gọi helper ngắn vẽ thông tin/nút `Open Subgraph` & `Unpack` cho `BlackNode` |
| [node_graph.rs (render)](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs) | `480` | 🟢 An toàn | Đặt hàm đệ quy evaluate `BlackNode` ở `crates/render/src/nodes/black_node.rs` |

---

## 2. KIẾN TRÚC CỔNG ĐỘNG & ĐÓNG GÓI ĐỀ XUẤT

### Cấu trúc Port Động cho mỗi `BlackNode`
Mỗi `BlackNode` có thể có số lượng & kiểu Input/Output khác nhau hoàn toàn tùy preset:
```rust
pub struct ExposedPort {
    pub label: String,           // Tên hiển thị trên vỏ (vd: "Main Video", "Scale Mod", "Matte Out")
    pub data_type: NodeDataType, // Texture | Scalar | Vec2 | AudioFloat | Color | Any
    pub internal_node_id: usize, // Node nội bộ trong subgraph
    pub internal_pin: usize,     // Index pin nội bộ
}
```
- **Tương thích ngược JSON:** Giữ `#[serde(default)]` cho các trường mới (`subgraph`, `exposed_inputs`, `exposed_outputs`) và giữ đường đọc `exposed_pins` cũ để không vỡ `project.json` / `.preset.json` trước đó.
- **Ví dụ thực tế:**
  - *Preset Color Grade (1→1):* `Inputs: [Image In (Texture)]` · `Outputs: [Texture Out (Texture)]`.
  - *Preset Audio Beat Shake (2→1):* `Inputs: [Image In (Texture), Shake In (Scalar)]` · `Outputs: [Texture Out (Texture)]`.
  - *Preset Keyer + Garbage Matte (2→2):* `Inputs: [Image In (Texture), Garbage Matte (Texture)]` · `Outputs: [Texture Out (Texture), Matte Out (Texture)]`.
  - *Preset Lower-Third tự sinh (0→1):* `Inputs: []` · `Outputs: [Overlay Out (Texture)]`.

---

## 3. LỘ TRÌNH THỰC HIỆN THEO TẦNG CARGO (PHÂN CHIA GIAI ĐOẠN)

### Giai đoạn A — Lõi Dữ Liệu L0 & Thuật Toán Pack / Unpack / Auto-Expose (`crates/node-graph-core`)
- [ ] **A1. Tạo `crates/node-graph-core/src/compound.rs`:**
  - Định nghĩa `ExposedPort`, `SubgraphRef` / `BlackNodePayload` (chứa `subgraph: Box<NodeGraphDoc>`, `exposed_inputs: Vec<ExposedPort>`, `exposed_outputs: Vec<ExposedPort>`).
  - Nâng cấp `DarkNode::BlackNode` trong [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs) kèm helper `input_data_type` / `output_data_type` đọc động từ `exposed_inputs` / `exposed_outputs`.
- [ ] **A2. Thuật toán `pack_selection_to_black_node` (Bottom-Up):**
  - Input: `doc: &NodeGraphDoc` + danh sách `selected_ids` (từ vùng chọn hoặc từ `VisualGroup`).
  - Bảo vệ an toàn: Từ chối đóng gói `Final Output` (`DarkNode::Output`) hoặc tập rỗng; kiểm tra không để tạo chu trình mới khi nối lại dây.
  - Quét **boundary wires** (dây đi từ ngoài vào cụm ➔ sinh `exposed_inputs` + nối lại vào `BlackNode`; dây đi từ cụm ra ngoài ➔ sinh `exposed_outputs` + nối lại từ `BlackNode`).
  - Lọc/xóa các node đã đóng gói khỏi đồ thị cha, đặt `BlackNode` vào tâm tọa độ cụm cũ.
- [ ] **A3. Thuật toán `unpack_black_node` & `preset_to_black_node` (Top-Down):**
  - `unpack_black_node`: Bung lại các node bên trong ra đồ thị cha tại vị trí quanh `BlackNode` và khôi phục nguyên vẹn các dây nối vào/ra.
  - `preset_to_black_node`: Chuyển bất kỳ `NodeGraphPresetDoc` nào (bỏ `Output`, giữ chuỗi node hiệu ứng + tự dò đầu `VideoInput` / cổng hở) thành 1 `BlackNode` có đầy đủ `exposed_inputs` & `exposed_outputs`.
- [ ] **A4. Chuyển `BlackNodeSubgraph` ở `crates/node-graph/src/compound.rs`:**
  - Đồng bộ hoặc ủy quyền về lõi L0 ở `crates/node-graph-core/src/compound.rs` tránh trùng lặp logic.

### Giai đoạn B — Giao Diện Động, Drill-down & 2 Chiều Anti-Spaghetti (`crates/node-graph` & `crates/ui-egui`)
- [ ] **B1. Dynamic Pins trong [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs):**
  - `inputs(node)` trả `exposed_inputs.len()`, `outputs(node)` trả `exposed_outputs.len()`.
  - `show_input` & `show_output` vẽ đúng `port.label` và màu `pin_color32(port.data_type)`.
- [ ] **B2. Thân `BlackNode` trong [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs):**
  - Hiển thị tóm tắt số node bên trong (`"📦 4 nodes"`), nút **`🔍 Open (Drill-down)`** và nút **`📤 Unpack`** (hoặc dùng tín hiệu event nhỏ trả về UI panel, không làm `node-graph` phụ thuộc ngược `ui-egui`).
- [ ] **B3. Stack Điều Hướng Drill-down & Breadcrumb (`crates/ui-egui/src/panels/node_graph_blackbox.rs`):**
  - Duy trì `subgraph_stack: Vec<SubgraphFrame>` trong `NodeGraphState` (lưu `node_id` của `BlackNode` đang mở ở cấp cha + tên hiển thị).
  - Nhấp đúp header/nút Open ➔ đẩy vào stack và nạp `subgraph` lên `state.snarl` để chỉnh sửa bình thường bằng toàn bộ công cụ Node Graph (có Undo/Redo).
  - Thanh Breadcrumb ở đầu panel: `🏠 Root  >  ⬛ Neon Beat Glow  [⬅ Back to Parent]` (khi Back hoặc Auto-sync, ghi ngược `doc_from_snarl` vào `BlackNode` ở cấp cha và cập nhật lại `exposed_inputs`/`exposed_outputs` nếu người dùng có đổi cổng).
  - Ràng buộc bảo mật trạng thái: Khi đang ở trong Drill-down, **tất cả nút `Apply to Clip` / `Add as FX Clip` / `Save Preset` phải lưu từ `Root` đồ thị**, không lưu nhầm mỗi đồ thị con đè mất `Root`!
- [ ] **B4. Lối vào Anti-Spaghetti cho Người Dùng (`node_graph_menus.rs`, `node_graph_groups.rs`, `node_graph_presets.rs`):**
  - Nút toolbar / phím tắt **`📦 Pack Selection`** (`Ctrl + Alt + G` hoặc menu chuột phải trên selection).
  - Nút **`📦 Pack to Black Box`** trong Context Menu chuột phải của `VisualGroup` ([node_graph_groups.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_groups.rs)).
  - Tùy chọn **`📦 Import as Black Box`** (hoặc chế độ áp thứ 3 cạnh `Replace` / `Chain`) trong [node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs).
  - (Tùy chọn trong Drill-down) Bảng nhỏ quản lý **Exposed Ports**: cho phép đổi tên nhãn, bật/tắt/sắp xếp thứ tự chân Input/Output lộ ra ngoài.

### Giai đoạn C — Bộ Thực Thi Render & Tối Ưu GPU (`crates/render` & `crates/node-graph-core`)
- [ ] **C1. Đánh giá tín hiệu & Render đệ quy (`crates/node-graph-core/src/evaluator.rs` + `crates/render/src/nodes/black_node.rs`):**
  - Truyền `BlackNode` qua `DagEvaluator` (tính `Signal` cho `TimeDriver` / `AudioReactor` nằm cả trong `subgraph` lồng nhau, có `depth_guard <= 8`).
  - Khi [node_graph.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs) gặp `DarkNode::BlackNode`: lấy các `Image` / `f32` / `[f32; 2]` đã tính từ các chân Input ngoài ➔ nạp sẵn vào bảng map của `subgraph` cho `(internal_node_id, internal_pin)` ➔ chạy eval `subgraph` ➔ trả về đúng map kết quả cho các chân Output `(0..exposed_outputs.len())`.
  - Hỗ trợ `BlackNode` lồng `BlackNode` (nested, tối đa 8 tầng chống tràn stack).
- [ ] **C2. Trải phẳng lên GPU (`flatten_black_nodes` cho [gpu_plan.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan.rs)):**
  - Trước khi lập kế hoạch GPU trong `compile_gpu_plan` / `plan.rs`, mở phẳng các `BlackNode` tuyến tính về đồ thị tương đương tạm thời (chỉ phục vụ biên dịch `LayerFx` / `PlanStep::Adjust`), giúp `VideoInput -> BlackNode(Keyer + ColorGrade + Transform2D) -> Output` vẫn chạy **100% GPU 60 FPS** không rớt CPU!

---

## 4. KẾ HOẠCH KIỂM THỬ & TIÊU CHÍ NGHIỆM THU (TEST MATRIX)

### Tầng 1: Kiểm thử tự động (Unit & Integration Tests)
- [ ] **T1. Backward Compatibility (`node-graph-core`):** Deserialize được `DarkNode::BlackNode` kiểu cũ chỉ có `name`, `subgraph_id`, `exposed_pins` không panic.
- [ ] **T2. Pack / Unpack Round-trip (`node-graph-core`):**
  - Pack cụm 3 node (`ColorGrade -> BlurSharpen -> Transform2D`) nằm giữa `VideoInput` và `Output` + 1 dây `AudioReactor -> Scale Mod`: kiểm tra sinh đúng `2` Input (`Image In: Texture`, `Scale Mod: Scalar`), `1` Output (`Texture Out: Texture`), và `Root` còn đúng `4` node.
  - Unpack lại: số node, tọa độ, dây nối phục hồi nguyên vẹn.
- [ ] **T3. Port Mapping Đa Dạng Theo Preset (`node-graph-core` + `node-graph`):**
  - Kiểm tra 3 preset cấu trúc khác nhau: `0→1` (Generator), `1→1` (Filter), `2→2` (Keyer + Matte Out) đều trả đúng `inputs()`, `outputs()`, `input_data_type()`, `output_data_type()` và chặn nối sai kiểu (`Scalar` vào `Texture`).
- [ ] **T4. Render Pixel Parity (`filmcraft-render`):**
  - Chạy `eval_item_graph` trên đồ thị phẳng vs đồ thị đã pack thành `BlackNode` (cả trường hợp 1 dây Texture, nhiều dây `Texture + Scalar` từ `AudioReactor`, và 2 `BlackNode` lồng nhau): kết quả RGBA từng pixel phải khớp **100%** (`max_diff == 0.0`).
- [ ] **T5. GPU Fast-Path Parity (`filmcraft-render`):**
  - `VideoInput("Auto") -> BlackNode(ColorGrade + Keyer) -> Output` phải biên dịch được qua `gpu_plan` thành `FramePlan::Layers` (`LayerFx`), **không** rơi về CPU `render_sequence`.

### Tầng 2: Kiểm thử thực tế trên GUI (`apps/darkworks`)
- [ ] **G1. Anti-Spaghetti Collapse & Unpack:** Tạo 5 node rối ➔ quét chọn 3 node giữa ➔ Pack thành `BlackNode` ➔ kiểm tra canvas sạch gọn ➔ Unpack kiểm tra bung lại nguyên dây.
- [ ] **G2. Pack từ `VisualGroup`:** Tạo `VisualGroup` bọc cụm hiệu ứng ➔ chuột phải header ➔ `Pack to Black Box`.
- [ ] **G3. Import Preset thành 1 BlackNode:** Dùng `Import as Black Box` nạp `News Ticker` hoặc `Cinematic Soft Glow` ➔ chỉ xuất hiện **1 node** trên canvas, nối dây chạy được ngay.
- [ ] **G4. Drill-down & Live Edit:** Nhấp đúp vào `BlackNode` ➔ chỉnh thông số bên trong (vd `Exposure` / `Radius`) ➔ bấm `Back to Root` ➔ Program Monitor cập nhật tức thì; bấm `Apply to Clip` khi đang ở trong Drill-down vẫn lưu trọn vẹn `Root` vào clip.
- [ ] **G5. Lưu & Mở Lại (`project.json` + `.preset.json`):** Save `project.json` và Export `.preset.json` chứa `BlackNode` ➔ đóng app mở lại ➔ vẫn giữ nguyên `BlackNode`, `ExposedPorts`, `subgraph`, và hình ảnh Monitor.
- [ ] **G6. Undo/Redo & Delete:** Pack, Drill-down sửa thông số, Unpack, Xóa `BlackNode` ➔ `Ctrl + Z` / `Ctrl + Y` hoạt động chuẩn không mất dữ liệu.

### Tầng 3: Cổng kiểm toán cuối đợt
- [ ] `cargo check --workspace --all-targets`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test -p darkworks-node-graph-core -p darkworks-node-graph -p filmcraft-render`
- [ ] `cargo xtask layers` (đảm bảo L0/L2 không kéo `egui`)
- [ ] `python3 .agents/harness/audit.py` (`0` vi phạm `>= 700` dòng, `0` `.unwrap()`/`.expect()`/`panic!()` trong code production)

---

## 5. NHẬT KÝ TIẾN ĐỘ PHIÊN LÀM VIỆC

| Ngày | Giai đoạn | Hạng mục hoàn tất | Trạng thái | Ghi chú |
| :--- | :---: | :--- | :---: | :--- |
| 2026-11-30 | Khởi tạo | Khảo sát hiện trạng, chốt thiết kế 2 chiều Anti-Spaghetti & Dynamic `ExposedPort`, lập kế hoạch quản lý | 🟢 Xong | Chờ duyệt bắt đầu Giai đoạn A |
