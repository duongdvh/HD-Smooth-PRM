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

### Xử lý ảnh bằng pill

Kéo thả từ 1–20 tệp ảnh vào pill giữa thanh tác vụ, rồi chọn **Nén thành JPEG (75%)**, thu nhỏ cạnh dài xuống **1280/1920 px (PNG)** hoặc **Gộp ảnh thành PDF** (mỗi ảnh một trang A4 theo thứ tự thả). Chọn **Chỉ giữ trong khay tạm** để không xử lý. Nhóm ảnh gốc vẫn được cất như trước; nhấp chuột phải vào nhóm ảnh trong Win+V để mở lại Công cụ ảnh. Nhóm lẫn tệp không phải ảnh vẫn chỉ vào khay tạm.

Kết quả được lưu vào thư mục mới `Smooth output` (hoặc tên có số) cạnh ảnh đầu tiên, đồng thời xuất hiện trong khay tạm. Không ghi đè ảnh gốc hay kết quả trước. Xử lý ngoại tuyến với codec ảnh WIC có sẵn trên Windows (HEIC/AVIF cần codec tương ứng); ảnh tối đa 40 megapixel và 128 MiB/tệp. Nén bỏ qua ảnh nếu JPEG không nhỏ hơn bản gốc; PNG giữ độ trong suốt và không phóng lớn. JPEG/PDF dùng nền trắng, chỉ lấy khung hình đầu tiên và không giữ metadata. PDF giới hạn cạnh dài 2400 px/ảnh, dừng cả thao tác nếu có ảnh lỗi.

## Cài đặt và dùng thử

Dự án cung cấp bộ cài MSI x64 cho Windows 11 và Windows 10 từ phiên bản 1909, build 18363, ở mức hỗ trợ thử nghiệm. [Tải bản phát hành mới nhất từ dự án Smooth Pro](https://github.com/100dayvibecoding/smooth-pro/releases/latest). Sau khi cài, có thể chạy `smooth.exe --try` để thử ứng dụng bên cạnh Taskbar mặc định.

Nếu muốn tự biên dịch, cần Rust với bộ công cụ MSVC x64, Visual Studio C++ Build Tools và .NET 10 SDK. Tại thư mục dự án, chạy `.\build-msi.ps1` trong PowerShell để tạo bộ cài trong thư mục `out`.

## Quyền riêng tư và khôi phục Taskbar

Ứng dụng không có telemetry và không yêu cầu tài khoản. Tính năng kiểm tra cập nhật, thời tiết, lịch trực tuyến và các nguồn giới hạn AI chỉ liên hệ dịch vụ tương ứng khi được bật hoặc cấu hình. Lịch sử clipboard được bảo vệ bằng Windows DPAPI cho tài khoản đang dùng.

Smooth Pro lưu trạng thái Taskbar trước khi ẩn. Nếu ứng dụng dừng bất thường, tiến trình bảo vệ sẽ khôi phục Taskbar. Bạn cũng có thể chạy `smooth --restore` khi cần.

## Nguồn gốc và giấy phép

Tác giả dự án gốc là [fursonek](https://github.com/fursonek/smooth). Bản Smooth Pro được [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) phát triển tiếp. Các tác giả được ghi nhận bằng lịch sử Git thực tế và trang [Contributors](https://github.com/duongdvh/HD-Smooth-PRM/graphs/contributors). Phần mềm được phân phối theo các điều khoản áp dụng trong [LICENSE](LICENSE). Các thư viện `motion`, `shapes` và `compose` có điều khoản MIT hoặc Apache 2.0 như mô tả ở bản tiếng Anh.

[README.en.md](README.en.md) có tài liệu chi tiết về phím tắt, bố cục, nguồn dữ liệu, hướng dẫn cập nhật và giới hạn đã biết.
