<div align="right">

[🇻🇳 **TIẾNG VIỆT**](README.md) &nbsp;·&nbsp; [🇬🇧 **ENGLISH**](README.en.md)

</div>

<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Thanh tác vụ Smooth Pro trên ba hình nền"></p>
<h1 align="center">Smooth Pro</h1>
<p align="center">Giao diện desktop tùy chỉnh cho Windows 11 và Windows 10 (hỗ trợ thử nghiệm).</p>

![Giao diện tối với cài đặt nhanh, Home và menu Start](docs/images/dark.jpg)


## Smooth Pro là gì?

Smooth Pro là bản phát triển cộng đồng dựa trên [Smooth của fursonek](https://github.com/fursonek/smooth), được [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) mở rộng. Kho lưu trữ này giữ nguyên lịch sử tác giả của hai dự án và tiếp tục phát triển tại [HD-Smooth-PRM](https://github.com/duongdvh/HD-Smooth-PRM).

Ứng dụng thay thế Taskbar, menu Start, Alt+Tab và bảng cài đặt nhanh trên Windows. Giao diện được viết bằng Rust và dùng bộ dựng giao diện của Windows. Ứng dụng không yêu cầu tài khoản hoặc dịch vụ chạy nền.

## Cập nhật đáng chú ý

Xem [PROJECT_UPDATES.md](PROJECT_UPDATES.md) để theo dõi các thay đổi chính, tác động đối với người dùng, phần đã kiểm thử và các lưu ý quan trọng. Lịch sử phát hành theo phiên bản nằm trong [CHANGELOG.md](CHANGELOG.md).

## Tính năng chính

- **Taskbar tùy chỉnh** có các ô hiển thị ứng dụng, ngày và thời tiết, CPU, GPU, RAM, ổ đĩa, mạng, giới hạn AI, hoạt động GitHub và thời gian sử dụng. Bạn có thể kéo để đổi thứ tự, chỉnh vị trí, tự động ẩn hoặc chỉ hiển thị trên màn hình chính.
- **Home và vùng thông báo giữa Taskbar** hiển thị nhạc, bộ hẹn giờ, chế độ tập trung, lịch, việc cần làm, thông báo và nội dung bạn vừa sao chép.
- **Lịch sử clipboard** mở bằng <kbd>Win</kbd>+<kbd>V</kbd>, hỗ trợ văn bản, liên kết, ảnh và tệp. Có thể tìm kiếm, ghim mục thường dùng, xem mã QR của liên kết và nhận dạng chữ trong ảnh qua Windows OCR.
- **Start và tìm kiếm** mở bằng phím Windows. Tìm ứng dụng, tệp, cài đặt, phép tính và lệnh nhanh như `timer 10`.
- **Alt+Tab** hiển thị cửa sổ đang mở với ảnh xem trước và cho phép tìm, chọn hoặc đóng cửa sổ.
- **Cài đặt nhanh** điều khiển Wi-Fi, Bluetooth, âm lượng từng ứng dụng, độ sáng và chế độ nguồn.
- **Hỗ trợ tiếng Việt**, tiếng Anh và tiếng Ba Lan trong giao diện. Để chọn tiếng Việt, vào *Settings → General → Language → Tiếng Việt*.

## Cài đặt và dùng thử

Dự án cung cấp bộ cài MSI x64 cho Windows 11 và Windows 10 từ phiên bản 1909, build 18363, ở mức hỗ trợ thử nghiệm. [Tải bản phát hành mới nhất từ dự án Smooth Pro](https://github.com/100dayvibecoding/smooth-pro/releases/latest). Sau khi cài, có thể chạy `smooth.exe --try` để thử ứng dụng bên cạnh Taskbar mặc định.

Nếu muốn tự biên dịch, cần Rust với bộ công cụ MSVC x64, Visual Studio C++ Build Tools và .NET 10 SDK. Tại thư mục dự án, chạy `.\build-msi.ps1` trong PowerShell để tạo bộ cài trong thư mục `out`.

## Bối cảnh làm việc

- Trong **Start**, chọn biểu tượng **Bối cảnh làm việc** ở hàng dưới hoặc tìm "Bối cảnh". Chọn **Lưu bối cảnh**, nhập tên (ví dụ `lưu bối cảnh Học tập` hoặc `save workspace Học tập`) rồi nhấn Enter.
- Để khôi phục, gõ tên (ví dụ `Học tập`) trong Start và chọn **Mở**, hoặc **Mở và tập trung** để bật Focus theo thời lượng đang cài. Nếu đã có bộ hẹn giờ, app giữ nguyên. Lưu lại cùng tên có nhãn ghi đè; chọn **Xóa bối cảnh** để xóa cấu hình đã lưu.
- Smooth ưu tiên cửa sổ đang mở, chỉ mở ứng dụng còn thiếu và xếp theo tỷ lệ vùng làm việc của từng màn hình. Khi màn hình không còn kết nối, dùng màn hình chính. Không đóng cửa sổ nào. Cửa sổ admin, fullscreen, treo, không mở được hoặc không nhận bố cục sẽ được bỏ qua/báo kết quả.
- Bối cảnh lưu tối đa 24 tên và 64 cửa sổ mỗi tên. Dữ liệu tên ứng dụng, tiêu đề cửa sổ (để ghép đúng khi có nhiều cửa sổ), vị trí và màn hình được bảo vệ bằng DPAPI trên máy. Không lưu nội dung tài liệu, tab trình duyệt hoặc phiên đăng nhập. Ứng dụng đơn phiên có thể không mở thêm đủ cửa sổ.

## Quyền riêng tư và khôi phục Taskbar

Ứng dụng không có telemetry và không yêu cầu tài khoản. Tính năng kiểm tra cập nhật, thời tiết, lịch trực tuyến và các nguồn giới hạn AI chỉ liên hệ dịch vụ tương ứng khi được bật hoặc cấu hình. Lịch sử clipboard được bảo vệ bằng Windows DPAPI cho tài khoản đang dùng.

Smooth Pro lưu trạng thái Taskbar trước khi ẩn. Nếu ứng dụng dừng bất thường, tiến trình bảo vệ sẽ khôi phục Taskbar. Bạn cũng có thể chạy `smooth --restore` khi cần.

## Nguồn gốc và giấy phép

Tác giả dự án gốc là [fursonek](https://github.com/fursonek/smooth). Bản Smooth Pro được [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) phát triển tiếp. Các tác giả được ghi nhận bằng lịch sử Git thực tế và trang [Contributors](https://github.com/duongdvh/HD-Smooth-PRM/graphs/contributors). Phần mềm được phân phối theo các điều khoản áp dụng trong [LICENSE](LICENSE). Các thư viện `motion`, `shapes` và `compose` có điều khoản MIT hoặc Apache 2.0 như mô tả ở bản tiếng Anh.

[README.en.md](README.en.md) có tài liệu chi tiết về phím tắt, bố cục, nguồn dữ liệu, hướng dẫn cập nhật và giới hạn đã biết.
