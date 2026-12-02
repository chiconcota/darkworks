---
trigger: glob
globs: **/crates/node-graph/**, **/crates/ui-egui/**, **/vendor/egui-snarl/**
---
# SCOPED GUARDRAILS: NODE GRAPH & UI (`crates/node-graph`, `crates/ui-egui`)

- **Bố cục `egui_snarl::show_body`:** `vendor/egui-snarl` khởi tạo `body_ui` với `Layout::left_to_right`; luôn bọc gốc `render_node_body` bằng `ui.vertical(...)` để widget không xếp ngang đè chữ.
- **Kiểm soát Undo khi xóa trên Snarl:** Không để thư viện `vendor/` tự xử lý `Delete`/`Backspace` bỏ qua `push_undo()`. Giữ 100% vòng đời xóa tại Darkworks và khóa cố định `SnarlWidget::new().id(...)` để đọc đúng vùng chọn.
- **Font tiếng Việt & Symbol:** Không dùng font mặc định `Ubuntu-Light` hay emoji màu (lỗi ô vuông Tofu); nạp `DejaVuSans.ttf` vào `egui::FontDefinitions` và dùng Symbol Unicode monochrome.
- **Đồng bộ nhận diện & đa ngôn ngữ:** Khi đổi hoặc thêm chuỗi UI, kiểm tra luôn `crates/ui-egui/src/i18n/*.tsv`, hộp thoại `rfd`, và icon app (`app_icon()` / desktop icon).
- **Chia cột `ScrollArea` trong `egui`:** Không bọc `ScrollArea::vertical()` trong `ui.horizontal(...)` (sẽ bị kẹp chiều cao xuống ~64px); luôn chia `Rect` tường minh qua `ui.new_child(UiBuilder::new().max_rect(...))`.
