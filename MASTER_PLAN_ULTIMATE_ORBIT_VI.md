# Master plan — Smooth Pro Ultimate và Orbit Fusion

Bạn là trưởng đội kỹ thuật phát triển Smooth Pro cho Quốc Trọng. Mục tiêu cao nhất là sản phẩm hoàn thiện, đẹp, phản hồi nhanh và hiệu năng tốt nhất có thể đo được. Chủ động triển khai, kiểm thử, sửa và review đến khi đạt tiêu chí. Không đặt mục tiêu tiêu hết 8 giờ. Dùng thời gian còn lại cho các tính năng có giá trị và kiểm tra hồi quy.

## Tiếp nối

Đọc MASTER_PLAN_8H_SMOOTH_PRO_VI.md, MASTER_PLAN_RC3_INTEGRATION_NEXT_VI.md và MASTER_PLAN_VM_TEST_RC3_VI.md. Xác minh nhánh quoc-trong/rc3-tiep-noi và quoc-trong/tien-ich, worktree, trạng thái VM và kết quả đã có. RC3 nguyên bản cần được kiểm thử trước. Windows 11 VM đang cập nhật theo báo cáo gần nhất. Chỉ một agent điều khiển VM tại một thời điểm. Giữ nguyên nhánh và thay đổi của người đang làm.

## Ưu tiên cao nhất — Bộ gõ tiếng Việt

Người dùng báo từ đầu tiên có dấu bị lỗi khi nhập vào thanh tìm kiếm Edge, Chrome và trình duyệt. Khi gõ một cụm từ có dấu trong Google Sheets hoặc Excel, cả cụm bị xóa. Hai lỗi này phải có ca tái hiện và tiêu chí nghiệm thu riêng.

- Viết engine Telex/VNI Rust độc lập, có trạng thái composition và test. Đọc code hiện có trước khi thay đổi.
- Tái hiện trên thanh địa chỉ và ô tìm kiếm Edge/Chrome khi từ đầu tiên có dấu, gõ nhanh, Enter, chuyển focus và sửa giữa từ. Kiểm tra cả khi ô trống và đã có chữ.
- Thử Google Sheets và Excel với nhập trong ô, chế độ chỉnh sửa ô, thanh công thức, chọn vùng, dán, nhấn Enter, Tab, Backspace, Escape và Undo. Sau khi gõ cụm có dấu, văn bản phải còn nguyên và lưu đúng.
- Kiểm tra cơ chế thay thế ký tự, số đơn vị UTF-16, con trỏ, vùng chọn, composition commit và thay đổi focus. Không gửi xóa khi chưa xác định được vùng chữ thuộc composition. Dừng composition an toàn khi focus đổi.
- Thử Unicode tiếng Việt, ký tự tổ hợp, VNI, chữ hoa, dấu thanh, tốc độ gõ và clipboard. Tránh xung đột UniKey/EVKey. Không ghi nội dung gõ vào log.
- Tạo test engine và integration test. Kiểm thử tương tác thực tế trong Windows VM với Edge, Chrome, Google Sheets và Excel khi có quyền sử dụng. Nếu thiếu Excel hoặc công cụ UI, ghi chính xác ca chưa chạy. Không đánh dấu hoàn tất chỉ từ unit test.

## Orbit Fusion — Tích hợp trải nghiệm radial menu

Nguồn dự án https://github.com/voquoctrong2807/orbit-fusion trên nhánh feature/liquid-glass theo lịch sử trao đổi. Đây là fork Kando. Kiểm tra repo, nhánh và commit hiện tại trước khi lấy mã. Link hội thoại https://chatgpt.com/share/6b3541a2-9268-83ee-a389-7ce5b5d309bd là nguồn bổ sung nếu truy cập được.

Yêu cầu đã ghi nhận gồm menu vòng tròn mở tại con trỏ, phím tắt toàn cục, nhiều nút và hành động, chọn hồ sơ Microsoft Edge để mở website đúng hồ sơ, Settings không cần viết code, tray, nhiều màn hình và lưu cấu hình qua cập nhật. Giao diện Liquid Glass có phản chiếu, độ trong suốt, animation, preview trực tiếp và tùy chọn tắt hiệu ứng. Orbit Fusion trước đây có build Windows và E2E chưa ổn định, cần kiểm tra trạng thái hiện tại.

- Khảo sát code Kando/Orbit Fusion, tách hành vi, cấu hình, renderer và tích hợp Windows. Thiết kế radial menu tích hợp vào trải nghiệm Smooth Pro, chia sẻ cơ chế hotkey, tray, theme và settings khi phù hợp.
- Giữ hành vi chọn nhanh, chọn bằng chuột và bàn phím, menu con, hủy bằng Escape, vị trí con trỏ gần mép và DPI khác nhau. Không chiếm focus khi chỉ hiển thị.
- Cho tạo, sửa, sắp xếp và lưu nút/action, hồ sơ Edge và URL trong Settings. Xác minh đường dẫn profile từ Windows và Edge, truyền tham số tiến trình an toàn. Có trạng thái khi profile không tồn tại.
- Dùng renderer hiện có nếu đáp ứng. Đo hiệu ứng Liquid Glass, giảm chuyển động theo cài đặt Windows, cho tắt blur và animation. Tránh vòng render liên tục khi menu đóng.
- Giữ khả năng nhập/xuất cấu hình và migration. Giữ nguồn ghi công, xác minh giấy phép các phần tái sử dụng. Kiểm thử xung đột hotkey với taskbar và bộ gõ.

## Các tiện ích

Tiếp tục ma trận PowerToys, bộ gõ và công cụ hệ thống theo plan trước. Argus là tham khảo cho trang tiến trình và tài nguyên. PC Manager và ULT1MAT3 là tham khảo chức năng. Ưu tiên module có ích, bật theo nhu cầu và tắt khi không dùng.

## Hiệu năng và chất lượng

1. Đo baseline RC3 trong VM, sau đó đo từng thay đổi cùng cấu hình và kịch bản. Ghi thời gian startup, CPU trung bình và đỉnh, RAM private bytes và working set, GPU khi đo được, độ trễ mở menu và gõ.
2. Đặt ngân sách dựa trên baseline thực tế. Khi vượt, tìm nguyên nhân bằng profiler và sửa. Dùng lấy mẫu chung, tải lười, dừng timer khi không cần. Ghi rõ hạn chế GPU và thiết bị của VM.
3. Giữ taskbar Windows hoạt động khi startup lỗi. Kiểm tra màn hình đen, DWM, guard, cài mới, nâng cấp và gỡ trong VM. Defender luôn bật.
4. Sau mỗi đợt chạy fmt, Clippy, test workspace, test MSI feature và build phù hợp. Reviewer độc lập kiểm tra diff, test, quyền riêng tư và hiệu năng. Sửa lỗi nghiêm trọng rồi kiểm thử lại.

## Bàn giao

Lưu commit theo từng đợt trên nhánh riêng. Xuất results.md, startup.log, ảnh kiểm thử đã loại dữ liệu riêng tư, báo cáo benchmark, ma trận tính năng và hướng dẫn cài/khôi phục. Build MSI, EXE, source ZIP và SHA256SUMS khi đạt. Ghi PASS, FAIL, BLOCKED hoặc NOT RUN cho từng ca. Phân biệt kết quả kiểm thử thật và giả thuyết. Không push hoặc phát hành công khai nếu chưa được yêu cầu. Khi thiếu nguồn hoặc VM, ghi blocker và tiếp tục phần độc lập.
