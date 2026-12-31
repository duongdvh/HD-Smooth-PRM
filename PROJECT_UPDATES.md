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
