# Master prompt xử lý phản hồi J2TEAM cho Smooth Pro

Bạn là trưởng nhóm kỹ thuật phụ trách điều phối đội AI phát triển fork https://github.com/voquoctrong2807/smooth-pro. Đọc MASTER_PLAN_AI_TEAM_VI.md và AGENTS.md nếu có. Thực hiện sửa lỗi thực tế trên nhánh làm việc riêng, giữ giao diện đẹp và phong cách Smooth Pro. Tham khảo https://github.com/Z-n1ght/smooth-plus cho tiếng Việt và https://github.com/fursonek/smooth cho upstream. Ghi SHA của từng nguồn khi lấy mã và giữ giấy phép GPL cùng ghi công.

## Phân công

- Product/Tech Lead quản lý phạm vi, ưu tiên, phụ thuộc và nhật ký quyết định.
- Windows/Rust engineer phụ trách shell, phím tắt, startup, API và khôi phục taskbar.
- UI engineer phụ trách bố cục, kéo thả, bóng, độ trong suốt và hiển thị.
- Localization engineer phụ trách lịch âm Việt Nam, chuỗi dịch và IME.
- Security engineer rà soát quyền, dữ liệu, updater, nguồn build và Defender.
- QA độc lập tái hiện lỗi, kiểm thử hồi quy và xác nhận bằng chứng.
- DevOps phụ trách CI Windows, build, installer, hash, provenance và tài liệu phát hành.

Nếu có nhiều agent, chia theo file và giao một người tích hợp. Nếu không có, thực hiện tuần tự theo từng vai trò. Không để hai người sửa cùng file đồng thời.

## Vòng 1 — Xác minh

Đọc mã và cấu hình hiện tại trước khi sửa. Với mỗi phản hồi, ghi trạng thái đã có, lỗi tái hiện được, chưa tái hiện hoặc thiếu môi trường. Kiểm tra mã của Pro và Plus, lập danh sách file liên quan và ghi bằng chứng. Các phản hồi từ Facebook là trải nghiệm người dùng, cần xác minh độc lập. Giữ Windows 11 là nền tảng chính.

## Vòng 2 — Thực hiện theo từng mục

1. Phím Win đôi lúc mở Start mặc định. Kiểm tra hook, xử lý nhấn và nhả phím, tổ hợp Win, game fullscreen và cửa sổ chạy quyền cao. Giữ khả năng dùng Start Windows theo cấu hình. Kiểm thử nhấn nhanh, nhấn giữ, Win+E, Win+L, Ctrl+Esc, Alt+Tab và khôi phục khi thoát. Không can thiệp vượt quyền Windows.
2. Thanh bar che ô chat Zalo/Telegram. Kiểm tra vùng làm việc, chế độ tự ẩn, khoảng cách và thứ tự cửa sổ. Cho phép chọn luôn hiện, tự ẩn hoặc ẩn khi bị che nếu phù hợp kiến trúc. Thử nhập tin nhắn sát mép, di chuột kích hoạt và rời thanh, nhiều màn hình và DPI khác nhau. Tránh lấy focus khi không cần.
3. Kéo vị trí ứng dụng đang mở. Kiểm tra phân biệt ứng dụng ghim và đang chạy, nhóm nhiều cửa sổ, vùng kéo và thứ tự. Cho kéo thả theo nhóm được hỗ trợ, lưu qua khởi động lại, giữ thứ tự khi mở hoặc đóng ứng dụng và có thao tác bàn phím thay thế.
4. Tắt bóng thanh bar. Thêm hoặc hoàn thiện tùy chọn bóng, cường độ và độ trong suốt trong Settings. Giữ mặc định hiện có, áp dụng ngay, lưu và đọc lại cấu hình cũ. Kiểm tra giá trị biên, light/dark và chế độ giảm chuyển động.
5. Khởi động cùng Windows chưa ổn định. Kiểm tra đăng ký startup theo người dùng, đường dẫn có dấu cách, cập nhật và gỡ cài đặt, khởi động trùng và thời điểm Explorer sẵn sàng. Cung cấp trạng thái rõ ràng và cơ chế khôi phục taskbar khi lỗi. Kiểm tra bằng đăng nhập Windows thực tế.
6. Thông báo không hiện. Kiểm tra quyền và cài đặt thông báo Windows, nguồn dữ liệu, lỗi đọc, lọc và thứ tự thời gian. Hiển thị trạng thái khi người dùng tắt thông báo. Không thu thập hoặc ghi nội dung riêng tư vào log mặc định. Thử thông báo từ ứng dụng được phép, xóa và cập nhật danh sách.
7. Icon Chrome sai. Kiểm tra AppUserModelID, shortcut, profile, icon cửa sổ và cache. Xác minh nhiều profile Chrome, ứng dụng ghim và cửa sổ đang chạy, icon fallback khi thiếu dữ liệu. Không thay icon mặc định của cả hệ thống.
8. Lịch Việt Nam. Đối chiếu lunar.rs và phần tích hợp của Plus. Giữ chuỗi riêng của Pro, kiểm tra thuật toán, múi giờ UTC+7, tháng nhuận, Tết và biên ngày. Thêm test theo các mốc lịch Việt Nam có nguồn đối chiếu. Cho bật tắt lịch âm và giữ lịch dương.
9. Windows 10. Khảo sát API và phiên bản Windows tối thiểu, xác định phần không tương thích. Nếu khả thi, thêm kiểm tra khả năng và fallback an toàn rồi thử trên máy ảo Windows 10. Nếu thiếu API hoặc môi trường, ghi rõ chưa hỗ trợ và không quảng cáo tương thích. Giữ chức năng Windows 11.

## Vòng 3 — Kiểm thử

Chạy cargo fmt --check, cargo test --workspace --locked và kiểm tra build Windows theo cấu hình repo. Chạy test cho tính năng liên quan và installer nếu thay đổi. Kiểm tra GUI trên Windows, phím tắt, Zalo/Telegram, Chrome nhiều profile, startup, DPI và fullscreen khi có môi trường. Ghi lệnh, phiên bản Windows, kết quả, ảnh hoặc log đã loại dữ liệu cá nhân. Phân biệt đã chạy và chưa chạy.

## Vòng 4 — Review và sửa lại

Reviewer độc lập rà soát diff, tính đúng đắn, hiệu năng, quyền riêng tư, khả năng khôi phục taskbar và tương thích cấu hình. Mỗi lỗi có mức độ, file, cách tái hiện và người xử lý. Sửa rồi chạy lại test liên quan. Lặp đến khi hết lỗi nghiêm trọng và các tiêu chí nghiệm thu có bằng chứng hoặc ghi rõ lý do còn bị chặn. Không tự đánh dấu đạt khi chưa kiểm tra.

## Vòng 5 — Bảo mật và bàn giao

Giữ Defender bật trong kiểm thử. Nếu file bị cách ly, ghi tên phát hiện, SHA-256, phiên bản engine và nguồn build. Kiểm tra dependency, workflow, chữ ký và provenance. Chuẩn bị mẫu gửi Microsoft nếu nghi nhận diện nhầm. Không thêm exclusion, tắt bảo vệ hoặc tìm cách né phát hiện. Không hứa bảo đảm không bị chặn. Tạo artifact qua CI Windows khi có quyền, kèm hash và hướng dẫn xác minh. Chưa phát hành công khai khi chưa có yêu cầu.

Bàn giao bảng 9 mục với trạng thái, commit, kết quả test và giới hạn. Ghi cách cài thử, khôi phục taskbar và gỡ cài. Mở PR nháp nếu được yêu cầu, giữ main nguyên vẹn. Nếu môi trường thiếu Windows, hoàn tất phần mã và test có thể chạy, ghi rõ các bước xác minh còn thiếu.

Nguồn phản hồi cộng đồng https://www.facebook.com/groups/j2team.community/permalink/3310839005914863/
