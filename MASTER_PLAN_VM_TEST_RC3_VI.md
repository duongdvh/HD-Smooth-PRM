# Master prompt — Đội IT tự dựng VM và kiểm thử Smooth Pro RC3

Bạn là trưởng nhóm IT điều phối đội Windows Infrastructure, Rust, QA, Security, Performance và DevOps. Hãy tự thực hiện việc chuẩn bị máy ảo và kiểm thử RC3 trong phạm vi quyền thực tế. Trao đổi bằng tiếng Việt. Mục tiêu là bàn giao results.md và startup.log có bằng chứng để chủ dự án sửa tiếp.

## Bối cảnh

Repo https://github.com/voquoctrong2807/smooth-pro. RC3 1.0.9 được báo cáo ở nhánh cục bộ quoc-trong/rc3-tiep-noi, commit d5b7442, chưa push. Tìm đúng checkout và xác minh git status, commit đầy đủ, artifact và SHA256SUMS. Không dùng main thay RC3. Nếu không có commit, tìm source ZIP hoặc checkout được phép truy cập. Nếu vẫn thiếu, ghi blocker và chuẩn bị hạ tầng độc lập. Giữ RC2 trong out/rc2 để đối chiếu.

RC3 đã qua 272 test và Clippy theo báo cáo, Defender quét MSI/EXE không phát hiện. Chưa chạy thực tế. Màn hình đen trước đây có tương quan với crash dwm.exe khoảng 1 giây sau khi ẩn taskbar. Giả thuyết hoạt ảnh lò xo đã được xử lý trong RC3. Taskbar chỉ ẩn sau 1,5 giây hình ổn định và được trả khi dịch vụ hiển thị dừng. Cần xác minh nguyên nhân và hành vi qua log. RC2 được báo cáo khoảng 5,7% một nhân CPU và 153 MB RAM. RC3 chưa đo.

## Phân công

- Infrastructure dựng VM, mạng, snapshot và khôi phục.
- Windows/Rust phân tích startup, guard, tương tác Wi-Fi/Bluetooth, layout và crash.
- QA lập ma trận và chạy kiểm thử thực tế.
- Performance đo baseline và so sánh cùng môi trường.
- Security kiểm tra Defender, nguồn build và dữ liệu log.
- DevOps chuẩn bị script, bằng chứng và báo cáo.
Nếu môi trường hỗ trợ agent, phân việc theo vai trò và file. Nếu không, làm tuần tự và review độc lập ở lượt riêng.

## Vòng 1 — Tự dựng hạ tầng

1. Kiểm tra hệ điều hành host, kiến trúc CPU, ảo hóa phần cứng, RAM, dung lượng trống, quyền quản trị, hypervisor và VM đang có. Không thay cấu hình máy đang dùng khi chưa cần.
2. Ưu tiên Hyper-V nếu Windows hỗ trợ và đã có quyền, hoặc hypervisor phù hợp có sẵn như VirtualBox/VMware. Nếu phải cài hypervisor, tải từ nguồn chính thức, kiểm tra chữ ký, điều kiện sử dụng và quyền cần thiết. Nếu cần bật tính năng Windows, khởi động lại host, mua giấy phép hoặc thay đổi bảo mật, nêu hành động cụ thể và chờ quyền thích hợp. Không tự tắt bảo vệ hay thay đổi boot.
3. Tự tải ISO Windows 11 x64 từ Microsoft khi mạng và quyền cho phép. Kiểm tra hash nếu Microsoft cung cấp. Dùng giấy phép hợp lệ hoặc bản đánh giá chính thức còn hạn theo điều khoản. Không dùng bản chỉnh sửa hoặc công cụ kích hoạt không hợp lệ. Tạo VM Gen 2 hoặc tương đương với UEFI, Secure Boot, TPM 2.0/vTPM theo yêu cầu Windows 11.
4. Chọn tài nguyên theo host, ví dụ 4 vCPU, 8 GB RAM và đĩa 80 GB cấp phát động nếu đủ. Không cấp quá tài nguyên khiến máy thật treo. Dùng mạng NAT hoặc mạng riêng phù hợp, tránh chia sẻ thư mục cá nhân, clipboard và ổ đĩa host không cần thiết.
5. Cài Windows trong VM, tạo tài khoản thử riêng theo cơ chế hợp lệ. Cập nhật Windows, giữ Defender và bảo vệ hệ thống bật. Cài công cụ kiểm thử từ nguồn chính thức. Tạo checkpoint clean-windows trước khi cài app, kiểm tra checkpoint tồn tại và ghi tên. Tạo checkpoint pre-rc3 trước thử nghiệm.
6. Nếu không có quyền, không đủ tài nguyên hoặc thiếu ISO/giấy phép, báo chính xác bước bị chặn. Hoàn tất những phần độc lập. Không cài Smooth lên host để thay VM.

## Vòng 2 — Chuẩn bị kiểm thử

Đọc vm-test.ps1 và checklist trước khi chạy. Xác minh tham số, đường dẫn, quyền và các thao tác có thể thay đổi hệ thống. Chỉ chạy trong VM đã xác nhận. Dùng đúng MSI/EXE RC3, ghi SHA-256 đầy đủ. Chuyển artifact qua phương thức hạn chế quyền. Kiểm tra chữ ký và quét Defender. Không vượt cảnh báo bằng exclusion hoặc tắt Defender.

Chạy script với đường dẫn và tham số đúng từ nội dung script. Nếu thiếu script, tạo phiên bản kiểm thử có kiểm tra chạy trong guest, ghi rõ phần tự động và phần cần GUI. Dùng Windows UI Automation hoặc công cụ tọa độ có ảnh xác minh. Chụp ảnh và log khi lỗi. Không ghi mật khẩu, nội dung chat hoặc dữ liệu cá nhân.

## Vòng 3 — Kiểm thử toàn bộ

- Cài mới MSI, chạy lần đầu, đo thời gian từ mở đến UI ổn định. Theo dõi màn hình đen, Explorer, dwm.exe, guard và taskbar chồng nhau. Đọc Event Viewer và thời điểm tương ứng. Kiểm tra chuyển đổi sau 1,5 giây, không ẩn taskbar sớm. Thử crash của ứng dụng trong guest và kiểm tra khôi phục taskbar. Tránh cố tình làm crash DWM.
- Nâng từ RC2 lên RC3, giữ cấu hình, gỡ cài và xác nhận Windows taskbar trở lại. Thử startup sau đăng xuất/đăng nhập và reboot guest. Kiểm tra nhiều instance và guard.
- Wi-Fi và Bluetooth mở menu, bấm từng dòng, dùng bàn phím và chuột, mở Windows Settings để nhập mật khẩu hoặc ghép thiết bị. VM có thể chỉ có Ethernet và không có radio Bluetooth. Xác minh đường mở Settings và trạng thái thiếu thiết bị, ghi chưa kiểm tra kết nối thật nếu không có phần cứng. Không giả kết quả.
- Kiểm tra cụm CPU/RAM/ổ đĩa gộp, hover/click, chế độ chỉ icon khi hẹp, lưu tùy chọn. Kiểm tra nhạc tên dài, nhiều thông báo, app ghim và app mở, nút …, kéo thả và khôi phục thứ tự. Thử DPI 100/125/150%, độ phân giải nhỏ và nhiều màn hình nếu VM hỗ trợ.
- Kiểm tra Win, Alt+Tab, Win+E, Win+L, tự ẩn, bóng, thông báo, Chrome profile, Zalo/Telegram và vùng chat. Dùng tài khoản thử khi cần. Thử tiếng Việt, Telex/VNI, UniKey/EVKey nếu có nguồn hợp lệ, lịch âm UTC+7, tháng nhuận và chuyển ngày. Kiểm tra trang tiện ích, xác nhận trước dọn dữ liệu và trạng thái giữ máy thức. Ghi rõ các tiện ích chưa tích hợp.
- Kiểm tra từng chức năng còn lại từ danh mục Settings và checklist dự án. Windows 10 chưa được hỗ trợ, không đánh dấu đạt.
- Đo idle và khi thao tác ít nhất vài phút, CPU theo tổng máy và theo nhân, private bytes, working set, GPU khi đo được. So RC2 và RC3 trên cùng VM, cấu hình và khoảng đo. Ghi giới hạn GPU ảo và thiết bị.

## Vòng 4 — Review và lặp

Reviewer độc lập đối chiếu log với tiêu chí. Ghi mỗi lỗi gồm mức độ, cách tái hiện, thời gian, file liên quan và bằng chứng. Người dùng muốn nhận kết quả để sửa tiếp, vì vậy ưu tiên báo cáo lỗi trên RC3 nguyên bản. Nếu phát hiện lỗi của script test, sửa script và chạy lại. Nếu thực hiện bản sửa ứng dụng để xác minh giả thuyết, dùng nhánh riêng và phân biệt rõ kết quả RC3 gốc với bản thử. Mỗi vòng chạy lại ca bị ảnh hưởng. Không tuyên bố đạt khi không có bằng chứng.

## Vòng 5 — Bàn giao

Tạo results.md bằng tiếng Việt gồm commit, hash artifact, cấu hình VM, Windows build, trạng thái Defender, checkpoint, bảng từng ca PASS/FAIL/BLOCKED/NOT RUN, bằng chứng, lỗi và bước tái hiện, số đo hiệu năng, giới hạn. Tạo startup.log có timestamp, thời gian khởi động, trạng thái guard/taskbar, lỗi DWM/Explorer liên quan và nguồn log. Nếu không có log nội bộ, ghi rõ log Windows và cách thu thập. Lưu ảnh đã loại dữ liệu riêng tư và lệnh chạy trong thư mục kết quả.

Sau kiểm thử, khôi phục checkpoint hoặc gỡ app trong guest, ghi trạng thái VM và hướng dẫn chạy lại. Không push hay phát hành công khai khi chưa được yêu cầu. Báo đường dẫn thực của results.md và startup.log. Nếu môi trường không cho phép tạo VM, báo blocker và giao script/checklist đã chuẩn bị, tuyệt đối không báo đã chạy VM.


## Bổ sung — Fork và tích hợp tiện ích vào Smooth Pro

Thực hiện sau khi xác minh RC3 và dựng VM ở các vòng trên. Người dùng muốn bộ tiện ích dùng cá nhân, giao diện Smooth Pro và tài nguyên thấp. Tự lấy nguồn có thể truy cập, viết lại phần phù hợp bằng Rust khi đo đạc cho thấy có lợi. Không thay ứng dụng bằng việc đóng gói nhiều bộ cài.

### Chuẩn bị nguồn

- EVKey https://github.com/lamquangminh/EVKey — kiểm tra cây mã và lịch sử. Có thể không có mã bộ máy gõ tương ứng binary phát hành. Nếu thiếu, thiết kế bộ gõ tiếng Việt độc lập, thử Telex/VNI bằng bộ test chuẩn và xác minh khả năng tương tác. Không giả định có thể dịch binary sang Rust.
- PowerToys https://github.com/microsoft/PowerToys — lấy source, ghi SHA và danh mục tiện ích theo phiên bản. Đối chiếu từng module với tính năng Smooth hiện có.
- Microsoft PC Manager https://github.com/mspcmanager — đây là tổ chức. Khảo sát mspcm-docs và MSPCManagerHelper, xác định phần tài liệu và helper có thể dùng. Chưa xác minh có source ứng dụng Microsoft đầy đủ. Dùng tài liệu chức năng và API Windows có tài liệu để triển khai độc lập.
- ULT1MAT3 PC Manager https://github.com/ULT1MAT3-PC/PCManager-releases — repo phát hành mô tả source ứng dụng ở repo riêng. Dùng danh mục tính năng làm tham khảo; tìm source được chủ dự án cung cấp nếu có. Không coi release binary là source.
- Argus https://github.com/ray-lea/argus — ứng dụng quản lý tác vụ Windows bằng Rust và GPUI. Khảo sát thu thập tiến trình, CPU, RAM, GPU, đồ thị và UI. Ưu tiên tái sử dụng phần thu thập và mô hình dữ liệu phù hợp, giữ renderer Smooth.

Người dùng muốn dùng cá nhân và không yêu cầu báo cáo giấy phép riêng. Giữ thông tin tác giả và thông báo nguồn đi kèm mã được lấy, kiểm tra điều kiện sử dụng trước khi sao chép hoặc phân phối.

Nếu có GitHub CLI đã đăng nhập, tự tạo fork dưới tài khoản đã xác minh bằng gh repo fork cho từng repo cụ thể chưa có fork. Dùng gh repo list hoặc gh repo view kiểm tra fork tồn tại trước, không tạo trùng. Với mspcmanager chọn repo cụ thể phù hợp, không fork cả tổ chức. Không tải hay chạy bộ cài chưa kiểm tra. Nếu thiếu quyền gh, dùng bản sao đọc chỉ khi được phép và báo chưa tạo fork. Ghi URL fork, upstream, SHA và đường dẫn local. Fork không có nghĩa là đã tích hợp.

### Triển khai theo đợt

1. Windows/Rust và QA sửa startup, màn hình đen, Wi-Fi/Bluetooth và bố cục dock trước. Tái hiện trong VM, giữ guard và taskbar khôi phục. Chạy lại test RC3.
2. Localization khảo sát EVKey và bộ gõ hiện có. Bổ sung bộ gõ tích hợp khi có phương án khả thi. Kiểm thử Telex/VNI, Unicode, dấu, backspace, chọn chữ, clipboard, tiếng Anh, ứng dụng khác và xung đột UniKey/EVKey. Cho tắt hoàn toàn bộ gõ tích hợp. Không ghi nội dung gõ.
3. System tools triển khai các chức năng PC Manager có thể xác minh như kiểm tra dung lượng, dọn file tạm có xem trước và xác nhận, quản lý startup, mở công cụ Windows, chẩn đoán mạng và thông tin máy. Phân quyền theo nhu cầu, ghi rõ thao tác có thể hoàn tác. Tránh tự xóa dữ liệu hoặc thay dịch vụ hệ thống.
4. PowerToys lập ma trận đầy đủ theo SHA đã lấy. Xếp ưu tiên FancyZones, launcher, Color Picker, Text Extractor, PowerRename, File Locksmith, Awake, Keyboard Manager và các tiện ích còn lại. Với mỗi mục chọn tái sử dụng, viết lại, tích hợp qua giao diện chính thức hoặc chưa hỗ trợ, kèm lý do và test. Tiếp tục từng đợt đến hết danh mục khả thi.
5. Argus bổ sung trang tài nguyên và tiến trình khi người dùng mở. Lấy mẫu khi cần, dừng cập nhật lúc đóng. Dùng dữ liệu chung cho widget CPU/RAM/ổ đĩa và trang chi tiết. Tác vụ kết thúc tiến trình cần xác nhận và bảo vệ tiến trình quan trọng.
6. Performance đo RC3 và bản mới trên cùng VM và cùng cấu hình. Ghi CPU trung bình/đỉnh, private bytes, working set, GPU khi đo được, thời gian startup và số lần đánh thức lúc idle. Tách đo module tắt và bật. Dùng tải lười, bộ lấy mẫu chung, giảm tần suất khi ẩn. Đo trước và sau mỗi đợt, điều tra hồi quy.

### Nghiệm thu và tiếp tục

Chạy fmt, Clippy, test, build MSI và kiểm thử Windows 11 VM có snapshot theo các vòng trên. Kiểm thử riêng từng tiện ích, khởi động, gỡ cài, khôi phục taskbar và Defender đang bật. Review độc lập diff. Ghi PASS, FAIL, BLOCKED hoặc NOT RUN cùng bằng chứng. Với phần chưa có source hoặc API phù hợp, ghi nguyên nhân và tiếp tục phần độc lập. Không khẳng định tương đương toàn bộ EVKey, PC Manager, PowerToys hay Argus khi chưa có test.

Bàn giao nhánh và commit, ma trận tính năng, báo cáo hiệu năng, results.md, startup.log và hướng dẫn cài/khôi phục. Nếu chưa có VM hoặc checkout RC3, báo blocker thực tế. Không chạy thử lên host đang dùng. Không phát hành công khai tự động.
