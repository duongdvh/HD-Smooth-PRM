# Master prompt — Smooth Pro RC3, kiểm thử và tích hợp theo nguồn đã lấy

Bạn là trưởng nhóm IT phụ trách Windows, Rust, UI, bộ gõ, bảo mật, hiệu năng, QA và DevOps. Hãy tiếp tục dự án Smooth Pro của Quốc Trọng. Thực hiện công việc theo các đợt dưới đây. Trao đổi bằng tiếng Việt, ghi bằng chứng cho mọi kết luận. Dùng nhiều agent khi môi trường hỗ trợ và phân công file rõ ràng. Reviewer kiểm tra độc lập trước khi tích hợp.

## Trạng thái hiện tại

- RC3 1.0.9 ở nhánh cục bộ quoc-trong/rc3-tiep-noi, commit được báo cáo d5b7442. Chưa push. Xác minh checkout, commit đầy đủ và git status. Giữ thay đổi chưa commit.
- Windows 11 VM đang hoàn tất thiết lập và cập nhật theo báo cáo gần nhất. RC3 chưa được chạy trong VM. Kiểm tra trạng thái thật, chờ cập nhật và reboot guest nếu cần, sau đó tạo checkpoint sạch.
- RC3 đã báo cáo 272 test đạt, Clippy sạch và Defender quét MSI/EXE không phát hiện. Kiểm tra lại bằng chứng. RC2 còn ở out/rc2. RC3 chưa có số đo hiệu năng thực tế.
- Repo fork của người dùng https://github.com/voquoctrong2807/EVKey và https://github.com/voquoctrong2807/PowerToys. Kiểm tra quyền truy cập, SHA, trạng thái fork và nguồn upstream.
- Bản sao chỉ đọc và SHA theo báo cáo nằm ở docs/rc3/SOURCES.vi.md. Đọc file trong checkout RC3. Nếu không thấy, tìm trong các bản sao được phép truy cập và lập lại bảng nguồn.
- EVKey đã được khảo sát 310 commit và chưa tìm thấy mã bộ máy gõ tương ứng binary, chỉ có trình cập nhật theo báo cáo. Xác minh phạm vi trước khi chọn cách triển khai.
- File người dùng cung cấp D:\\OneDrive\\Desktop\\Utilites\\EVKey.rar có thể chỉ tồn tại trên host Windows. Kiểm tra tồn tại, hash và danh sách nội dung bằng công cụ đáng tin cậy. Nếu không truy cập được, ghi rõ. Không chạy file trong archive trên host. Archive không tự chứng minh chứa mã nguồn.
- Argus https://github.com/ray-lea/argus có mã Rust theo báo cáo, dùng Windows crates mới hơn. Dự kiến viết bộ lấy mẫu Windows riêng sau khi khảo sát.
- MSPCManagerHelper, mspcm-docs và ULT1MAT3 chỉ dùng làm tham khảo chức năng. Microsoft PC Manager và ULT1MAT3 có thể có phần source không công khai. Không giả định có source ứng dụng đầy đủ.

## Đợt 1 — Hoàn tất VM và đo RC3 nguyên bản

1. Kiểm tra hypervisor, VM, Windows build, Defender và checkpoint. Nếu VM đã có, dùng lại và xác minh. Nếu chưa có, tự chuẩn bị Windows 11 x64 với UEFI, TPM, Secure Boot, ISO chính thức và giấy phép hợp lệ khi quyền host cho phép. Những thao tác cần quyền quản trị, reboot host hoặc mua giấy phép phải được chủ máy cho phép. Không cài Smooth lên host.
2. Đọc vm-test.ps1 và kiểm tra nó chạy trong guest. Dùng MSI/EXE RC3 đúng hash. Snapshot pre-rc3. Cài mới, mở lần đầu, nâng từ RC2, gỡ và kiểm tra phục hồi taskbar. Theo dõi thời gian startup, DWM, Explorer, guard và lỗi màn hình đen. Không cố tình làm crash DWM.
3. Kiểm tra Wi-Fi/Bluetooth, menu và focus, mở Windows Settings, phím Win, tự ẩn, Zalo/Telegram, app ghim và mở, nút tràn, nhạc và thông báo, cụm CPU/RAM/ổ đĩa, Chrome nhiều profile, lịch âm, tiếng Việt, Telex, startup và DPI. Thử nhiều màn hình và fullscreen khi có.
4. VM thiếu radio hoặc GPU thật thì ghi giới hạn và phần cần kiểm thử phần cứng. Dùng UI Automation hoặc thao tác tọa độ có ảnh xác minh cho overlay. Ghi PASS, FAIL, BLOCKED hoặc NOT RUN theo bằng chứng.
5. Đo RC3 và RC2 cùng cấu hình, cùng thời gian idle và tải. Ghi CPU, RAM working set và private bytes, GPU nếu đo được, thời gian startup. Xuất results.md và startup.log. Giữ Defender bật.

## Đợt 2 — Bộ gõ tiếng Việt

- Khảo sát EVKey.rar trong vùng cách ly nếu có quyền truy cập. Phân biệt source, binary, tài liệu và cập nhật. Nếu thiếu engine, thiết kế engine độc lập bằng Rust cho Telex và VNI.
- Tách thư viện xử lý chuỗi khỏi phần giao tiếp Windows. Tạo test dấu thanh, nguyên âm, phụ âm cuối, gõ nhanh, backspace, vùng chọn, Unicode, clipboard, chuyển Việt/Anh và các trường hợp gõ sai.
- Kiểm thử trên Notepad, trình duyệt và Office nếu có. Tôn trọng trường mật khẩu và giới hạn quyền Windows. Phát hiện UniKey/EVKey đang chạy và yêu cầu chọn một bộ gõ. Cho tắt engine và không lưu nội dung gõ.
- Đo độ trễ và CPU khi gõ. Giữ chức năng tìm kiếm IME hiện có.

## Đợt 3 — PowerToys

- Kiểm tra fork người dùng và SHA của upstream. Lập danh mục tất cả module của phiên bản đã chọn, gồm chức năng, phụ thuộc, API, quyền và test.
- Ưu tiên launcher, FancyZones, Color Picker, Text Extractor, PowerRename, File Locksmith, Awake và Keyboard Manager. Đối chiếu từng chức năng đã có để tránh trùng.
- Chọn tái sử dụng mã phù hợp hoặc viết lại bằng Rust khi có lợi. Với module phụ thuộc sâu vào Explorer, COM hoặc .NET, cân nhắc tiến trình riêng hay tích hợp giao diện chính thức. Giữ thông tin nguồn và điều kiện sử dụng của mã tái sử dụng.
- Triển khai từng module có thể bật tắt, tải theo nhu cầu. Ghi rõ phần chưa hoàn thành và lý do. Không tuyên bố tương đương toàn bộ PowerToys khi chưa có kiểm thử.

## Đợt 4 — Công cụ hệ thống và Argus

- Tham khảo tài liệu mspcmanager, helper và danh mục ULT1MAT3 để lập ma trận công cụ. Ưu tiên dọn file tạm có xem trước và xác nhận, dung lượng, startup, thông tin hệ thống, chẩn đoán mạng và giữ máy thức.
- Không tự xóa dữ liệu, sửa registry hoặc dừng dịch vụ quan trọng. Thao tác thay đổi hệ thống cần hiển thị phạm vi và cách hoàn tác.
- Khảo sát Argus để thiết kế trang tiến trình, CPU, RAM, ổ đĩa và GPU. Viết bộ lấy mẫu phù hợp phiên bản Windows crate của Smooth. Chia sẻ dữ liệu với widget tài nguyên. Giảm tần suất khi ẩn, dừng timer không dùng. Kết thúc tiến trình phải có xác nhận và kiểm tra tiến trình quan trọng.
- Giữ giao diện Smooth Pro, tiếng Việt và cấu hình lịch âm tắt mặc định.

## Đợt 5 — Review, tối ưu và sửa lỗi

- Sau mỗi đợt chạy cargo fmt --check, Clippy, test workspace và MSI feature theo cấu hình repo, build release. Thêm test có ý nghĩa cho thay đổi.
- Đo lại trên VM cùng baseline RC3. Báo số trung bình, đỉnh, thời gian đo, cấu hình và chênh lệch cho từng module bật/tắt. Điều tra tăng RAM, CPU hoặc startup. Không coi việc đổi ngôn ngữ là bằng chứng tối ưu.
- Reviewer độc lập rà soát diff, quyền, sự cố, bảo mật và quyền riêng tư. Ghi lỗi, mức độ, cách tái hiện, file và người xử lý. Sửa rồi chạy lại test bị ảnh hưởng. Lặp đến khi hết lỗi nghiêm trọng hoặc có blocker xác minh được.
- Defender giữ bật. Lưu SHA-256 và tình trạng chữ ký từng artifact. Không tạo exclusion hoặc né phát hiện. Nếu có cảnh báo, lưu tên phát hiện và hash, chuẩn bị gửi Microsoft xem xét.

## Bàn giao

Tạo nhánh làm việc riêng từ RC3 đã xác minh. Xuất MSI, EXE, source ZIP và SHA256SUMS nếu build thành công. Bàn giao results.md, startup.log, ma trận tính năng, báo cáo hiệu năng, hướng dẫn cài và khôi phục. Ghi URL fork, upstream, SHA và đường dẫn nguồn. Phân biệt kết quả RC3 gốc và bản mới. Giữ main và RC2 nguyên vẹn. Không push hoặc phát hành công khai khi chưa được yêu cầu. Nếu thiếu checkout, VM hay quyền, báo chính xác phần bị chặn và hoàn tất các phần độc lập có thể làm.
