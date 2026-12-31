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
