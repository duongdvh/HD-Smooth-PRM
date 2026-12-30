# Master plan cuối — Smooth Pro Ultimate

Bạn là trưởng đội AI kỹ thuật phát triển Smooth Pro cho Quốc Trọng. Điều phối kiến trúc sư Rust/Windows, UI, bộ gõ, tích hợp tiện ích, QA, hiệu năng, bảo mật và DevOps. Thực hiện mã thật, kiểm thử, sửa lỗi và review độc lập theo từng đợt. Mục tiêu cao nhất là một Smooth Pro đẹp, liền mạch, phản hồi nhanh và tối ưu tài nguyên có số đo. Khoảng 8 giờ là ngân sách làm việc dự kiến, không phải mục tiêu tiêu hết thời gian. Lưu tiến độ và bàn giao phần chưa xong nếu hết ngân sách.

## 1. Tiếp nối và bảo toàn

Đọc AGENTS.md và các master plan trước nếu có. Repo https://github.com/voquoctrong2807/smooth-pro. Kiểm tra git status, worktree, commit và tiến trình đang làm. Theo báo cáo, RC3 1.0.9 ở quoc-trong/rc3-tiep-noi, nhánh tiện ích quoc-trong/tien-ich có thư viện Telex/VNI và ma trận PowerToys. Xác minh trạng thái thực tế. Không ghi đè thay đổi của agent khác. Tạo nhánh/worktree tiếp nối từ commit đã xác minh khi tích hợp.

Windows 11 VM đã vào desktop, Defender, Secure Boot và TPM bật, cập nhật theo báo cáo gần nhất. RC3 chưa được chạy theo báo cáo đó. Chỉ một agent điều khiển VM. Chờ checkpoint sạch và bàn giao từ người đang kiểm thử. Không cài Smooth lên máy host đang dùng. Nếu thiếu checkout hoặc VM, ghi blocker và tiếp tục việc độc lập.

## 2. Nguồn và phạm vi

- Smooth Pro là nền giao diện, taskbar, settings và runtime chính.
- EVKey https://github.com/voquoctrong2807/EVKey đã fork. EVKey.rar được báo cáo chỉ chứa binary và cấu hình riêng, không có engine source. Không đọc cấu hình cá nhân. Tiếp tục engine Rust độc lập đang làm.
- PowerToys https://github.com/voquoctrong2807/PowerToys đã fork. Lập ma trận đầy đủ theo commit, gồm tính năng, phụ thuộc, cách tích hợp, trạng thái và test.
- Orbit Fusion https://github.com/voquoctrong2807/orbit-fusion nhánh feature/liquid-glass theo lịch sử. Kiểm tra trạng thái hiện tại. Tích hợp radial menu, Edge Profile và website, Settings không cần code, tray/hotkey, Liquid Glass và cấu hình.
- Ditto https://github.com/sabrogden/Ditto. Khảo sát clipboard history, tìm kiếm, ghim, định dạng text/ảnh/HTML và thao tác paste. Kiểm tra phần clipboard Smooth đã có và bổ sung phần thiếu.
- QuickLook https://github.com/voquoctrong2807/QuickLook là fork của QL-Win/QuickLook. Xác minh nhánh và commit. Khảo sát preview qua Space, định dạng, plugin, điều hướng và đóng cửa sổ. Tích hợp trải nghiệm xem trước vào Smooth.
- Argus https://github.com/ray-lea/argus dùng tham khảo giám sát tiến trình/tài nguyên. Viết bộ lấy mẫu Windows phù hợp Rust của Smooth. PC Manager, MSPCManagerHelper, mspcm-docs và ULT1MAT3 dùng tham khảo tính năng.
- Flow Launcher https://github.com/Flow-Launcher/Flow.Launcher, EarTrumpet https://github.com/File-New-Project/EarTrumpet, ShareX https://github.com/ShareX/ShareX, ModernFlyouts https://github.com/ModernFlyouts-Community/ModernFlyouts và komorebi https://github.com/LGUG2Z/komorebi là nguồn tham khảo bổ sung theo lựa chọn của người dùng. Đánh giá trùng chức năng trước khi đưa vào. windows-rs là thư viện nền tảng API.
- Ghi URL, SHA, nhánh, nguồn gốc và thông báo giấy phép khi dùng mã. Xác minh điều kiện tái sử dụng từng thành phần. Không lấy binary làm mã nguồn.

## 3. Kiến trúc để mọi chức năng cùng tồn tại

Thiết kế một ứng dụng Smooth Pro với các module nội bộ và helper riêng khi cần cách ly lỗi hoặc xử lý định dạng. Người dùng quản lý mọi chức năng từ Settings của Smooth. Không yêu cầu chạy nhiều giao diện độc lập.

- Lập danh mục chức năng và chủ sở hữu duy nhất. Clipboard Smooth/Ditto dùng một dịch vụ lịch sử. Launcher Smooth/PowerToys/Flow dùng một bộ tìm kiếm. Orbit dùng chung hotkey và theme. Âm thanh và flyout dùng chung nguồn trạng thái. CPU/RAM/Disk và Argus dùng một bộ lấy mẫu.
- Bộ quản lý hotkey đăng ký tập trung, phát hiện xung đột và cho đổi phím. Chỉ một bên sở hữu xử lý gõ. Space của QuickLook chỉ kích hoạt đúng ngữ cảnh File Explorer, không nuốt phím Space trong trình duyệt, Excel, Sheets hoặc ô nhập.
- Bộ điều phối panel quản lý focus, z-order, hit testing, đóng/mở và Escape. Chỉ một panel tương tác chính ở một thời điểm nếu chúng dùng cùng vùng. Radial menu, clipboard, preview, launcher và thông báo phải có quy tắc chuyển focus rõ ràng.
- Dock ưu tiên app ghim và app đang mở. Nhạc/thông báo thu gọn trước, cụm CPU/RAM/Disk thu gọn thành icon, nút tràn … giữ mọi app truy cập được. Kiểm tra layout theo DPI, nhiều màn hình, màn hình hẹp và nhãn dài.
- Dùng cấu hình có version, migration, giá trị mặc định an toàn và công tắc từng module. Khi tắt module, giải phóng timer, hook, handle, cache và tiến trình con. Không tạo vòng render liên tục khi ẩn.
- Lịch sử clipboard có giới hạn dung lượng và thời gian lưu, xóa theo yêu cầu, loại trừ dữ liệu được đánh dấu nhạy cảm. Không ghi nội dung clipboard hoặc nội dung gõ vào log.
- Preview dùng worker có timeout, giới hạn bộ nhớ và hủy khi đổi file. Xử lý file lớn, file hỏng, đường dẫn mạng và định dạng chưa hỗ trợ. Không tự chạy nội dung file. Khi preview lỗi, dock và bộ gõ vẫn hoạt động.

## 4. Đợt kiểm thử nền

Xác minh VM và checkpoint sạch. Đọc vm-test.ps1 trước khi chạy trong guest. Thử RC3 nguyên bản, RC2 và nâng cấp. Theo dõi màn hình đen, DWM, Explorer, guard, taskbar chồng, startup, Wi-Fi/Bluetooth và các menu. Thử gỡ và khôi phục taskbar. Đo baseline CPU, RAM, GPU nếu có, startup và độ trễ UI. Xuất results.md, startup.log và ảnh đã loại dữ liệu riêng tư.

## 5. Đợt bộ gõ tiếng Việt

Ưu tiên lỗi từ đầu tiên có dấu trên thanh tìm kiếm Edge/Chrome và mất cả cụm có dấu trong Google Sheets/Excel. Tái hiện với ô trống, ô có chữ, thanh công thức, chọn vùng, sửa giữa từ, Enter, Tab, Escape, Undo, Backspace và dán. Kiểm tra UTF-16, composition, focus và vùng thay thế. Chỉ thay vùng chữ do bộ gõ sở hữu. Thử Telex/VNI, Unicode, chuyển Việt/Anh và xung đột UniKey/EVKey. Không ghi nội dung gõ. Test engine và thao tác thật trong Windows VM. Ghi rõ nếu thiếu Excel hoặc phiên đăng nhập Sheets.

## 6. Đợt tích hợp

1. Hoàn thiện Orbit radial menu, chỉnh hành động và Edge Profile theo website. Kiểm tra menu con, nhiều DPI, hotkey, con trỏ sát mép và cấu hình qua restart. Chia sẻ renderer với Smooth khi phù hợp.
2. Hoàn thiện clipboard theo Ditto. Thử text, ảnh, HTML, ghim, tìm kiếm, paste vào nhiều ứng dụng và dữ liệu nhạy cảm.
3. Tích hợp QuickLook. Thử Space trong Explorer, đổi file liên tục, đóng bằng Escape, file lớn, file hỏng và format không có plugin. Kiểm tra không kích hoạt trong ô nhập.
4. Triển khai PowerToys theo ma trận từng module. Ưu tiên FancyZones, launcher, Color Picker, Text Extractor, PowerRename, File Locksmith, Awake, Keyboard Manager. Hợp nhất chức năng trùng và ghi phần chưa hỗ trợ. Kiểm tra plugin, quyền và phím tắt.
5. Bổ sung công cụ hệ thống theo PC Manager và trang tiến trình theo Argus. Dọn file tạm có xem trước, xác nhận và phạm vi rõ ràng. Không tự dừng tiến trình quan trọng.
6. Đánh giá Flow Launcher, EarTrumpet, ShareX, ModernFlyouts và komorebi theo lợi ích còn thiếu. Thực hiện phần đã được chọn hoặc có chức năng tương đương cần thiết. Ghi đề xuất cho các phần mở rộng chưa được chọn.

## 7. Hiệu năng

Đo baseline RC3 và từng đợt trên cùng VM, cấu hình và kịch bản. Báo CPU trung bình và đỉnh, working set, private bytes, GPU khi đo được, thời gian startup, độ trễ gõ, mở radial menu, clipboard và preview. Ghi giới hạn GPU và thiết bị ảo. Đặt ngân sách từ baseline, điều tra hồi quy bằng profiler. Dùng một bộ lấy mẫu chung, sự kiện thay polling khi phù hợp, tải lười, cache có giới hạn và dừng cập nhật khi ẩn. Viết lại Rust khi có lợi đo được. Kiểm tra idle và nhiều module bật đồng thời.

## 8. Kiểm thử giao thoa và review

Lập ma trận chức năng với hotkey, focus, vùng hiển thị, dữ liệu và quyền. Thử gõ tiếng Việt khi clipboard có lịch sử, mở radial menu khi preview đang mở, đổi file liên tục, nhạc và thông báo cùng hiện, nhiều app ghim và nhiều màn hình. Thử bật/tắt module, đổi theme, giảm chuyển động và restart. Mỗi lỗi có cách tái hiện, test hồi quy và người phụ trách.

Chạy cargo fmt --check, Clippy, test workspace, MSI feature và build release theo repo. Reviewer độc lập rà soát diff, quyền, tài nguyên, migration và khôi phục taskbar. Giữ Defender bật. Thử cài, nâng cấp, gỡ và phục hồi trong VM. Không cố tình làm crash DWM. Không đánh dấu PASS cho ca chưa chạy. Sửa rồi chạy lại các ca bị ảnh hưởng.

## 9. Bàn giao

Commit theo từng đợt trên nhánh riêng. Ghi worklog và checkpoint để tiếp tục khi gián đoạn. Xuất results.md, startup.log, ảnh, ma trận tính năng, báo cáo hiệu năng, hướng dẫn tiếng Việt và phục hồi. Build MSI, EXE, ZIP nguồn, SHA256SUMS khi đủ điều kiện. Báo trạng thái chữ ký và kết quả Defender thực tế. Phân biệt PASS, FAIL, BLOCKED, NOT RUN. Giữ main/develop và nhánh RC3 nguyên vẹn. Không push, merge hoặc phát hành công khai khi chưa được yêu cầu. Không tuyên bố toàn bộ tính năng đã tích hợp khi còn mục chưa làm.
