# SỔ TAY QUYẾT ĐỊNH KIẾN TRÚC DOANH NGHIỆP: DARKWORKS (decision-log.md)
@project: DARKWORKS | @authority: Giám Đốc (Người Dùng) | @status: Bất Biến (Immutable Memory)

> Tài liệu này lưu trữ toàn bộ các quyết định chiến lược và kiến trúc kỹ thuật đã được Giám Đốc phê duyệt.  
> Nhân viên AI tuyệt đối không được tự ý lật lại hay hỏi lại những vấn đề đã được chốt trong file này.

---

## CÁC QUYẾT ĐỊNH NỀN TẢNG ĐÃ CHỐT:

### 1. Nền Tảng Công Nghệ (100% Native Rust)
- Toàn bộ phần mềm viết bằng Rust thuần, giao diện `egui`, render đồ họa `wgpu` (Vulkan/VA-API), âm thanh `cpal` (PipeWire/ALSA).
- Không dùng GStreamer cồng kềnh (tránh phụ thuộc GObject/GLib); ưu tiên giải mã phần cứng OS native kết hợp Ring-Buffer cache.

### 2. Khung Sườn Nền Tảng (Base Engine)
- Chọn **FilmCraft (`storytold/filmcraft`)** làm khung sườn nền móng: tận dụng sẵn hệ thống giải mã/mã hóa Rust, cơ chế Undo/Redo CoW (Copy-on-Write snapshots), cấu trúc lệnh `Session::execute()`, và MCP Server đã có sẵn.
- Tránh xa các dự án C++ cồng kềnh đời cũ (Kdenlive/Shotcut/MLT Framework) hoặc dự án C++ thiếu ổn định (Olive 0.2).

### 3. Kiến Trúc Hiệu Ứng (DAG Node Graph Thay Vì Linear Stack)
- Không dùng mô hình danh sách phẳng tuần tự (Effect Controls của Premiere).
- Nâng cấp thành **Mạng lưới đồ thị có hướng (DAG)** sử dụng `egui_snarl`: cho phép rẽ nhánh, trộn lớp song song, và lấy tín hiệu âm thanh (Audio Peak/Pitch) điều khiển chuyển động hình ảnh.
- Toàn bộ sơ đồ Node có thể xuất/nhập thành file `.preset.json` độc lập.

### 4. Đồ Họa 2D & Chữ (Canvas 2D Node Trên GPU)
- Khai tử ý tưởng nhúng trình duyệt Web (Chromium/CEF/WebKit) để tránh ngốn 1GB RAM và nghẽn băng thông chuyển pixel về CPU.
- Sử dụng **Vello + Cosmic-text** làm **Generator Node** bên trong Node Graph: vẽ vector, biểu đồ, chữ Karaoke nhảy màu trực tiếp bằng Compute Shader trên VRAM (Zero-copy).

### 5. Quản Lý Bộ Nhớ & Đồng Bộ Khung Hình
- Khóa cứng mức trần bộ nhớ RAM hệ thống `< 2GB (2048MB)` bằng Ring-Buffer LRU cache; giải phóng khung hình kịp thời, tuyệt đối không phình to 10GB như Blender VSE. Đủ sức chứa ~600 frame 1080p hoặc ~150 frame 4K mượt mà.
- Đồng bộ thời gian theo đơn vị Tick nguyên thủy (`filmcraft_time::Tick`), bảo đảm tính xác định theo từng khung hình (Deterministic Frame-by-Frame).

### 6. Tự Động Hóa & Buồng Lái AI Agent (Antigravity CLI)
- Trạng thái dự án lưu hoàn toàn dưới dạng văn bản mở: `project.json` (kèm File Watcher hot-reload).
- Mở cổng MCP Server nội bộ để Antigravity CLI tự động đọc transcript, cắt khoảng lặng (Silero VAD), tạo phụ đề (Whisper/Moonshine), và bơm code preset vào Timeline.

### 7. Chiến Lược "Bọc Ngoài & Thay Ruột" Cho FilmCraft (Modding Strategy)
- Không xóa thẳng tay hệ thống Effect của FilmCraft để tránh gây gãy compiler và mất 93 WGSL Shader có sẵn.
- Tái sử dụng toàn bộ 93 shader của FilmCraft thành các Node nguyên tử (Atomic Nodes) bên trong mạng lưới DAG Node Graph của Darkworks.
- Cửa sổ mã nguồn FilmCraft được clone nguyên bản tại `reference/filmcraft/` để làm tư liệu đối chiếu tham khảo và cách ly bằng `.gitignore`.

### 8. Chuẩn Hóa Cấu Trúc Buồng Lái & Bộ Nhớ (Zero-Trash & 3-Drawers)
- Buồng lái AI gom gọn về duy nhất `.agents/` (chứa `rules/`, `skills/`, `workflows/`, `harness/`).
- Bộ nhớ dự án nằm tại `.darkworks-ai/` chia làm 3 ngăn kéo chuẩn: `1-overview/`, `2-memory/`, `3-modules/`.
- Luật cốt tử #1 (`~/.gemini/GEMINI.md`): Tuyệt đối không tự ý sửa code khi User báo lỗi; bắt buộc phân tích RCA và xin phép trước.

### 9. Phân Tách Node Text & Node Shape/Vector Trên Node Graph (Vello GPU Backend)
- **Engine Tầng Dưới (`crates/canvas-renderer`):** Dùng chung engine Vello (GPU Vector Compute Shader) + Cosmic-text để render mọi đường cong Bézier, vector và font glyphs lên VRAM.
- **Tầng Giao Diện Editor (`crates/node-graph`):** Tách bạch triệt để UX thành các Node chuyên biệt, không gộp chung:
  - **Node Text / Subtitle (Generator Node):** Chuyên text string, font, size, alignment, karaoke color sync theo tick.
  - **Node Shape / Vector (Generator Node):** Chuyên vẽ hình khối cơ bản (Rectangle, Circle, Star), hỗ trợ import file `.svg` vector sắc nét.
  - **Node Canvas Group (Composite Node):** Đóng gói cụm nhiều layer text + shape (ví dụ: Lower-third tin tức) thành một preset JSON duy nhất.

### 10. Giới Hạn Dòng Code (< 700 Dòng) & Quy Trình Báo Cáo Người Dùng
- **Mức trần chuẩn mực & báo động:** **700 dòng code** mỗi file `.rs`.
- **Quy tắc tuyệt đối:** Khi file chạm mốc 700 dòng, Agent phải dừng lại báo cáo chi tiết cho Người Dùng để xin ý kiến quyết định phương án (tách module hoặc cấp phép ngoại lệ nếu thấy cần thiết). Tuyệt đối không tự tiện tối ưu hay cắt xén code.
- **Công cụ kiểm toán:** Tích hợp script kiểm tra tại `.agents/harness/check_file_size.py`.

### 11. Kiến Trúc Crate `crates/media`: Ring-Buffer Cache (Trần Cứng 2GB RAM) & Hardware Probe VA-API
- **Byte-Budgeted LRU Cache:** Quản lý bởi `FrameCache`, khóa trần 2048MB (2GB) theo đúng Khẩu quyết tối thượng #1. Tự động giải phóng các khung hình cũ nhất về 85% budget khi chạm ngưỡng.
- **Phần cứng Linux VA-API:** Tách biệt và bảo vệ an toàn qua `libloading` động (`libva.so.2` + `libva-drm.so.2` trên `/dev/dri/renderD128`).
- **Đồng bộ A/V Sync:** Khởi chạy `cpal` với đồng hồ nguyên thủy `Tick Clock`.
- **Không Panic:** Mọi luồng xử lý audio/video và FFI trả về `Result<T, MediaError>`. Cấm tuyệt đối unwrap/panic.
- **Giả lập kiểm thử độc lập:** Tích hợp `ProceduralMotion` 60fps và `SmpteBars` (1kHz tone) để test Viewport, scrubbing và audio playback tức thì.

### 12. Triệt Tiêu Lỗi Đứt Gãy Pha Âm Thanh (Audio Phase Discontinuity) & Khóa Đồng Bộ Audio Master Clock
- **Nguyên nhân gốc rễ (RCA):** Việc bù đệm âm thanh theo `playhead` hiện tại (trong quá khứ so với đuôi của ring buffer) gây hiện tượng giật lùi pha (phase jump) 60 lần/giây ➔ tạo tiếng rè rè liên tục.
- **Con trỏ Monotonic Audio Feed Head:** Quản lý bởi `audio_feed_head: Tick`. Khi nạp đệm, liên tục tịnh tiến `audio_feed_head` về tương lai, đảm bảo đường sóng âm liền mạch 100%.
- **Khóa Đồng bộ Audio Master Clock:** Playhead bám trực tiếp theo số khung hình audio phần cứng đã tiêu thụ (`audio_player.current_tick()`), loại bỏ độ trôi lệch tích lũy. Khi không có thiết bị âm thanh, tự động fallback an toàn về `dt` của egui.

### 13. Tích Hợp `FfmpegMediaSource`: Giải Mã Video MP4 1 Tiếng Thực Tế & Đệm Âm Thanh On-Demand
- **Giải mã Video Fast Seek:** Sử dụng FFmpeg sub-pipeline với tham số `-ss` trước `-i` để nhảy nhanh đến đúng keyframe (< 80ms) và trích xuất khung hình RGBA8 đưa vào `FrameCache` (2GB cap).
- **Bộ đệm Audio On-Demand:** Thay vì nạp toàn bộ 1 tiếng audio uncompressed (ngốn 1.2GB RAM), `audio_samples` trích xuất và đệm từng block 3 giây âm thanh PCM f32le, giữ RAM toàn bộ ứng dụng chỉ ở mức ~150MB - 300MB khi phát video 1 tiếng.
- **Nghiệm thu DoD Phase 1:** Hoàn thành 100% việc nạp và phát video 1 tiếng `tropical_paradise_1hour.mp4` trên Darkworks Viewport và Timeline.

### 14. Kiến Trúc Luồng Prefetch Ngầm (Background Streaming Prefetch Worker) Khôi Phục Vững Chắc 60 FPS
- **Nguyên nhân gốc rễ (RCA) tụt xuống 5 - 11 FPS:** Ở kiến trúc cũ, khi cache miss, vòng lặp Viewport trên UI Main Thread trực tiếp spawn tiến trình FFmpeg đơn lẻ (`ffmpeg -ss ... -frames:v 1`), gây nghẽn UI Thread 80 - 120ms mỗi frame ➔ FPS tụt thảm hại xuống 5 - 11 FPS.
- **Giải pháp Luồng Ngầm Streaming Pipe:**
  - Tách rời hoàn toàn việc giải mã khỏi luồng UI: `FfmpegMediaSource` khởi chạy một worker thread ngầm (`run_prefetch_loop`).
  - Worker thread duy trì 1 tiến trình ffmpeg streaming output raw RGBA pipe liên tục với tốc độ giải mã cực nhanh (~53x real-time), liên tục bơm khung hình vào `FrameCache` trước vị trí Playhead khoảng 45 khung hình (~1.5 giây).
  - Vòng lặp Viewport trên UI Thread chỉ việc lấy frame đã có sẵn trong `FrameCache` (< 0.001ms), khôi phục và giữ vững 60 FPS mượt mà tuyệt đối.
  - Hỗ trợ Fast Seek: Khi người dùng kéo thả (scrubbing) timeline hoặc nhảy vị trí, worker thread tự động ngắt pipe cũ và mở nhanh stream mới từ vị trí đích.

### 15. Phân Tầng Cache 2 Cấp (Mức 1: 1GB, Mức Trần: 2GB) & Thuật Toán Dọn Dẹp O(1) Triệt Tiêu Lỗi Tụt 10 FPS
- **Nguyên nhân gốc rễ (RCA) tụt 10 FPS khi chạm trần RAM:**
  - Khi cache chạm ngưỡng, thuật toán cũ xả lũ 15% budget cùng lúc (~300MB, ~350 frame) ngay trong khi đang giữ khóa `Mutex`.
  - Quá trình clone 2.000+ key chuỗi và sort hàng ngàn phần tử làm tắc nghẽn luồng UI Thread trong vài mili-giây, dẫn đến việc rớt 10 FPS.
- **Giải pháp 2 cấp độ bộ nhớ:**
  - **Mức 1 (1024MB = 1GB):** Ngân sách đệm video chuẩn khi phát video dài.
  - **Mức Trần (2048MB = 2GB):** Trần cứng bất biến của toàn bộ ứng dụng Darkworks, chừa không gian cho AI Worker (Whisper/VAD ~350MB) và Audio (~100MB). Các shader Node Graph và Canvas 2D chạy 100% trên VRAM nên không tiêu tốn RAM hệ thống.
- **Thuật toán Eviction vi mô O(1) & Deallocate Ngoài Khóa Mutex:**
  - Sử dụng `VecDeque<(K, u64)>` theo dõi thứ tự truy cập. Mỗi khi cache đầy, hệ thống chỉ giải phóng frame cũ nhất xa nhất trong quá khứ ($O(1)$) ngay khi nạp frame mới.
  - Con trỏ frame cũ được đẩy ra khỏi HashMap và giải phóng vùng nhớ (`drop`) hoàn toàn NGOÀI khóa `Mutex`, đảm bảo độ trễ truy xuất frame trên UI Thread luôn $< 0.0001\text{ms}$, giữ vững 60 FPS vĩnh viễn từ đầu đến cuối video 1 tiếng.


### 16. Định Hướng Chiến Lược Hướng 1: Nền Tảng FilmCraft + Timeline Lightworks + Node Graph
- **Kế thừa nền tảng vững chắc:** Tận dụng 100% năng lực giải mã phần cứng VA-API, A/V clock sync `cpal`, `FrameCache` LRU < 2GB và cơ chế quản lý dự án của FilmCraft để tiết kiệm hàng tháng code lại bánh xe.
- **Cấy ghép Lightworks UX:** Đưa trọn vẹn triết lý Mark & Park đỉnh cao của Lightworks vào Timeline (`I, O, P, X, Z, S`, dải Cyan Highlight xuyên track, 2 ngoặc `[` `]`, Gap đen chuẩn NLE).
- **Trọng tâm cách mạng:** Cắt bỏ hoàn toàn khối `Vec<EffectInstance>` tuyến tính cũ kỹ của FilmCraft, thay bằng Đồ thị DAG Node Graph (`egui_snarl`) và 93 Shader WGSL nguyên tử.

### 17. Nâng Cấp Công Cụ Kiểm Toán `audit.py` & Cơ Chế Ngoại Lệ Lớp Nền (Vendor Exemption)
- Đổi tên và tái cấu trúc `check_file_size.py` thành công cụ trung tâm `audit.py` dạng mô-đun mở rộng.
- Thiết lập cơ chế phân định minh bạch:
  - Mã nguồn mới do Darkworks phát triển: Bắt buộc tuân thủ trần nghiêm ngặt `< 700 dòng`.
  - Mã nguồn lớp nền Upstream / Vendor của FilmCraft: Được cấp quyền ngoại lệ (`⚪ [VENDOR EXEMPT]`) qua file `filesize_exceptions.txt` để bảo toàn tính nguyên bản và tránh sinh lỗi ngầm.
- Tách `crates/ui/src/panels/timeline_menu.rs` (100 dòng) độc lập khỏi `timeline.rs` (634 dòng), giữ toàn bộ 32/32 files của Darkworks luôn xanh đạt chuẩn `< 650 dòng`.

### 18. Lịch Sử Thao Tác Con Người (`HistoryManager`) & Menu Ngữ Cảnh Chuột Phải
- **Hệ thống Undo/Redo tức thì:** Tích hợp `HistoryManager` (`crates/ui/src/history.rs`) lưu tối đa 50 snapshots `Project` trong RAM với chi phí < 0.001ms.
- **Phân định phím tắt chuẩn:** Phím `Z` đơn lẻ là lệnh **Lift (Xóa rỗng giữ chỗ)**; tổ hợp `Ctrl + Z` là lệnh **Undo (Hoàn tác)**; `Ctrl + Y` hoặc `Ctrl + Shift + Z` là lệnh **Redo (Làm lại)**.
- **Thao tác nhanh cho con người:** Bổ sung phím `Delete` / `Backspace` xóa clip được chọn và Menu Chuột Phải (`response.context_menu`) cho Clip (Split, Ripple Delete, Lift, Delete, Toggle Mute).

### 19. Tái Thiết Lập Workspace Darkworks Natively Trên Lớp Nền FilmCraft (2026-11-21)
- **Khắc phục triệt để lỗi lệch hướng:** Xóa bỏ hoàn toàn 3 crate mini chắp vá (`crates/schema`, `crates/media` dùng ffmpeg subprocess pipe, `crates/ui`).
- **Lớp nền chuẩn mực:** Đưa trực tiếp 33 crates của FilmCraft vào làm hạ tầng cốt lõi (`crates/*`).
- **Ứng dụng chính Darkworks:** Đổi tên và cấu hình `apps/darkworks` (Desktop NLE) và `apps/darkworks-cli` (Headless CLI / MCP server).
- **Kiểm chứng thực tế:** Biên dịch 100% thành công, render frame 1080p bằng `darkworks-cli render` đạt tốc độ 32.5 ms. Sẵn sàng cho Giai đoạn cấy ghép Node Graph DAG (`egui_snarl`) và trải nghiệm Lightworks.

### 20. Cắt Bỏ Triệt Để Mô-đun Cập Nhật Tự Động (Updater Module Removal) Khỏi Darkworks (2026-11-21)
- **Nguyên nhân gốc rễ (RCA):** Lớp nền FilmCraft tích hợp sẵn module `craft-update` và `updates_ui` tự động truy vấn máy chủ GitHub/Storytold của FilmCraft lúc khởi động app. Vì Darkworks đánh dấu phiên bản `version = 0.1.0`, updater thấy `0.1.0 < 0.20.1` nên bật popup modal yêu cầu người dùng update FilmCraft.
- **Giải pháp giải phẫu ngoại khoa (Xóa bỏ tận gốc, không chỉ tắt cờ):**
  - Gỡ bỏ vĩnh viễn dependency `craft-update` khỏi root `Cargo.toml`, `apps/darkworks/Cargo.toml`, và `crates/ui-egui/Cargo.toml`.
  - Xóa file giao diện update `crates/ui-egui/src/updates_ui.rs` và test liên quan `crates/ui-egui/tests/flatpak_updates.rs`.
  - Cắt bỏ hoàn toàn runtime kiểm tra update và menu `"app.checkForUpdates"` trong `main.rs`, `lib.rs`, `app.rs`, `frame.rs`, và `menus.rs`.
  - Dọn sạch thư mục dư thừa `apps/filmcraft-web/`.
- **Kết quả nghiệm thu:** Biên dịch `cargo check --workspace` và `cargo build --bin darkworks` thành công 100%, modal popup hoàn toàn biến mất, ứng dụng khởi động độc lập tuyệt đối.

### 21. Chuẩn Hóa Kiến Trúc Kiểm Thử 2 Tầng: Phân Định Rạch Ròi Cổng Kỹ Thuật (`/e2e_test`) & Cổng Nghiệp Vụ (`/verify-feature`) (2026-11-21)
- **Bối cảnh & Vấn đề:** Kịch bản kiểm thử hành vi người dùng (Feature Map) sinh ra từ template mẫu ngoài bị nằm lạc lõng trong `.cursor/` và `.agents/skills/verify-darkworks/`, không tương thích với quy chuẩn 3 ngăn kéo (`docs-management.md`) và bị nhầm lẫn chức năng với `/e2e_test`.
- **Phân định 2 tầng kiểm thử chuẩn mực:**
  - **Tầng 1 - Cổng Kỹ Thuật Toàn Cục (`/e2e_test` qua `run_e2e_audit.py`):** Kiểm tra tính toàn vẹn code trước khi kết ca (compile, clippy, memory leak, trần dòng code, smoke test khởi động).
  - **Tầng 2 - Cổng Chấp Nhận Nghiệp Vụ (`/verify-feature` qua `drive_feature.py`):** Lái app thật theo đúng kịch bản hành vi người dùng (User Journey), trích xuất khung hình render, log trạng thái và bắt bằng chứng thực tế.
- **Sắp đặt cấu trúc Không Rác (Zero-Trash):**
  - Đưa toàn bộ 9 file kịch bản tính năng về Ngăn kéo 1: `.darkworks-ai/1-overview/features/` và lưu bản đồ tổng quan tại `.darkworks-ai/1-overview/feature_map.md`.
  - Tạo skill chuẩn `.agents/skills/verify-feature/SKILL.md` và script điều khiển `.agents/harness/drive_feature.py`.
  - Xóa bỏ hoàn toàn thư mục thừa `.cursor/` và `.agents/skills/verify-darkworks/`.
- **Nghiệm thu:** `drive_feature.py --feature playback` tự động kích hoạt `darkworks-cli` render khung hình 1080p và bắt bằng chứng tại `target/feature_evidence/playback_demo_frame.png` thành công.

### 22. Cấy Ghép Triết Lý Lightworks UX Vào Nền Tảng Darkworks (2026-11-21)
- **Kích hoạt Preset phím tắt Darkworks Default:**
  - `I` ➔ Mark In (`markers.markIn`)
  - `O` ➔ Mark Out (`markers.markOut`)
  - `P` ➔ Clear In/Out (`markers.clearInOut`)
  - `X` ➔ Extract (`sequence.extract` - Ripple Delete vùng chọn In/Out)
  - `Z` ➔ Lift (`sequence.lift` - Xóa rỗng vùng chọn để lại khoảng trống Gap)
  - `S` / `C` ➔ Razor Split (`sequence.addEdit` - Cắt clip tại Playhead)
  - `Shift+S` ➔ Snap Toggle (`sequence.snap` - Bật/tắt hít mép timeline)
- **Trực quan hóa dải sáng Cyan Highlight:**
  - Thước đo Ruler: Vẽ dải phủ màu Cyan `rgba(0, 210, 255, 90)` kết hợp 2 dấu ngoặc vuông `[` (In) và `]` (Out).
  - Thân Timeline: Phủ dải bán trong suốt màu Cyan `rgba(0, 210, 255, 35)` xuyên suốt toàn bộ chiều dọc tất cả các Track (V1, V2, A1, A2...) kèm 2 đường laser biên độ Cyan tại In và Out.
- **Nghiệm thu Giai đoạn 2 (DoD 2):**
  - Chạy `python3 .agents/harness/drive_feature.py -f all` xác nhận 100% 3/3 features PASS (Media Playback, Multi-Track Timeline, Lightworks Editing).
  - Kiểm toán `python3 .agents/harness/audit.py` xác nhận 0 vi phạm dòng code. Bản build sẵn sàng tại `target/debug/darkworks`.

### 23. Tinh Chỉnh Giao Diện Header & Menu Bar (Loại Bỏ Discord & Submenu Help) (2026-11-22)
- **Loại bỏ nút Discord:** Gỡ bỏ hoàn toàn nút bấm Discord trên thanh Header bar (`crates/ui-egui/src/header.rs`), giải phóng không gian cho tiêu đề project.
- **Lược bỏ Submenu Help:**
  - Giữ lại chữ `Help` trên thanh Menu Bar làm placeholder cho hệ thống tài liệu Darkworks tương lai.
  - Xóa bỏ toàn bộ các mục con thừa kế của ArtCraft/FilmCraft (`help.discord`, `help.website`, `help.github`, `help.reportIssue`, v.v.).
  - Cập nhật bộ kiểm thử `links_ui` và `menus_ui` xác nhận không còn tồn tại các mục Help rác.
- **Nghiệm thu:** `cargo check --workspace` PASS, `cargo test -p filmcraft-ui-egui --test it` PASS, `audit.py` 0 vi phạm.

### 24. Chuẩn Hóa Thương Hiệu Người Dùng (FilmCraft ➔ Darkworks Rebranding) (2026-11-22)
- **Hộp thoại khôi phục & cảnh báo (`crates/ui-egui`):**
  - Đổi `"FilmCraft quit unexpectedly while “{name}” had unsaved changes."` ➔ `"Darkworks quit unexpectedly while “{name}” had unsaved changes."`
  - Đổi `"FilmCraft was closed while..."` ➔ `"Darkworks was closed while..."`
  - Đổi `"FilmCraft hit an error"` ➔ `"Darkworks hit an error"`
  - Cập nhật toàn bộ các file từ điển bản dịch `crates/ui-egui/src/i18n/*.tsv`.
- **Dự án mẫu mặc định & Cài đặt hệ thống (`crates/engine`, `crates/project`):**
  - Đổi tên dự án mẫu mặc định từ `"FilmCraft – Demo Project"` ➔ `"Darkworks – Demo Project"`.
  - Đổi Renderer mặc định sang `"Darkworks GPU Acceleration (wgpu)"` và `"Darkworks Software Only (CPU)"`.
- **Ứng dụng chính Desktop (`apps/darkworks`):**
  - Khởi chạy cửa sổ eframe với tiêu đề `"Darkworks"`.
  - Cập nhật tiêu đề hộp thoại cảnh báo hệ thống (`rfd::MessageDialog`) và bộ lọc file (`"Darkworks Project"`).
  - Cập nhật menu ứng dụng macOS native (`"Darkworks"`, `"About Darkworks"`) và file `.desktop` Linux.
- **Nghiệm thu:** `cargo check --workspace` PASS, `cargo test` PASS, `audit.py` 0 vi phạm (< 700 dòng), `drive_feature.py -f all` 100% PASS. Biên dịch binary thành công tại `target/debug/darkworks`.

### 25. Cập Nhật Icon Ứng Dụng Chính Thức (Darkworks App Icon & Desktop Integration) (2026-11-22)
- **Tạo bộ icon Darkworks đa kích thước:**
  - Kết xuất icon hình học Squircle 1024x1024 từ logo chòm sao Node Graph Play Triangle (Neon Cyan & Purple Flare) tại `assets/branding/darkworks-app-icon.html`.
  - Tự động sinh trọn bộ icon chuẩn `assets/app-icon/darkworks-{512, 256, 128, 64, 48, 32, 24, 16}.png` và `darkworks.ico`.
  - Cập nhật theme hicolor hệ thống `~/.local/share/icons/hicolor/` và desktop entry `dev.darkworks.editor.desktop`.
- **Nạp icon trong ứng dụng (`apps/darkworks/src/main.rs`):**
  - Sửa hàm `app_icon()` nạp trực tiếp `darkworks-256.png` và `darkworks-512.png`.
- **Nghiệm thu:** Icon trên thanh Taskbar / Dock Linux và tiêu đề window hiển thị chuẩn xác biểu tượng Darkworks. Biên dịch `cargo build --bin darkworks` thành công 100%.

### 26. Kiến Trúc Node Graph Mở Rộng: Text Generator, Black Node & Action Node (2026-11-22)
- **Bối cảnh & Quyết định:** Khai tử danh sách tuyến tính `Vec<EffectInstance>` cũ của FilmCraft/Premiere, thay thế bằng đồ thị DAG (`egui_snarl`). Mở rộng kiến trúc đồ thị với 3 thành phần cốt lõi:
  1. **Text Generator Node:** Đưa Text Node thành Node nguyên tử nền tảng ngay trong Phase 3 (dựa trên `crates/text`), sinh texture RGBA có alpha để hòa trộn qua Blend Node đè lên video.
  2. **Black Node (Compound / Subgraph FX Layer):**
     - Đóng gói cụm nhiều Atomic Nodes (Text + Glow + Blur + Color Grade...) thành 1 Node duy nhất trên canvas, chống rối đồ thị (Anti-Spaghetti).
     - Hỗ trợ Drill-down (nhấp đúp mở đồ thị con) và bộc lộ các chân cắm quan trọng (`Exposed Pins`).
     - Định dạng lưu trữ chuẩn của file `.preset.json`.
     - Đóng vai trò như một FX Layer / Adjustment Block trên Timeline khi áp dụng cho toàn bộ các layer video bên dưới.
  3. **Action Node (Workflow Automation & Batch Runner):**
     - Trạm tự động hóa quy trình dựng video trực quan.
     - Tiếp nhận phạm vi áp dụng (Target Scope: Selected Clips, Track V1/V2, hoặc Vùng `[Mark In, Mark Out]`).
     - Có nút bấm `[ ▶ Run Workflow ]` gọi trực tiếp vào hệ thống lệnh nguyên tử `Session::execute` để chỉnh sửa/áp hiệu ứng hàng loạt trên timeline bên dưới.
     - Hỗ trợ hoàn tác 100% bằng `Ctrl + Z` thông qua snapshot Copy-on-Write.

### 27. Bộ Công Cụ Tổ Chức Đồ Thị Trực Quan Kiểu ComfyUI (Canvas Ergonomics & Organization) (2026-11-22)
- **Bối cảnh & Quyết định:** Để đồ thị Node Graph không chỉ mạnh về tính toán mà còn trực quan, sạch sẽ và thân thiện với con người khi dự án phình to, Darkworks tích hợp bộ công cụ tổ chức canvas lấy cảm hứng từ ComfyUI, Blender và Unreal Engine:
  1. **Visual Group / Backdrop Box (Khung phân vùng màu):** Khung hình chữ nhật có màu nền mờ và tiêu đề lớn; khi kéo thanh header của Group, toàn bộ các node con bên trong sẽ di chuyển đồng bộ.
  2. **Sticky Note Node (Ghi chú / Memo):** Node ghi chú không có socket, hiển thị khung text ghi nhớ, chú thích workflow hoặc nhắc việc (TODO).
  3. **Reroute Node (Nút bẻ góc dây):** Node chấm tròn nhỏ pass-through giúp bẻ góc dây nối uốn lượn ngăn nắp, tránh dây vắt chéo che khuất mặt node.
  4. **Canvas Utilities:** Lưới nền Dot-Grid, cơ chế Snap-to-Grid (hít lưới thẳng hàng), phím tắt căn lề tự động (Auto-align), và Minimap ở góc màn hình.

### 28. Kiến Trúc "Code Node" Mở Rộng Vô Hạn Khi Chạm Giới Hạn (Custom WGSL & Script) (2026-11-22)
- **Bối cảnh & Quyết định:** Để giải quyết bài toán "khi chạm tới giới hạn của các node có sẵn thì làm sao?", Darkworks thiết lập cơ chế Code Node cho phép người dùng hoặc AI Agent tạo hiệu ứng mới ngay lập tức mà không cần build lại app:
  1. **Custom WGSL Shader Node (GPU JIT):**
     - Nhúng khung soạn code WGSL trực tiếp trên thân Node.
     - `wgpu` JIT-compile trực tiếp trên VRAM trong < 2ms, Hot-reload 60fps tức thì.
     - Tự động phân tích các biến `uniform` khai báo trong shader để tạo ra các socket tham số kéo dây ra ngoài.
     - Sẵn sàng đón đầu AI Agent (Antigravity CLI): người dùng yêu cầu bằng lời ➔ AI sinh code WGSL bơm thẳng vào node.
  2. **Script Action Node (CPU Procedural Automation):**
     - Chạy script Lua qua `crates/plugin-host` (`mlua` / LuaJIT) cho các logic tự động hóa timeline phức tạp.
  3. **Đóng gói thành Preset:** Code Node có thể đóng gói thành Black Node và xuất file `.preset.json` để chia sẻ cho cộng đồng sử dụng qua các thanh trượt trực quan mà không bị lộ code.


### 29. Quy Hoạch AI Visual Inference Node (Face Swap / Swiper & AI Background Removal) Vào Phase 5 (2026-11-22)
- **Bối cảnh:** Người dùng đặt câu hỏi về khả năng mở rộng AI trong tương lai (tích hợp các mô hình AI xử lý hình ảnh như Swipers/Face Swap hoặc Tách nền AI).
- **Quyết định kiến trúc:**
  1. **Phân tách 2 hình thái tích hợp AI:**
     - **AI Audio & Automation (Whisper, Silero VAD):** Tích hợp dưới dạng `Action Node` hoặc tiến trình ngầm (chạy 1 lần, không render per-frame 60 FPS).
     - **AI Computer Vision (Face Swap / Swiper, Rembg / AI Matte, Depth-Map):** Tích hợp dưới dạng **AI Visual Node** trên canvas Node Graph: Nhận luồng `Texture` GPU ➔ Gọi inference `crates/ai-workers` (`ort` ONNX GPU) ➔ Xuất `Texture` đã qua xử lý (kèm kênh Alpha).
  2. **Bổ sung Task 5.3 vào Phase 5:**
     - Mở rộng năng lực của `crates/ai-workers` phục vụ cả Speech AI lẫn Visual AI.
     - Khả năng kết hợp tự nhiên trên Node Graph: Ghép `VideoInput` ➔ `AiRembgNode` ➔ `Blend` với nền mờ phía sau để tạo hiệu ứng xóa phông điện ảnh cực nhanh.


### 30. Hệ Sinh Thái 18 Versatile Atomic Nodes Bản Đầy Đủ & Kho 5 Built-in Presets Mẫu Cốt Lõi (2026-11-22)
- **Bối cảnh & Quyết định:** 
  - Thống nhất nguyên tắc: **Không chia bản Simple / Advanced** gây phức tạp phân mảnh. Toàn bộ 18 Node nguyên tử đều được cung cấp bản đầy đủ 100% (Full Production-Ready) ngay từ đầu.
  - Hợp nhất 93 Shaders WGSL cũ của FilmCraft thành 18 Node nguyên tử đa năng theo chuẩn Nuke/Fusion (tránh sinh 93 node lẻ gây bãi rác canvas):
    1. *Generators (4):* `VideoInput`, `TextGenerator`, `ShapeGenerator`, `TimeDriver`.
    2. *Color & Optics (4):* `ColorGrade` (tích hợp Invert & B&W), `BlurSharpen` (5 loại blur), `DistortLens` (6 loại biến dạng), `Keyer` (Ultra Keyer phông xanh kèm spill suppress).
    3. *Transform & Compositing (3):* `Transform2D` (kèm Flip H/V & Anchor), `CropMask` (kèm feather), `Blend` (26 chế độ hòa trộn).
    4. *Transitions (1):* `Transition` (30 kiểu chuyển cảnh).
    5. *Signals & Automation (2):* `AudioReactor` (lấy RMS Peak tần số âm thanh lái thông số hình ảnh 60 FPS), `ActionNode` (tự động hóa).
    6. *Advanced & Ergonomics (4):* `BlackNode` (Compound Subgraph), `CustomWgsl` (JIT shader), `StickyNote`, `Reroute Dot`, kèm `Output`.
  - **Kho 5 Built-in Presets Mẫu Cốt Lõi:** Tích hợp sẵn nạp 1-click trên Toolbar:
    1. `News Ticker Banner`: Dải tin tức nền xanh bo góc + Text tiêu đề + TimeDriver cuộn ngang + Blend.
    2. `Continuous Audio Waveform Line`: Shape line 4px + Distort wave + AudioReactor + TimeDriver + Blend Screen (đường sóng nhạc liên tục 60 FPS).
    3. `Spotlight Invert`: VideoIn + Solid trắng + Shape circle mask + Blend difference (vùng tròn âm bản di chuyển).
    4. `Audio Beat Invert Flash`: VideoIn + Solid trắng + AudioReactor bass + Blend difference (chớp âm bản theo tiếng trống kick).
    5. `Cinematic Soft Glow`: VideoIn + Blur Bokeh bloom + Blend screen.

### 31. Hệ Thống Visual Group Đa Năng: Gom Nhóm Nhanh `Ctrl + G`, Kéo Thả Đồng Bộ & Khắc Phục Lỗi Chồng Đè (2026-11-23)
- **Bối cảnh & Vấn đề giải quyết:**
  - Người dùng phản ánh khi tạo 2 nhóm từ hộp thoại, cả 2 nhóm đều bị sinh ra tại tọa độ cố định `(120, 120)` đè nghẽn lên nhau gây lỗi rối chữ `gro[p 2121`.
  - Chưa có tính năng quét chọn nhiều node để gom nhóm nhanh mà phải ném thủ công từng node; chưa có khả năng di chuyển nhóm trên canvas.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Phím tắt `Ctrl + G` (hoặc `Cmd + G`):**
     - Truy vấn danh sách node đang được chọn qua `egui_snarl::ui::get_selected_nodes`.
     - Tự động tính toán Bounding Box bao quanh tất cả các node được chọn cộng thêm khoảng đệm lề 35px thẩm mỹ.
     - Tự động sinh tên mặc định `Group {N}` nếu người dùng không đặt tên.
  2. **Bảng màu xoay vòng tự động (Auto-Rotating Palette):**
     - Triển khai `VisualGroup::default_color(idx)` xoay vòng qua 6 màu sắc chuẩn ComfyUI/Darkworks (Tím, Xanh dương, Xanh ngọc, Xanh lục, Cam, Đỏ thẫm) độ trong suốt 35%.
     - Nếu không có node nào chọn, vị trí nhóm mới tự động lệch so le (+50px mỗi nhóm), triệt tiêu hoàn toàn lỗi chồng đè `gro[p 2121`.
  3. **Tương tác trực tiếp trên Canvas (Direct Manipulation):**
     - **Header Bar (30px trên cùng):** Nhấp giữ chuột trái kéo thanh tiêu đề sẽ di chuyển cả khung Group VÀ đồng thời tịnh tiến tất cả các Node con nằm bên trong theo đúng độ dời `delta`.
     - **Tay cầm co giãn góc dưới phải (Resize Grip 20x20px):** Cho phép kéo mở rộng/thu hẹp biên độ khung Group mà không làm dịch chuyển các node bên trong.
     - **Khóa Panning nền Canvas:** Bắt cờ `is_dragging_group` truyền vào `DarkworksViewer::current_transform` để khóa đứng yên vị trí nền canvas, tránh bị trôi màn hình khi kéo group.
  4. **Tài liệu đặc tả UX/UI toàn diện:**
     - Lập bảng ma trận 20 tính năng UX/UI chuẩn chuyên nghiệp tại `.darkworks-ai/3-modules/node-graph/visual_group_ux_specs.md` sẵn sàng cho phiên phát triển tiếp theo.


### 32. Hoàn Thiện Bộ Công Cụ Tương Tác Visual Group UX Đạt Chuẩn ComfyUI & Blender (2026-11-24)
- **Bối cảnh & Quyết định kiến trúc:**
  - Tiếp tục nâng cấp Visual Group thành công cụ tổ chức đồ thị chuyên nghiệp, mượt mà và trực quan theo bảng đặc tả `visual_group_ux_specs.md`:
  1. **Inline Rename trên Header Bar (`F2` hoặc Nhấp đúp):**
     - Nhấp đúp trực tiếp lên Header Bar hoặc bấm phím tắt `F2` (khi rê chuột vào Group) để bật ô nhập liệu `egui::TextEdit::singleline` ngay trên tiêu đề.
     - Phím `Enter` hoặc click ra ngoài lưu tên mới; phím `Escape` hủy thao tác.
  2. **Menu Ngữ Cảnh Chuột Phải Đầy Đủ (Context Menu):**
     - Nhấp chuột phải lên thanh Header Bar để mở menu ngữ cảnh: Đổi tên (Inline Rename), Bảng màu 6 màu ComfyUI dịu mắt (Purple, Blue, Turquoise, Green, Orange, Crimson), Căn vừa Node con (Auto-Fit), Khóa / Mở khóa vị trí (Lock / Unlock), Rã nhóm (Ungroup), Xóa toàn bộ cụm.
  3. **Phím Tắt Rã Nhóm Nhanh `Ctrl + Shift + G` (Ungroup):**
     - Hủy khung nhóm Visual Group nhưng **giữ nguyên 100% tất cả Node và dây nối bên trong**.
     - Tự động ưu tiên rã nhóm chứa các node đang được quét chọn, hoặc nhóm vừa được rê chuột qua.
  4. **Căn Vừa Tự Động (Auto-Fit to Content):**
     - Nhấp đúp vào tay cầm co giãn góc dưới phải hoặc chọn "🎯 Auto-Fit" trong Menu để khung Group tự động tính lại Bounding Box bao khít toàn bộ các Node con (+35px padding lề và chừa 40px không gian Header).
  5. **Chế Độ Khóa Vị Trí (Lock Mode):**
     - Thêm trường `is_locked: bool` (hỗ trợ `#[serde(default)]` tương thích ngược tuyệt đối).
     - Khi bị khóa, thanh Header hiển thị biểu tượng 🔒, vô hiệu hóa việc kéo di chuyển và resize để bảo vệ sơ đồ khỏi bấm nhầm.
  6. **Kiến Trúc Tách Phân Hệ `node_graph_groups.rs` Độc Lập:**
     - Tách toàn bộ logic tương tác canvas, menu ngữ cảnh, inline rename và hộp thoại quản lý nhóm sang `crates/ui-egui/src/panels/node_graph_groups.rs` (354 dòng).
     - Giữ `node_graph.rs` (520 dòng) luôn xanh đạt chuẩn thiết quân luật `< 700 dòng`.
     - Bộ 14/14 tests tích hợp của `darkworks-node-graph` đạt **100% PASS**, clippy sạch 0 lỗi cảnh báo.
  7. **Khắc Phục Lỗi 01 & Lỗi Khóa Cứng Hai Chiều Khi Kéo Tách Nhóm / Resize Grip (2026-11-24):**
     - **Nguyên nhân gốc rễ (RCA):**
       - Lỗi lồng nhóm không tương tác: Hộp va chạm kiểm tra `over_any_node` dùng Bounding Box giả định thô `(220, 160)` của Node cha tạo vùng chết ảo chiếm trọn Header Bar của Group con bên dưới; đồng thời duyệt mảng theo thứ tự xuôi `0..N` khiến Group cha cướp sự kiện của Group con.
       - Lỗi không kéo tách 2 nhóm ra xa nhau được (Mutual Lock): Việc kiểm tra `old_rect.contains(center)` quá lỏng lẻo khiến hai nhóm chỉ giao cắt một phần (`nhóm 1` và `nhóm 2`) đều chứa tâm của nhau, dẫn đến việc kéo nhóm này thì nhóm kia cũng bị tịnh tiến theo, khóa chặt 2 nhóm vào nhau.
       - Lỗi tay cầm Resize khó bắt chuột: Tay cầm co giãn chỉ có kích thước 20x20px, quá bé khi hiển thị trên màn hình độ phân giải cao hoặc khi canvas ở tỷ lệ thu phóng (zoom).
     - **Giải pháp ngoại khoa toàn diện:**
       - Thu hẹp vùng kiểm tra Header Node (`over_node_header`) chỉ quét thanh tiêu đề ~26px.
       - Đảo ngược thứ tự duyệt tương tác (`.rev()`) để Group con (nằm trên / tạo sau) luôn có Z-order cao hơn và ưu tiên đón nhận hover/click trước.
       - Thay thế kiểm tra tâm bằng **Bao hàm nghiêm ngặt 100% (Strict Containment)**: `old_rect.contains(child.min) && old_rect.contains(child.max)`. Hai nhóm chỉ chồng đè một phần hoàn toàn độc lập, kéo tách rời nhau tự do.
       - Mở rộng vùng tương tác tay cầm co giãn `resize_rect` từ `20px` lên `32px` (tăng diện tích hit-box 2.5 lần), đồng thời vẽ 3 đường rãnh chéo tương phản cao chuẩn đồ họa chuyên nghiệp.
       - Bổ sung unit test `test_nested_visual_groups_detection_and_translation` bảo vệ hồi quy (14/14 tests PASS).


### 33. Đồng Bộ Phím Xóa Toàn Cục (`Delete` / `Backspace`) Cho Node Graph & Tự Động Bắt Tiêu Điểm (2026-11-24)
- **Bối cảnh & RCA:**
  - Người dùng quét chọn hàng loạt Node (`Shift + drag`) hoặc rê chuột vào Visual Group và nhấn `Delete` nhưng không có phản hồi.
  - RCA: `node_graph::show` ban đầu chưa cập nhật tiêu điểm `app.ui.focused = PanelKind::NodeGraph`, trong khi phím `Delete` bị bộ điều phối toàn cục `FilmcraftApp::handle_shortcuts` nuốt (`consume_chord`) từ đầu frame và điều hướng nhầm về Timeline.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Tự động bắt tiêu điểm:** Gán `app.ui.focused = PanelKind::NodeGraph` ngay khi con trỏ chuột tương tác (click, drag) trong vùng Node Graph.
  2. **Bắt chặn thông minh trong `keys.rs`:** Khi nhận lệnh `edit.clear` hoặc `edit.rippleDelete` (`Delete` / `Backspace`), nếu tiêu điểm là `NodeGraph` hoặc Node Graph có node/group đang chọn (`has_selection`), hệ thống ưu tiên gọi `delete_selected_or_hovered` xóa ngay lập tức cho Node Graph và chặn rơi xuống Timeline.
  3. **Nút xóa trực quan trên Toolbar:** Bổ sung nút `🗑 Delete` trên thanh công cụ trên cùng để hỗ trợ thao tác chuột nhanh.
  4. **Kiểm toán an toàn:** Duy trì toàn bộ file < 700 dòng (`node_graph.rs`: 682 dòng, `keys.rs`: 517 dòng), zero panics, 15/15 unit tests PASS.


### 34. Tích Hợp Ngăn Xếp Lịch Sử Undo / Redo (`GraphHistory`) Cho Node Graph (2026-11-24)
- **Bối cảnh & RCA:**
  - Người dùng lỡ xóa node hoặc rã group nhưng bấm `Ctrl + Z` không khôi phục lại được.
  - RCA: `NodeGraphState` lưu trạng thái đồ thị trực tiếp mà không có snapshot dự phòng; lệnh `edit.undo` (`Ctrl + Z`) từ đầu frame được FilmCraft điều hướng xuống Timeline.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Module `GraphHistory` & `GraphSnapshot` (`crates/node-graph/src/history.rs`):** Lưu trữ ngăn xếp ảnh chụp trạng thái `Snarl<DarkNode>`, `groups`, `custom_titles` với độ sâu tối đa 50 bước (< 5MB RAM).
  2. **Tự động chụp Snapshot:** Gọi `state.push_undo()` trước mọi thao tác xóa (`Delete`, `node_to_remove`), gom nhóm (`Ctrl + G`), rã nhóm (`Ctrl + Shift + G`), dọn sạch (`Clear All`), nạp preset (`Load Preset`).
  3. **Điều phối Phím tắt `Ctrl + Z` & `Ctrl + Y`:** Bắt chặn trong `keys.rs` khi tiêu điểm ở Node Graph để gọi `node_graph::undo` / `node_graph::redo`.
  4. **Nút bấm trực quan:** Bổ sung 2 nút `↶ Undo` và `↷ Redo` trên thanh công cụ Node Graph (tự động bật/tắt theo `can_undo` / `can_redo`).
  5. **Tách module `node_graph_menus.rs`:** Đưa menu thêm node và nạp preset ra module riêng (247 dòng), giúp `node_graph.rs` giảm mạnh từ 682 xuống 577 dòng (< 700 dòng).


### 35. Khắc Phục Triệt Để Lỗi Node Mất Snapshot Undo Khi Xóa (`Ctrl + Delete` / `Delete`) (2026-11-24)
- **Bối cảnh & RCA:**
  - Người dùng xóa node bằng tổ hợp `Ctrl + Delete` (hoặc `Delete`), node biến mất nhưng nút `↶ Undo` bị xám và `Ctrl + Z` không hồi phục được node (trong khi Group vẫn Undo được).
  - RCA:
    1. `vendor/egui-snarl/src/ui.rs` (dòng 1252-1260) có cơ chế tự tiện xóa node khỏi `snarl` bên trong hàm render `snarl.show()` mà không hề gọi `push_undo()`. Cụ thể `i.key_pressed(Key::Delete)` luôn trả về true cả khi giữ Ctrl.
    2. `snarl_id` bị lệch định danh giữa Ui cha và `canvas_ui` con, khiến `get_selected_nodes` ở ngoài truy vấn sai ID và nhận danh sách rỗng.
    3. `keys.rs` bỏ lọt tổ hợp `Ctrl + Delete` / `Ctrl + Backspace`.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Xóa bỏ cơ chế xóa ngầm trong `vendor/egui-snarl`:** Chuyển giao 100% quyền kiểm soát vòng đời xóa node cho Darkworks để đảm bảo luôn lưu snapshot Undo.
  2. **Chuẩn hóa ID với `SnarlWidget::new().id(...)`:** Đảm bảo `snarl_canvas_id` cố định nhất quán 100% giữa lúc render và lúc đọc danh sách chọn.
  3. **Bắt trọn `Ctrl + Delete` & `consume_key`:** Tiêu thụ chính xác các sự kiện phím trong cả `keys.rs` và `node_graph.rs`, ngăn ngừa hiện tượng lặp phím.
  4. **Xóa vùng chọn sau khi xóa:** Gọi `egui_snarl::ui::deselect_all_nodes` để làm sạch trạng thái chọn. Nút `↶ Undo` lập tức sáng đèn và `Ctrl + Z` hồi phục đầy đủ node cùng dây nối.

### 36. Tách Lõi `darkworks-node-graph-core` (L0) & Nối Cầu Node Graph ➔ Timeline / Compositor (2026-11-25)
- **Bối cảnh & Ràng buộc:** `xtask layers` cấm mọi crate tầng L0–L4 (`project`, `render`, `gpu`, `engine`) phụ thuộc vào `egui`. Trong khi đó `darkworks-node-graph` kéo `egui` và `egui-snarl`, nên chưa thể gắn Node Graph xuống `TrackItem` hay thực thi trong `crates/render`.
- **Quyết định kiến trúc:**
  1. **Tách crate `crates/node-graph-core` (L0):** Chứa mô hình thuần dữ liệu `NodeGraphDoc`, `DarkNode`, `DagEvaluator`, `WgslParser` (chỉ phụ thuộc `serde`, `serde_json`, `thiserror`). `crates/node-graph` (L5) cung cấp cầu nối 2 chiều `doc_from_snarl` / `snarl_from_doc`.
  2. **Lưu trữ trong `TrackItem` & Lệnh `Session::execute`:** Thêm `pub node_graph: Option<Box<NodeGraphDoc>>` vào `TrackItem` (`crates/project`); bổ sung các lệnh `nodeGraph.{setOnClip, createOverlayClip, applyScope, clearFromClip, getFromClip}` (`crates/engine`) ăn theo `Arc<Project>` Undo/Redo và `project.json`.
  3. **DAG Compositor & `CustomWgsl` GPU:** `crates/render/src/node_graph.rs` (+ `node_graph_ops.rs`) đánh giá đồ thị theo frame tại `Tick` hiện tại (hỗ trợ cả media clips và adjustment/overlay layers, trích xuất RMS/band cho `AudioReactor`), kết hợp `crates/gpu/src/custom_wgsl.rs` chạy fragment shader an toàn qua `push_error_scope`.
  4. **Đồng bộ UI (`node_graph_bridge.rs` & `timeline/clips.rs`):** Thêm nút `📌 Apply to Clip`, `🎬 Add as FX Clip`, `⛓ Gỡ`, kích hoạt `[ ▶ RUN WORKFLOW ]` trên `ActionNode`, live sync khi nhả chuột và vẽ badge `◈` Cyan trên clip Timeline.

### 37. Bổ Sung Hệ Thống Keyframe & `KeyframeCurve` Node Vào Giai Đoạn 4 (2026-11-25)
- **Bối cảnh:** Giai đoạn 3 mới triển khai chuyển động procedural (`TimeDriver` + `AudioReactor`), chưa có keyframe theo mốc thời gian cho Node Graph. Tuy nhiên khi dựng motion graphics thực tế vẫn cần điều khiển chính xác theo từng mốc `Tick` (Ease-In/Out, giữ yên, trượt vào/ra).
- **Quyết định của Giám Đốc:** Bổ sung hạng mục Keyframe vào **Giai đoạn 4 (Phase 4)** song song với Vello Canvas 2D Node, gồm 2 lớp:
  1. **Keyframe trực tiếp trên tham số của `DarkNode`:** Đặt/xóa/nhảy mốc `◀ ◆ ▶` theo Playhead (`Tick`), hỗ trợ `Hold`, `Linear`, `EaseIn`, `EaseOut`, `EaseInOut` / Cubic Bezier, lưu tương thích ngược bằng `#[serde(default)]`.
  2. **Node `KeyframeCurve` (Spline Signal):** Xuất tín hiệu `Scalar` để 1 đường cong keyframe điều khiển đồng bộ nhiều Node qua socket `Mod`, đồng thời kết hợp được với `TimeDriver` và `AudioReactor` và đóng gói vào `.preset.json`.

### 38. Lộ Trình Thay Thế 100% `Effects` & `Effect Controls` FilmCraft Bằng Node Graph + Kho Preset `.preset.json` (2026-11-25)
- **Mục tiêu:** Thay toàn bộ hiệu ứng cũ của FilmCraft bằng Node Graph + Thư viện `.preset.json` lưu sẵn, sau đó xóa hẳn UI `Effects` và `Effect Controls` cũ khỏi Darkworks.
- **Lộ trình an toàn 3 bước (không làm mất tính năng giữa chừng):**
  1. **Phase 3 (Task 3.8 / 3.12):** Nâng cấp Export/Import file `.preset.json` thật theo `NodeGraphDoc` (đầy đủ `nodes`, `pos`, `wires`, `groups`) + Thư mục User Presets dùng 1-click (hỗ trợ Replace/Chain).
  2. **Phase 4 (Task 4.7):** Xong Keyframe Node Graph + nối Transform Handles trên Program Monitor vào `Transform2D` + đóng gói các Video/Color Presets ➔ **Ẩn** `Effect Controls` và `Video Effects` cũ khỏi UI mặc định.
  3. **Phase 5 (Task 5.5):** Bổ sung Audio DSP Nodes & Edit-Point Transition Bridge trên Timeline ➔ **Xóa sạch** `PanelKind::Effects` và `PanelKind::EffectControls` cũ khỏi giao diện Darkworks.

### 39. Kiến Trúc Node & Preset Library (Search/Filter/Thumbnail Preview & Micro-Presets) (2026-11-25)
- **Bối cảnh:** Menu thả xuống `📂 Load Preset` không đủ khả năng tìm kiếm, lọc nhóm, xem trước và kéo-thả khi thay thế toàn bộ `Effects` + `Effect Controls` cũ (số lượng preset có thể lên 50–200+).
- **Quyết định kiến trúc đã duyệt:**
  1. **Node & Preset Library Browser:** Nâng cấp UI chọn Preset thành bảng thư viện có tìm kiếm real-time, lọc Category/Favorites, Quick Search `Tab` trên Canvas, và kéo thả trực tiếp vào Node Graph hoặc thẳng lên Clip Timeline.
  2. **Thumbnail Preview thống nhất:** Tái sử dụng ảnh mẫu `lumetri_presets::preview_image` chạy qua bộ thực thi Node Graph (cache ảnh nhỏ) để hiển thị thumbnail trực quan cho cả Color Presets cũ lẫn Custom User Presets.
  3. **Micro-Presets & Migrate `lumetri_presets`:** Đóng gói các hiệu ứng phổ biến thành Micro-Presets `.preset.json` (1–2 Atomic Nodes cài sẵn) và chuyển đổi dần `lumetri_presets` sang `ColorGrade` Presets kèm lộ trình nâng cấp Atomic Nodes tương ứng.

### 40. Nâng Cấp Toàn Diện Node Quang Học, Biên Dịch Nhánh Tuyến Tính Lên GPU (`gpu_plan.rs` + `OP_CHROMA_KEY = 37`) & Phân Tách Module Controls/Tests (2026-11-26)
- **Bối cảnh & RCA:**
  - `DistortLens` trước đó luôn hiện các ô `Radius` / `Center X/Y` dù chế độ không dùng (như `Posterize`, `ChromaticAberration`) và thiếu `Twirl`, `FindEdges`, `NoiseGrain`, `TurbulentDisplace`; `BlurSharpen` thiếu `RadialZoom`, `dimensions`, `repeat_edge`, `bokeh_sides`.
  - Khi chạy `Ultra Keyer` (hoặc `ultra_key` của FilmCraft) trên Timeline có video nền 4K (`V1`) + clip xanh lá (`V2`), máy lag nặng (~87% CPU) và còn viền xanh vì: (a) `GPU_EFFECTS` thiếu `"ultra_key"`, (b) `plan.rs` đẩy mọi clip có `node_graph` xuống `render_sequence` toàn khung trên CPU, và (c) `apply_keyer` dùng khoảng cách RGB tuyến tính không tách Y'CbCr hay choke biên.
- **Quyết định kiến trúc & Giải pháp:**
  1. **UI Controls lọc theo Mode & Tách Module:** Tách `crates/node-graph/src/node_controls_fx.rs` khỏi `node_controls.rs` để giữ mỗi file dưới trần 700 dòng (`438` & `319` dòng); chỉ vẽ tham số phù hợp với từng `DistortType` / `BlurType`, bổ sung đủ 4 chế độ Distort + 3 tham số Blur mở rộng.
  2. **GPU `OP_CHROMA_KEY = 37` (Y'CbCr Bt.709 + Anti-Fringe):** Triển khai `FxOp::ChromaKey` trong `crates/gpu/src/fx.wgsl`, `fx.rs` và `crates/render/src/gpufx.rs` (kèm mở khóa FilmCraft `"ultra_key"` khi không dùng `soften`/CC phụ), sử dụng tách chroma Y'CbCr Bt.709, 1px neighbor choke kẹp tọa độ biên (`clamp`), và kìm kênh màu chủ đạo (`spill_suppress`).
  3. **Biên dịch nhánh tuyến tính Node Graph lên GPU (`crates/render/src/nodes/gpu_plan.rs`):** Khi Media Clip mang đồ thị tuyến tính `VideoInput("Auto"|"Clip") -> Keyer/ColorGrade/BlurSharpen/DistortLens/CropMask/Transform2D -> Output`, `plan.rs` giữ nguyên ở `FramePlan::Layers` và chạy GPU `LayerFx`. Đồng thời tối ưu đường fallback CPU (`take_or_clone_texture`, bỏ `snapshot()` thừa khi không đọc nền, tái sử dụng `below_image` và `pool::recycle_f32`), tách `node_graph_tests.rs` khỏi `node_graph.rs` (416 dòng).
  4. **Phạm vi bàn giao phiên tiếp theo (`ultra-keyer-pro-upgrade.md`):** Chuyên tâm hoàn thiện `Ultra Keyer` bản Pro (`AlphaChannel` preview, `Pedestal/Highlight/Shadow/Choke/Soften/Spill Luma`, `LumaKey`, Eyedropper trên Monitor, và đưa nốt `Add as FX Clip` + mẫu 4 node `V1+Blend` lên GPU).

### 41. Kiến Trúc `NodeFxOp` Tách Riêng (`node_fx.wgsl` / `node_fx.rs`), `Ultra Keyer` Pro GPU 3-Pass, Shared Eyedropper & Domain-Split `gpu_plan.rs` (2026-11-27)
- **Bối cảnh & RCA:**
  - Cần nâng cấp `DarkNode::Keyer` lên chuẩn Pro (`ChromaKey` / `LumaKey`, `Pedestal/Highlight/Shadow`, `Choke/Soften`, `AlphaChannel`/`ColorChannel`, `Garbage Matte` / `Matte Out`) và tăng tốc 9 chế độ `DistortLens` + `RadialZoom` lên GPU mà không làm phình to `crates/gpu/src/fx.wgsl` hay `crates/render/src/gpufx.rs`.
  - Khi người dùng đặt clip nền xanh ở track `V2` và chọn `VideoInput("V2") -> Keyer` (hoặc thêm `Blend(Bg = "V1")`), cả khi `V1` có khoảng trống hoặc đang phát, `gpu_plan.rs` trả `None` khiến luồng rớt về CPU (`87% CPU`) vì trước đó `is_self_input` chưa nhận diện track chứa chính clip (`V2`) và `single_below_track_name` trả `None` lúc `V1` trống.
  - Ngoài ra `crates/render/src/nodes/gpu_plan.rs` chạm `705` dòng (vượt trần `700` dòng).
- **Quyết định kiến trúc & Giải pháp:**
  1. **Tách riêng module Compute Shader cho Node Graph:** Tạo `crates/gpu/src/node_fx.wgsl` (`503` dòng) + `crates/gpu/src/node_fx.rs` (`190` dòng), `crates/render/src/nodes/node_fx_ops.rs` (`536` dòng) + `node_fx_distort_cpu.rs` (`279` dòng), và `crates/node-graph-core/src/node_fx_types.rs` (`279` dòng) giữ cho `fx.wgsl`/`gpufx.rs`/`node.rs` gọn nhẹ dưới trần 700 dòng.
  2. **14 `NodeFxOp` GPU + Parity FilmCraft `ultra_key`:** Toàn bộ `ChromaKeyPro` (3-texture ping-pong `Matte -> Choke -> Finish` hỗ trợ `Choke`/`Soften`, `AlphaChannel`/`ColorChannel`, `Pedestal/Highlight/Shadow/Spill Luma`), `LumaKey`, `RadialZoom`, và 9 chế độ `DistortLens` (`Pixelate`, `ChromaticAberration`, `RippleWave`, `LensDistort`, `Twirl`, `FindEdges`, `NoiseGrain`, `TurbulentDisplace`) đều chạy GPU Compute Shader; đồng thời mở khóa GPU cho cả `Relaxed` / `Aggressive` / `Soften` / `Choke` / `AlphaChannel` / `ColorChannel` của FilmCraft `ultra_key`.
  3. **Shared Eyedropper & Self-Track / `Blend(V1)` / `FX Clip` GPU:** Tái sử dụng chung 1 bộ Eyedropper trên Program Monitor cho cả 4 node chọn màu (`Keyer` có auto-bypass khi hút màu, `ColorGrade`, `TextGenerator`, `ShapeGenerator`); cập nhật `gpu_plan.rs` + `plan.rs` hỗ trợ `VideoInput` trùng track của clip (`V2` trên track `V2`), `Blend(Bg = "V1" | "All Below")` kể cả khi `V1` trống, và `AdjustmentLayer` (`Add as FX Clip`) qua `PlanStep::Adjust`.
  4. **Tách Domain Helpers khỏi `gpu_plan.rs` (Cách 1):** Giữ `gpu_plan.rs` (`369` dòng) chỉ làm Graph Planner/Scheduler; chuyển logic biên dịch `FxOp` của từng node về `color.rs` (`383` dòng), `blur_distort.rs` (`450` dòng) và `transform_blend.rs` (`290` dòng) để dễ mở rộng cho các node GPU mới mà không lặp lại tình trạng file vượt 700 dòng.

### 42. Nâng Cấp `Transform2D` 100% GPU (`ResampleArea`, `Uniform Scale`, `Skew`), `Blend` Nối 1 Dây & Quy Hoạch `CropMask` / `Transform 3D` (2026-11-28)
- **Bối cảnh & RCA:**
  - Khi test `Transform2D -> Ultra Keyer -> Blend -> Final Output` nhưng mới cắm 1 đầu vào `Blend` (chưa nối `VideoInput(V1 / All Below)` vào `Background`), `gpu_plan.rs` trả `None` khiến toàn bộ đồ thị rớt về CPU.
  - Ngoài ra `Transform2D` trước đó bị chặn fallback CPU khi `|Scale| < 0.5` hoặc nối `Scale Mod`, và thiếu `Uniform Scale` cùng `Skew / Skew Axis`.
- **Quyết định kiến trúc & Giải pháp:**
  1. **`Blend` nối 1 dây chạy GPU (`gpu_plan.rs`):** Trong `trace_linear_from` & `compile_chain_ops`, nếu `Blend` không nối `Mask`: chỉ nối `Background` ➔ pass-through GPU; chỉ nối `Foreground` (`mode != Dissolve`) ➔ pass-through hoặc `FxOp::AlphaAdjust` trên GPU (khớp 100% với hành vi trộn nền trong suốt ở CPU).
  2. **Nâng cấp `Transform2D` Pro (`Uniform Scale`, `Skew / Skew Axis`, `NodeFxOp::ResampleArea`):**
     - Bổ sung `uniform_scale`, `skew`, `skew_axis` với `#[serde(default)]` (giữ tương thích ngược `project.json`/`.preset.json` cũ; tạo mới qua `DarkNode::default_transform()` mặc định bật `uniform_scale: true`).
     - Thêm `NodeFxOp::ResampleArea` (`OP_NODE_RESAMPLE_AREA = 114` trong `node_fx.wgsl` + `resample_area_cpu` parity 1:1) siêu lấy mẫu `2×2..8×8` khi `minify > 2.01`, gỡ bỏ `static_chain_ok` trong `gpu_plan.rs` để cả `|Scale| < 0.5` lẫn `Scale Mod` chạy 100% trên GPU.
  3. **Quy hoạch `CropMask` & `Transform 3D`:**
     - **`CropMask` (Phase 4 — `Task 4.7`, Cách 1):** Giữ 1 Node `Crop / Mask` đa năng với 2 chế độ (`Edge Crop` 4 cạnh + `Bezier / Pen Mask` nối công cụ bút/Ellipse/Polygon trực tiếp trên Program Monitor từ `masks.rs` & `mask.wgsl`, bổ sung chân `Matte Out`).
     - **`Transform 3D` (Phase 7 — `Task 7.1`, sau Milestone/Production):** Tách thành Atomic Node độc lập (Lightworks 3D DVE / Homography 3×3: `Pos X/Y/Z`, `Rot X/Y/Z`, `Pivot`, `Perspective`, `Hide Backface`) tái sử dụng toán học từ `basic_3d` / `rotate_3d` và chạy GPU WGSL.

### 43. Nâng Cấp UX `TimeDriver` (`Clip01` & `Duration`), `Add as FX Clip` Thông Minh Cho `Transition` & Dùng Chung Động Cơ Chuyển Cảnh FilmCraft (Phương Án A) (2026-11-28)
- **Bối cảnh & RCA:**
  - `Add as FX Clip` trước đó luôn gán cứng `seconds: 5.0` tại `playhead` khi không có Mark In/Out, còn `TimeDriver` chỉ chạy theo `time_sec * speed` và thiếu ô nhập `Duration (s)`, khiến FX Clip dài hơn hiệu ứng và phải move/resize thủ công.
  - Ngoài ra `apply_transition` trong `transform_blend.rs` trước đó tự viết tay 8 nhánh rút gọn (như `ZoomPush` thu nhỏ Clip B còn `0.35x` lộ viền xám, thiếu easing & motion blur) thay vì gọi `crate::transitions::apply_scaled` của FilmCraft.
- **Quyết định kiến trúc & Giải pháp:**
  1. **`TimeDriver` (`Clip 0→1` & `Duration (s)` đồng bộ `Speed`):** Bổ sung `TimeMode::Clip01` (`(timeline_time_sec / clip_duration_sec).clamp(0.0, 1.0)`) và `DagEvaluator::evaluate_signals_for_clip`; thêm ô `Duration (s)` đồng bộ 2 chiều với `Speed` (`1.0 / duration`) cho `Linear`/`SineLoop`/`PingPong`.
  2. **`Add as FX Clip` thông minh (`NodeGraphDoc::overlay_hint` + `create_overlay_clip`):** Ưu tiên theo thứ tự: `Mark [In, Out]` (tôn trọng 100% vùng đánh dấu, vd Markzone `3s` + `TimeDriver 2s` chạy `2s` đầu giữ cuối) ➔ `TimeDriver` theo giây (vd `2s`, tự kẹp trong vùng overlap nếu đang đứng trên overlap) ➔ tự bắt vùng giao nhau (`Overlap`) khi dùng `Clip01` hoặc chưa có `TimeDriver` ➔ mặc định `2.0s` cho `Transition` (`5.0s` cho đồ thị khác).
  3. **Phương án A cho `DarkNode::Transition`:** Giữ nguyên độ gọn Atomic 8 kiểu, chuyển `apply_transition` sang gọi chung `vtransition::find_transition` + `crate::transitions::apply_scaled` (`film_dissolve`, `linear_wipe`, `push`, `iris_round`, `motion_camera`, `dip_to_color`, `blur_dissolve`), hỗ trợ cả 2 clip gối đầu lẫn 1 clip chuyển sang đen.
  4. **Giữ tính minh bạch Node Graph:** Không thêm chế độ `Auto` ngầm vào `Transition` (tránh trùng lặp với `TimeDriver (Clip01)` và giấu luồng tín hiệu). Ghi chú tồn đọng về Wipe hình học Vello (`Task 4.3`), chuyển cảnh 3D (`Task 7.1`/`7.2`) và Optical Flow `Morph Cut` (`Task 7.2`) vào `master-plan-a-z.md`.

### 44. Tối Ưu Bộ Luật Buồng Lái AI: Tách `scope-*.md` (`glob`), Bỏ `self-improve.md` & `.agents/AGENTS.md` (2026-11-29)
- **Bối cảnh & Vấn đề:** Tổng payload `always_on` từng lên tới `41,175` bytes trên 6 file (do `.agents/AGENTS.md` trùng 100% `AGENTS.md`, `darkworks-system-rules.md` chép lại `AGENTS.md`, `improve.md` phình `11.6 KB` kể lể lịch sử, `docs-management.md` nạp mọi lúc dù chỉ dùng lúc sửa doc, còn `self-improve.md` bỏ quên thành "nghĩa địa log").
- **Quyết định tái cấu trúc:**
  1. **Loại bỏ trùng lặp:** Xóa `.agents/AGENTS.md` và `.darkworks-ai/2-memory/self-improve.md` (lỗi từng ca lưu ở `checkpoint.md` / `3-modules/<crate>/architecture.md`); rút gọn `darkworks-system-rules.md` (`1,764` bytes) và `improve.md` (`1,156` bytes).
  2. **Nạp theo đúng ngữ cảnh (`glob` & `model_decision`):** Đưa bẫy riêng từng vùng về `.agents/rules/scope-render-gpu.md` (`**/crates/render/**, **/crates/gpu/**`) và `.agents/rules/scope-node-graph-ui.md` (`**/crates/node-graph/**, **/crates/ui-egui/**, **/vendor/egui-snarl/**`); chuyển `docs-management.md` sang `trigger: model_decision`.
  3. **Đồng bộ vòng đời ca làm việc:** Cập nhật `start_session`, `end_session` (`skills/` & `workflows/`) và `AGENTS.md` để không đọc lại `improve.md` thừa và áp dụng nguyên tắc "Vào kỹ – Ra định kỳ" (hễ đã khóa bằng test/lint hoặc qua phase thì xóa khỏi rule).
- **Kết quả:** Tổng dung lượng `always_on` giảm từ `41,175` bytes xuống `15,898` bytes (~61.4%).

### 45. Nâng Cấp `AudioReactor` Chuẩn Beat-Sync (`Threshold`, `Offset`, Causal `Decay`, `Shake Out`) & Chốt `Auto Cut Silence` Thuần RMS/dB Không Dùng Silero VAD (2026-11-29)
- **Bối cảnh & Nhu cầu:**
  - Người dùng test `AudioReactor` cho các hiệu ứng giật theo nhịp kiểu CapCut nhận thấy 3 hạn chế: (a) `Scale Mod` của `Transform2D` nhân trực tiếp từ `0.0` làm video co rúm khi im lặng, (b) thiếu `Threshold` cắt tạp âm nền & `Attack/Decay` nhân quả, và (c) `Vec2 Out` / `Rot Mod` chỉ giật 1 chiều dương thay vì lắc âm/dương (`±`).
  - Đồng thời Giám Đốc chốt **không dùng Silero VAD / AI** cho tính năng `ActionNode -> Auto Cut Silence`, chỉ dùng đo ngưỡng RMS/dB thuần túy trên sóng PCM (siêu nhẹ, không phụ thuộc ONNX).
- **Quyết định kiến trúc & Giải pháp:**
  1. **Nâng cấp `DarkNode::AudioReactor` tương thích ngược (`#[serde(default)]`):** Bổ sung `threshold`, `offset`, `decay`, `shake`, và cổng Output thứ 3 **`Shake Out` (`Scalar`, pin `2`)** vào `crates/node-graph-core/src/node.rs` + `evaluator.rs` (`EvaluationContext::pin_scalar_outputs`, dao động lắc xác định theo `timeline_time_sec`).
  2. **Envelope Nhân Quả & Chia Sẻ Helper RMS/dB (`crates/render/src/nodes/signals.rs`):** Đổi `compute_audio_rms_map` sang bộ dò đường bao nhân quả (`Smooth` điều khiển Attack `2..122ms`, `Decay` điều khiển Release `15..465ms`), cập nhật `lookup_scalar` đọc theo `(src_id, out_pin)`, và export `mono_rms_peak` + `linear_rms_to_db` qua `crates/render/src/nodes.rs` để tái sử dụng trực tiếp cho `Auto Cut Silence` trong `crates/engine`.
  3. **Giao diện `AudioReactor` (`viewer.rs`, `node_controls.rs`):** Hiển thị 3 chân Output (`Peak Value`, `Vec2 Out`, `Shake Out`) và các ô `Offset`, `Thresh`, `Decay`, `Shake (± Oscillate)`.

### 46. Dời `BlackNode` Hoàn Chỉnh (`Dynamic ExposedPort`, Drill-down & GPU Flatten) Sang Phase 7 Sau Production (`Task 7.3`) (2026-11-30)
- **Bối cảnh:** Khi kiểm tra hiện trạng `DarkNode::BlackNode` (`crates/node-graph-core/src/node.rs`) và `BlackNodeSubgraph` (`crates/node-graph/src/compound.rs`), mới có phần vỏ struct + prototype preset, chưa nối cổng Input/Output động theo từng preset, thuật toán Pack/Unpack, Drill-down stack, và bộ thực thi `crates/render/src/node_graph.rs`. Đồng thời trong Phase 3–6 đã có `VisualGroup` (chống rối trực quan) và `.preset.json` Replace/Chain (`Task 3.8`).
- **Quyết định của Giám Đốc:** Tách riêng `BlackNode` hoàn chỉnh thành phân hệ lớn để triển khai ở **Giai đoạn 7 sau Milestone Production (`Task 7.3` trong `master-plan-a-z.md`)** theo đặc tả [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md), nhằm tập trung nguồn lực dứt điểm các tính năng NLE thiết yếu trước mắt (`AudioReactor`, Atomic Nodes, `Auto Cut Silence` thuần RMS/dB, `Task 3.9` Preset Browser, Phase 4–6).
- **Ranh giới thiết kế đã chốt cho Phase 7:** Chống rối 2 chiều (`Collapse Selection/VisualGroup` + `Import Preset as Black Box`), mỗi `BlackNode` tự mang danh sách `ExposedPort` Input/Output động kèm ánh xạ `(internal_node_id, internal_pin)`, tách module độc lập (`node-graph-core/src/compound.rs`, `render/src/nodes/black_node.rs`, `ui-egui/src/panels/node_graph_blackbox.rs`) giữ mọi file dưới 700 dòng.

### 47. Tách `ActionNode` Khỏi Effect Node Graph Sang Kiến Trúc `Workflow / Automation Graph` Riêng (2026-11-30)
- **Bối cảnh & Phản biện của Giám Đốc:** Việc đặt `ActionNode` chung với Effect Node Graph (60 FPS) và nhồi toàn bộ thao tác Timeline vào 1 node hoặc bắt user dựng 4–5 node (đọc audio ➔ AI ➔ dịch ➔ text) ngay trên bảng hiệu ứng hình ảnh tạo ra sự chồng chéo, phi lý.
- **Quyết định kiến trúc:**
  1. **Tách làm 2 đồ thị riêng biệt:** **Tab 1 `Effect Node Graph`** chỉ làm xử lý hình ảnh/VFX/Audio-React 60 FPS gắn vào Clip; **Tab 2 `Workflow / Automation Graph`** (kiểu n8n/ComfyUI chạy 1 lần ở cấp Project/Timeline qua `Session::execute`, `Ctrl+Z` 1 lượt) nơi dây nối truyền dữ liệu thật (`ClipRef`, `TimeRanges`, `AudioBuffer`, `Transcript`, `FxPreset`, `Trigger`).
  2. **1-Click `.workflow.json` cho Editor thường:** Đóng gói sẵn các pipeline phức tạp (*Auto Cut Silence*, *Auto Sub + Dịch*) thành `.workflow.json` chạy bằng 1 nút bấm trên Timeline; chỉ mở bảng `Workflow Graph` khi cần tùy biến quy trình.
  3. **Chuyển toàn bộ sang Phase 5 (`Task 5.1`, `Task 5.2`, `Task 5.6`):** Phase 3 tập trung **100% vào Node Effect** (kế tiếp là **`Task 3.9` Thư viện Preset & chuyển Effect/Lumetri FilmCraft sang DarkNode `.preset.json`**). Toàn bộ `Workflow / Automation Graph` và `Auto Cut Silence` (RMS/dB, bỏ Silero VAD) triển khai ở **Phase 5** theo [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md).

### 48. Thiết Kế Responsive `Nodes & Presets` Browser (`Pop-out Gallery`, `Tab` Quick Search) & Nâng Cấp 18/18 Lumetri `ColorGrade` CPU/GPU (`Task 3.9`) (2026-12-01)
- **Bối cảnh & Yêu cầu Giám Đốc:** Khi thay thế `Effects` cũ bằng kho hàng trăm `.preset.json`, ngăn hẹp cạnh `Project` không đủ chỗ hiển thị lưới thumbnail; đồng thời cần chuyển đủ 18/18 `lumetri_presets` sang `DarkNode::ColorGrade` (bao gồm 6 preset dùng `look`, `wheel_*`, `curve_*`) mà không mất đường GPU 60 FPS.
- **Quyết định kiến trúc & Giải pháp:**
  1. **UI Browser 3 chế độ (Ska App Design):** Dock `PanelKind::NodeLibrary` tự thích ứng hẹp (`< 480px` list gọn) ➔ rộng (`>= 480px` sidebar + lưới), **Pop-out Gallery** lớn dùng `ScrollArea::show_rows` (Virtual Scroll) + Lazy Render (`2` thumb/frame) + PNG Disk Cache (`<data_dir>/Node Presets/.cache/`), và **Quick Search `Tab`** ngay trên Canvas Node Graph tìm chung 18 Atomic Nodes + Presets.
  2. **18/18 `ColorGrade` Parity CPU & GPU (`NodeFxOp::ColorLookWheels` + `ColorCurve1D`):** Mở rộng `DarkNode::ColorGrade` (`#[serde(default)]` tương thích ngược) và triển khai đủ trong `color.rs` lẫn `node_fx.wgsl` + `node_fx.rs`, giúp mọi preset màu giữ nguyên GPU Compute Shader.
  3. **Unified Thumbnail & Kéo-Thả Timeline:** Dùng `preview_node_graph_thumbnail` trên `lumetri_presets::preview_image` để đồng bộ diện mạo thumbnail, kết nối `nodeGraph.applyPresetToClip` (`Replace`/`Chain`, hỗ trợ Undo `Ctrl+Z`) khi kéo thả lên Canvas hoặc Clip Timeline.
  4. **Tránh tự Deadlock Mutex khi render chéo panel:** Không gọi `node_graph::with_state(ctx, ...)` từ bên trong `node_graph::show` khi đang giữ khóa `Arc<Mutex<NodeGraphState>>`; dùng `collect_all_presets_with_state(app, state)` truyền thẳng `&mut NodeGraphState`.
  5. **Thống nhất cổng duyệt Preset & gọn Toolbar (2026-12-02):** Bỏ menu `📂 Load Preset` trùng lặp; toàn bộ việc tìm/duyệt/nạp/xóa Preset đi qua `Nodes & Presets` / `📚 Gallery` / `Tab` Quick Search (User Preset xóa qua menu chuột phải `delete_user_preset_by_id`), còn Toolbar `Node Graph` chỉ giữ `📚 Gallery` và menu gọn `💾 Preset` (`Save`, `Export`, `Import`, mở/quét lại thư mục).

### 49. Chuẩn Hóa `1 Preset = 1 File .preset.json` (`assets/presets/`), Hỗ Trợ Gói Thương Mại (`Preset Packs`) & Lộ Trình Chuyển Giao Cuốn Chiếu FilmCraft (2026-12-02)
- **Bối cảnh:** Việc viết cứng các Preset hệ thống bằng code Rust (`preset_catalog_color.rs`, `preset_catalog_fx.rs`, `crates/node-graph/src/preset.rs`) làm file Rust nhanh phình chạm trần `700` dòng và không khớp định hướng thuần văn bản mở cho các gói Preset mở rộng (như TikTok Pack / CapCut Pack) sau này. Đồng thời việc chuyển toàn bộ ~304 `effect_defs()` của FilmCraft cần tách rõ cái chuyển theo từng Phase, cái cần nâng cấp Atomic Node, và cái loại bỏ.
- **Quyết định đã chốt với Giám Đốc:**
  1. **Mỗi Preset là 1 file `.preset.json` độc lập (`assets/presets/`):** Chia theo thư mục danh mục (`builtin/`, `color-grade/`, `color-fx/`, `blur-glow/`, `distort-stylize/`, `keyer-matte/`, `transform-motion/`, `overlay-text/`, `transitions/`, `audio-fx/`); `crates/node-graph-core/build.rs` quét đệ quy lúc biên dịch và nhúng via `include_str!` (0 dependency mới, không lỗi thiếu asset khi đóng gói binary, giữ file Rust gọn vĩnh viễn). Lưu ý thư mục `color-grade/` giữ đúng 18 Lumetri Color presets (`PresetSource::ColorLook`), các preset màu FX khác đặt ở `color-fx/`.
  2. **Hỗ trợ `Preset Packs` cho User Presets (`<data_dir>/Node Presets/`):** Thêm `id`, `pack`, `aliases` (`#[serde(default)]`) vào `NodeGraphPresetDoc`; nâng cấp `scan_user_presets_recursive` quét đệ quy thư mục con (lấy tên thư mục cấp 1 làm `pack` mặc định) và `delete_user_preset_by_id` dùng `user:<rel_path>` an toàn.
  3. **Chuyển giao FilmCraft Effect ➔ Node Preset cuốn chiếu 4 chặng & tách Tầng A / Tầng B ([filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md)):**
     - **Làm Tầng A trước (Phase 3 Đợt 1 — chỉ JSON trên 18 Atomic Nodes sẵn có):** Đã bổ sung 24 Preset Tầng A (tổng `73` System Presets) + alias Legacy/VR.
     - **Làm Tầng B sau (Phase 3 Đợt 2–3 — Cách 1):** Nâng cấp gọn Atomic Nodes tái sử dụng `FxOp` GPU sẵn có của FilmCraft (`Levels`, `LeaveColor`, `ColorReplace`, `AscCdl`, `VideoLimiter`, `RoundedCrop` / `DropShadow` / `Gradient` / `Spherize` / `Emboss` / `ChannelBlur`, mở rộng `TransitionType` 2D).
     - **Chuyển Keyframe sau Phase 3:** Làm Keyframe + `KeyframeCurve` ở Phase 4 (`Task 4.5`–`4.6`), rồi mới bổ sung Motion Ease Presets và ẩn bảng `Effects` cũ (`Task 4.7`). Chặng 3 (Phase 5) chuyển Audio DSP + `Workflow Graph` (`warp_stabilizer`, `auto_reframe`, batch `time_remap`) + `VideoInput` `Time Offset` (`echo`, `posterize_time`) và xóa sạch `Effects` cũ; Chặng 4 (Phase 7) làm `Transform 3D` & `Transition 3D` / `Morph Cut`.
     - **Loại bỏ có kiểm soát khỏi Preset UI:** `Legacy` trùng lặp (`11` Video Effects + `21` Transitions), `Obsolete` (`10` Video Effects + `7` Transitions), `Immersive VR 360°` (`19` IDs), `Intrinsic` (`6` IDs), và `2` hiệu ứng Broadcast/DPX cũ (chỉ giữ Search Alias cho các mục có bản thay thế).

### 50. Visual Group Auto-Fit Theo `Rect` Thực Tế (`final_node_rect`), Tự Bọc Tên Preset & Định Tuyến `All Below`/`Auto` Cho `Transition` (2026-12-03)
- **Bối cảnh & Các vấn đề phát hiện khi nghiệm thu Tầng A trên GUI:**
  1. `News Ticker` chưa nối `TimeDriver` sang `TextGenerator (Pos Mod)`, trong khi `Audio Waveform Line` thừa `TimeDriver` không nối đi đâu (`RippleWave` tự chạy theo `time_sec`).
  2. Toàn bộ `67` Preset ngoài `5` Built-in + `Lower Third` thiếu Visual Group mang tên Preset; đồng thời `Auto-Fit` / `Ctrl + G` dùng kích thước giả định cứng `220×160` và các file JSON đặt cột sát (`270–320px`) khiến node lớn (`ColorGrade`, `AudioReactor`) bị cấn mép và tràn khỏi khung Group.
  3. Khi dùng `Linear Wipe (2s)` (cũng như toàn bộ `8` Transition Presets có cặp `VideoInput("All Below")` + `VideoInput("Auto")`), `resolve_video_input` trước đó fallback `.or(clip_image)` cho `All Below` và `.or(below_image)` cho `Auto` khiến `Clip A == Clip B` ở cả `Apply to Clip` trên `V1` lẫn `Add as FX Clip`.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Đo `Rect` thực tế bằng `SnarlViewer::final_node_rect` (`crates/node-graph/src/viewer.rs`):** Trong `egui_snarl`, `r.response.rect` đã nằm sẵn trong Graph Space (`snarl_layer_id` đã áp `to_global`), nên lưu trực tiếp vào `NodeGraphState::node_rects` (tuyệt đối không nhân thêm `to_global.inverse()`) để `Ctrl + G`, `Auto-Fit` và `apply_pending_group_fits` ôm khít 100% node con ở mọi tỷ lệ zoom/pan.
  2. **Tự động bọc Visual Group mang tên Preset & nới bố cục `73` JSON:** Bổ sung `ensure_preset_visual_group` & `chain_node_graphs_with_label` (`crates/node-graph-core/src/preset.rs`, tách test sang `preset_tests.rs`) cho cả UI và Engine (`applyPresetToClip`), đồng thời nới cột ngang `>= 390px` và khoảng cách dọc trong `assets/presets/**/*.preset.json`.
  3. **Tách bạch nguồn `All Below` / `Auto` cho `Transition` (`crates/render/src/nodes/signals.rs`, `gpu_plan.rs`):** Bỏ `.or(clip_image)` ở `All Below`; khi `FX Clip` chạy đồ thị có cả `All Below` và `Auto` (`doc_has_dual_below_and_auto`), tự tách track ngay dưới (`V2` -> `Auto`) với các track dưới nữa (`V1` -> `All Below`) nếu có `>= 2` track dưới, hoặc trả ảnh rỗng/đen cho `Auto` nếu chỉ có `<= 1` track dưới (giữ nguyên fallback `Auto -> below_image` cho filter 1 đầu vào). Bổ sung `DarkNode::Transition` vào `graph_replaces_below`.


### 51. Chuẩn Hóa Kiến Trúc `1 File Main + 1 Folder Theo Nhóm` (`build.rs` Auto-Scan Shader) & Hoàn Thành Nâng Cấp Tầng B1/B2 (`149` Presets) (2026-12-04)
- **Bối cảnh:** Để mở rộng hàng loạt node Tầng B1/B2 mà mọi file mã nguồn Darkworks vẫn giữ dưới ngưỡng `700` dòng (cả shader WGSL, UI Controls lẫn Render/Core), cần thống nhất cấu trúc thư mục theo nhóm ngay từ trước khi thêm tính năng.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Quy chuẩn `1 File Main + 1 Folder Theo Nhóm` (cập nhật vào `system_map.md` & `.agents/rules/improve.md`):**
     - `crates/gpu/build.rs` tự động quét `crates/gpu/src/node_fx/*.wgsl` (`common.wgsl`, `keyer.wgsl`, `color.wgsl`, `distort.wgsl`, `stylize.wgsl`) và sinh hàm `dispatch_node_fx_groups` vào `$OUT_DIR/node_fx_merged.wgsl`.
     - Tách `node_controls.rs` ➔ `node_controls/{generators,color_keyer,blur_distort,transform_crop_blend,transition}.rs`; tách `signals.rs` ➔ `video_input.rs` + `audio_signals.rs`; tách `impl DarkNode` ➔ `node_methods.rs` + `node_tests.rs`.
  2. **Hoàn thành Tầng B1 + B2 trên Atomic Nodes (`Box<ColorGradeExtra>` & `#[serde(default)]`):**
     - Bọc `extra: Box<ColorGradeExtra>` trong `DarkNode::ColorGrade` để tránh `clippy::large_enum_variant` mà vẫn giữ JSON phẳng tương thích 100% với 73 preset cũ; bổ sung Levels, ASC CDL, Channel Mixer, Color Balance, Leave Color, Color Replace/Change Color, Video Limiter, Hue Shift (`color_extra.rs`), `BlurType::ChannelBlur`, 13 `DistortType` mới (`stylize.wgsl` + `stylize_fx.rs`), `KeyerMode::{ColorPass, Extract, TrackMatte}`, `ShapeType` Gradients, `CropMask` bo góc (`RoundedCrop`) & **49/49 `TransitionType`** (`transition_types.rs` + `TransitionRenderParams`).
  3. **Đóng gói đủ `76` `.preset.json` mới (tổng `149` System Presets nhúng):** Khóa kiểm định qua `all_embedded_presets_parse_and_validate_dag` (đủ `49/49` Transitions) và `micro_fx_thumbnails_render_cleanly_and_differ_from_base`.
  4. **Lộ trình GPU cho `Transition` (`Whip` v.v.):** Tạm giữ `DarkNode::Transition` đi qua CPU `transitions::apply_scaled` ở Phase 3; việc GPU hóa đồ thị 2+ đầu vào (`Task 4.8` Multi-Branch GPU DAG Texture Pool) và shader WGSL cho các transition phổ biến (`Task 7.2`) thực hiện ở Phase 4 & 7.

### 52. Keyframe Tham Số Node, `KeyframeCurve` Node, Auto Cut Silence & Ẩn `Effects` Cũ (Phase 4.5/4.6/4.7 + Phase 5.1/5.5) (2026-12-31)
- **Bối cảnh:** Phase 4 cần hệ thống keyframe để lái tham số node theo thời gian, đồng thời Phase 5 cần `Auto Cut Silence` thuần RMS/dB và loại bỏ panel `Effects`/`Effect Controls` cũ của FilmCraft khỏi UI mặc định.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Thời gian keyframe dùng `f64` giây (clip-relative), KHÔNG dùng `Tick`:** Khớp `EvaluationContext::timeline_time_sec` hiện có, tránh thêm phụ thuộc mới và đúng với bộ duyệt đang dùng. `KeyframeCurve` hỗ trợ `Absolute` (giây) và `Normalized01` (0%→100% clip) để đóng gói `.preset.json`.
  2. **Quy ước tên track keyframe dùng dot-notation:** `position.x`/`position.y`/`scale.x`/`scale.y` (Vec2 theo kênh), `scale` (uniform cả 2 trục), và tên scalar (`rotation_deg`, `opacity`, `top`, `bottom`, `left`, `right`, `feather`, `exposure`, `contrast`, `saturation`, `gamma`, `radius`, `intensity`, `angle_deg`, `corner_radius`, `stroke_width`, `alpha_opacity`). Hàm `apply_keyframe_overrides` match từng variant `DarkNode` để ghi đè tham số.
  3. **Lưu keyframe trong `NodeGraphDoc.keyframes: BTreeMap<usize, NodeKeyframeSet>`** (`#[serde(default)]` + `skip_serializing_if` rỗng) — tương thích ngược 100% với `project.json`/`.preset.json` cũ. `split_track_at` (edit crate) clone toàn bộ `TrackItem` nên mảnh clip còn lại sau khi cắt vẫn giữ nguyên `node_graph` FX.
  4. **Áp keyframe ở CẢ 2 đường render:** CPU (`eval_doc_with_video_input`) và GPU (`gpu_plan::compile_chain_ops` — nếu chỉ áp CPU thì preview GPU bỏ qua keyframe, đây là lỗi đã sửa).
  5. **`Auto Cut Silence` (`timeline.autoCutSilence`):** Quét audio sequence bằng `mono_rms_peak` + `linear_rms_to_db` (không Silero VAD/ONNX), tìm khoảng dưới `thresholdDb` (mặc định -40 dBFS) dài hơn `minSilence` (0.5s), thêm `padding` (0.1s) mỗi biên, rồi `edit::transcript::ripple_delete_ranges` cắt & dồn trong 1 bước Undo. Đặt trong module riêng `crates/engine/src/auto_cut.rs` (không nhồi `commands.rs`).
  6. **Ẩn `Effects`/`EffectControls` khỏi workspace mặc định, menu Window & phím tắt Shift+5/Shift+7:** Giữ nguyên enum variant + file panel (vì còn chứa Audio FX & Transition cho tới Phase 5) nhưng thay bằng `NodeGraph` + `NodeLibrary` trong workspace Editing; nút Search mở `NodeLibrary`.
- **Các file đụng tới:** `node-graph-core/{keyframe,node,node_methods,evaluator,doc,preset,lib}.rs`, `node-graph/{node_controls/generators,viewer,doc,preset,node}.rs`, `render/{node_graph,gpu_plan}.rs`, `engine/auto_cut.rs` + `commands.rs`, `ui-egui/{dock,menus,header,app/window,panels}.rs`.

### 53. Software HEVC + AV1 Encoders & Software Baseline (Phase 6.1) (2026-12-31)
- **Bối cảnh:** Phase 6.1 cần export HEVC (H.265) và AV1 mà máy không có NVIDIA GPU (chỉ VA-API + ffmpeg). Trước đây 2 format này chỉ chạy qua hardware NVENC/VideoToolbox (probe-only), nên `has_builtin_encoder()` trả `false`.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Dùng encoder pure-Rust `craft_video::hevc`/`craft_video::av1`** (mirror `H264Encoder`): 8-bit Main 4:2:0, sRGB/709 RGBA8 → limited-range BT.709 qua `h264_input` converter rồi widen vào u16 planes; length-prefixed (HEVC) / OBU (AV1) samples; `duration = rate.den`; không B-frame nên `composition_offset = 0`, `flush` rỗng. `sample_entry()` dùng `SampleEntry::hevc(HevcConfig::parse(&enc.hvcc()), w, h)` / `av1(Av1Config::parse(&enc.av1c()), w, h)` với fallback từ `parameter_sets()` nếu record không đọc được.
  2. **Software encoder là baseline (`has_builtin_encoder()` = true):** `Format::Hevc`/`Av1` luôn `available()`; hardware (NVENC/VideoToolbox) vẫn `register_encoder` chèn **đầu** danh sách và được thử trước. Với `HardwareEncoding::Off`, nvenc/vt factory trả `None` (đã thêm check `Auto`) để software chạy.
  3. **UI Export cập nhật:** hiện `hardwareEncoding` toggle cho HEVC/AV1 (Auto = hardware trước), cho phép CRF (ConstantQp — software có quality knob), giữ two-pass H.264-only; nhãn "Built-in software (H.265; hardware where available)".
- **Các file đụng tới:** `export/{Cargo.toml,src/hevc_av1.rs (mới),src/encoders.rs,src/format.rs,src/registry.rs,src/job.rs,src/settings_tests.rs,tests/it/pool_trim.rs}`, `platform/{src/hardware_encode.rs,src/nvenc/export.rs,tests/it/{hardware_encode,nvenc_hevc_export,nvenc_hevc_probe}.rs}`, `ui-egui/{src/panels/export_mode/settings.rs,tests/it/export_ui.rs}`.
- **Ghi chú test:** 2 test H.264 (`software_h264_keeps_the_filmcraft_encoder_identification`, `h264_high10_and_all_intra_export`) fail **pre-existing** — đã xác nhận bằng `git stash` chạy lại trên HEAD trước thay đổi; không liên quan HEVC/AV1.

### 54. Canvas 2D Node (Vello + cosmic-text), PenMask & Workflow Graph (Phase 4.1–4.4/4.7 + Phase 5.6) (2026-12-31)
- **Bối cảnh:** Phase 4 cần Generator Node vẽ vector/infographic/karaoke trên GPU; Task 4.7 cần Pen Mask đa giác tự do; Task 5.6 cần thực thi `ActionNode` theo scope.
- **Quyết định kiến trúc & Giải pháp:**
  1. **`CanvasScene`/`CanvasShape`/`CanvasText` nằm ở `darkworks-node-graph-core::canvas` (thuần data, serde)** — không đưa vào `filmcraft-canvas` để `DarkNode::Canvas2D` giữ được scene trong `project.json` mà node-graph-core (L0) không kéo theo Vello/cosmic-text nặng. `filmcraft-canvas` phụ thuộc node-graph-core (hướng lên), `filmcraft-render` gọi `render_scene`.
  2. **Dùng vello_cpu (CPU rasterizer) làm đường eval mặc định:** đường eval hiện tại là CPU DAG (`eval_doc_with_video_input`), không có `wgpu::Device` handle; vello_cpu xuất `PremulRgba8` → chuyển premul linear f32 đúng định dạng `Image`. DoD 4 "thuần GPU" đạt một phần (kết quả nạp texture GPU ở composite); nâng vello GPU cần refactor tầng render — ghi nhận là hướng mở.
  3. **Text vẽ bằng glyph outline (swash) thay vì bitmap atlas:** cosmic-text layout (size/weight/align, Unicode tiếng Việt) → mỗi glyph lấy `scale_outline` → `BezPath` → `fill_path`. Sắc nét ở mọi kích thước, không phụ thuộc DPI atlas.
  4. **`PenMask` là matte generator thuần (0 input / 1 texture output)** render qua `filmcraft_render::mask::coverage` (nonzero winding) vào premultiplied black matte — đúng vai trò Garbage Matte / Track Matte, không cần đọc texture input.
  5. **`workflow.runAction` chọn target theo `ActionScope`** (MarkedInOut/SelectedClips/TrackV1/TrackV2/AllTracks), scope ghi đè được qua MCP payload; hành động mẫu bật clip (enable). `ActionScope::MarkedInOut` dùng `seq.mark_in`/`seq.mark_out` (`Option<Tick>`), không có struct `MarkInOut` riêng.
  6. **Hoãn Task 4.8 Multi-Branch GPU DAG:** CPU path đã là DAG đầy đủ (textures HashMap + `count_wire_uses` + `take_or_clone_texture` xử lý Garbage Matte, Blend 2-input, Transition, Mask). Nâng GPU path cần refactor lớn `FxStage`/`FxJob`/`LayerFx` (op 2-input, matte texture pool, FxJob lồng) — rủi ro phá 302 render tests; ưu tiên tính năng (PenMask, Workflow, Canvas) hơn tối ưu. Quyết định ghi ở `checkpoint.md` mục 0.
- **Các file đụng tới:** `canvas-renderer/{Cargo.toml,src/{lib,render,tests}.rs}`, `node-graph-core/{canvas.rs (mới),node.rs,node_methods.rs,lib.rs}`, `node-graph/{viewer.rs,node_controls/transform_crop_blend.rs}`, `render/{Cargo.toml,node_graph.rs,node_graph_tests.rs}`, `engine/{workflow.rs (mới),lib.rs,commands.rs}`, root `Cargo.toml`/`Cargo.lock`.

### 55. Workflow / Automation Graph Tách Riêng Hoàn Chỉnh (Đợt A + B + C) (2027-01-01)
- **Bối cảnh:** WIP nối UI `ActionNode` trong Effect Node Graph bị chốt là **sai hướng** — giống DaVinci Resolve có 2 loại node graph riêng (Effect vs Color/Compositing), Action phải là hệ thống graph riêng tác động lên Timeline.
- **Quyết định kiến trúc & Giải pháp:**
  1. **Crate mới `crates/workflow-core` (`darkworks-workflow-core`, L0):** data model thuần `WorkflowDoc`/`WorkflowNode` (13 biến thể Reader/Processor/Writer)/`WorkflowSocketType` (`ClipRef`, `TimeRanges`, `AudioBuffer`, `Transcript`, `FxPreset`, `Trigger`), validator `validate_workflow` (kiểu socket, 1 wire/input, input bắt buộc, cycle Kahn, phải có Writer), `WorkflowPreset` `.workflow.json` (`format: "darkworks.workflow"`, `version: 1`) + 4 builtin nhúng từ `assets/workflows/` qua `build.rs`. **Không node nào dùng chung với Effect Graph**; chỉ chia sẻ `ActionScope`, preset id (`preset_library`) và `Session::execute`.
  2. **Engine `crates/engine/src/workflow/`:** runner `run_doc` duyệt topo và thực thi toàn bộ trong **một `Session::edit_group`** (1 `Ctrl+Z` hoàn tác sạch, lỗi rollback); ops gọi lại lệnh lõi (`sequence.extractRanges`/`liftRanges`/`splitAtRanges`, `sequence.closeGap`, `nodeGraph.applyPresetToClip`/`clearFromClip`/`createOverlayClip`, `graphics.newText`, `timeline.addMarkers`, `timeline.batchClipProps`); lệnh `workflow.runDoc/runPreset/validate/list/save/load/delete` (user workflow ở `<data_dir>/Workflows/`); bổ sung `crates/engine/src/timeline_crud.rs` 5 lệnh timeline còn thiếu. Xóa placeholder `workflow.runAction`.
  3. **UI riêng `PanelKind::WorkflowGraph`:** `WorkflowGraphState` + `WorkflowViewer` (`egui_snarl`, không dùng `DarkworksViewer`/`node_controls` của effect graph), controls, palette, Save/Load `.workflow.json`, RUN/Validate, Undo/Redo local; nút `⚙ Workflows` trên toolbar Timeline chạy `workflow.runPreset` 1-click; state giữ trong egui temp memory.
  4. **`DarkNode::ActionNode` deprecated:** giữ biến thể enum để deserialize `project.json` cũ, ẩn khỏi palette/Quick Search, bỏ nút RUN và trigger trong `node_graph_bridge.rs`.
  5. **AI & Text:** AI Audio/Automation (`WhisperTranscribe`, `TranslateSubtitles`, `AddSubtitleClips`) thuộc Workflow Graph (Đợt D, chờ model ONNX); AI CV per-frame (Rembg/FaceSwap/Depth) thuộc Effect Graph; **không nhân đôi `TextGenerator`** — Workflow có `AddTextClip` tạo layer chữ mới, `TextGenerator`/`Canvas2D` vẫn ở Effect Graph.
  6. **Ngoài phạm vi:** sửa `cargo xtask layers` fail sẵn từ base bằng cách thêm `("canvas", 3)` + edge `render → canvas` cho `filmcraft-canvas`.
- **Các file đụng tới:** `crates/workflow-core/**`, `assets/workflows/*.workflow.json`, `crates/engine/src/workflow/**`, `crates/engine/src/timeline_crud.rs`, `crates/engine/src/{lib,commands,auto_cut}.rs`, `crates/ui-egui/src/panels/workflow_graph*`, `crates/ui-egui/src/{dock,panels}.rs`, `crates/ui-egui/src/panels/timeline/ruler.rs`, `crates/node-graph/src/{viewer,node_controls/transition}.rs`, `crates/ui-egui/src/panels/node_graph_{bridge,menus,quick_search}.rs`, root `Cargo.toml`, `xtask/src/main.rs`, `docs/architecture.md`, `.darkworks-ai/**`.
- **Kiểm chứng:** `cargo test` workflow-core 20 + engine workflow 11 + timeline_crud 8 + auto_cut 4 + node-graph 16 + ui-egui workflow_graph 2/dock 10 pass; `cargo check/clippy --workspace --all-targets` sạch; `cargo xtask layers` ok; `audit.py` 0 vi phạm; `cargo build --bin darkworks` PASS; E2E `darkworks-cli run` (`workflow.list`, `runPreset add_text_clip`, `edit.undo` = 1 bước "Run Workflow", `close_gaps` no-op).
