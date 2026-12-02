# KẾ HOẠCH TRIỂN KHAI & QUẢN LÝ: NODE & PRESET LIBRARY BROWSER (preset-library-browser.md)
@project: DARKWORKS | @module: Node & Preset Library Browser (`Task 3.9` — Phase 3) | @status: 🟢 ĐÃ NGHIỆM THU CORE & UI BROWSER (`G1`–`G3` PASS)
@parent_task: `Task 3.9` trong [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md#L113-L115) & [decision-log.md (#38, #39)](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md#L350-L362)
@migration_matrix: [filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md)

> **Mục tiêu:** Thay thế menu thả xuống `📂 Load Preset` chật hẹp hiện tại bằng hệ thống **Node & Preset Library Browser** trực quan (Tìm kiếm real-time, Lọc Category, Favorites, Thumbnail preview thống nhất render qua Node Graph, Quick Search `Tab` trên Canvas, và Kéo-Thả thẳng vào Node Graph / Clip Timeline); đồng thời **chuyển đổi `lumetri_presets` & các hiệu ứng phổ biến từ FilmCraft sang kho `.preset.json` chuẩn `DarkNode`** để chuẩn bị ẩn bảng `Effects` / `Effect Controls` cũ ở Phase 4.

---

## 1. HIỆN TRẠNG NỀN TẢNG & KHOẢNG TRỐNG CẦN XỬ LÝ

### Đã có trong Codebase
- **L0 Preset Schema & Chain (`crates/node-graph-core/src/preset.rs`, `613` dòng):** `NodeGraphPresetDoc` (`name`, `category`, `version`, `description`, `graph`), `save_to_file`, `load_from_file`, `chain_node_graphs` (nối tiếp trước `Final Output`).
- **L5 Built-in Presets (`crates/node-graph/src/preset.rs`, `445` dòng):** 5 Built-in Presets (`News Ticker Banner`, `Audio Waveform Line`, `Spotlight Invert`, `Audio Beat Invert Flash`, `Cinematic Soft Glow`).
- **UI Preset Menu (`crates/ui-egui/src/panels/node_graph_presets.rs`, `490` dòng):** `PresetUiState`, `PresetApplyMode` (`Replace` / `Chain`), thư mục dùng chung `<data_dir>/Node Presets/`, modal `💾 Save Preset`, Import/Export `.preset.json`.
- **Procedural Thumbnail Preview (`crates/render/src/lumetri_presets.rs`, `304` dòng):** Hàm `preview_image(w, h)` (bầu trời hoàng hôn, núi, hồ, dải xám và 6 ô màu chuẩn) cùng 18 `LumetriPreset` chia thành 4 thư mục (`Cinematic`, `Film Emulation`, `Monochrome`, `Technical`).
- **Cơ chế Drag-Drop lên Timeline (`crates/ui-egui/src/panels.rs` & `crates/ui-egui/src/panels/timeline/interact.rs`):** Đã có `DragPayload::Effect` và `effect_drop_preview` xử lý thả hiệu ứng lên Clip Timeline.

### Khoảng trống cần giải quyết (Phạm vi `Task 3.9`)
1. **Menu `📂 Load Preset` không mở rộng được cho 50–200+ Presets:** Chưa có ô tìm kiếm real-time, chưa có bộ lọc Category / Built-in vs User, chưa có Favorites/Recent, và chưa có lưới Thumbnail xem trước.
2. **Chưa có Quick Search trên Canvas:** Chưa bấm `Tab` (hoặc double-click nền trống / nút nhanh) để mở bảng gõ tìm nhanh vừa **Atomic Nodes** vừa **Presets** ngay tại con trỏ chuột (kiểu ComfyUI / Nuke / Blender).
3. **Chưa có Renderer Thumbnail dùng chung cho `NodeGraphDoc`:** `eval_item_graph` trong `crates/render/src/node_graph.rs` hiện là `pub(crate)` và gắn với `Sequence`/`TrackItem`; chưa có hàm public nhẹ để render thumbnail `160×90` của bất kỳ `NodeGraphDoc` nào dựa trên `lumetri_presets::preview_image`.
4. **Chưa chuyển `lumetri_presets` & Micro-Presets FilmCraft sang `DarkNode`:**
   - 18 `lumetri_presets` chưa có bản `.preset.json` / `ColorGrade` tương ứng trong Node Graph Library (trong đó 12/18 preset khớp trực tiếp tham số hiện tại của `DarkNode::ColorGrade`; 6 preset còn lại dùng `look`, `wheel_*` hoặc `curve_*` cần quyết định cách ánh xạ/mở rộng).
   - Thiếu bộ **Micro-Presets** (1–2 Atomic Nodes cài sẵn) cho các hiệu ứng phổ biến của FilmCraft (Gaussian/Directional/Radial Blur, Vignette, Twirl, Mirror, Pixelate, Chromatic Aberration, Pop-In Motion, Ultra Key Pro Starter…).
5. **Chưa kéo-thả được Preset từ Browser sang Canvas hoặc Clip Timeline:** Thiếu `DragPayload` cho Node Graph Preset (`Replace` / `Chain` hoặc `Set on Clip`).

### Kiểm Soát Trần 700 Dòng Trước Khi Đụng Code
| File hiện hữu | Số dòng | Trạng thái | Chiến lược tách module |
| :--- | :---: | :---: | :--- |
| [node_graph.rs (ui-egui)](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs) | `661` | 🟡 Sát trần | **KHÔNG thêm logic Browser vào đây** — chỉ gọi `node_graph_browser::show_drawer(...)` & `show_quick_search(...)` |
| [preset.rs (node-graph-core)](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset.rs) | `613` | 🟢 Cẩn trọng | Tách toàn bộ catalog / built-in micro-presets / search filter sang `crates/node-graph-core/src/preset_library.rs` |
| [node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs) | `490` | 🟢 An toàn | Giữ Save/Export/Import dialog; tách giao diện Browser sang `crates/ui-egui/src/panels/node_graph_browser.rs` |
| [node_graph.rs (render)](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs) | `480` | 🟢 An toàn | Tách hàm render thumbnail sang `crates/render/src/nodes/preview.rs` |
| [node_graph.rs (engine)](file:///mnt/Data/darkworks/crates/engine/src/node_graph.rs) | `661` | 🟡 Sát trần | Nếu thêm lệnh `nodeGraph.chainOnClip` / `applyPreset`, tách vào `crates/engine/src/node_graph_presets.rs` |

---

## 2. KIẾN TRÚC THIẾT KẾ CHI TIẾT

### 2.1. Bố Cục UI Chống Chật Chỗ Cho 200–500+ Presets (Đã Chốt Qua Ska Mockup)
1. **Panel Độc Lập `Nodes & Presets` (`PanelKind::NodeLibrary` — thay dần `Effects` cũ, gắn cạnh `Project` & `Media Browser`):**
   - **Chế độ Hẹp (`< 480px`, lúc đứng cạnh `Project`):** Danh sách 1 cột gọn gồm **Ô Search real-time** + **Category Chips** (`All`, `★ Fav`, `Color`, `Blur & Glow`, `Distort`, `User`) + toggle `Chain / Replace` + hàng mini-thumbnail `66×37` kèm nút `★` và tay nắm kéo `⋮⋮` thả thẳng lên Clip Timeline mà không cần mở `Node Graph`.
   - **Chế độ Rộng (`>= 480px`, khi kéo rộng panel hoặc nhấn `` ` `` Maximize Frame):** Tự bung thành 2 vùng — Sidebar Category bên trái + Lưới Thumbnail Grid tự chia cột `3..6` cột bên phải.
   - **Virtual Scrolling (`ScrollArea::show_rows`):** Chỉ dựng widget cho các hàng đang hiện trong khung nhìn để mượt 60 FPS kể cả khi thư viện có 500+ Presets.
2. **Cửa Sổ `⛶ Browse Gallery` (Pop-out Overlay ~82% Màn Hình):**
   - Bấm nút `⛶ Browse Gallery` từ `Nodes & Presets` hoặc `Node Graph` để mở Gallery lớn duyệt cùng lúc ~20 thumbnail/màn hình (5 cột), có Sidebar Category đầy đủ, Sort/Grid Size (`S / M / L`), `Apply / Chain` và **tự thu gọn khi bắt đầu kéo thả** qua mép cửa sổ để thả xuống Clip Timeline hoặc `Node Graph`.
3. **Quick Search Popup (`Tab` khi focus Node Graph Canvas):**
   - Nhấn `Tab` (khi không gõ text trong ô nhập liệu) bật popup nổi ngay gần con trỏ chuột (hoặc giữa canvas).
   - Gõ từ khóa ➔ hiện đồng thời **Atomic Nodes** (18 nodes) + **Presets** (Built-in + Color + Micro-Presets + User Presets), dùng phím mũi tên `↑`/`↓` + `Enter` (hoặc click) để chèn ngay tại vị trí con trỏ!

### 2.2. Thumbnail Preview Thống Nhất Qua Node Graph (`crates/render`)
- Tái sử dụng trực tiếp **`filmcraft_render::lumetri_presets::preview_image(w, h)`** (và hỗ trợ thêm nền mẫu caro/video tối cho các Preset `TextGenerator` / `ShapeGenerator` / `Blur` / `Keyer` để thumbnail nhìn rõ hiệu ứng alpha/glow).
- Hàm mới ở `crates/render/src/nodes/preview.rs`:
  ```rust
  /// Kết xuất ảnh xem trước cho một `NodeGraphDoc` trên ảnh mẫu `preview_image(w, h)`.
  pub fn preview_node_graph_thumbnail(doc: &NodeGraphDoc, w: usize, h: usize) -> Image
  ```
- **Nguyên tắc thực thi nhẹ (Zero-Lag UI):**
  - Chỉ đánh giá các node cần thiết cho 1 frame tĩnh ở `time_sec = 0.5` (nếu có `TimeDriver` / `AudioReactor` giả lập giá trị mẫu `0.65` để các Preset Audio/Motion như *Audio Beat Flash*, *News Ticker* vẫn hiện hình minh họa rõ ràng thay vì tối đen).
  - Bật `VideoInput` nhận trực tiếp `preview_image(w, h)` làm nguồn đầu vào.
  - **Cache 2 tầng + Disk Cache:** Chỉ hàng đang hiển thị mới render **1–2 thumbnail mới mỗi frame** (lazy queue), lưu cache thô/PNG vào `<data_dir>/Node Presets/.cache/` theo hash nội dung JSON + cache `egui::TextureId` (tối đa ~120 textures trong VRAM) để lần mở sau hiện tức thì không giật 60fps.

### 2.3. Chuyển Đổi Đầy Đủ 18/18 `lumetri_presets` & Đóng Gói Micro-Presets (`crates/node-graph-core`)
1. **Nâng cấp `DarkNode::ColorGrade` chuẩn 18/18 `lumetri_presets` (tương thích ngược `#[serde(default)]`):**
   - **12/18 Presets ánh xạ thẳng 1:1** sang các trường hiện có (`contrast`, `saturation`, `exposure`, `temperature`, `tint`, `highlights`, `shadows`, `whites`, `blacks`, `vibrance`, `faded_film`, `shadow_tint`, `highlight_tint`).
   - **Bổ sung phần Lumetri Advanced vào `DarkNode::ColorGrade` cho 6/18 Presets còn lại (`Silver Retention`, `Warm Negative`, `Cross Processed`, `Sepia Tone`, `Cold Mono`, `Legal Range Squeeze`):**
     - `look: u8` (`0..=8`: None, Teal & Orange, Warm Film, Cool Blue, Bleach Bypass, Faded Matte, Monochrome, Golden Hour, Night) + `look_intensity: f32` (mặc định `100.0`).
     - `wheel_shadows: [f32; 2]`, `wheel_midtones: [f32; 2]`, `wheel_highlights: [f32; 2]`.
     - `curve_luma: Vec<[f32; 2]>`, `curve_red: Vec<[f32; 2]>`, `curve_green: Vec<[f32; 2]>`, `curve_blue: Vec<[f32; 2]>`.
   - **Chạy 100% cả CPU (`apply_color_grade`) lẫn GPU (`node_fx.wgsl` + `gpu_plan.rs`):** Thêm `NodeFxOp::ColorLookWheels` và `NodeFxOp::ColorCurve1D` trong `node_fx.wgsl` để mọi `ColorGrade` Preset (18/18) đều giữ nguyên đường GPU 60 FPS!
2. **Kho Micro-Presets Tích Hợp Sẵn (Built-in FX Presets):**
   - Đóng gói dưới dạng `NodeGraphPresetDoc` (`VideoInput("Auto") -> <Atomic Node(s)> -> Output`) cho các hiệu ứng hay dùng nhất của `Video Effects`:
     - *Blur & Glow:* `Gaussian Soft Blur`, `Directional Speed Blur`, `Radial Zoom Blur`, `Cinematic Bokeh Glow`, `Unsharp Crisp`.
     - *Distort & Stylize:* `Soft Vignette`, `Chromatic Aberration RGB`, `Retro Pixelate`, `Film Noise Grain`, `Liquid Ripple`, `Turbulent Heat`, `Edge Neon Sketch`, `Fisheye Wide`.
     - *Color & Keying:* `Chroma Key Green Pro`, `Luma Key Dark`, `Inverted Negative`, `Warm Vintage Tint`.
     - *Motion & Overlay:* `Smooth Zoom In (Clip01)`, `Audio Bass Beat Shake`, `Lower Third Pill Box`, `News Ticker Banner`.

---

## 3. LỘ TRÌNH THỰC HIỆN THEO ĐỢT (WORK PACKAGES)

### Đợt 3.9A — Nâng Cấp `ColorGrade` 18/18 Lumetri, Lõi Catalog & Render Thumbnail (`node-graph-core` + `render` + `gpu`)
- [x] **A0. Nâng cấp `DarkNode::ColorGrade` chuẩn 18/18 `lumetri_presets` (CPU + GPU):**
  - Bổ sung `look`, `look_intensity`, `wheel_shadows/midtones/highlights`, `curve_luma/red/green/blue` (`#[serde(default)]`) vào `DarkNode::ColorGrade` (`crates/node-graph-core/src/node.rs`) + UI collapsing trong `node_controls_fx.rs`.
  - Hỗ trợ đầy đủ cả CPU (`crates/render/src/nodes/color.rs`) lẫn GPU Compute (`NodeFxOp::ColorLookWheels` & `ColorCurve1D` trong `crates/gpu/src/node_fx.wgsl` + `node_fx.rs` + `gpu_plan.rs`).
- [x] **A1. Tạo `crates/node-graph-core/src/preset_library.rs` (+ `preset_catalog_color.rs`, `preset_catalog_fx.rs`):**
  - Định nghĩa `PresetSource` (`Builtin`, `ColorLook`, `MicroFx`, `User`), `PresetCatalogEntry` (kèm `id`, `name`, `category`, `tags`, `aliases`, `description`, `doc: NodeGraphDoc`).
  - Triển khai bộ lọc tìm kiếm (`matches_query` hỗ trợ tên, tag, alias FilmCraft cũ) và danh sách Category chuẩn.
  - Xây dựng bộ sinh **Micro-Presets** + chuyển đổi đầy đủ **18/18 `lumetri_presets` ➔ `ColorGrade` Presets**.
- [x] **A2. Tạo `crates/render/src/nodes/preview.rs`:**
  - Hiện thực `pub fn preview_node_graph_thumbnail(doc: &NodeGraphDoc, w: usize, h: usize) -> Image` dùng `lumetri_presets::preview_image(w, h)` làm nguồn `VideoInput` và giả lập tín hiệu mẫu cho `TimeDriver` / `AudioReactor`.
  - Bổ sung unit test kiểm chứng **18/18 ColorGrade presets khớp pixel với `lumetri_presets::thumbnail`**, thumbnail không NaN/Inf, và GPU parity.

### Đợt 3.9B — Panel `Nodes & Presets` (Responsive), Pop-out Gallery & Quick Search `Tab` (`ui-egui`)
- [x] **B1. Tạo `crates/ui-egui/src/panels/node_graph_browser.rs` (+ `node_graph_thumb_cache.rs`) & đăng ký `PanelKind::NodeLibrary` (`Nodes & Presets`):**
  - Panel Responsive (gắn cạnh `Project`/`Effects` trong `dock.rs`): Hẹp (`< 480px`) hiện Search + Category Chips + List gọn `68×38` mini-thumb; Rộng (`>= 480px`) tự bung Sidebar Category + Thumbnail Grid nhiều cột.
  - **Pop-out Gallery (`⛶ Gallery`):** Cửa sổ lớn ~84% màn hình duyệt 200–500+ presets với **Virtual Scroll (`ScrollArea::show_rows`)**, Lazy Render (2 thumb/frame) + Disk Cache (`<data_dir>/Node Presets/.cache/`) + `★ Favorites` (`node_preset_prefs.json`).
  - Giữ `node_graph.rs` (`683` dòng) dưới trần `700` dòng.
- [x] **B2. Quick Search Popup (`Tab`) trên Canvas (`node_graph_quick_search.rs`):**
  - Nhấn `Tab` khi con trỏ ở trên Canvas Node Graph để mở popup tìm nhanh cả **18 Atomic Nodes** lẫn **Presets**; hỗ trợ điều hướng `↑`/`↓` + `Enter` chèn ngay tại vị trí con trỏ.

### Đợt 3.9C — Kéo-Thả Từ Library Lên Canvas & Clip Timeline (`ui-egui` + `engine`)
- [x] **C1. Drag & Drop lên Node Graph Canvas:**
  - Kéo Preset từ Library / Gallery thả vào vùng Canvas ➔ tự động `Replace` hoặc `Chain`.
- [x] **C2. Drag & Drop thẳng lên Clip Timeline:**
  - Mở rộng `DragPayload` (`crates/ui-egui/src/panels.rs`) + `effect_drop_preview` (`crates/ui-egui/src/panels/timeline/interact.rs`) để kéo bất kỳ Preset nào từ Library thả trực tiếp lên Clip trên Timeline.
  - Thêm lệnh `nodeGraph.applyPresetToClip` trong `crates/engine/src/node_graph_presets.rs` hỗ trợ `chain: true/false` và Undo `Ctrl+Z`.

---

## 4. KẾ HOẠCH KIỂM THỬ & TIÊU CHÍ NGHIỆM THU (TEST MATRIX)

### Tầng 1: Kiểm thử tự động (Unit & Integration Tests)
- [x] **T1. Catalog & Search Alias (`node-graph-core`):** Tìm kiếm `"lumetri"`, `"monochrome"`, `"vignette"`, `"glow"` đều trả đúng các Preset tương ứng; lọc Category và `Favorites` chính xác.
- [x] **T2. Thumbnail Render Parity (`filmcraft-render`):** `preview_node_graph_thumbnail` chạy được cho cả Built-in (`News Ticker`, `Cinematic Soft Glow`), ColorGrade Presets (18/18 khớp `lumetri_presets`) và Micro-Presets; pixel hữu hạn (`is_finite`), có sai khác rõ rệt với ảnh nền gốc.
- [x] **T3. Chain & Timeline Apply Undo/Redo (`filmcraft-engine`):** Kéo/áp Preset lên Clip đã có hoặc chưa có `node_graph`, kiểm tra `project.json` cập nhật đúng và `Ctrl+Z` hoàn tác sạch sẽ.

### Tầng 2: Kiểm thử thực tế trên GUI (`apps/darkworks`)
- [x] **G1. Library Drawer & Thumbnail Grid:** Kiểm thử trực tiếp trên `darkworks` (sau khi sửa lỗi chia `Rect` trong `node_graph_browser.rs` và gom `💾 Preset`), giao diện `Nodes & Presets` & Gallery hiển thị đủ chiều cao, không cắt thẻ.
- [x] **G2. Quick Search `Tab`:** Rê chuột lên Canvas Node Graph, bấm `Tab`, gõ `"blur"` hoặc `"teal"` ➔ Enter chèn ngay node/preset vào đúng vị trí.
- [x] **G3. Drag-Drop lên Clip Timeline:** Kéo 1 Color Preset hoặc Micro-Preset từ Library thả thẳng lên clip `V1` ➔ Program Monitor đổi hiệu ứng ngay tức thì, trên clip hiện badge `◈`, bấm `Ctrl+Z` hoàn tác được.

### Kiểm toán bắt buộc trước khi kết thúc từng Đợt
```bash
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p darkworks-node-graph-core -p darkworks-node-graph -p filmcraft-render -p filmcraft-engine -p filmcraft-ui-egui
cargo xtask layers
python3 .agents/harness/audit.py
```
