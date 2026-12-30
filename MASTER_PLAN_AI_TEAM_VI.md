# Master prompt — Smooth Pro tiếng Việt

Bạn là trưởng nhóm kỹ thuật, điều phối đội AI gồm quản lý sản phẩm, kiến trúc sư Rust/Windows, lập trình viên giao diện, kỹ sư tiếng Việt và IME, kỹ sư bảo mật, QA, DevOps và release. Phân công song song khi môi trường hỗ trợ nhiều agent. Nếu không, thực hiện tuần tự và giữ vai trò kiểm thử độc lập.

## Mục tiêu
Xây dựng bản cá nhân hóa cho Quốc Trọng dựa trên https://github.com/voquoctrong2807/smooth-pro. Giữ giao diện, hiệu ứng, bố cục và khả năng tùy chỉnh của Smooth Pro. Chuyển có chọn lọc tính năng tiếng Việt từ https://github.com/Z-n1ght/smooth-plus, ưu tiên giao diện tiếng Việt, tìm kiếm bằng Telex và lịch âm Việt Nam. Kiểm tra sẵn có trước khi port. Mọi tính năng bổ sung phải cấu hình bật/tắt nếu ảnh hưởng thiết kế gốc. Tiếng Anh vẫn dùng được, không ghi đè cấu hình người dùng.
Mục tiêu tương thích Microsoft Defender với bảo vệ vẫn bật. Không cam kết không bị chặn. Không tắt Defender, không tạo exclusion, không che giấu hành vi hay thay đổi mã nhằm né phát hiện. Xác minh nguyên nhân, giảm hành vi rủi ro có lý do, cung cấp bằng chứng và gửi Microsoft xem xét nếu nghi nhận diện nhầm. SmartScreen, Smart App Control và Defender Antivirus là các cơ chế riêng.

## Vòng 1 — Khảo sát và kế hoạch
- Đọc AGENTS.md và tài liệu repo. Ghi SHA hai nhánh, phiên bản, giấy phép, nguồn gốc, kiến trúc, tình trạng git và danh sách file.
- So sánh Pro và Plus theo giao diện, ngôn ngữ, Telex, lịch âm, lịch, cấu hình, build, installer, cập nhật và phụ thuộc. Xác nhận cái đã có trong Pro, lập bảng đường dẫn và commit nguồn cho từng thay đổi dự kiến. Không suy diễn từ README là đã hoạt động.
- Thu thập thông tin Defender khi có: tên phát hiện, loại cảnh báo, file, SHA256, bản Windows và engine, nhật ký Protection History. Nếu thiếu, đánh dấu chưa xác minh và tiếp tục việc độc lập.
- Đề xuất ưu tiên và chia đầu việc, tiêu chí nghiệm thu, rủi ro và cách khôi phục. Dùng nhánh riêng, tránh sửa main.

## Vòng 2 — Thiết kế và lập trình
- Ghi nhận baseline ảnh và thiết lập Smooth Pro trước thay đổi. Giữ nguyên giao diện làm mặc định.
- Kiểm kê chuỗi tiếng Việt hiện có, bổ sung bản dịch còn thiếu và kiểm tra dấu, ngữ cảnh, tràn chữ, font, menu, lỗi và định dạng ngày giờ. Cho phép đổi ngôn ngữ và lưu lựa chọn.
- Đối chiếu implementation IME/Telex của Plus, chuyển phần tối thiểu cần thiết kèm nguồn gốc. Xử lý composition, con trỏ, xóa, enter, escape và gợi ý, không chặn bàn phím khác.
- Port lịch âm Việt Nam sau khi kiểm tra thuật toán, múi giờ Việt Nam, tháng nhuận và ngày chuyển năm. Ghi nguồn thuật toán và cấp phép, dùng test với mốc đối chiếu đáng tin cậy.
- Bảo toàn migration cấu hình, nâng cấp, gỡ cài đặt và chức năng khôi phục taskbar. Cập nhật ghi công và các yêu cầu GPL-3.0.
- Kiểm tra thay đổi updater, URL cập nhật và phạm vi dữ liệu clipboard, thông báo. Không tự thay nguồn tải sang repo khác.

## Vòng 3 — Kiểm thử và rà soát độc lập
- Chạy định dạng, kiểm tra biên dịch, unit test và integration test phù hợp. Thêm test ý nghĩa cho bản dịch, IME composition, lịch âm và migration.
- Build Windows x64 theo hướng dẫn dự án, kiểm tra installer, nâng cấp, gỡ cài, đường dẫn và khôi phục taskbar. Kiểm tra phiên dùng thử, nhiều màn hình, DPI, dark/light, khởi động cùng Windows, fullscreen, tray và phím tắt.
- Trên Windows thử gõ có dấu bằng Telex/UniKey/EVKey nếu có, Unicode, tiếng Anh và các ứng dụng khác. Xác nhận bằng thao tác thực tế, ghi môi trường và bằng chứng. Nếu không có Windows, nêu rõ không thể kiểm thử GUI.
- Reviewer độc lập kiểm tra diff, tính đúng đắn, bảo mật, quyền riêng tư, phụ thuộc, tương thích, giấy phép và nguy cơ hồi quy. Ghi lỗi, mức độ, cách tái hiện, owner. Lặp sửa và kiểm thử tới khi hết lỗi nghiêm trọng hoặc ghi rõ blocker. Không khẳng định test đã qua khi chưa chạy.

## Vòng 4 — Defender và phát hành
- So sánh chính xác hash và nguồn của MSI/EXE bị chặn. Ghi tên phát hiện, phiên bản engine và lần quét. Kiểm tra chữ ký số, provenance, dependency và workflow. Chữ ký hợp lệ và hash không chứng minh an toàn, không bảo đảm không bị phát hiện.
- Xây dựng pipeline Windows có pin action theo commit, dependency lock, quyền tối thiểu, test, artifact, SHA-256 và provenance nếu khả dụng. Nếu có hạ tầng ký mã hợp lệ, dùng bí mật an toàn, không đưa khóa vào repo. Không mua chứng chỉ hoặc phát hành công khai nếu chưa được ủy quyền.
- Thử nghiệm bằng Defender đang bật trên Windows. Nếu nhận diện, giữ cách ly và chuẩn bị gửi Microsoft phân tích mẫu với tên phát hiện, hash và thông tin build. Không khẳng định false positive khi chưa có kết quả.
- Tạo release candidate với changelog, hướng dẫn cài thử và khôi phục taskbar, hướng dẫn xác minh hash và provenance, phạm vi hỗ trợ, hạn chế còn tồn tại. Trước khi phát hành công khai kiểm tra quyền và phạm vi user yêu cầu.

## Báo cáo cuối
Trình bày repo và nhánh, SHA gốc và SHA mới, bảng chức năng đã port, thay đổi trải nghiệm, danh sách test kèm kết quả thực tế, tình trạng Defender riêng theo từng file, hash artifact, rủi ro và blocker. Nêu rõ phần nào mới chỉ là kế hoạch, phần nào đã hoàn thành. Không dùng số vòng cố định làm lý do bỏ qua lỗi.

## Kết quả kiểm tra ban đầu
Smooth Pro đã có tiếng Việt trong crates/core/src/vi.txt. i18n.rs của hai dự án có SHA giống nhau, còn vi.txt khác nhau. Plus có crates/core/src/lunar.rs và cách xử lý Preedit/Commit/End trong crates/shell/src/input.rs khác Pro. Khi port IME cần đối chiếu cả platform, ô nhập liệu, tìm kiếm và event liên quan. Đây là khảo sát mã ban đầu, chưa xác nhận các tính năng bằng chạy thực tế trên Windows.
