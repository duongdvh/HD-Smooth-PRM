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
