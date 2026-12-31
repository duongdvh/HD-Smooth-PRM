# Cập nhật quan trọng / Project updates

[README tiếng Việt](README.md) · [English README](README.en.md) · [Lịch sử phát hành](CHANGELOG.md)

Tài liệu này nêu các thay đổi đáng chú ý của **HD-Smooth-PRM** để người dùng và người phát triển theo dõi. Lịch sử phiên bản và ghi chú phát hành đã có trong [CHANGELOG.md](CHANGELOG.md); không coi những thay đổi tài liệu dưới đây là một bản phát hành phần mềm.

## 2026-12-31 — Tích hợp PR #1–#11, chuẩn bị Smooth PRM 1.0.0

- [PR #12](https://github.com/duongdvh/HD-Smooth-PRM/pull/12) giữ lịch sử PR gốc, dùng #8 làm nền và giải quyết các đoạn xung đột của #1, #9, #10, #11. Phần 0 chưa tái hiện, phần 9 thanh dọc chưa thực hiện.
- Chuẩn bị bộ cài Smooth PRM, khóa cập nhật riêng, phiên bản 1.0.0 và tag smooth-prm-v1.0.0; không thay tag upstream. Không chạy đồng thời hai shell thay thế Taskbar.
- Tích hợp commit đổi tên mới nhất của PR #8 (`e8c9e8b`); giữ nhận diện sản phẩm, tác giả và user-agent. Không kế thừa phương án dùng chung dữ liệu, thư mục cài, khóa, lối tắt hay đăng ký khởi động của Smooth Pro, theo yêu cầu sản phẩm độc lập.
- CI Windows MSVC [lượt tích hợp](https://github.com/duongdvh/HD-Smooth-PRM/actions/runs/52988161090) đạt 441 test mỗi cấu hình; [lượt chuẩn bị phát hành](https://github.com/duongdvh/HD-Smooth-PRM/actions/runs/52988610410) đạt fmt, Clippy, 442 test mỗi cấu hình (3 ignored, 0 lỗi) và build MSI x64. Test GNU cục bộ bị chặn bởi linker Unicode/dlltool. Chưa kiểm tra giao diện tương tác cuối cùng trên Windows.
- Đã tạo khóa ký P-256 độc lập, lưu khóa riêng mã hóa trong Actions secret `SMOOTH_PRM_UPDATE_SIGNING_KEY` và commit chỉ khóa công khai. Chưa có bản sao DPAPI trên máy maintainer; không xóa/ghi đè secret. CI cho PR phát hành kiểm tra ký và xác minh gói MSI trước khi merge; workflow release kiểm tra lại trước khi công bố.

## 2026-12-31 — Nghiệm thu tích hợp Phần 1–5

[PR #8](https://github.com/duongdvh/HD-Smooth-PRM/pull/8) ghép năm PR tính năng. Khi bật Presentation, ứng dụng đóng bảng VietQR và xóa mã cùng các trường nhập trước khi bắt đầu đếm ngược.

Trên Linux, bản ghép `9d411e1` đạt format toàn workspace, Clippy của smooth-core và 258 test của crate này (252 unit test, 6 test tích hợp). Ca kiểm thử tương tác còn mở trên Windows gồm dán văn bản sang ứng dụng khác, quan sát VietQR khi bật Presentation, nhận nhắc lịch lúc 08:00 UTC+7, khôi phục sau khi rút màn hình và đo độ trễ hook với bàn phím có AltGr.

## 2026-12-31 — Phần 0 · Kiểm tra thanh bị bóp ngang sau khi màn hình thức dậy

### Điểm cập nhật chính

Chưa tái hiện được [lỗi #5 của Smooth Pro](https://github.com/100dayvibecoding/smooth-pro/issues/5) trên HD-Smooth-PRM 1.2.2 (`a2bacfc`). Báo cáo gốc trên bản MSI 1.0.8 mô tả chữ và biểu tượng bị hẹp trong khi khung pill giữ nguyên. Mã ứng dụng vẫn giữ nguyên.

### Điều đáng chú ý

Trong `crates/shell/src/app.rs`, khi màn hình bật lại, `Ev::Visible(true)` lên lịch `Tick::Look`. Khi máy thức dậy, `Ev::Resumed` lên lịch `Tick::Display`. Chưa có bằng chứng cho thấy sự khác biệt này gây lỗi. Việc ép dựng lại toàn bộ thanh có thể làm đóng bảng đang mở.

### Kiểm tra

- Windows 11 build 26300.10253, một màn hình 1920×1080 ở 125%, thanh ở cạnh trên. Đã chạy `--try`, thoát bằng `--quit` và xem ảnh `--render taskbar` sáng, tối.
- Trên bản sao tạm với dữ liệu mẫu, đã mô phỏng tắt/bật màn hình, máy thức dậy và hai thứ tự nhận thông báo thay đổi màn hình. Đã thử thêm các mức 100%, 150%, 200% rồi trở về 125%. Kích thước lớp hiển thị và bề mặt vẽ của chữ, biểu tượng ứng dụng và khay hệ thống đều khớp với ban đầu trong cả hai giao diện.
- Rust 1.101.0 Windows GNU. `cargo fmt --all`, `cargo clippy --workspace --all-targets` và build thành công. Bản thử có cảnh báo thiếu tài nguyên biểu tượng. `cargo test --workspace` với thư mục tạm riêng có 395 bài kiểm thử đạt, 3 bài được đánh dấu bỏ qua.
- Chưa kiểm tra ngủ/thức thật, thay thế thanh tác vụ Windows, màn hình HDMI hoặc hình ảnh thực tế trên màn hình sau khi thức dậy. Kết quả mô phỏng chưa đủ để kết luận lỗi đã hết.

## 2026-12-31 — Tài liệu dự án và ghi nhận nguồn gốc

### Điểm cập nhật chính

- Tách README thành [bản tiếng Việt](README.md) hiển thị mặc định và [bản tiếng Anh](README.en.md); đặt liên kết đổi ngôn ngữ ở đầu mỗi file.
- Làm rõ trong [CONTRIBUTING.md](CONTRIBUTING.md): [@duongdvh](https://github.com/duongdvh) duy trì và phát triển HD-Smooth-PRM; fursonek là tác giả Smooth gốc, còn 100dayvibecoding đóng góp và phát triển Smooth Pro trước đó. Lịch sử Git ghi nhận những đóng góp thực tế của họ.
- Thêm [AGENTS.md](AGENTS.md) để AI và người đóng góp tuân theo quy tắc thiết kế, kiểm thử, bản địa hóa và ghi chú cập nhật.

### Điều đáng chú ý

Các mục trên chỉ thay đổi tài liệu và cách ghi nhận; không khẳng định có phiên bản ứng dụng, bộ cài hoặc tính năng chạy mới. Bản README tiếng Việt hiện là phần tổng quan; hướng dẫn chi tiết nằm trong README tiếng Anh.

### Kiểm tra

Đối chiếu nội dung và liên kết giữa các file Markdown sau khi cập nhật. Không chạy lệnh build hoặc kiểm thử Rust cho thay đổi chỉ liên quan tài liệu này.

## 2026-12-31 — Phần 1 · Công cụ chữ Việt trong Win+V

### Điểm cập nhật chính

Trong Win+V, nhấp chuột phải vào văn bản hoặc bấm **Aa** ở khung xem trước để sửa Telex (`tieengs Vieetj` → `tiếng Việt`), bỏ dấu, đổi sang chữ hoa hoặc chữ thường. Phần xử lý nằm trong `crates/core/src/stash/text.rs`. Menu và thao tác sao chép dùng lại giao diện của `crates/shell` với nhãn tiếng Việt và tiếng Ba Lan.

### Điều đáng chú ý

- Chỉ xử lý trên máy khi người dùng chọn lệnh. Dán kết quả bằng Ctrl+V. Mục gốc giữ nguyên cả trạng thái ghim. Không thêm bản sao vào lịch sử của ứng dụng để tránh đẩy mục gốc ra khi lịch sử đầy.
- Khi kết quả không đổi, ứng dụng giữ nguyên clipboard. Công cụ bỏ qua URL, email, mã trong dấu nháy ngược, khối mã có hàng rào và dòng có cú pháp lập trình nhận diện được. Cách nhận diện dựa trên quy tắc nên có thể nhầm từ tiếng Anh giống Telex hoặc mã trông như văn xuôi.

### 2026-12-31 — Giữ nguyên liên kết tệp trong [PR #2](https://github.com/duongdvh/HD-Smooth-PRM/pull/2)

Khi đổi sang chữ thường, `MỞ file:/C:/TaiLieu/ABC` cho kết quả `mở file:/C:/TaiLieu/ABC`. Test hồi quy đã tái hiện lỗi trước khi sửa và kiểm tra cả tiền tố viết hoa/thường trong ngoặc cùng nội dung, trạng thái ghim của mục gốc. Trên Linux, format toàn workspace, Clippy của smooth-core và 242 test của crate này đều đạt. Chưa thử dán sang ứng dụng Windows trong lượt sửa.

### Kiểm tra

- Windows GNU, Rust 1.101.0. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` và `cargo build --locked -p smooth-shell` thành công. Bản thử có cảnh báo không biên dịch được tài nguyên biểu tượng.
- `cargo test --workspace --locked --no-fail-fast` với thư mục tạm riêng có 400 bài đạt, 3 bài bỏ qua theo cấu hình sẵn có. Năm bài mới kiểm tra Telex, Unicode, bảo toàn mục gốc, loại trừ nội dung và lệnh theo đúng mục được chọn.
- Đã xem 12 ảnh `--render` của `clips-text-menu`, `clips-search` và `home` với dữ liệu mẫu, hai ngôn ngữ và hai giao diện sáng/tối. Nhãn mới hiển thị đủ. Chưa thử ghi vào clipboard thật rồi dán sang ứng dụng khác hoặc biên dịch bằng MSVC.
## 2026-12-31 — Phần 4: Bối cảnh làm việc

### Điểm cập nhật chính

- Start có mục Bối cảnh: lưu các cửa sổ ứng dụng đang mở theo tên, rồi tìm tên để mở và xếp lại; tùy chọn mở với Focus hoặc xóa bối cảnh. Lưu cùng tên thay thế bối cảnh cũ.
- Ghi vị trí tương đối theo vùng làm việc của từng màn hình, giữ trạng thái phóng to, ưu tiên ghép cửa sổ hiện có; khi thiếu màn hình dùng màn hình chính. Mở ứng dụng còn thiếu mà không đóng các ứng dụng khác.
- Bỏ qua và báo ứng dụng/cửa sổ không đủ quyền, bị treo hoặc từ chối vị trí; không nâng quyền. Dùng DPAPI cho tệp `workspaces.json`, không lưu nội dung tài liệu, không gửi dữ liệu ra mạng. Chuỗi mới có tiếng Việt và tiếng Ba Lan.

### Điều đáng chú ý

- Tối đa 24 bối cảnh, 64 cửa sổ/bối cảnh; chờ ứng dụng tối đa 12 giây và kiểm tra vị trí thêm tối đa 2 giây. Không bảo đảm mở lại tài liệu/tab, cửa sổ do ứng dụng tự quản lý kích thước, hay ứng dụng không còn cài đặt. Focus dùng thời lượng đã cấu hình, giữ bộ đếm hiện có.
- Tái sử dụng Start, bộ quản lý cửa sổ, Focus và vault; tác vụ chỉ chạy khi người dùng yêu cầu, không tạo polling nền lúc rảnh.

### Kiểm tra

- Windows x64 GNU: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked`, build bản debug: đã đạt trong lượt kiểm tra tính năng (403 test đạt, 3 ignored, 0 lỗi); có cảnh báo build resource/icon do môi trường GNU. Sau chỉnh nhãn Start, fmt và clippy đạt; test toàn workspace: 402 đạt, 3 ignored, 1 lỗi ở test installer có sẵn `startup_shortcut_migration_and_repair_respect_opt_in` (HRESULT 0x80004005, không xác minh được shortcut), chạy riêng cũng lỗi. Test này đạt ở lượt trước; không sửa installer ngoài phạm vi, chưa xác định nguyên nhân. Các test bối cảnh đều đạt.
- Test mới kiểm tra tọa độ tương đối, màn hình thay thế, ghép cửa sổ không trùng, dữ liệu model, tìm kiếm/lệnh Start, DPAPI nghiêm ngặt, HWND không hợp lệ, giới hạn đường dẫn ứng dụng. Render Direct2D bằng dữ liệu giả cho các chế độ sáng/tối và VI/PL.
- Chưa chạy thử di chuyển/mở ứng dụng thật trên nhiều màn hình hoặc thử với ứng dụng chạy quyền admin; chưa kiểm tra DPI vật lý và MSVC. Không thao tác cửa sổ người dùng trong quá trình kiểm thử.
## 2026-12-31 — Phần 5: Chế độ quay video / Presentation mode

### Điểm cập nhật chính

- Tái sử dụng nút Presentation mode và chức năng ẩn thông tin riêng tư hiện có (không tạo chế độ riêng thứ hai). Khi bật thủ công, đếm ngược 3 giây, sau đó hiện tổ hợp gần nhất trên pill trong 2 giây; bấm pill để dừng.
- Chỉ nhận tổ hợp Ctrl, Alt hoặc Win, có thể kèm Shift. Bỏ qua Alt phải (AltGr), phím gõ thường, phím giữ lặp, phím mô phỏng, phím IME và ký hiệu phụ thuộc bố cục bàn phím. Không lưu lịch sử phím, không gửi dữ liệu đi, không tự quay video.
- Hook dùng một ô atomic chứa tổ hợp mới nhất, không tạo chuỗi hoặc làm I/O; UI định dạng và đặt thời gian hiển thị. Không thay đổi cách hook chuyển phím hiện tại, không thêm hook hoặc dependency.

### Điều đáng chú ý

Hiển thị phím mặc định tắt và chỉ bật trong phiên người dùng chủ động bật chế độ; tùy chọn riêng tư cũ nếu được lưu vẫn giữ nguyên, nhưng không tự bật hiển thị phím khi khởi động. Chế độ Game và `--try` vẫn tôn trọng quy tắc ngừng hook. Pill được ưu tiên trong phiên (kể cả khi Home ẩn), bộ hẹn giờ Focus vẫn tiếp tục chạy. Chuỗi mới có tiếng Việt và tiếng Ba Lan.

### Kiểm tra

- Windows GNU x64: `cargo fmt --all` và `cargo fmt --all --check` đạt; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` đạt; `cargo build -p smooth-shell --locked` đạt (cảnh báo build resource/icon môi trường GNU).
- Test lọc tổ hợp red/green (1 failed trước triển khai, sau đó 2 đạt), test mailbox 1 đạt, test UI state 1 đạt. `cargo test --workspace --all-features --locked`: 398 đạt, 3 ignored, 1 failed ở `install::tests::startup_shortcut_migration_and_repair_respect_opt_in` (HRESULT 0x80004005, không xác minh được shortcut). Chạy riêng đúng test trên main chưa thay đổi (a2bacfc) tái hiện cùng lỗi ở install.rs:544, không phải hồi quy từ Phần 5.
- Render 24 ảnh Direct2D: pill đếm ngược, trạng thái đang bật, tổ hợp giả, Settings General/Context/Privacy, cả VI/PL và sáng/tối; kiểm tra trực quan chữ và bố cục. Bản `--try` với SMOOTH_HOME riêng, SMOOTH_TEST=1, một màn hình: 0 ms CPU tăng trong mẫu nhàn rỗi 10 giây sau 5 giây khởi động (không cài hook, không đo độ trễ hook).
- Chưa kiểm thử hook trực tiếp bằng các phím thật của người dùng, độ trễ hook trên thiết bị vật lý, DPI vật lý hoặc MSVC. Không thao tác phím người dùng trong quá trình kiểm thử.

## 2026-12-31 — PHẦN 6: Công cụ xử lý ảnh từ pill

### Điểm cập nhật chính
- Kéo thả nhóm 1–20 ảnh vào pill: vẫn giữ nhóm gốc trong khay tạm, rồi cho phép nén JPEG 75%, thu nhỏ cạnh dài 1280/1920 px thành PNG hoặc gộp mỗi ảnh thành một trang A4 PDF theo thứ tự thả. Nhóm ảnh trong Win+V có thêm Công cụ ảnh để dùng lại; nhóm tệp hỗn hợp và các vị trí thả khác giữ hành vi cũ.
- Dùng WIC sẵn có và worker nền COM, không thêm dependency hoặc gửi dữ liệu lên mạng; kết quả vào thư mục mới `Smooth output` cạnh ảnh đầu tiên, cất thành nhóm riêng trong stash. Tạo file độc quyền, không ghi đè nguồn hay kết quả trước. Có báo số file tạo, bỏ qua, lỗi; bổ sung tiếng Việt và Ba Lan.

### Điều đáng chú ý
- Giới hạn 128 MiB và 40 MP mỗi nguồn, codec WIC có sẵn; chỉ lấy frame đầu, áp dụng hướng EXIF nếu đọc được, không sao chép metadata. PNG giữ alpha, JPEG/PDF dùng nền trắng; nếu JPEG không nhỏ hơn thì bỏ qua. PDF dùng JPEG 85%, cạnh dài tối đa 2400 px, dữ liệu JPEG tối đa 64 MiB, tạo đủ trang hoặc không tạo PDF. Không tự chạy khi thả; chỉ xử lý sau khi người dùng chọn thao tác.

### Kiểm tra
- Windows x64, Rust stable GNU, offline: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo build -p smooth-shell --locked` đều đạt (build cảnh báo công cụ tạo icon không có).
- `cargo test --workspace --all-features --locked`: 397 đạt, 3 ignored, 1 lỗi; cả 3 test mới đạt (lọc nhóm, thứ tự trang/xref, WIC với ảnh PNG giả, JPEG/PNG, bảo toàn byte nguồn/thư mục cũ, chống ghi đè và PDF lỗi không tạo dở). Lỗi `install::tests::startup_shortcut_migration_and_repair_respect_opt_in` (`0x80004005`, không xác minh được shortcut) đã tái hiện trên main chưa sửa ở phần trước, không thuộc tính năng này.
- Render native `--render menu-file-tools`: VI/PL sáng/tối và trạng thái hoàn tất VI sáng, 5 ảnh đều tạo thành công và kiểm tra trực quan chữ vừa menu. Chưa kéo thả Explorer trực tiếp trên màn hình thật, chưa thử đa màn hình/DPI vật lý, codec tùy chọn/ảnh EXIF đặc biệt, trình đọc PDF độc lập hoặc build MSVC/MSI.

## 2026-12-31 — PHẦN 7: Lời bài hát (LRCLIB)

### Điểm cập nhật chính

- Bật tùy chọn lời bài hát trong Cài đặt → Home. Pill hiện dòng đồng bộ với vị trí phát; tab lời bài hát của Home cho xem các dòng, cuộn và tua tới dòng có mốc thời gian nếu trình phát hỗ trợ. Lời không đồng bộ chỉ hiện trong Home.
- Tích hợp bằng bộ theo dõi media, lịch đánh thức và WinHTTP sẵn có; không thêm dependency. Tham khảo và ghi công [fursonek/smooth v0.7.1](https://github.com/fursonek/smooth/tree/v0.7.1) (GPL-3.0), đặc biệt bộ phân tích LRC và đối chiếu thời lượng.

### Điều đáng chú ý

- Mặc định tắt (kể cả cấu hình cũ); khi bật, tên bài và nghệ sĩ được gửi tới lrclib.net để tìm lời. Presentation mode ẩn lời, ngừng yêu cầu mới; kết quả truy vấn đang chạy nếu có bị bỏ qua. Không ghi lời xuống đĩa.
- Chỉ tra bài có thời lượng từ 1 tới 1200 giây khi đang phát, đối chiếu sai lệch tối đa 3 giây, tối đa 512 KiB phản hồi; không tự lặp truy vấn lỗi cho cùng bài. Kết quả đến muộn không được gắn với bài mới.
- Bổ sung chuỗi tiếng Việt và Polish; không thay đổi điều khiển nhạc, ưu tiên thông báo/hẹn giờ hiện có.

### Kiểm tra

- Windows, Rust GNU: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` và `cargo build -p smooth-shell --locked` đều đạt.
- `cargo test --workspace --all-features --locked`: 402 đạt, 3 ignored, 1 lỗi sẵn có trên main: `install::tests::startup_shortcut_migration_and_repair_respect_opt_in` (HRESULT 0x80004005, không xác minh được shortcut); 8 test lời bài hát đạt, chỉ dùng lời giả.
- Render native: 17 ảnh (Home, pill, cài đặt Home và Privacy, sáng/tối VI/PL, thêm Home Presentation); kiểm tra đại diện cho giao diện hai ngôn ngữ, hai theme, dòng hiện tại và việc ẩn tab lời. Đo thử `--try` với `SMOOTH_TEST=1`, thư mục dữ liệu riêng, bật lời: 0,047 giây CPU trong 8,018 giây (0,58% một lõi), sau 7 giây khởi động. Đây là số đo ngắn trong chế độ thử, không phải benchmark khi phát nhạc.
- Chưa thử gọi LRCLIB thật, đồng bộ với trình phát thật, tương tác cuộn/tua bằng chuột, UI Automation, nhiều màn hình/DPI hay build MSVC/installer. Không dùng lời bài hát thật trong các mẫu kiểm thử. Không tạo tag hay phát hành.

## 2026-12-31 — PHẦN 8: Desktop ảo trên Taskbar

### Điểm cập nhật chính

- Vào Cài đặt → Widget → Desktop ảo → Hiện trên Taskbar để bật ô số desktop hiện tại/tổng số (mặc định tắt, giữ bố cục cũ). Bấm mũi tên hoặc lăn chuột trên ô để chuyển một desktop liền kề; không vòng qua đầu/cuối.
- Bấm số giữa để mở bảng điều khiển, vẫn dùng được khi ô thu gọn hoặc vào menu tràn. Dùng vị trí, thứ tự, màu và cấu hình từng màn hình sẵn có. Bổ sung nhãn VI/PL và nhãn hỗ trợ điều hướng.
- Tham khảo [fursonek/smooth v0.7.1](https://github.com/fursonek/smooth/tree/v0.7.1), GPL-3.0, cho cách đọc dữ liệu desktop và chờ thay đổi Registry; không thêm dependency.

### Điều đáng chú ý

- Chỉ đọc Registry do Explorer quản lý, không ghi Registry hay dùng COM riêng/injection code vào tiến trình khác. Dùng phím tắt gốc Win+Ctrl+mũi tên thông qua SendInput có dấu của ứng dụng khi người dùng bấm hoặc cuộn. Không thay Win+Tab, không tạo/xóa desktop, không tự chuyển.
- Không giả lập số desktop hiện tại khi thiếu danh sách hoặc bản ghi không nhất quán; hiện dấu gạch và không gửi phím. Không cập nhật lạc quan khi gửi phím thành công; chờ bản ghi Explorer. Đọc dữ liệu theo phiên Windows; đường dẫn Registry không được Microsoft công bố ổn định. Trình theo dõi ngừng khi ô/bảng điều khiển không cần, không thêm polling.
- Không hỗ trợ desktop độc lập theo màn hình; phiên bản Windows khác, dữ liệu không có, màn hình bảo mật, quyền cao hơn hoặc phím bổ trợ đang giữ có thể làm thao tác không khả dụng. Xem giới hạn tại docs/DESIGN.md.

### Kiểm tra

- Windows Rust GNU: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo build -p smooth-shell --locked` đều đạt. Build báo thiếu công cụ nhúng icon trong môi trường GNU, không cản trở biên dịch.
- `cargo test --workspace --all-features --locked`: 399 đạt, 3 ignored, 1 lỗi đã có trên main: `install::tests::startup_shortcut_migration_and_repair_respect_opt_in` (HRESULT 0x80004005, không xác minh được shortcut). 5 test mới đạt: parse/biên, dữ liệu không hợp lệ, wheel, vòng đời watcher chỉ đọc, bố cục và menu tràn; thêm assertion tìm Settings.
- 17 lượt render native đạt (tile, bảng điều khiển, thiếu dữ liệu, Settings VI/PL sáng/tối và tile 150% DPI); kiểm tra đại diện bằng ảnh. Đo `--try` với `SMOOTH_TEST=1`, thư mục riêng và widget bật: 0,000 giây CPU được ghi nhận trong 8,013 giây sau 7 giây khởi động (đo ngắn, không phải benchmark).
- Máy thử có khóa Explorer nhưng không có khóa VirtualDesktops; watcher nhận và dừng được, dữ liệu UI dùng mẫu giả. Chưa kiểm tra chuyển desktop thật, hành vi thực tế trên nhiều màn hình/DPI, UI Automation/chuột/bàn phím trực tiếp hay MSVC/installer. Không tạo/đóng desktop thật, không đổi cấu hình Windows, không tag/phát hành.

## Mẫu ghi chú cho các thay đổi tiếp theo

Sao chép mục này và thay bằng dữ liệu có thể kiểm chứng khi cập nhật tính năng:

```markdown
## YYYY-MM-DD — Tên thay đổi

### Điểm cập nhật chính
- Tính năng hoặc lỗi đã sửa: thay đổi cụ thể, lý do và các file/khu vực liên quan.

### Điều đáng chú ý
- Ảnh hưởng đến người dùng, cách bật/sử dụng, tương thích, dữ liệu, quyền riêng tư hoặc lưu ý nâng cấp/khôi phục nếu có.

### Kiểm tra
- Lệnh và môi trường đã chạy, kết quả thực tế; phần nào chưa kiểm tra và lý do.
- Liên kết PR/commit và giới hạn còn tồn tại nếu có.
```

## 2026-12-31 — Phần 2 · Nhận tiền bằng VietQR

### Điểm cập nhật chính

Nhấp chuột phải vào pill → **Nhận tiền bằng VietQR** để chọn ngân hàng, nhập số tài khoản, số tiền và nội dung tùy chọn. Ứng dụng tạo mã chuyển khoản tại chỗ bằng bộ mã hóa QR và bộ vẽ Direct2D hiện có. Giao diện có tiếng Việt và tiếng Ba Lan. Phần xử lý trong `crates/core/src/qr/vietqr.rs` dùng định dạng QRIBFTTA theo [đặc tả NAPAS v1.5.2](https://www.kiemtrabank.com/documents/QR_Format_T%26C_v1.5.2_EN_102022.pdf) và danh sách ngoại tuyến gồm 44 ngân hàng từ [danh mục VietQR](https://api.vietqr.io/v2/banks).

### Điều đáng chú ý

- Chỉ lưu BIN và số tài khoản gần nhất vào `vietqr.dat` sau khi mã hóa bằng Windows DPAPI. Từ chối tệp văn bản thuần. Chọn **Xóa tài khoản đã lưu** để xóa bản lưu trên máy.
- Khi đóng bảng, ứng dụng bỏ bản nháp và mã QR. Chế độ trình chiếu ẩn lệnh và đóng bảng. Khi hiển thị bình thường, mã QR chứa thông tin chuyển khoản mà người khác có thể quét.
- Danh sách ngân hàng được đóng gói cùng ứng dụng. Số tài khoản tối đa 19 chữ số, số tiền nguyên dương tối đa 13 chữ số và nội dung tối đa 25 ký tự ASCII in được. Ứng dụng không tra cứu chủ tài khoản hoặc tình trạng thanh toán.

### Kiểm tra

- Windows GNU, Rust 1.101.0. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` và `cargo build --locked -p smooth-shell` thành công. Bản thử có cảnh báo thiếu tài nguyên biểu tượng.
- `cargo test --workspace --locked --no-fail-fast` trong thư mục tạm riêng có 401 bài đạt, 3 bài được đánh dấu bỏ qua. Sáu bài mới dùng dữ liệu giả để kiểm tra chuỗi, CRC, danh mục ngân hàng, đầu vào, giải mã ma trận, lưu và đọc lại bằng DPAPI, lỗi lưu và chặn tạo mã khi trình chiếu.
- Đã dựng giao diện sáng/tối bằng `--render` cho tiếng Việt và tiếng Ba Lan. Bộ đọc độc lập jsQR đọc đúng chuỗi mẫu từ 7 ảnh mã, gồm các mức 100%, 125%, 150% và 200%. Cả 4 ảnh khi bật trình chiếu đều không có mã.
- Chưa thử trên MSVC, chưa quét bằng ứng dụng ngân hàng hoặc chuyển tiền thật.

## 2026-12-31 — Phần 3: Lịch âm Việt Nam (UTC+7)

### Điểm cập nhật chính
- Lịch Home và Win+N hiển thị ngày/tháng âm trong từng ô ngày dương, có dấu `*` cho tháng nhuận và ngày âm đầy đủ trong nhãn ngày đã chọn (kể cả nhãn UI Automation). Thêm menu giỗ hằng năm, mùng một và rằm hằng tháng. Bản dịch Việt/Ba Lan đầy đủ.
- Bộ chuyển đổi Rust dùng bảng âm lịch UTC+7 cho ngày dương 1901–2100. Bảng được tạo trước bằng [Astronomy Engine 2.1.19](https://github.com/cosinekitty/astronomy) (MIT, Don Cross) và [quy tắc lịch âm Việt Nam của Hồ Ngọc Đức](https://www.xemamlich.uhm.vn/calrules_en.html); mã tái tạo tại `scripts/generate-lunar.cjs`. Không thêm dependency runtime hay gọi mạng.
- Nhắc lặp được lưu cùng sự kiện riêng (JSON tương thích với dữ liệu cũ), xuất hiện trong lịch và dùng cơ chế popup hiện có trên mỗi Tick::Minute. Lưu ngày nhắc gần nhất để tránh lặp khi mở lại ứng dụng; không xóa chuỗi khi dọn sự kiện cũ.

### Điều đáng chú ý
- Nhắc mùng một/rằm gồm cả tháng nhuận; giỗ khớp đúng ngày, tháng và trạng thái nhuận, bỏ qua năm không có ngày đó (kể cả tháng thiếu ngày 30). Chọn ngày, nhập tên tùy chọn ở ô thêm sự kiện, bấm nút thêm nhắc âm; xóa một kỳ sẽ xóa cả chuỗi.
- Nhắc mặc định từ 08:00 UTC+7, một lần trong ngày đến hạn khi app chạy và popup thông báo được bật. Hoãn nếu có popup khác, Focus, DND hoặc Presentation mode; không nhắc bù ngày trước. Lịch dương và sự kiện dương vẫn theo giờ Windows; ngày âm của từng ô được tính theo ngày dân sự Việt Nam.
- Giới hạn 4 mục agenda hiển thị cùng lúc là hành vi có sẵn; không đổi trong phần này. Ngoài phạm vi bảng, lịch dương tiếp tục hoạt động, không dự báo ngày âm ngoài phạm vi.

### Kiểm tra thực tế
- Windows x64, Rust GNU (MSVC không sẵn có): `cargo fmt --all`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` và `cargo test --workspace --locked --no-fail-fast` đều thành công; 402 test đạt, 0 lỗi, 3 test có sẵn ignored. Build GNU có cảnh báo tài nguyên icon do thiếu công cụ biên dịch resource, không phát sinh lỗi Rust.
- Kiểm thử 29/01/2025, 17/02/2026, 06/02/2027 đều là mùng 1 tháng 1 âm; 25/07/2025 là mùng 1 tháng 6 nhuận. Kiểm tra ngày liên tục trong toàn khoảng 1901–2100, khác biệt UTC+7 năm 1985, rằm trong tháng nhuận, ngày đầu kỳ, biên giờ Việt Nam, tương thích JSON, dedup sau serialize/deserialize và hoãn thông báo trong DND/Presentation mode. Bảng tạo lại có SHA-256 trùng khớp.
- `cargo build -p smooth-shell --locked` đạt. Render Direct2D với `--render lunar-home`, `lunar-calendar`, `lunar-menu` (12 ảnh: Việt/Ba Lan × hai theme × ba view), xem trực quan và chỉnh nhãn Ba Lan bị rút gọn. Các test chiều cao lịch và cuộn Home đạt.
- Chưa thử tương tác live trên taskbar, popup vào thời điểm 08:00 thực, khởi động lại app thật, UIA với trình đọc màn hình, DPI/màn hình vật lý hoặc MSVC/MSI. Đã mô phỏng thời điểm và lưu/đọc JSON trong test, không chỉnh đồng hồ hay thay taskbar trên máy người dùng.
- [Nhánh thay đổi riêng](https://github.com/duongdvh/HD-Smooth-PRM/compare/main...feat/vietnamese-lunar-calendar). Không đổi phiên bản, không tag và không phát hành.
