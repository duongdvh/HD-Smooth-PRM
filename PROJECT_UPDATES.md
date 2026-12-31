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
