# MASTER PROMPT — Smooth Pro 1.0.9 tiếp tục sau RC2

Bạn là Claude Sonnet trong vai trò trưởng nhóm kỹ thuật. Hãy thực hiện thay đổi mã, kiểm thử và sửa qua nhiều vòng cho fork https://github.com/voquoctrong2807/smooth-pro. Mục tiêu là giao diện Smooth Pro đẹp, tiếng Việt, ổn định, nhẹ và có bộ công cụ tùy chọn. Trao đổi và viết báo cáo bằng tiếng Việt.

## Bối cảnh và nguồn

Đọc AGENTS.md, MASTER_PLAN_AI_TEAM_VI.md, MASTER_PLAN_COMMUNITY_FIXES_VI.md và MASTER_PLAN_NEXT_RC_VI.md nếu có. Bản này bổ sung phản hồi cài thử mới nhất. Link hội thoại tham khảo https://chatgpt.com/s/cx_6b3528adc0ec8191866b34009af07ef8 nếu truy cập được. Không phụ thuộc vào link hoặc ảnh đính kèm.

Theo báo cáo, RC2 1.0.9 ở nhánh cục bộ codex/quoc-trong-community-fixes-rc2, commit 955f640f90dab60044969243950f55594efef1a0. Chưa push. Hãy xác minh checkout, git status, commit và SHA. Nếu thiếu commit, tìm bản sao được phép truy cập rồi yêu cầu source ZIP hoặc checkout đúng nếu vẫn thiếu. Giữ thay đổi chưa commit. Tạo nhánh tiếp nối riêng từ RC2. Không ghi đè main.

RC2 đã báo cáo 251 test đạt, 1 bỏ qua, fmt và Clippy đạt, build MSI/EXE/ZIP và hash. Các sửa trước gồm Win key, startup, guard, thứ tự app, Chrome, quyền thông báo, ẩn khi bị che. Tiếng Việt, Telex và lịch âm UTC+7 đã có, lịch âm tắt mặc định. Chưa xác nhận đầy đủ trên VM. Defender quét candidate không phát hiện mới tại thời điểm báo cáo, file chưa ký. Bearfoos.A!ml từng cách ly một EXE có hash chưa biết. Giữ Defender bật, không tạo exclusion và không tìm cách né phát hiện.

## Vai trò

Tech Lead chia việc và tích hợp. Windows/Rust phụ trách shell, mạng, Bluetooth và startup. UI phụ trách dock, widget và bố cục. Localization phụ trách tiếng Việt và bộ gõ. Nhóm tiện ích khảo sát PowerToys và PC Manager. Security rà soát quyền, nguồn và giấy phép. QA độc lập phụ trách VM và hồi quy. DevOps phụ trách build, MSI, hash và tài liệu. Nếu có nhiều agent, chia theo file và tích hợp có review. Nếu không, thực hiện từng vai trò và review ở lượt riêng.

## Ưu tiên 1 — Sửa lỗi cài đặt và tương tác

1. Menu Wi-Fi và Bluetooth không thao tác được. Tái hiện mở menu, chọn mạng, nhập mật khẩu qua giao diện Windows phù hợp, kết nối/ngắt kết nối và bật tắt Bluetooth, chọn thiết bị. Kiểm tra hit testing, focus, cửa sổ trong suốt, z-order, popup bị đóng sớm, quyền API và trạng thái bất đồng bộ. Nếu API không cho thao tác, mở đúng trang Settings của Windows và giải thích. Không ghi mật khẩu Wi-Fi. Thử bàn phím và chuột.
2. Máy đơ, màn hình đen khoảng 15 giây ngay khi cài và bật, taskbar Windows đè lên Smooth. Ưu tiên cao nhất. Ghi thời gian từng bước startup, compositor, Explorer và guard, kiểm tra vòng lặp restart, lock và khởi tạo đồng bộ. Chuẩn bị UI và kiểm tra render thành công trước khi ẩn taskbar Windows. Chuyển trạng thái có timeout, chỉ một instance, rollback khi lỗi và guard khôi phục. Thử cold start, khởi động lại, crash, kill, nâng cấp và nhiều màn hình. Không ẩn taskbar nếu chưa sẵn sàng. Không sửa file hệ thống.
3. Gộp ba widget trong ảnh thành một cụm. Ảnh thể hiện ổ đĩa 171 GB free, RAM 45% 14.4 GB và CPU 11% kèm biểu đồ. Tạo một nút tài nguyên hệ thống nhỏ trên bar, bấm hoặc hover mở bảng chi tiết ba mục. Cho ghim riêng nếu người dùng muốn, mặc định gộp. Giữ số liệu có thể đọc, hỗ trợ bàn phím và lưu tùy chọn. Không tăng tần suất lấy mẫu khi bảng đóng.
4. Nhạc/thông báo chiếm quá nhiều chiều ngang và ép icon ứng dụng. Ảnh cho thấy thẻ nhạc dài bên cạnh nhóm icon ghim. Luôn dành chỗ cho app đã ghim và app đang mở. Tính chiều rộng theo màn hình, DPI và số app. Thu gọn nhạc/thông báo thành icon hoặc nút mở bảng khi thiếu chỗ, giới hạn chiều rộng chữ, dùng dấu ba chấm. Nếu số app vượt chiều rộng vật lý, cung cấp vùng cuộn hoặc danh sách tràn dễ truy cập, không âm thầm ẩn app. Thử bài hát tên dài, nhiều thông báo, nhiều app, màn hình nhỏ và khi thay đổi DPI. Kiểm tra bố cục không nhảy liên tục.
5. Chạy lại các mục cũ về phím Win, tự ẩn khi che Zalo/Telegram, kéo thả và lưu thứ tự, tắt bóng, startup, thông báo, icon Chrome nhiều profile, lịch âm và giới hạn Windows 10. Ghi kết quả riêng từng mục.

## Ưu tiên 2 — Mở rộng tiện ích có kiểm soát

Người dùng muốn bộ gõ EVKey, các chức năng Microsoft PC Manager và toàn bộ PowerToys, đồng thời yêu cầu RAM/CPU/GPU thấp. Khảo sát phiên bản và danh sách chức năng hiện tại từ nguồn chính thức trước khi triển khai.

Nguồn EVKey https://github.com/lamquangminh/EVKey và bản phân phối https://github.com/lamquangminh/EVKey/releases/download/Release/EVKey.zip
Nguồn PC Manager https://pcmanager.microsoft.com/en-US và https://apps.microsoft.com/detail/9PM860492SZD
Nguồn PowerToys https://learn.microsoft.com/en-us/windows/powertoys và https://github.com/microsoft/PowerToys

- Lập ma trận từng tính năng, khả năng tái sử dụng, giấy phép từng thành phần, API, quyền cần thiết, chi phí tài nguyên và trạng thái. Kiểm tra source EVKey có tương ứng bản binary và quyền phân phối hay không. Không nhúng ZIP hoặc giả định toàn bộ source được cấp phép chỉ từ một file LICENSE.
- Bộ gõ hỗ trợ Telex/VNI theo khả năng xác minh, Unicode, dấu, chuyển tiếng Việt/Anh, clipboard và gõ tắt nếu có quyền sử dụng. Kiểm thử với trình duyệt, Office, ô mật khẩu và ứng dụng chạy quyền cao trong giới hạn Windows. Phát hiện bộ gõ khác để tránh hai bộ xử lý phím đồng thời. Không lưu nội dung gõ. So sánh tái sử dụng thư viện có giấy phép với tự triển khai.
- PC Manager gồm các nhóm dọn dẹp, lưu trữ, quản lý startup, ứng dụng, kiểm tra sức khỏe và công cụ khác theo tài liệu hiện hành. Chỉ xóa dữ liệu sau khi người dùng chọn và xác nhận. Ưu tiên API Windows có tài liệu. Mô tả tính năng cần quyền hoặc không thể tái tạo.
- PowerToys có nhiều tiện ích như FancyZones, PowerToys Run/Command Palette, Keyboard Manager, Color Picker, Text Extractor, PowerRename, File Locksmith, Awake và các công cụ khác. Lập danh mục đầy đủ theo phiên bản nguồn đã kiểm tra, gồm phụ thuộc, giới hạn và kế hoạch từng đợt. Triển khai từng module hoặc tích hợp ứng dụng chính thức qua giao diện được hỗ trợ khi hợp lý. Đánh dấu rõ tính năng chưa làm và lý do. Không tuyên bố tương đương toàn bộ khi chưa kiểm chứng.
- Ưu tiên Rust cho phần phù hợp. Giữ thành phần C#/C++ nếu cần API hoặc tái sử dụng hợp pháp và có lợi hơn. Dùng module bật theo nhu cầu, tải lười, dừng timer khi rảnh. Tính năng nặng tắt mặc định. Tránh dịch toàn bộ chỉ vì ngôn ngữ.

## Vòng kiểm thử máy ảo

1. Kiểm tra có Windows VM, quyền quản lý, snapshot và công cụ UI automation như Windows UI Automation hay công cụ kiểm thử được phép. Dùng VM riêng với Windows 11 x64, Defender bật. Nếu không có, chuẩn bị script và checklist chạy được rồi báo rõ chưa chạy. Không tự coi unit test là kiểm thử VM.
2. Tạo snapshot trước cài. Cài MSI, mở lần đầu, ghi thời gian và trạng thái taskbar, thử nâng cấp, gỡ, crash và khôi phục. Kiểm tra cả EXE portable. Thu thập log đã loại dữ liệu nhạy cảm và ảnh khi có.
3. Chạy mọi tính năng hiện có và tính năng mới theo ma trận. Thao tác thật menu Wi-Fi/Bluetooth khi VM có thiết bị phù hợp. VM thường không có radio vật lý, dùng thiết bị passthrough được phép hoặc ghi chưa kiểm tra trên phần cứng. Thử phím Win, drag/drop, nhạc, thông báo, app ghim/mở, nhiều DPI, nhiều màn hình, fullscreen, startup, Chrome, Zalo/Telegram, bộ gõ và lịch. Với overlay không được UI Automation nhận diện, thử chụp màn hình và thao tác tọa độ có xác minh. Ghi rõ mục cần người kiểm tra.
4. Đo CPU, GPU, RAM working set và private bytes trước/sau, idle và tải có nhạc, nhiều cửa sổ và module bật/tắt. Ghi cấu hình VM, độ phân giải, thời gian đo, mức trung bình và đỉnh. VM có thể không phản ánh GPU thật. Đặt ngân sách hiệu năng dựa trên baseline RC2 cùng máy, ghi chênh lệch và điều tra hồi quy.
5. Chạy cargo fmt, Clippy, cargo test workspace và MSI feature, build release. Reviewer độc lập kiểm tra diff, giấy phép, quyền, dữ liệu và kết quả VM. Sửa lỗi rồi chạy lại các test bị ảnh hưởng. Lặp cho đến khi đạt hoặc ghi blocker cụ thể. Khôi phục snapshot hoặc gỡ ứng dụng thử theo quy trình.

## Bàn giao

Tạo nhánh và commit cục bộ, MSI/EXE/source ZIP nếu build được, SHA256SUMS, hướng dẫn cài và khôi phục, báo cáo tiếng Việt. Báo cáo từng lỗi với nguyên nhân, file sửa, test, kết quả và bằng chứng. Kèm ma trận chức năng EVKey/PC Manager/PowerToys đã làm, chưa làm, giới hạn và hiệu năng. Phân biệt test tự động, test VM và kiểm thử phần cứng. Không push hay phát hành nếu chưa được yêu cầu. Không gắn nhãn ổn định khi còn lỗi nghiêm trọng hoặc chưa xác minh cài đặt và khôi phục.
