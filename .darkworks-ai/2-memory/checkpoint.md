# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Preset Library Browser | @status: 🟢 Sửa Xong Lỗi UX/UI Browser & Gọn Toolbar `Node Graph`
@session_end: 2026-12-02 | @next_session_focus: Chuyển các Effect cũ của FilmCraft ➔ Preset Effect trên Node Graph (kiểm kê `effect_defs()` vs `preset_catalog_fx.rs`, bổ sung Micro-Presets & kiểm thử `G2`/`G3`)

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** Đã hợp nhất `feature/preset-library-browser` vào `main`; nhánh tiếp theo cho ca sau: `feature/build-preset-library` (đã tạo sẵn từ `main` sạch, chưa push remote).
- **Môi trường:** Linux x86_64, Pure Rust (`wgpu` + `egui` 0.37 + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (2026-12-02 — PASS 100%):**
  - `cargo check --workspace --all-targets`: **PASS** (`25.42s`, 0 errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`17.33s`, 0 warnings, 0 errors).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **PASS** (`Tổng số file kiểm toán: 933`, `Mã nguồn Darkworks đạt chuẩn: 26`, `Cảnh báo Darkworks (> 650 dòng): 0`, `Vi phạm Darkworks (>= 700 dòng): 0`, `Ngoại lệ Upstream / Vendor: 907`).
  - `cargo test -p filmcraft-ui-egui --test it node_graph_browser_ui`: **1 passed; 0 failed** (`0.85s`, chạy sau lần sửa mã `.rs` cuối cùng).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-12-02
- [node_graph_browser.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_browser.rs) (`645` dòng):
  - Thêm `SplitBrowserPane` + `render_sidebar_and_grid` chia 2 vùng `Rect` tường minh cho Sidebar & Grid trong cả `show_panel` và `show_gallery_modal`.
  - Cập nhật `render_virtual_grid` tự cân 1 / 2 / N cột theo `avail_w`, chừa khoảng cho thanh cuộn dọc, đồng bộ `item_spacing` với `ScrollArea::show_rows` và kẹp chữ bằng `with_clip_rect`.
  - Tách `attach_preset_context_menu` dùng chung cho Compact List & Grid; bổ sung `CardAction::DeleteUser` (`🗑 Xóa khỏi thư viện` cho `PresetSource::User`).
- [node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs) (`461` dòng):
  - Bỏ `render_load_preset_menu` trùng lặp; thay bằng `render_preset_actions_menu` (`💾 Preset`: Save, Export, Import, Mở thư mục User Presets, Quét lại).
  - Thêm `delete_user_preset_by_id` xóa an toàn User Preset theo ID `user:<filename>` và làm mới catalog.
- [node_graph.rs (ui-egui)](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs) (`648` dòng):
  - Rút gọn Toolbar: bỏ `📂 Load Preset`, gộp `Save`/`Export`/`Import` vào menu `💾 Preset` ngay cạnh `📚 Gallery`.
- Tài liệu & Guardrail cập nhật: [architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md), [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md), [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md), [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (**#48.5**), [scope-node-graph-ui.md](file:///mnt/Data/darkworks/.agents/rules/scope-node-graph-ui.md), và [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md).

---

## 3. CÁC LỖI ĐÃ GIẢI QUYẾT TRONG PHIÊN (RESOLVED ISSUES)
1. **Khắc phục giao diện `Nodes & Presets` bị co chiều cao còn ~64px và cắt mép thẻ phải:**
   - **RCA:** Ở chế độ rộng (`rect.width() >= 480.0`), `show_panel` bọc Sidebar + Grid vào `ui.horizontal(...)`, vốn khởi tạo chiều cao khả dụng ban đầu bằng `spacing().interact_size.y` (~18px) khiến `ScrollArea::vertical()` bị kẹp xuống `min_scrolled_size.y` (`64px`); đồng thời `render_virtual_grid` ép `.max(2)` cột với `cw = 210px` dù độ rộng lưới thực tế nhỏ hơn `430px`.
   - **Fix:** Chia `body_rect` bằng `render_sidebar_and_grid` (`ui.new_child(UiBuilder::new().max_rect(...))`), tự co cột theo `avail_w`, và cắt tràn tên trong card bằng `with_clip_rect`. Người Dùng đã kiểm tra trực tiếp trên app và xác nhận ổn định (`G1` đạt).
2. **Dọn gọn Toolbar `Node Graph` trùng lặp với Preset Browser:**
   - **Fix:** Bỏ nút `📂 Load Preset` (đã có `Nodes & Presets`, `📚 Gallery`, `Tab` Quick Search thay thế), gom thao tác file vào menu `💾 Preset`, và chuyển tính năng xóa User Preset vào menu chuột phải của Browser/Gallery.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Kiểm kê & Chuyển đổi toàn bộ Effect cũ của FilmCraft ➔ Preset Effect trên Node Graph:**
  - Đối chiếu danh sách `effect_defs()` (`crates/project`) với các Atomic Nodes (`node-graph-core` / `render`) và kho `preset_catalog_fx.rs` hiện có (~26 Micro-Presets).
  - Xác định các Video Effects / Transitions / Stylize còn thiếu từ FilmCraft, kiểm tra thông số Node tương ứng (`ColorGrade`, `BlurSharpen`, `DistortLens`, `Keyer`, `Transform2D`, `CropMask`, `Blend`, `Transition`), bổ sung Micro-Presets + alias tìm kiếm + parity CPU/GPU & unit tests.
- [ ] **2. Chốt nốt nghiệm thu GUI `Task 3.9` (`G2`–`G3` trong [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md#L118-L121)) & Merge nhánh:**
  - Test nhanh `Tab` Quick Search (`G2`) và Drag-Drop Preset lên Clip Timeline (`G3`).
  - Merge `feature/preset-library-browser` về `main` khi Giám Đốc duyệt.
