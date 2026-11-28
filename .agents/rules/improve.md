---
trigger: always_on
---
# GUARDRAILS PHÒNG TRÁNH LỖI TOÀN CỤC (improve.md)
@target: Toàn bộ AI Agents | @status: ALWAYS ACTIVE | @cap: Tối đa ~1.5KB (chỉ giữ quy tắc chung chưa có test/lint khóa).

- **Kế thừa nền tảng & Atomic Nodes đầy đủ:** Tận dụng Player/Decode/Sync của FilmCraft; không chia bản Simple/Advanced giả tạo hay xé shader thành hàng chục node lẻ.
- **File điều phối gọn & Trần 700 dòng:** File planner/router chỉ điều phối và gọi helper theo miền. File mới chạm `700` dòng phải báo cáo Người Dùng; mã nguồn Upstream/Vendor giữ nguyên qua `filesize_exceptions.txt` của `python3 .agents/harness/audit.py`.
- **Vòng đời quy tắc (Vào kỹ – Ra định kỳ):** Chỉ thêm quy tắc 1–2 dòng vào đây khi lỗi lặp lại và chưa có test/lint tự chặn (bẫy riêng của từng crate đưa vào `.agents/rules/scope-*.md` với `trigger: glob`; chi tiết ca làm việc lưu tại `checkpoint.md`). Hễ lỗi đã khóa cứng bằng unit test/lint hoặc qua giai đoạn thì **xóa** dòng đó khỏi file này.
