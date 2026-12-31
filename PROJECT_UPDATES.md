# Cập nhật quan trọng / Project updates

[README tiếng Việt](README.md) · [English README](README.en.md) · [Lịch sử phát hành](CHANGELOG.md)

Tài liệu này nêu các thay đổi đáng chú ý của **HD-Smooth-PRM** để người dùng và người phát triển theo dõi. Lịch sử phiên bản và ghi chú phát hành đã có trong [CHANGELOG.md](CHANGELOG.md); không coi những thay đổi tài liệu dưới đây là một bản phát hành phần mềm.

## 2026-12-31 — Tài liệu dự án và ghi nhận nguồn gốc

### Điểm cập nhật chính

- Tách README thành [bản tiếng Việt](README.md) hiển thị mặc định và [bản tiếng Anh](README.en.md); đặt liên kết đổi ngôn ngữ ở đầu mỗi file.
- Làm rõ trong [CONTRIBUTING.md](CONTRIBUTING.md): [@duongdvh](https://github.com/duongdvh) duy trì và phát triển HD-Smooth-PRM; fursonek là tác giả Smooth gốc, còn 100dayvibecoding đóng góp và phát triển Smooth Pro trước đó. Lịch sử Git ghi nhận những đóng góp thực tế của họ.
- Thêm [AGENTS.md](AGENTS.md) để AI và người đóng góp tuân theo quy tắc thiết kế, kiểm thử, bản địa hóa và ghi chú cập nhật.

### Điều đáng chú ý

Các mục trên chỉ thay đổi tài liệu và cách ghi nhận; không khẳng định có phiên bản ứng dụng, bộ cài hoặc tính năng chạy mới. Bản README tiếng Việt hiện là phần tổng quan; hướng dẫn chi tiết nằm trong README tiếng Anh.

### Kiểm tra

Đối chiếu nội dung và liên kết giữa các file Markdown sau khi cập nhật. Không chạy lệnh build hoặc kiểm thử Rust cho thay đổi chỉ liên quan tài liệu này.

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
