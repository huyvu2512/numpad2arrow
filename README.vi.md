<div align="center">

<img src="assets/logo.png" alt="Numpad Arrow Logo" width="96">

# Numpad Arrow

**Tiện ích Windows viết bằng Rust giúp dùng cụm phím Numpad thay phím mũi tên.**

[English](./README.md) · **Tiếng Việt**

[![Rust](https://img.shields.io/badge/Rust-Win32%20API-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Version](https://img.shields.io/badge/Version-1.0.0-2ea44f)](https://github.com/huyvu2512/numpad2arrow/releases/tag/v1.0.0)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](./LICENSE)

[![Stars](https://img.shields.io/github/stars/huyvu2512/numpad2arrow?style=flat-square&label=Stars&color=FFCC00)](https://github.com/huyvu2512/numpad2arrow/stargazers)
[![Forks](https://img.shields.io/github/forks/huyvu2512/numpad2arrow?style=flat-square&label=Forks&color=6e7681)](https://github.com/huyvu2512/numpad2arrow/forks)
[![Issues](https://img.shields.io/github/issues/huyvu2512/numpad2arrow?style=flat-square&label=Issues&color=f85149)](https://github.com/huyvu2512/numpad2arrow/issues)
[![Last Commit](https://img.shields.io/github/last-commit/huyvu2512/numpad2arrow?style=flat-square&label=Last%20Commit&color=3fb950)](https://github.com/huyvu2512/numpad2arrow/commits/main)
![Visitors](https://visitor-badge.laobi.icu/badge?page_id=huyvu2512.numpad2arrow&left_text=Visitors&left_color=6e7681&right_color=0284C7)

[Website](https://numpad.huyvu2512.io.vn/) · [Tải Bộ Cài Đặt](https://github.com/huyvu2512/numpad2arrow/releases/latest/download/Numpad2Arrow.exe) · [Releases](https://github.com/huyvu2512/numpad2arrow/releases) · [Báo Lỗi](https://github.com/huyvu2512/numpad2arrow/issues)

</div>

---

## Giới thiệu

**Numpad Arrow** là tiện ích **Rust** (Win32 API) siêu nhẹ giúp dùng cụm phím Numpad thay cho phím mũi tên trên Windows, phù hợp khi bàn phím thiếu phím mũi tên rời hoặc cần thao tác một tay. Phát triển bởi Huy Vũ ([@huyvu2512](https://github.com/huyvu2512) · [huyvu2512.io.vn](https://huyvu2512.io.vn/)).

<table>
  <tr>
    <td align="center" width="33%"><img src="assets/1.png" alt="Phím điều hướng" /></td>
    <td align="center" width="33%"><img src="assets/2.png" alt="Cài đặt" /></td>
    <td align="center" width="33%"><img src="assets/3.png" alt="Thông tin" /></td>
  </tr>
</table>

<p align="center">
  <img src="assets/preview.png" alt="Giao diện Website" />
</p>

---

## Tính năng chính

- **Siêu nhẹ bằng Rust thuần Win32** - Không cần cài thêm runtime, khởi động tức thì, tối ưu RAM chạy ngầm.
- **Bật / Tắt nhanh kiểu Unikey trên System Tray** - Click chuột trái vào icon dưới khay hệ thống (hoặc bấm `F9`) để chuyển **Đang bật ↔ Đang tắt** tức thì với 2 trạng thái icon riêng biệt.
- **Bảng điều khiển Dark Mode 3 tab gọn gàng** - Chia rõ `Phím điều hướng`, `Cài đặt` và `Thông tin`, tự nhận DPI `PerMonitorV2` sắc nét.
- **Đổi phím trực tiếp (Click-to-Rebind)** - Bấm vào từng hướng (`Lên`, `Xuống`, `Trái`, `Phải`) hoặc phím nóng bật/tắt rồi nhấn phím muốn gán; hỗ trợ hủy bằng `Esc` hoặc click ra ngoài.
- **Bộ phím nhanh & Khôi phục mặc định** - Chuyển nhanh giữa `8 - 5 - 4 - 6` (T-ngược) và `8 - 2 - 4 - 6` (truyền thống), kèm nút khôi phục mặc định.
- **Khóa phím Numpad còn lại & Tự tắt NumLock** - Tránh bấm nhầm các phím Numpad khác và tự động tắt `NumLock` khi bật để giữ tổ hợp `Shift + Numpad` không bị Windows ngắt.
- **Đa ngôn ngữ tự động theo Windows** - Tự nhận ngôn ngữ hệ thống (`Tiếng Việt`, `English`, `日本語`, `한국어`, `中文`) và cho phép đổi trực tiếp qua dropdown.
- **Tự khởi động quyền Admin & Kiểm tra cập nhật** - Hỗ trợ tự chạy cùng Windows qua Task Scheduler (không hiện bảng UAC khi bật máy) và kiểm tra bản mới từ GitHub Releases.
- **Gửi Báo cáo & Góp ý trực tiếp trong app** - Người dùng không có tài khoản GitHub vẫn có thể gửi báo lỗi ngay trong app (tự tạo GitHub Issue qua endpoint `api/report`).
- **Kèm phương án Registry `Scancode Map`** - Có sẵn `enable_numpad_arrows.reg` và `restore_default.reg` để map thẳng ở tầng driver bàn phím khi ứng dụng khác chặn phím giả lập.

---

## Phím tắt & Bộ phím mặc định

| Phím Numpad | Chức năng | Ghi chú |
| :--- | :--- | :--- |
| **Numpad 8** | Lên (`Up Arrow`) | Có thể đổi trong Bảng điều khiển |
| **Numpad 5** | Xuống (`Down Arrow`) | Hoặc chuyển nhanh sang `Numpad 2` |
| **Numpad 4** | Trái (`Left Arrow`) | Có thể đổi trong Bảng điều khiển |
| **Numpad 6** | Phải (`Right Arrow`) | Có thể đổi trong Bảng điều khiển |
| **F9** | Bật / Tắt nhanh | Phím nóng toàn cục (đổi được) |

---

## Hướng dẫn cài đặt & sử dụng

### Cách 1: Cài đặt bằng `Numpad2Arrow.exe` (Khuyên dùng)

[![Tải Numpad2Arrow.exe](https://img.shields.io/badge/TẢI%20NGAY-Numpad2Arrow.exe-2ea44f?style=for-the-badge)](https://github.com/huyvu2512/numpad2arrow/releases/latest/download/Numpad2Arrow.exe)

1. Tải file `Numpad2Arrow.exe` ở nút trên.
2. Chạy bộ cài (hỗ trợ 5 ngôn ngữ, bấm biểu tượng cờ lê ở góc trái dưới nếu muốn đổi thư mục cài đặt khỏi ổ `C:\`), chọn **Install**.
3. Sau khi cài xong, **Numpad Arrow** tự mở Bảng điều khiển; bấm **`X`** để thu gọn xuống khay hệ thống (System Tray).
4. **Click chuột trái** vào icon dưới khay (hoặc bấm `F9`) để bật/tắt; **click chuột phải** để mở menu hoặc **Bảng điều khiển**.

> [!NOTE]
> Nếu một số ứng dụng chặn phím giả lập `SendInput`, bạn có thể chạy file `enable_numpad_arrows.reg` trong thư mục cài đặt rồi **Restart máy** (và chạy `restore_default.reg` khi muốn trả lại bàn phím gốc).

### Cách 2: Biên dịch từ mã nguồn (Rust)

```bash
git clone https://github.com/huyvu2512/numpad2arrow.git
cd numpad2arrow
cargo build --release
```

File chạy sẽ được xuất ra tại `target/release/Numpad2Arrow.exe`.

---

## Lưu trữ cấu hình

Toàn bộ thiết lập phím, phím nóng, ngôn ngữ và tùy chọn được tự động lưu tại:

```text
%APPDATA%\numpad2arrow\config.ini
```

Khi cập nhật lên phiên bản mới, cấu hình cũ vẫn được giữ nguyên.

---

## Giấy phép

Mã nguồn được phát hành theo giấy phép [GNU General Public License v3.0 (GPL-3.0)](./LICENSE).
