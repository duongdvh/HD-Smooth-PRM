# Cập nhật quan trọng / Project updates

[README tiếng Việt](README.md) · [English README](README.en.md) · [Lịch sử phát hành](CHANGELOG.md)

Tài liệu này nêu các thay đổi đáng chú ý của **HD-Smooth-PRM** để người dùng và người phát triển theo dõi. Lịch sử phiên bản và ghi chú phát hành đã có trong [CHANGELOG.md](CHANGELOG.md); không coi những thay đổi tài liệu dưới đây là một bản phát hành phần mềm.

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
