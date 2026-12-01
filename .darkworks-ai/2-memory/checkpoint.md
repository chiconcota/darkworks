# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Preset Library Browser | @status: 🟡 Hoàn Thành Core `Task 3.9` + Sửa Deadlock Khởi Động — Chờ Test GUI
@session_end: 2026-12-01 | @next_session_focus: Test GUI `Task 3.9` (`Nodes & Presets`, `⛶ Gallery`, `Tab` Quick Search, Drag-Drop lên Clip Timeline) trên nhánh `feature/preset-library-browser`

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `feature/preset-library-browser` (tạo từ `main` `00c7f0a`, commit local cuối phiên theo yêu cầu Người Dùng, **chưa push remote**).
- **Môi trường:** Linux x86_64, Vulkan (`AMD Radeon Graphics RADV RENOIR`) / VA-API, Pure Rust (`wgpu` + `egui` + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (2026-12-01 — PASS 100%):**
  - `cargo check --workspace --all-targets`: **PASS** (`30.73s`, 0 errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`9.21s`, 0 warnings, 0 errors).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **PASS** (`Tổng số file kiểm toán: 933`, `Mã nguồn Darkworks đạt chuẩn: 26`, `Cảnh báo Darkworks (> 650 dòng): 0`, `Vi phạm Darkworks (>= 700 dòng): 0`, `Ngoại lệ Upstream / Vendor: 907`).
  - `cargo test -p filmcraft-ui-egui --test it node_graph_browser_ui`: **1 passed; 0 failed** (`0.45s`, trước bước cập nhật tài liệu cuối phiên; mã `.rs` không đổi thêm sau lần test này).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-12-01

### Lõi Catalog & ColorGrade 18/18 (`node-graph-core`, `node-graph`, `gpu`, `render`)
- [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs), [node_fx_types.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node_fx_types.rs), [preset.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset.rs), [lib.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/lib.rs): Nâng cấp `DarkNode::ColorGrade` chuẩn **18/18 `lumetri_presets`** (`look`, `look_intensity`, `wheel_shadows/midtones/highlights`, `curve_luma/red/green/blue`).
- [preset_library.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_library.rs) *(mới)*, [preset_catalog_color.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_color.rs) *(mới)*, [preset_catalog_fx.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_fx.rs) *(mới)*: Catalog L0 (`PresetSource`, `LibraryCategory`, `PresetCatalogEntry`, 18 ColorLook presets, Micro-Presets & tìm kiếm theo alias).
- [node_fx.rs](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.rs) & [node_fx.wgsl](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.wgsl): Thêm GPU Compute ops `ColorLookWheels` & `ColorCurve1D`.
- [color.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/color.rs), [node_fx_ops.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/node_fx_ops.rs), [node_graph.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs), [nodes.rs](file:///mnt/Data/darkworks/crates/render/src/nodes.rs), [node_graph_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tests.rs): Parity CPU/GPU cho `ColorGrade` 18/18.
- [preview.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/preview.rs) *(mới)*: Hàm `preview_node_graph_thumbnail` dựng ảnh xem trước thống nhất từ `lumetri_presets::preview_image`.
- [node.rs (node-graph)](file:///mnt/Data/darkworks/crates/node-graph/src/node.rs), [node_controls_fx.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls_fx.rs), [graph_tests.rs](file:///mnt/Data/darkworks/crates/node-graph/tests/graph_tests.rs): UI điều khiển mở rộng cho `ColorGrade` Lumetri & test đồng bộ.

### Engine & Giao Diện Browser / Quick Search / Timeline Drop (`engine`, `ui-egui`)
- [node_graph_presets.rs (engine)](file:///mnt/Data/darkworks/crates/engine/src/node_graph_presets.rs) *(mới)*, [node_graph.rs (engine)](file:///mnt/Data/darkworks/crates/engine/src/node_graph.rs), [lib.rs (engine)](file:///mnt/Data/darkworks/crates/engine/src/lib.rs): Thêm lệnh `nodeGraph.applyPresetToClip` hỗ trợ `Replace`/`Chain` và Undo `Ctrl+Z`.
- [node_graph_browser.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_browser.rs) *(mới)* & [node_graph_thumb_cache.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_thumb_cache.rs) *(mới)*: Panel `PanelKind::NodeLibrary` responsive (`< 480px` list / `>= 480px` sidebar + grid), Pop-out Gallery Virtual Scroll, PNG Disk Cache, Favorites/Recent và `collect_all_presets_with_state`.
- [node_graph_quick_search.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_quick_search.rs) *(mới)*: Popup `Tab` Quick Search chèn nhanh Atomic Nodes & Presets ngay tại con trỏ.
- [node_graph.rs (ui-egui)](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs), [dock.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/dock.rs), [panels.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels.rs), [frame.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/app/frame.rs), [interact.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/timeline/interact.rs): Đăng ký `PanelKind::NodeLibrary`, `DragPayload` kéo-thả Preset lên Canvas & Clip Timeline.
- [node_graph_browser_ui.rs](file:///mnt/Data/darkworks/crates/ui-egui/tests/it/node_graph_browser_ui.rs) *(mới)* & [main.rs (it)](file:///mnt/Data/darkworks/crates/ui-egui/tests/it/main.rs): Test hồi quy `node_graph_and_preset_library_render_without_deadlock`.

### Hồ Sơ Tài Liệu (`.darkworks-ai/`)
- [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md) *(mới)* & [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md): Kế hoạch chi tiết & tiến độ `Task 3.9` (Đợt A, B, C và T1–T3 đã hoàn tất; chờ G1–G3 GUI).
- [architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md), [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (**Quyết định #48**), [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md), và [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md).

---

## 3. CÁC LỖI ĐÃ GIẢI QUYẾT TRONG PHIÊN (RESOLVED ISSUES)
1. **Sửa lỗi `cargo run --bin darkworks` biên dịch xong nhưng không bật cửa sổ (Self-Deadlock Mutex khung đầu tiên):**
   - **RCA:** Khi workspace mở sẵn panel `NodeGraph` lúc khởi động, `node_graph::show` khóa `state_arc: Arc<Mutex<NodeGraphState>>` (`std::sync::Mutex`), rồi trong lúc vẫn giữ khóa lại gọi `node_graph_browser::collect_all_presets(app, ui.ctx())` ➔ gọi `node_graph::with_state` ➔ cố `lock()` lại chính `state_arc` trên luồng chính gây tự deadlock trước khi present khung hình đầu tiên (tiến trình cũ PID `96405` đã được dừng sạch).
   - **Fix & Khóa hồi quy:** Tách `collect_all_presets_with_state(app, ng: &mut NodeGraphState)` trong [node_graph_thumb_cache.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_thumb_cache.rs), truyền thẳng `state` đang khóa từ [node_graph.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs), và thêm test hồi quy `node_graph_and_preset_library_render_without_deadlock` trong [node_graph_browser_ui.rs](file:///mnt/Data/darkworks/crates/ui-egui/tests/it/node_graph_browser_ui.rs) (dùng `.allow_missing_glyphs()` do glyph emoji `"🟩"` của `ShapeGenerator`).

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Chạy ứng dụng & Nghiệm thu GUI `Task 3.9` (`G1`–`G3` trong [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md#L118-L121)):**
  - Chạy `cargo run --bin darkworks`, mở `Nodes & Presets`, kiểm tra chuyển đổi hẹp/rộng, Pop-out Gallery (`⛶ Gallery`), PNG thumbnail 18/18 ColorGrade + Micro-Presets, và `★ Favorites` lưu bền vững.
  - Rê chuột vào Canvas `NodeGraph`, bấm `Tab` để kiểm tra Quick Search (tìm & chèn nhanh Node + Preset).
  - Kéo-thả Preset từ `Nodes & Presets` / Gallery thẳng lên Canvas hoặc Clip trên Timeline (`Chain`/`Replace`, kiểm tra badge `◈` & `Ctrl+Z`).
- [ ] **2. Chốt nghiệm thu `Task 3.9` & Merge nhánh (khi Người Dùng hài lòng kết quả test):**
  - Đánh dấu hoàn tất `G1`–`G3` & `Task 3.9` trong `preset-library-browser.md` / `master-plan-a-z.md`, merge `feature/preset-library-browser` về `main` khi Giám Đốc duyệt, rồi chuyển sang **Phase 4** (Vello Canvas 2D, Keyframe & ẩn `Effects` cũ).
