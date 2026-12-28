# HomePod for Windows

Ứng dụng desktop Windows nhẹ, mã nguồn mở, độc lập (`HomePodForWindows.exe`), được viết hoàn toàn bằng Rust để truyền âm thanh hệ thống Windows (Spotify, trình duyệt, trò chơi, Discord, v.v.) không dây qua Wi-Fi nội bộ đến loa AirPlay/RAOP.

🌐 **[Trang web & Tải xuống](https://ishanp8761.github.io/homepod-for-windows/)**

- **Không phụ thuộc đám mây, không thu thập dữ liệu (telemetry), không quảng cáo**
- **Không cần runtime bên ngoài** (không Electron, Node.js, Python hay iTunes)
- **Một tệp thực thi Windows gốc duy nhất** với giao diện sáng/tối phong cách Windows 11 và khay hệ thống

> **Tuyên bố miễn trừ trách nhiệm:** "Apple", "HomePod", "HomePod mini" và "AirPlay" là thương hiệu của Apple Inc. Dự án này là phần mềm mã nguồn mở độc lập và **không liên kết hoặc được Apple Inc. xác nhận.**

---

## Bắt đầu nhanh (3 bước)

1. Tải **`HomePodForWindows.exe`** từ [trang web](https://ishanp8761.github.io/homepod-for-windows/) hoặc [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Nhấp đúp để chạy (cùng mạng Wi-Fi với loa của bạn).
3. Chọn loa trong mục **Speakers** và nhấn **Connect**.

Cần hỗ trợ? Xem [FAQ](FAQ.md).

---

## Khả năng tương thích giao thức (AirPlay / RAOP)

Apple **AirPlay 2** sử dụng cơ chế ghép nối/mã hóa HomeKit Accessory Protocol (HAP) độc quyền và xác thực FairPlay. **`v1.5.0` triển khai bộ phát AirPlay 1 / RAOP thực sự (RTSP + RTP/UDP + ALAC/PCM) bằng Rust thuần.**

| Thiết bị | Giao thức | Trạng thái v1.5.0 | Ghi chú |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Được hỗ trợ | Hoạt động qua mDNS hoặc IP thủ công (`5000`/`7000`). |
| **AirPort Express** / Loa AirPlay 1 | RAOP (AirPlay 1) | Được hỗ trợ | Hoạt động với ALAC hoặc PCM L16. |
| **OwnTone / Bộ thu AirPlay 1** | RAOP (AirPlay 1) | Được hỗ trợ | Bắt tay RTSP/RTP/ALAC tiêu chuẩn. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Hạn chế** | Firmware mới có thể từ chối RAOP với lỗi `403 Forbidden`. |
| **Cặp stereo HomePod / Đa phòng** | AirPlay 2 (PTP + HAP) | Chưa hỗ trợ trong v1.5.0 | Yêu cầu đồng bộ PTP và mã hóa HAP. |

---

## Biên dịch từ mã nguồn

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Tệp thực thi đã biên dịch nằm tại `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Giấy phép

Giấy phép MIT — xem [LICENSE](../LICENSE) và [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (cập nhật thường xuyên trong năm 2027):** Bao gồm kiến trúc kép AirPlay 2 + AirPlay 1 (RAOP) tự động chuyển đổi dự phòng, khôi phục sau khi ngủ/thức, định tuyến âm thanh theo từng ứng dụng, đồng bộ âm lượng/phím media và trình cài đặt Windows 8 ngôn ngữ (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
