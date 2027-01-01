<div align="right">
  <a href="README.md"><img src="https://img.shields.io/badge/Tiếng_Việt-red" alt="Tiếng Việt"></a>
  <a href="README.en.md"><img src="https://img.shields.io/badge/English-blue" alt="English"></a>
</div>

# Smooth PRM

Giao diện desktop tùy chỉnh cho Windows 11 và Windows 10 (thử nghiệm).


## Demo

<p align="center"><img src="docs/images/banner.webp" width="880" alt="Smooth PRM"></p>

Hình trình diễn có sẵn, xem thêm [ảnh giao diện tối](docs/images/dark.jpg).

[Mở demo / xem bản phát hành](https://github.com/duongdvh/HD-Smooth-PRM/releases)

## Mục lục

- [Giới thiệu](#giới-thiệu)
- [Tính năng chính](#tính-năng-chính)
- [Công nghệ sử dụng](#công-nghệ-sử-dụng)
- [Yêu cầu hệ thống và cài đặt](#yêu-cầu-hệ-thống-và-cài-đặt)
- [Cách dùng](#cách-dùng)
- [Cấu hình và biến môi trường](#cấu-hình-và-biến-môi-trường)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Kiểm thử](#kiểm-thử)
- [Lộ trình](#lộ-trình)
- [Đóng góp](#đóng-góp)
- [Câu hỏi thường gặp](#câu-hỏi-thường-gặp)
- [Giấy phép và liên hệ](#giấy-phép-và-liên-hệ)

## Giới thiệu

Dự án cộng đồng dựa trên [Smooth](https://github.com/fursonek/smooth) của fursonek và [Smooth Pro](https://github.com/100dayvibecoding/smooth-pro), do @duongdvh phát triển tiếp; thay thế Taskbar, Start, Alt+Tab và cài đặt nhanh.

## Tính năng chính

- Taskbar tùy chỉnh, Home/pill, nhạc, focus, thông báo, task, calendar.
- Win+V clipboard, QR, OCR và công cụ chữ Việt; VietQR offline.
- Start/search, Alt+Tab, cài đặt nhanh, lịch âm Việt Nam, bối cảnh làm việc và Presentation mode.
- UI tiếng Việt/Anh/Ba Lan, tiến trình bảo vệ khôi phục Taskbar.

## Công nghệ sử dụng

Rust 1.90+, Windows Direct2D/DirectComposition, Win32, MSVC, .NET 10 SDK (MSI).

## Yêu cầu hệ thống và cài đặt

Windows x64; Windows 11 hoặc Windows 10 1909/build 18363 trở lên (preview). Tải MSI từ Releases khi có. Tự build cần Rust MSVC x64, Visual Studio C++ Build Tools và .NET 10 SDK:

```powershell
git clone https://github.com/duongdvh/HD-Smooth-PRM.git
cd HD-Smooth-PRM
cargo build -p smooth-shell --profile fast
.\target\fast\smooth.exe --try
.\build-msi.ps1
```

MSI trong `out/`; dùng `--try` trước khi thay Taskbar.

## Cách dùng

Win mở Start, Win+V clipboard, Win+A quick settings, Win+N lịch. Chuột phải pill để mở VietQR và Presentation mode; vào Settings → General → Language để chọn tiếng Việt. Xem [PROJECT_UPDATES.md](PROJECT_UPDATES.md) và [CHANGELOG.md](CHANGELOG.md).

## Cấu hình và biến môi trường

Thiết lập qua Settings, clipboard/VietQR và bối cảnh lưu cục bộ với DPAPI theo tài liệu dự án. Không sửa khóa ký cập nhật; đọc [DESIGN.md](docs/DESIGN.md). VietQR không xác nhận giao dịch; kiểm tra tên/số tiền tại app ngân hàng.

## Cấu trúc thư mục

- `crates/core/`
- `crates/platform/`
- `crates/compose/`
- `crates/motion/`
- `docs/`
- `Cargo.toml`
- `build-msi.ps1`
- `CHANGELOG.md`
- `PROJECT_UPDATES.md`

## Kiểm thử

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Lộ trình

[PROJECT_UPDATES.md](PROJECT_UPDATES.md) · [CHANGELOG.md](CHANGELOG.md)

## Đóng góp

[CONTRIBUTING.md](CONTRIBUTING.md). Mở issue hoặc PR, giữ phạm vi nhỏ, kiểm tra thay đổi, không commit token hoặc dữ liệu riêng tư.

## Câu hỏi thường gặp

**Khôi phục Taskbar?** Tiến trình bảo vệ tự phục hồi hoặc chạy `smooth --restore`. **Có hỗ trợ Linux/macOS?** Không, dùng Windows APIs.

## Giấy phép và liên hệ

Xem [LICENSE hiện có](LICENSE); giữ nguyên điều khoản của dự án và các crate.

Ghi công fursonek và 100dayvibecoding; giữ nguyên lịch sử. các crate `motion`, `shapes`, `compose` có giấy phép riêng MIT/Apache theo repo.

Chủ repo / liên hệ: [@duongdvh](https://github.com/duongdvh). Báo lỗi tại [Issues](https://github.com/duongdvh/HD-Smooth-PRM/issues).

**Tài liệu chi tiết trước lần chuẩn hóa:** [README.md](https://github.com/duongdvh/HD-Smooth-PRM/blob/9e153efadca1d50cd0526b15f06ede43896e873f/README.md). Giữ liên kết để tra cứu hướng dẫn nâng cao và quy tắc cũ; kiểm tra lại nếu mã nguồn thay đổi.
