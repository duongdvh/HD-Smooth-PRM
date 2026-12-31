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
