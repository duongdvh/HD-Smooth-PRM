<div align="right">

[🇻🇳 **TIẾNG VIỆT**](README.md) &nbsp;·&nbsp; [🇬🇧 **ENGLISH**](README.en.md)

</div>

<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Thanh tác vụ Smooth PRM trên ba hình nền"></p>
<h1 align="center">Smooth PRM</h1>
<p align="center">Giao diện desktop tùy chỉnh cho Windows 11 và Windows 10 (hỗ trợ thử nghiệm).</p>

![Giao diện tối với cài đặt nhanh, Home và menu Start](docs/images/dark.jpg)


## Smooth PRM là gì?

Smooth PRM là bản phát triển cộng đồng dựa trên [Smooth của fursonek](https://github.com/fursonek/smooth), được [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) mở rộng. Kho lưu trữ này giữ nguyên lịch sử tác giả của hai dự án và tiếp tục phát triển tại [HD-Smooth-PRM](https://github.com/duongdvh/HD-Smooth-PRM).

Ứng dụng thay thế Taskbar, menu Start, Alt+Tab và bảng cài đặt nhanh trên Windows. Giao diện được viết bằng Rust và dùng bộ dựng giao diện của Windows. Ứng dụng không yêu cầu tài khoản hoặc dịch vụ chạy nền.

## Cập nhật đáng chú ý

Xem [PROJECT_UPDATES.md](PROJECT_UPDATES.md) để theo dõi các thay đổi chính, tác động đối với người dùng, phần đã kiểm thử và các lưu ý quan trọng. Lịch sử phát hành theo phiên bản nằm trong [CHANGELOG.md](CHANGELOG.md).

## Tính năng chính

- **Taskbar tùy chỉnh** có các ô hiển thị ứng dụng, ngày và thời tiết, CPU, GPU, RAM, ổ đĩa, mạng, giới hạn AI, hoạt động GitHub và thời gian sử dụng. Bạn có thể kéo để đổi thứ tự, chỉnh vị trí, tự động ẩn hoặc chỉ hiển thị trên màn hình chính.
- **Desktop ảo**: vào *Cài đặt → Widget → Desktop ảo → Hiện trên Taskbar* để bật ô số desktop hiện tại/tổng số. Bấm mũi tên hoặc lăn chuột trên ô để chuyển liền kề; bấm số ở giữa để mở điều khiển khi thanh bị thu gọn. Win+Tab vẫn do Windows quản lý. Khi Explorer không cung cấp dữ liệu, ô hiện dấu gạch ngang và không chuyển desktop.
- **Home và vùng thông báo giữa Taskbar** hiển thị nhạc, bộ hẹn giờ, chế độ tập trung, lịch, việc cần làm, thông báo và nội dung bạn vừa sao chép.
- **Chế độ trình chiếu**: bấm chuột phải trên pill và chọn *Chế độ trình chiếu* (hoặc Cài đặt → Chung). Sau 3 giây, pill hiện tổ hợp Ctrl, Alt hoặc Win gần nhất trong 2 giây. Bấm pill để dừng; không lưu lịch sử phím và không tự quay màn hình. AltGr, phím gõ thường, phím lặp và phím mô phỏng bị bỏ qua.
- **Lịch sử clipboard** mở bằng <kbd>Win</kbd>+<kbd>V</kbd>, hỗ trợ văn bản, liên kết, ảnh và tệp. Có thể tìm kiếm, ghim mục thường dùng, xem mã QR của liên kết và nhận dạng chữ trong ảnh qua Windows OCR.
- **Công cụ chữ Việt** trong <kbd>Win</kbd>+<kbd>V</kbd> chạy ngay trên máy. Nhấp chuột phải vào mục văn bản hoặc bấm biểu tượng **Aa** ở khung xem trước. Chọn sửa Telex (`tieengs Vieetj` → `tiếng Việt`), bỏ dấu, chuyển sang chữ hoa hoặc chữ thường rồi dán bằng <kbd>Ctrl</kbd>+<kbd>V</kbd>. Mục gốc và trạng thái ghim vẫn còn. Công cụ bỏ qua URL, email và đoạn mã nhận diện được. Nếu chữ không đổi, clipboard giữ nguyên.
- **Start và tìm kiếm** mở bằng phím Windows. Tìm ứng dụng, tệp, cài đặt, phép tính và lệnh nhanh như `timer 10`.
- **Alt+Tab** hiển thị cửa sổ đang mở với ảnh xem trước và cho phép tìm, chọn hoặc đóng cửa sổ.
- **Cài đặt nhanh** điều khiển Wi-Fi, Bluetooth, âm lượng từng ứng dụng, độ sáng và chế độ nguồn.
- **Hỗ trợ tiếng Việt**, tiếng Anh và tiếng Ba Lan trong giao diện. Để chọn tiếng Việt, vào *Settings → General → Language → Tiếng Việt*.

### Nhận tiền bằng VietQR

Nhấp chuột phải vào **pill** (ô Home giữa thanh tác vụ) → **Nhận tiền bằng VietQR**. Nhập tên ngắn, mã ngân hàng hoặc BIN trong danh sách ngoại tuyến, ví dụ `VCB`, rồi kiểm tra tên ngân hàng hiện ra. Nhập số tài khoản (tối đa 19 chữ số, giữ cả số 0 ở đầu). Có thể điền thêm số tiền VND nguyên dương, tối đa 13 chữ số, và nội dung không dấu, tối đa 25 ký tự ASCII.

Bấm **Tạo VietQR** để người chuyển quét mã. Nếu để trống số tiền, người chuyển tự nhập. Ứng dụng tạo mã ngoại tuyến, không tra cứu chủ tài khoản hay xác nhận giao dịch. Hãy đối chiếu tên người nhận và số tiền trong ứng dụng ngân hàng trước khi chuyển.

### Xử lý ảnh bằng pill

Kéo thả từ 1–20 tệp ảnh vào pill giữa thanh tác vụ, rồi chọn **Nén thành JPEG (75%)**, thu nhỏ cạnh dài xuống **1280/1920 px (PNG)** hoặc **Gộp ảnh thành PDF** (mỗi ảnh một trang A4 theo thứ tự thả). Chọn **Chỉ giữ trong khay tạm** để không xử lý. Nhóm ảnh gốc vẫn được cất như trước; nhấp chuột phải vào nhóm ảnh trong Win+V để mở lại Công cụ ảnh. Nhóm lẫn tệp không phải ảnh vẫn chỉ vào khay tạm.

Kết quả được lưu vào thư mục mới `Smooth output` (hoặc tên có số) cạnh ảnh đầu tiên, đồng thời xuất hiện trong khay tạm. Không ghi đè ảnh gốc hay kết quả trước. Xử lý ngoại tuyến với codec ảnh WIC có sẵn trên Windows (HEIC/AVIF cần codec tương ứng); ảnh tối đa 40 megapixel và 128 MiB/tệp. Nén bỏ qua ảnh nếu JPEG không nhỏ hơn bản gốc; PNG giữ độ trong suốt và không phóng lớn. JPEG/PDF dùng nền trắng, chỉ lấy khung hình đầu tiên và không giữ metadata. PDF giới hạn cạnh dài 2400 px/ảnh, dừng cả thao tác nếu có ảnh lỗi.

### Lời bài hát (LRCLIB)

Mặc định tắt. Vào **Cài đặt → Home → Lời bài hát** để bật (tùy chọn gửi tên bài và ca sĩ đến `lrclib.net`). Khi đang phát bản thu có lời đồng bộ, pill ở chế độ hoạt động hiển thị dòng hiện tại; mở Home → Lời bài hát để xem tất cả các dòng, cuộn hoặc chuyển trang. Nếu nguồn chỉ có lời thường, chúng hiện trong Home, không chạy từng dòng trên pill. Chế độ trình chiếu ẩn lời và ngừng yêu cầu mới; lời không được ghi xuống đĩa. Tính năng dựa trên [Smooth v0.7.1 của fursonek](https://github.com/fursonek/smooth/tree/v0.7.1) (GPL-3.0).

## Cài đặt và dùng thử

Dự án cung cấp bộ cài MSI x64 cho Windows 11 và Windows 10 từ phiên bản 1909, build 18363, ở mức hỗ trợ thử nghiệm. [Trang phát hành Smooth PRM](https://github.com/duongdvh/HD-Smooth-PRM/releases). Chỉ tải khi có tài sản MSI tại trang phát hành. Smooth PRM là sản phẩm độc lập, không nâng cấp đè Smooth Pro; hãy thoát Smooth Pro trước khi dùng. Bộ cài chưa có chữ ký Authenticode; chữ ký cập nhật được xác minh riêng bằng tệp `.msi.sig`. Sau khi cài, có thể chạy `smooth.exe --try` để thử ứng dụng bên cạnh Taskbar mặc định.

Nếu muốn tự biên dịch, cần Rust với bộ công cụ MSVC x64, Visual Studio C++ Build Tools và .NET 10 SDK. Tại thư mục dự án, chạy `.\build-msi.ps1` trong PowerShell để tạo bộ cài trong thư mục `out`.

## Lịch âm Việt Nam

Mở Home hoặc bấm đồng hồ (Win+N) để xem lịch dương kèm ngày âm Việt Nam theo UTC+7. Dấu `*` chỉ tháng nhuận; chọn ngày để xem đầy đủ ngày/tháng/năm âm. Lịch hỗ trợ ngày dương 1901–2100 và hoạt động offline.

Chọn một ngày, nhập tên nhắc việc (không bắt buộc) vào ô thêm sự kiện, rồi bấm **Thêm nhắc âm lịch (tên ở trên)**. Chọn giỗ hằng năm, mùng một hoặc rằm hằng tháng. Mùng một và rằm lặp cả trong tháng nhuận; giỗ chỉ lặp đúng ngày, tháng và trạng thái nhuận đã chọn (bỏ qua năm không có ngày đó). Với nhắc hằng tháng, lịch chuyển đến kỳ đầu tiên từ ngày đã chọn. Nút xóa trên một kỳ nhắc xóa cả chuỗi.

Nhắc việc xuất hiện trên pill từ 08:00 giờ Việt Nam, một lần mỗi ngày đến hạn, khi Smooth đang chạy và bật popup thông báo. Chế độ tập trung, không làm phiền và Presentation mode hoãn thông báo; không nhắc bù ngày đã qua. Các nhắc được lưu trên máy cùng sự kiện riêng; không gửi lên mạng.
## Bối cảnh làm việc

- Trong **Start**, chọn biểu tượng **Bối cảnh làm việc** ở hàng dưới hoặc tìm "Bối cảnh". Chọn **Lưu bối cảnh**, nhập tên (ví dụ `lưu bối cảnh Học tập` hoặc `save workspace Học tập`) rồi nhấn Enter.
- Để khôi phục, gõ tên (ví dụ `Học tập`) trong Start và chọn **Mở**, hoặc **Mở và tập trung** để bật Focus theo thời lượng đang cài. Nếu đã có bộ hẹn giờ, app giữ nguyên. Lưu lại cùng tên có nhãn ghi đè; chọn **Xóa bối cảnh** để xóa cấu hình đã lưu.
- Smooth ưu tiên cửa sổ đang mở, chỉ mở ứng dụng còn thiếu và xếp theo tỷ lệ vùng làm việc của từng màn hình. Khi màn hình không còn kết nối, dùng màn hình chính. Không đóng cửa sổ nào. Cửa sổ admin, fullscreen, treo, không mở được hoặc không nhận bố cục sẽ được bỏ qua/báo kết quả.
- Bối cảnh lưu tối đa 24 tên và 64 cửa sổ mỗi tên. Dữ liệu tên ứng dụng, tiêu đề cửa sổ (để ghép đúng khi có nhiều cửa sổ), vị trí và màn hình được bảo vệ bằng DPAPI trên máy. Không lưu nội dung tài liệu, tab trình duyệt hoặc phiên đăng nhập. Ứng dụng đơn phiên có thể không mở thêm đủ cửa sổ.

## Quyền riêng tư và khôi phục Taskbar

Ứng dụng không có telemetry và không yêu cầu tài khoản. Tính năng kiểm tra cập nhật, thời tiết, lịch trực tuyến và các nguồn giới hạn AI chỉ liên hệ dịch vụ tương ứng khi được bật hoặc cấu hình. Lịch sử clipboard được bảo vệ bằng Windows DPAPI cho tài khoản đang dùng. Hiển thị phím tắt khi trình chiếu chỉ hoạt động trong phiên bật thủ công; không lưu hay gửi phím đi. Chế độ riêng tư đã lưu không tự bật hiển thị phím khi khởi động lại.

Khi tạo VietQR, ứng dụng dùng Windows DPAPI để mã hóa mã ngân hàng và số tài khoản gần nhất trong `vietqr.dat`. Đóng bảng sẽ xóa số tiền và nội dung khỏi biểu mẫu. Chọn **Xóa tài khoản đã lưu** để xóa thông tin trên máy. Chế độ trình chiếu ẩn lệnh VietQR và đóng bảng đang mở. Người nhìn thấy mã QR có thể đọc thông tin nhận tiền trong mã.

Smooth PRM lưu trạng thái Taskbar trước khi ẩn. Nếu ứng dụng dừng bất thường, tiến trình bảo vệ sẽ khôi phục Taskbar. Bạn cũng có thể chạy `smooth --restore` khi cần.

## Nguồn gốc và giấy phép

Tác giả dự án gốc là [fursonek](https://github.com/fursonek/smooth). Bản Smooth Pro được [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) phát triển tiếp. Các tác giả được ghi nhận bằng lịch sử Git thực tế và trang [Contributors](https://github.com/duongdvh/HD-Smooth-PRM/graphs/contributors). Phần mềm được phân phối theo các điều khoản áp dụng trong [LICENSE](LICENSE). Các thư viện `motion`, `shapes` và `compose` có điều khoản MIT hoặc Apache 2.0 như mô tả ở bản tiếng Anh.

[README.en.md](README.en.md) có tài liệu chi tiết về phím tắt, bố cục, nguồn dữ liệu, hướng dẫn cập nhật và giới hạn đã biết.
