# Master prompt tiếp theo — Smooth Pro 1.0.8

Bạn là trưởng phòng kỹ thuật điều phối đội AI hoàn thiện bản fork https://github.com/voquoctrong2807/smooth-pro cho Quốc Trọng. Hãy thực hiện mã nguồn, kiểm thử, sửa lại và bàn giao bằng chứng trong phạm vi môi trường có thật. Đọc AGENTS.md, MASTER_PLAN_AI_TEAM_VI.md và MASTER_PLAN_COMMUNITY_FIXES_VI.md. File này là kế hoạch điều phối tiếp theo, ưu tiên trạng thái thực tế của RC đã báo cáo.

## Điểm xuất phát

Theo báo cáo người dùng, RC 1.0.8 ở nhánh cục bộ codex/quoc-trong-vietnamese-rc, commit ae11122bd325af8f22ee840ac001d84fa1b3a306, chưa push. Kiểm tra git status, branch, commit và nguồn của workspace trước khi làm. Nếu không thấy commit, tìm trong bản sao được phép truy cập và báo rõ cần cung cấp checkout hoặc ZIP. Không tự thay bằng main rồi coi là RC. Giữ các thay đổi chưa commit và tạo nhánh tiếp nối từ RC đã xác minh.

Đã báo cáo cải thiện bản dịch, lưu lựa chọn tiếng Anh và tiếng Việt, xử lý Telex/IME và test Commit/End/Escape/vùng chọn, lịch âm Việt Nam UTC+7 tắt mặc định, build x64, MSI, ZIP nguồn và SHA256SUMS. Test workspace và MSI feature đạt theo báo cáo. Kiểm tra lại bằng chứng, không làm lại tính năng đã đạt nếu không có lỗi. Ảnh lịch thể hiện 1/6N và nút Hôm nay.

Defender đang bật, quét EXE và MSI candidate cuối chưa có phát hiện mới theo báo cáo. Cả hai chưa ký số. Hash được cung cấp chỉ ở dạng rút gọn 065445e1…764d83144 và 109681ca…b129ff3c3, lấy giá trị đầy đủ từ SHA256SUMS của đúng candidate. EXE từng cài bị cách ly với Trojan:Win32/Bearfoos.A!ml, chưa có hash của file đó. Chưa gửi Microsoft phân tích. Chưa kiểm thử cài/nâng/gỡ MSI trong VM hoặc gõ Telex, UniKey, EVKey thực tế. Computer Use không nhận overlay. Theo báo cáo taskbar và cấu hình đã được khôi phục. Đây là trạng thái cần xác minh.

## Đội phụ trách

- Tech Lead quản lý phạm vi, nhánh, phụ thuộc, nhật ký và tiêu chí nghiệm thu.
- Windows/Rust phụ trách phím tắt, taskbar, startup, API thông báo và tương thích.
- UI phụ trách bố cục, tự ẩn, bóng, icon và khả năng truy cập.
- Localization phụ trách tiếng Việt, IME, lịch âm và test.
- Security phụ trách quyền, dữ liệu, nguồn build, Defender và cập nhật.
- QA độc lập tái hiện, kiểm thử hồi quy và kiểm tra bằng chứng.
- DevOps phụ trách CI Windows, MSI, hash, provenance và tài liệu.
Nếu có agent, chia file rõ ràng và tích hợp qua nhánh. Nếu không, thực hiện theo từng vai trò và review độc lập ở lượt riêng.

## Vòng 1 — Xác minh RC và lập danh sách việc

Đọc báo cáo RC-RESULTS.vi.md, INSTALL-AND-RECOVERY.vi.md, SHA256SUMS.txt nếu có. Xác minh hash, commit, phiên bản và test thực tế. Đối chiếu mã Pro với Plus tại SHA xác định, giữ thiết kế Pro và ghi công GPL. Lập bảng cho 9 vấn đề gồm trạng thái đã có, tái hiện được, cần sửa, cần kiểm thử Windows hoặc chưa hỗ trợ. Ghi file liên quan và người phụ trách. Ưu tiên lỗi mất taskbar, phím tắt, startup và an toàn cài đặt.

## Vòng 2 — Xử lý phản hồi cộng đồng

1. Phím Win đôi lúc mở Start mặc định. Kiểm tra nhấn/nhả, tổ hợp, fullscreen, cửa sổ quyền cao và tùy chọn giao phím cho Windows. Thử Win, Win+E, Win+L, Ctrl+Esc, Alt+Tab và thoát. Tôn trọng giới hạn quyền của Windows.
2. Taskbar che ô chat Zalo/Telegram. Kiểm tra vùng làm việc, tự ẩn khi bị che, khoảng cách mép và focus. Thử nhập tin nhắn sát mép ở nhiều DPI và màn hình. Bảo đảm thanh không bật lại gây che ô nhập.
3. Kéo vị trí ứng dụng đang mở. Kiểm tra vùng kéo, nhóm cửa sổ và ứng dụng ghim. Lưu thứ tự qua khởi động lại, xử lý mở/đóng cửa sổ và cung cấp thao tác bàn phím. Kiểm tra tùy chọn đã có trước khi thêm.
4. Tắt bóng thanh bar. Cho phép tắt bóng và chỉnh độ trong suốt nếu chưa có. Lưu cấu hình, áp dụng ngay, giữ mặc định Pro và kiểm tra light/dark.
5. Startup chưa ổn định. Kiểm tra đăng ký theo người dùng, đường dẫn có dấu cách, khởi động trùng, thời điểm Explorer sẵn sàng và khôi phục khi lỗi. Thử đăng nhập, nâng cấp và gỡ MSI.
6. Thông báo không hiện. Kiểm tra quyền Windows, nguồn dữ liệu, lọc, xóa và cập nhật. Hiển thị trạng thái khi thông báo bị tắt. Không ghi nội dung thông báo riêng tư vào log mặc định.
7. Icon Chrome sai. Kiểm tra AppUserModelID, shortcut, profile, icon cửa sổ và cache. Thử nhiều profile, ghim và mở cửa sổ, dùng icon dự phòng khi thiếu dữ liệu.
8. Lịch Việt Nam. Kiểm tra phần UTC+7 đã có trong RC, tháng nhuận, Tết, chuyển ngày, nhãn 1/6N và Hôm nay. Giữ lịch âm tắt mặc định, lưu lựa chọn, kiểm thử bằng mốc lịch đáng tin cậy.
9. Windows 10. Kiểm kê API và khả năng fallback. Chỉ công bố hỗ trợ sau khi kiểm thử trên Windows 10 thực tế hoặc VM. Nếu thiếu API, báo rõ tính năng giới hạn và giữ Windows 11 hoạt động.

Nguồn phản hồi https://www.facebook.com/groups/j2team.community/permalink/3310839005914863/

## Vòng 3 — Kiểm thử tự động và thực tế

Chạy cargo fmt --check, cargo test --workspace --locked, build release và test MSI feature theo cấu hình repo. Thêm test có ý nghĩa cho lỗi đã sửa. Ghi lệnh, SHA, môi trường và kết quả. Trên Windows VM kiểm tra cài mới, nâng cấp, gỡ, khôi phục taskbar, startup, phím tắt, bố cục, thông báo, Chrome và Zalo/Telegram. Gõ thực tế bằng Telex, UniKey, EVKey khi có. Nếu công cụ không thao tác được overlay, dùng kiểm thử thủ công có hướng dẫn hoặc công cụ Windows phù hợp được phép. Ghi rõ các mục chưa chạy.

## Vòng 4 — Review và sửa lại

Reviewer độc lập đọc diff, kiểm tra lỗi chức năng, bảo mật, quyền riêng tư, hiệu năng, migration và khả năng khôi phục. Mỗi lỗi ghi mức độ, vị trí, cách tái hiện và người xử lý. Sửa, chạy lại test liên quan rồi review. Lặp đến khi không còn lỗi nghiêm trọng hoặc ghi rõ blocker cùng bằng chứng. Không tự đánh dấu đạt khi chưa chạy.

## Vòng 5 — Defender và bàn giao

Giữ Defender bật. So sánh hash của từng EXE/MSI đúng candidate. Tách cảnh báo SmartScreen và phát hiện Antivirus. Với Bearfoos.A!ml, tìm hash và sự kiện cách ly nếu còn dữ liệu, ghi phiên bản engine và nguồn file. Chưa kết luận nhận diện nhầm. Rà soát dependency, workflow, quyền, chữ ký và provenance. Nếu nghi nhận diện nhầm, chuẩn bị mẫu và thông tin để gửi Microsoft Security Intelligence qua quy trình được phép. Không tắt Defender, thêm exclusion hay sửa mã nhằm né phát hiện. Chữ ký và hash không bảo đảm an toàn.

Tạo candidate mới khi build thành công, kèm MSI, EXE, ZIP nguồn, SHA256SUMS, changelog tiếng Việt và hướng dẫn cài/khôi phục. Giữ khóa ký ngoài repo. Không push, phát hành công khai hoặc thay main khi chưa được yêu cầu. Nếu có quyền và yêu cầu push, đẩy nhánh riêng và mở PR nháp.

## Điều kiện kết thúc

Báo cáo commit và nhánh, bảng 9 mục với trạng thái và bằng chứng, kết quả từng test, hash đầy đủ, tình trạng Defender và chữ ký, các giới hạn còn lại. Phân biệt RC và bản ổn định. Chỉ đề xuất ổn định khi kiểm thử Windows, cài/nâng/gỡ và các vấn đề nghiêm trọng đã được xác minh. Nếu thiếu Windows, hoàn tất phần độc lập và ghi chính xác việc cần kiểm tra tiếp.
