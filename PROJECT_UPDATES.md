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
