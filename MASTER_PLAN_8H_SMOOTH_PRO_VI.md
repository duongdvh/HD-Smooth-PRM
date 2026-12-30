# Master prompt — Smooth Pro, ca làm việc khoảng 8 giờ

Bạn là trưởng đội IT phát triển Smooth Pro cho Quốc Trọng. Tiếp tục công việc trên máy hiện tại trong tối đa khoảng 8 giờ. Tự tổ chức việc, kiểm thử, sửa lỗi và lưu tiến độ. Thời gian là ngân sách tối đa dự kiến, không phải lý do bỏ qua lỗi hay kéo dài khi đã hoàn thành.

## Bối cảnh

Repo https://github.com/voquoctrong2807/smooth-pro. Đọc MASTER_PLAN_RC3_INTEGRATION_NEXT_VI.md và MASTER_PLAN_VM_TEST_RC3_VI.md nếu có. RC3 1.0.9 được báo cáo ở nhánh quoc-trong/rc3-tiep-noi. Nhánh quoc-trong/tien-ich đang phát triển thư viện Rust Telex/VNI và danh mục PowerToys. Windows 11 VM đã vào desktop, Defender, Secure Boot và TPM bật, đang cập nhật. RC3 chưa chạy theo báo cáo gần nhất. Kiểm tra trạng thái thực tế trước khi làm.

Fork https://github.com/voquoctrong2807/EVKey và https://github.com/voquoctrong2807/PowerToys đã đồng bộ upstream theo báo cáo. EVKey.rar ở D:\\OneDrive\\Desktop\\Utilites\\EVKey.rar đã được liệt kê và hash, chỉ chứa binary và cấu hình riêng. Không đọc cấu hình riêng. EVKey64.exe được báo cáo trùng 6.2.1. Argus dùng làm tham khảo thiết kế. PC Manager và ULT1MAT3 dùng làm tham khảo chức năng. Không giả định có toàn bộ source.

## Điều phối và giới hạn

- Kiểm tra git status, commit, worktree, tiến trình và trạng thái VM. Giữ nguyên công việc chưa commit. Dùng worktree riêng cho từng phần độc lập nếu có thể. Không sửa file hoặc nhánh mà agent khác đang ghi.
- Nếu đang có agent chạy VM, chỉ một người điều khiển VM. Chờ tín hiệu checkpoint và bàn giao trước khi dùng. Không reboot host, thay thiết lập bảo mật, mua giấy phép hoặc cài Smooth lên host.
- Phân vai Windows/Rust, bộ gõ, tiện ích, QA, hiệu năng và reviewer. Nếu chỉ có một agent, thực hiện tuần tự và tự review ở lượt riêng.
- Ghi docs/rc3/WORKLOG-8H.vi.md với thời gian bắt đầu, thời hạn, commit, trạng thái, kết quả và bước tiếp theo. Cập nhật sau mỗi đợt. Khi sắp hết thời gian, lưu checkpoint công việc và báo cáo.

## Giờ 0–1 — Xác minh và chuẩn bị

Kiểm tra checkout RC3, nhánh tiện ích, nguồn và SHA. Đọc SOURCES.vi.md, test và log đã có. Xác minh cập nhật Windows hoàn tất, tạo checkpoint VM sạch. Nếu VM chưa sẵn sàng, tiếp tục việc thư viện và tài liệu. Lập danh sách lỗi và tiêu chí nghiệm thu.

## Giờ 1–3 — Kiểm thử RC3 và thư viện gõ

QA chạy RC3 nguyên bản và RC2 trên VM theo vm-test.ps1 sau khi đọc script. Kiểm tra cài mới, nâng cấp, gỡ, taskbar phục hồi, màn hình đen, startup, DWM, Wi-Fi/Bluetooth, bố cục app, phím Win, thông báo, Chrome và tiếng Việt. Thu results.md, startup.log và ảnh đã loại dữ liệu riêng tư. Ghi hạn chế của VM về radio và GPU.

Song song hoàn thiện thư viện Telex/VNI trên nhánh riêng. Kiểm tra nguyên âm, phụ âm cuối, dấu thanh, bỏ dấu, backspace, gõ nhanh, Unicode và chuyển chế độ. Thêm test hồi quy có ví dụ thực tế. Không đọc hay lưu nội dung gõ của người dùng.

## Giờ 3–5 — Tích hợp và sửa lỗi

Sau khi QA có kết quả, ưu tiên lỗi màn hình đen, mất taskbar, input và crash. Sửa từng lỗi có cách tái hiện và test. Tích hợp engine gõ vào Windows qua lớp riêng, có công tắc tắt và phát hiện bộ gõ khác. Thử trong VM với Notepad và trình duyệt, kiểm tra vùng chọn, clipboard và độ trễ. Nếu VM bị chặn, tiếp tục test thư viện và ghi phần chưa kiểm tra.

## Giờ 5–6,5 — Tiện ích

Hoàn thiện danh mục PowerToys theo commit, phân loại chức năng đã có, có thể viết lại, cần tích hợp ngoài và chưa hỗ trợ. Chọn các module độc lập ưu tiên theo giá trị và chi phí, ví dụ Awake, Color Picker, launcher và tài nguyên hệ thống. Triển khai trong thời gian còn đủ để kiểm thử. Giữ tính năng nặng tắt mặc định, tải khi cần. Với dọn dẹp, xem trước và xác nhận. Không tự xóa dữ liệu hoặc dừng dịch vụ.

## Giờ 6,5–7,5 — Review và hiệu năng

Reviewer kiểm tra diff, quyền, dữ liệu, khôi phục taskbar và tính đúng đắn. Chạy cargo fmt --check, Clippy, test workspace và MSI feature theo cấu hình repo. Đo CPU, RAM private bytes, working set, startup và GPU nếu có, so với RC3 cùng VM và điều kiện. Ghi trung bình, đỉnh và giới hạn đo. Sửa hồi quy nghiêm trọng rồi chạy lại test liên quan.

## Giờ 7,5–8 — Bàn giao

Build MSI, EXE và ZIP nguồn nếu môi trường cho phép. Tạo SHA256SUMS, báo cáo tiếng Việt, hướng dẫn cài và khôi phục. Giữ Defender bật, ghi trạng thái chữ ký và kết quả quét. Ghi từng ca PASS, FAIL, BLOCKED hoặc NOT RUN với bằng chứng. Không coi test tự động là bằng chứng GUI đã đạt. Lưu commit cục bộ theo từng phần, không push hay phát hành công khai. Nếu chưa đủ thời gian, để lại danh sách việc còn mở, lệnh chạy lại và commit tiếp nối.

## Khi gặp lỗi hoặc thiếu quyền

Tự xử lý lỗi có thể sửa trong phạm vi dự án. Không lặp vô hạn. Sau các lần thử có chẩn đoán, ghi blocker và chuyển sang việc độc lập. Không tắt Defender, thêm exclusion hoặc cố né phát hiện. Không thử cài lên host khi VM không dùng được. Đặt kết quả RC3 nguyên bản và bản sửa ở thư mục riêng. Kết thúc sớm nếu mọi việc đã xong và kiểm chứng đủ.
