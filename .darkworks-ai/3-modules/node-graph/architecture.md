# MODULE KIẾN TRÚC: NODE GRAPH & GPU COMPOSITOR (node-graph/architecture.md)
@crate: `crates/node-graph-core` (L0) + `crates/node-graph` (L5) + `crates/render/src/node_graph.rs` & `nodes/` (L2) + `crates/gpu/src/{node_fx.rs, node_fx.wgsl, custom_wgsl.rs}` (L3)
@engine: egui_snarl + wgpu + crates/text | @status: 🟢 Nghiệm Thu Tầng A (73 Presets, Preset Packs, Auto-Fit Group & Transition FX) — Sẵn Sàng Đợt 2 Tầng B1

## 1. VAI TRÒ & TRÁCH NHIỆM
Đây là trái tim đồ họa phân biệt Darkworks với FilmCraft và Premiere truyền thống. Module này thay thế hoàn toàn danh sách tuyến tính `Vec<EffectInstance>` bằng mạng lưới đồ thị có hướng không chu trình (Directed Acyclic Graph - DAG), hỗ trợ các container đóng gói (Black Node), trạm tự động hóa quy trình (Action Node), công cụ tổ chức canvas ComfyUI Style, và khả năng mở rộng vô hạn qua Code Node (Custom WGSL JIT Shader).

## 2. KIẾN TRÚC & NGUYÊN LÝ HOẠT ĐỘNG
- **Node Graph UI:** Sử dụng `egui_snarl` để render bảng nối dây trực quan (zoom & pan vô cực, kéo dây Bézier, ghim sockets, đổi thông số).
- **Socket & Data Routing:**
  - Socket Hình ảnh (🔵 Xanh lam): truyền `wgpu::Texture` (RGBA8, Zero-copy GPU).
  - Socket Âm thanh (🟢 Xanh lá): truyền giá trị biên độ sóng âm `f32` (RMS Peak / Pitch từ `crates/audio-dsp`).
  - Socket Thông số (🟡 Vàng): truyền `f32`, `Vec2`, `Color` (dùng cho Scale, Position, Opacity, Procedural Motion).
  - Socket Luồng lệnh (🟣 Tím): kích hoạt luồng tự động hóa của Action Node.
  - Tương thích tín hiệu `NodeDataType::AudioFloat` có thể nối vào `NodeDataType::Scalar` để lái chuyển động procedural theo nhạc.

- **Hệ Sinh Thái 18 Versatile Atomic Nodes Bản Đầy Đủ (Gom Trọn 93 Shaders Cũ):**
  1. `VideoInput`: Lấy texture khung hình video từ `Auto (Clip)`, `All Below`, hoặc track tường minh `V1`, `V2`, `V3`, `V4` (hỗ trợ cả FX Clip có giới hạn `MAX_VIDEO_INPUT_DEPTH = 4` chống lặp).
  2. `TextGenerator`: Sinh chữ động có alpha (`font_size`, `font_family` ComboBox từ `filmcraft_text`, `bold`, `italic`, `align`, `position`, `tracking`, `line_spacing`, `stroke_width` + `stroke_color`, và socket `Pos Mod (Vec2)`).
  3. `ShapeGenerator`: Vẽ hình khối chữ nhật bo góc, hình tròn, Solid Matte kèm `position`, `stroke_width` + `stroke_color`, `feather` (làm mềm viền Mask), và socket `Pos Mod (Vec2)`.
  4. `TimeDriver`: Bộ đếm thời gian (`Linear`, `SineLoop`, `PingPong`, `Clip01`), hiển thị & đồng bộ 2 chiều `Duration (s)` ↔ `Speed` cho các mode theo giây, và chuẩn hóa `0.0..=1.0` theo `item.duration` qua `DagEvaluator::evaluate_signals_for_clip` khi chọn `Clip 0→1`; xuất cả `Time Value (Scalar)` lẫn `Vec2 Out (Vec2)`.
  5. `ColorGrade`: Chỉnh sáng/màu cơ bản (`exposure` + socket `Exp Mod`, `contrast`, `saturation`, `temperature`, `tint`, `gamma`, `tint_color`/`tint_amount`), `Invert Colors`, `Black & White`, và bộ Lumetri mở rộng (`highlights`, `shadows`, `whites`, `blacks`, `vibrance`, `faded_film`, `shadow_tint`, `highlight_tint`).
  6. `BlurSharpen`: Gom 6 thuật toán (`Gaussian`, `Box`, `Directional`, `BokehBloom`, `UnsharpMask`, `RadialZoom` — nay chạy GPU via `NodeFxOp::RadialZoom`) kèm `radius` + socket `Radius Mod (Scalar)`, `dimensions` (`Both`/`Horizontal`/`Vertical`), `repeat_edge`, `bokeh_sides` (Polygon shape 0..8), `center [X, Y]`, `angle_deg`, `highlight_boost`, `threshold`.
  7. `DistortLens`: Gom 13 hiệu ứng — cả 9 chế độ trước đây chạy CPU (`Pixelate`, `ChromaticAberration`, `RippleWave`, `FishEye`, `LensDistortion`, `Twirl`, `FindEdges`, `NoiseGrain`, `TurbulentDisplace`) nay chạy 100% GPU via `node_fx.wgsl`, cùng 4 chế độ gốc (`Vignette`, `Mirror`, `Offset`, `Posterize`); UI trong `node_controls_fx.rs` tự động ẩn các ô không liên quan theo từng chế độ.
  8. `Keyer` (`Ultra Keyer` Pro): Hỗ trợ 2 chế độ (`ChromaKey` Y'CbCr Bt.709 3-pass `Matte -> Choke -> Finish` / `LumaKey` Luminance threshold/cutoff), 3 chế độ output (`Composite`, `AlphaChannel`, `ColorChannel`), đầy đủ bộ lọc (`Pedestal`, `Highlight`, `Shadow`, `Choke`, `Soften`, `Matte Contrast`, `Invert Matte`, `Desaturate`, `Spill Luma`), pin `Garbage Matte` (in pin 1) + `Matte Out` (out pin 1), và **Shared Eyedropper** hút màu trực tiếp trên Program Monitor (kèm auto-bypass tức thì).
  9. `Transform2D`: Zoom (`Scale X/Y` + checkbox `Uniform` khóa `X = Y`), `Pan`, `Rotate`, `Skew` / `Skew Axis`, `Anchor`, `Opacity`, `[Flip H]`, `[Flip V]`; chạy **100% GPU** kể cả khi `|Scale| < 0.5` (`NodeFxOp::ResampleArea` siêu lấy mẫu `2×2..8×8`) hoặc nối `Scale Mod`.
  10. `CropMask`: Cắt xén 4 cạnh và làm mềm viền `feather` *(đã quy hoạch nâng cấp Cách 1 trong Phase 4 `Task 4.7`: thêm `Bezier / Pen Mask` nối `masks.rs` & `mask.wgsl` + `Matte Out`)*.
  11. `Blend`: Trộn 2 lớp hình ảnh với đầy đủ 27 chế độ hòa trộn của `filmcraft_render::Blend` (`BlendMode::ALL`, giữ `Add` tương thích ngược) và 3 cổng `Background`, `Foreground`, `Mask`; hỗ trợ pass-through / `AlphaAdjust` trên GPU khi nối 1 đầu.
  12. `Transition`: Chuyển cảnh 8 kiểu (`CrossDissolve`, `LinearWipe`, `Slide`, `Iris`, `ZoomPush`, `DipBlack`, `DipWhite`, `BlurDissolve`) kèm `direction`, `progress`, `feather`; dùng chung động cơ `crate::transitions::apply_scaled` của FilmCraft (`film_dissolve`, `linear_wipe`, `push`, `iris_round`, `motion_camera`, `dip_to_color`, `blur_dissolve`), hỗ trợ cả 2 clip gối đầu lẫn 1 clip chuyển sang đen. Kết hợp `NodeGraphDoc::overlay_hint()` trong `createOverlayClip` để tự động căn độ dài/vị trí FX Clip theo `Mark In/Out` > `TimeDriver` > vùng giao nhau (`Overlap`) > mặc định `2.0s`.
  13. `AudioReactor`: Đọc RMS/Envelope nhân quả (`Smooth` điều khiển Attack, `Decay` điều khiển đuôi thả mượt, không phồng trước nhịp trống) theo dải tần (`SubBass`, `Bass`, `LowMid`, `HighMid`, `Treble`, `MasterPeak`) từ `Master Mix`, `Linked Audio` hoặc track `A1..A4`. Hỗ trợ `Threshold` (ngưỡng cắt beat), `Offset` (giữ nền `1.0` cho `Transform2D -> Scale Mod`), chế độ `Shake (± Oscillate)` cho `Vec2 Out` (pin `1`), và chân thứ 3 `Shake Out` (`Scalar`, pin `2`) đọc qua `pin_scalar_outputs` để lái `Rot Mod` đồng thời; đồng thời export `mono_rms_peak` & `linear_rms_to_db` trong `crates/render/src/nodes.rs` làm nền cho `Auto Cut Silence` thuần RMS/dB sau này.
  14. `ActionNode`: Đã có nút `[ ▶ RUN WORKFLOW ]` gọi `nodeGraph.applyScope` (`Session::execute`, hoàn tác `Ctrl + Z`). Toàn bộ hướng mở rộng **Timeline CRUD + `Auto Cut Silence` (RMS/dB) + `Workflow / Automation Graph` tách biệt (`.workflow.json`)** đã được quy hoạch chuyển sang **Phase 5 (`Task 5.1`, `Task 5.6`)** tại [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md) để `Node Graph` Phase 3 tập trung 100% vào Effect/VFX.
  15. `BlackNode`: Đã có khung dữ liệu `DarkNode::BlackNode` + prototype `BlackNodeSubgraph` (`compound.rs`); phần `Dynamic ExposedPort`, Collapse/Unpack 2 chiều, Drill-down & GPU Flatten đã được quy hoạch sang **Phase 7 (`Task 7.3` — Sau Production)** tại [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md).
  16. `CustomWgsl`: Nhúng khung soạn code WGSL (kèm mẫu `fn fs_main` mặc định từ menu), wgpu JIT-compile < 2ms, tự động parse reflection biến `uniform`.
  17. `StickyNote`: Tấm thẻ ghi chú văn bản dán trên canvas.
  18. `Reroute`: Nút chấm tròn hỗ trợ đổi kiểu `Any`/`Texture`/`Scalar`/`Vec2`/`AudioFloat` trực tiếp để bẻ góc mọi dây tín hiệu; `DarkworksViewer::connect` kiểm tra hợp lệ qua `NodeDataType::can_connect_to`.
  19. `Output`: Khung hình kết xuất cuối cùng đẩy ra Viewport.

- **Kho 5 Built-in Presets Mẫu Cốt Lõi:**
  1. `News Ticker Banner`: Shape bo góc + Text tiêu đề + TimeDriver cuộn ngang + Blend.
  2. `Continuous Audio Waveform Line`: Shape line 4px + Distort wave + AudioReactor + TimeDriver + Blend Screen (đường sóng nhạc 60 FPS).
  3. `Spotlight Invert`: VideoIn + Solid trắng + Shape circle mask + Blend difference.
  4. `Audio Beat Invert Flash`: VideoIn + Solid trắng + AudioReactor bass + Blend difference.
  5. `Cinematic Soft Glow`: VideoIn + Blur Bokeh bloom + Blend screen.

- **Tổ Chức Canvas ComfyUI Style & Visual Groups (Backdrop Boxes):**
  - Cấu trúc `VisualGroup`: Lưu id, title, min/max tọa độ, mã màu RGBA, và cờ trạng thái `is_locked`.
  - Các hàm tiện ích: `header_rect()` (thanh tiêu đề kéo thả 30px trên cùng), `resize_rect()` (tay cầm góc dưới phải 20x20px), `contains_node()` (kiểm tra node thuộc vùng nhóm), `default_color(idx)` (xoay vòng bảng màu 6 màu ComfyUI dịu mắt), `auto_fit()` / `fit_exact_rects()` (tự động co/dãn khung ôm khít các Node con dùng `Rect` Graph-Space thực tế thu thập qua `DarkworksViewer::final_node_rect` trong `viewer.rs` & `node_rects` trong `node_graph.rs`), `toggle_lock()` (khóa/mở khóa vị trí chống kéo lệch).
  - Tự động bọc Visual Group khi nạp/nối Preset: `ensure_preset_visual_group` & `chain_node_graphs_with_label` (`crates/node-graph-core/src/preset.rs`) tự tạo `VisualGroupDoc` mang tên Preset (xoay vòng 6 màu ComfyUI khi `Chain`) cho mọi Preset chưa có `groups`, kết hợp `apply_pending_group_fits` (`node_graph_groups.rs`) căn lại theo kích thước thật ngay sau frame đầu tiên.
  - Phím tắt `Ctrl + G`: Tự động tính Bounding Box bao quanh các Node đang chọn (+35px padding) và tạo Visual Group mới kèm tên mặc định `Group {N}`.
  - Phím tắt `Ctrl + Shift + G`: Rã nhóm nhanh (hủy khung nhóm nhưng giữ nguyên toàn bộ Node và dây nối bên trong).
  - Tương tác kéo thả trên Canvas: Nhấp kéo Header Bar di chuyển đồng bộ cả Group và toàn bộ Node thành viên bên trong; kéo Resize Grip góc dưới phải mở rộng/thu hẹp khung Group mà không dịch chuyển node. Khóa panning nền canvas khi đang kéo group.
  - Inline Rename (`F2` hoặc Nhấp đúp Header): Cho phép gõ đổi tên trực tiếp trên thanh tiêu đề của Group.
  - Context Menu Chuột Phải: Chuột phải vào Header Bar hiện menu: Đổi tên, Bảng màu 6 màu ComfyUI, Auto-Fit, Khóa/Mở khóa vị trí, Rã nhóm (Ungroup), Xóa sạch cụm.
  - Đồng bộ Phím Xóa Toàn Cục (`Delete` / `Backspace`): Tự động gán tiêu điểm `app.ui.focused = PanelKind::NodeGraph` khi tương tác canvas; hàm `delete_selected_or_hovered` và `has_selection` cho phép xóa hàng loạt các node đang chọn hoặc group đang hover, kết nối trực tiếp với bộ điều phối phím tắt `keys.rs`. Bổ sung nút `🗑 Delete` trực quan trên thanh toolbar.
  - Ngăn Xếp Lịch Sử Hoàn Tác / Làm Lại (`Undo` / `Redo`): Cấu trúc `GraphHistory` & `GraphSnapshot` (`crates/node-graph/src/history.rs`) lưu tối đa 50 bước, tự động chụp snapshot trước mọi thao tác sửa đổi (`Delete`, `node_to_remove`, `Ctrl + G`, `Ctrl + Shift + G`, `Clear All`, `Load Preset`); kết nối phím tắt `Ctrl + Z` và `Ctrl + Y` / `Ctrl + Shift + Z`, bổ sung 2 nút `↶ Undo` và `↷ Redo` trên thanh toolbar. Khắc phục triệt để lỗi mất snapshot khi xóa bằng cách vô hiệu hóa cơ chế xóa ngầm tự phát của `vendor/egui-snarl`, khóa cứng `snarl_canvas_id` với `SnarlWidget::new().id(...)` và tiêu thụ sự kiện phím `consume_key` cho `Ctrl + Delete` / `Ctrl + Backspace`.
  - Phân hệ độc lập: `crates/ui-egui/src/panels/node_graph_groups.rs`, `crates/ui-egui/src/panels/node_graph_menus.rs`, và cầu nối Timeline `crates/ui-egui/src/panels/node_graph_bridge.rs` (hỗ trợ `Apply to Clip`, `Add as FX Clip`, tách sang chế độ Nháp `📝 New Graph (Nháp)` chống live-sync ghi đè clip cũ, `🗑 Gỡ khỏi Clip`, `ActionNode` scope execution).
  - Bố cục điều khiển dọc gọn (`max_width(195.0)`) trong `crates/node-graph/src/node_controls.rs` tích hợp `ComboBox` cho `Blend`, `ShapeGenerator`, `AudioReactor`, `ActionNode` và Color Picker trực tiếp trên node.
  - Lộ trình mở rộng chi tiết xem tại `visual_group_ux_specs.md`.

- **Phân Hệ Lưu / Xuất / Nhập `.preset.json` (`crates/node-graph-core/src/preset.rs` & `crates/ui-egui/src/panels/node_graph_presets.rs`):**
  - `NodeGraphPresetDoc`: Lưu metadata (`id`, `name`, `category`, `pack`, `version`, `description`, `aliases`) + trọn vẹn `NodeGraphDoc` (`nodes`, `pos`, `custom_title`, `wires`, `groups`), giữ tương thích ngược preset cũ.
  - Thư mục User Presets & Packs dùng chung mọi project tại `<data_dir>/Node Presets/`: `scan_user_presets_recursive` quét đệ quy các thư mục con (ví dụ `TikTok Pack/*.preset.json`), tự nhận tên thư mục làm `pack` nếu chưa khai báo, và xóa an toàn qua `delete_user_preset_by_id` (`user:<rel_path>`).
  - Hỗ trợ `chain_node_graphs` cho 2 chế độ áp Preset: **Thay thế (Replace)** hoặc **Nối tiếp trước `Final Output` (Chain)**.
  - Toolbar `Node Graph` dùng `📚 Gallery` + menu gọn `💾 Preset` (`render_preset_actions_menu`: Save, Export, Import, mở thư mục, quét lại); bỏ menu `📂 Load Preset` trùng lặp.
- **Node & Preset Library Browser, Quick Search & Thumbnail Parity (`Task 3.9`):**
  - **18/18 `lumetri_presets` ➔ `DarkNode::ColorGrade` (CPU + GPU):** Mở rộng `ColorGrade` (`#[serde(default)]` tương thích ngược) thêm `look`, `look_intensity`, `wheel_shadows/midtones/highlights`, `curve_luma/red/green/blue`, và 2 Compute ops `NodeFxOp::ColorLookWheels` + `ColorCurve1D` trong `node_fx.wgsl` (`631d`).
  - **Catalog JSON L0 (`assets/presets/` + `crates/node-graph-core/build.rs`):** Toàn bộ `73` System Presets (`5` Built-in + `18` ColorLook + `50` Micro-FX & Transitions gồm cả bộ Tầng A) lưu dưới dạng từng file `.preset.json` độc lập trong `assets/presets/<category>/` và nhúng lúc biên dịch qua `build.rs` (`59d`) + `preset_library.rs` (`270d`, hỗ trợ `matches_query` theo tên, tag, pack, alias FilmCraft cũ). `preset_catalog_color.rs` (`9d`), `preset_catalog_fx.rs` (`9d`) và `crates/node-graph/src/preset.rs` (`109d`) chỉ còn làm bộ lọc/wrapper gọn nhẹ.
  - **Renderer & `Transition` Input Routing (`crates/render/src/node_graph.rs`, `nodes/signals.rs`, `nodes/gpu_plan.rs`):** `preview_node_graph_thumbnail` (`preview.rs`, `126d`) dựng ảnh thumbnail thống nhất từ `lumetri_presets::preview_image(w, h)`. `resolve_video_input` (`signals.rs`, `678d`) bỏ fallback `.or(clip_image)` ở `All Below`, tách riêng `V1`/`V2` khi `FX Clip` dùng đồ thị 2 đầu vào (`All Below` + `Auto`, như `Transition`), giữ `Auto` fallback sang `below_image` cho filter 1 đầu vào, và `graph_replaces_below` (`gpu_plan.rs`, `392d`) hỗ trợ cả `DarkNode::Transition`.
  - **Engine Apply/Chain (`crates/engine/src/node_graph_presets.rs`, `152d`):** Lệnh `nodeGraph.applyPresetToClip` hỗ trợ `chain` (`true/false`), tự bọc Visual Group qua `ensure_preset_visual_group` / `chain_node_graphs_with_label` và Undo/Redo `Ctrl+Z`.
  - **UI Responsive Library, Pop-out Gallery & Quick Search (`crates/ui-egui/src/panels/`):** `node_graph_browser.rs` (`645d`, `PanelKind::NodeLibrary` hẹp 1 cột `< 480px` / rộng 2 vùng chia `Rect` tường minh qua `render_sidebar_and_grid` + tự cân cột trong `render_virtual_grid`, Pop-out Gallery Virtual Scroll `ScrollArea::show_rows`, `🗑 Xóa khỏi thư viện` cho `PresetSource::User`), `node_graph_thumb_cache.rs` (`210d`, lazy render tối đa 2 thumb/frame, PNG disk cache `<data_dir>/Node Presets/.cache/`, `node_preset_prefs.json`, dùng `collect_all_presets_with_state` khi đang giữ khóa `NodeGraphState` để tránh tự deadlock), `node_graph_quick_search.rs` (`365d`, bấm `Tab` trên Canvas tìm cả 18 Atomic Nodes lẫn Presets), và `DragPayload` thả Preset trực tiếp lên Canvas hoặc Clip Timeline (`timeline/interact.rs`).
- **Bố Cục UI & Render Nodes (`node_controls.rs`, `crates/render/src/`):**
  - `render_node_body` dùng `ui.vertical` (`set_max_width(210.0)`) khắc phục triệt để xung đột `Layout::left_to_right` của `egui_snarl`.
  - FX Clip (`AdjustmentLayer`) trong `crates/render/src/lib.rs` phân biệt đồ thị có `VideoInput` (`canvas.set(adj)`) và đồ thị overlay không có `VideoInput` (`blend::composite` đè lên `below`).
  - `crates/render/src/nodes/signals.rs` xử lý `resolve_video_input`, `compute_audio_rms_map` và các hàm `modulated_*`.

- **Topological DAG Evaluator & Cycle Proof:**
  - Thuật toán Kahn's Algorithm sắp xếp thứ tự thực thi và phát hiện vòng lặp `DagError::CycleDetected`.
  - Hàm `evaluate_signals()` tính toán luồng số thực thời gian thực.

## 3. CẤU TRÚC PHÂN TẦNG SOURCE CODE
```text
crates/node-graph-core/    # Layer 0 (không egui): build.rs (59d), doc.rs, evaluator.rs, node.rs, node_fx_types.rs, preset.rs (540d), preset_tests.rs (194d), preset_library.rs (270d), preset_catalog_color.rs (9d), preset_catalog_fx.rs (9d), wgsl_parser.rs
assets/presets/            # 73 System Presets (.preset.json): builtin/, color-grade/, color-fx/, blur-glow/, distort-stylize/, keyer-matte/, transform-motion/, overlay-text/, transitions/, audio-fx/
crates/node-graph/         # Layer 5 (egui_snarl UI): doc.rs, node_controls.rs, node_controls_fx.rs, viewer.rs (618d), preset.rs (109d), history.rs, group.rs (210d)
crates/render/src/
├── node_graph.rs          # DAG execution dispatcher (530d)
├── node_graph_tests.rs    # Unit tests (569d — gồm Linear Wipe single clip & FX overlay)
└── nodes/
    ├── gpu_plan.rs        # Graph planner/scheduler (392d)
    ├── gpu_plan_tests.rs  # Unit tests cho GPU planner
    ├── preview.rs         # preview_node_graph_thumbnail thống nhất cho Preset Browser (126d)
    ├── node_fx_ops.rs     # NodeFxOp + CPU parity (gồm ResampleArea, ColorLookWheels, ColorCurve1D)
    ├── node_fx_distort_cpu.rs # CPU parity helpers cho distort & resample_area_cpu
    ├── color.rs           # ColorGrade (18/18 Lumetri) & Keyer (CPU + push_*_gpu_op)
    ├── blur_distort.rs    # BlurSharpen & DistortLens (CPU + push_*_gpu_ops)
    ├── transform_blend.rs # Transform2D (Resample/ResampleArea/Skew), CropMask, Blend, Transition -> FilmCraft apply_scaled
    └── shape.rs / text.rs / signals.rs (678d)
crates/gpu/src/            # node_fx.rs (218d) + node_fx.wgsl (631d), fx.rs + fx.wgsl, custom_wgsl.rs
crates/engine/src/node_graph.rs & node_graph_presets.rs (152d) # Lệnh Session::execute (nodeGraph.*, nodeGraph.applyPresetToClip)
crates/ui-egui/src/panels/ # node_graph.rs (635d), node_graph_groups.rs (495d), node_graph_browser.rs (645d), node_graph_thumb_cache.rs (210d), node_graph_quick_search.rs (365d), node_graph_bridge.rs (401d), node_graph_presets.rs (518d), monitor.rs (Shared Eyedropper)
```
