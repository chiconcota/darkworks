---
trigger: always_on
---
# GUARDRAILS PHÒNG TRÁNH LỖI TOÀN CỤC (improve.md)
@target: Toàn bộ AI Agents | @status: ALWAYS ACTIVE | @cap: Tối đa ~1.5KB (chỉ giữ quy tắc chung chưa có test/lint khóa).

- **Kế thừa nền tảng & Atomic Nodes đầy đủ:** Tận dụng Player/Decode/Sync của FilmCraft; không chia bản Simple/Advanced giả tạo hay xé shader thành hàng chục node lẻ.
- **Kiến trúc `1 File Main + 1 Folder Theo Nhóm` & Trần 700 dòng:** Phân hệ mở rộng theo nhiều nhóm (Render `nodes.rs + nodes/`, Shader `node_fx.wgsl + node_fx/*.wgsl` tự quét `build.rs`, Controls, UI Panels, `assets/presets/<nhóm>/`) giữ file main mỏng để điều phối và đặt từng nhóm vào folder con thay vì đẻ file tiền tố rời hay nhồi chạm `700` dòng (chạm trần phải báo Người Dùng; Upstream giữ qua `filesize_exceptions.txt` của `python3 .agents/harness/audit.py`).
- **Tách biệt 2 đồ thị:** Node tác động Timeline/`.workflow.json` thuộc `workflow-core` + `engine/src/workflow/` + `PanelKind::WorkflowGraph`; cấm thêm node action vào `DarkNode`/Effect Graph (`ActionNode` chỉ còn để đọc `project.json` cũ).
- **Vòng đời quy tắc (Vào kỹ – Ra định kỳ):** Chỉ thêm quy tắc 1–2 dòng vào đây khi lỗi lặp lại và chưa có test/lint tự chặn (bẫy riêng của từng crate đưa vào `.agents/rules/scope-*.md` với `trigger: glob`; chi tiết ca làm việc lưu tại `checkpoint.md`). Hễ lỗi đã khóa cứng bằng unit test/lint hoặc qua giai đoạn thì **xóa** dòng đó khỏi file này.
