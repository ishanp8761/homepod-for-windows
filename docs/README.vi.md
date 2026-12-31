# HomePod for Windows

Ứng dụng Windows miễn phí, mã nguồn mở (`HomePodForWindows.exe`) bằng Rust thuần để truyền âm thanh PC qua Wi-Fi đến loa AirPlay/RAOP. Không đám mây, không telemetry, không phần mềm thừa.

🌐 **[Trang web & Tải xuống](https://ishanp8761.github.io/homepod-for-windows/)**

> **Miễn trừ trách nhiệm:** "Apple", "HomePod", "AirPlay" là thương hiệu của Apple Inc. Dự án độc lập.

## Bắt đầu nhanh
1. Tải `HomePodForWindows.exe` từ [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Mở trên cùng mạng Wi-Fi với loa của bạn.
3. Chọn loa trong **Speakers** và nhấn **Connect**.

## Tương thích (`v1.5.0`)
- **Hỗ trợ:** Shairport Sync, AirPort Express, OwnTone và loa AirPlay 1 (RAOP).
- **Hạn chế:** Apple HomePod (OS 14–18+) có thể trả về `403 Forbidden` (kiến trúc kép AirPlay 2 + 1 tự động dự phòng).
- **Tính năng:** khôi phục sau ngủ/thức, định tuyến âm thanh theo ứng dụng và đồng bộ âm lượng/phím media.

## Giấy phép
Giấy phép MIT — xem [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Tính năng mới (DSP, Đồng bộ & Tự động hóa)
- **DSP thời gian thực không cấp phát bộ nhớ**: EQ biquad 5 băng tần, cân bằng L/R, Chế độ Ban đêm (DRC) và mở rộng stereo Mid/Side.
- **Tự động giảm âm thông minh**: hạ nhỏ nhạc mượt mà khi có cuộc gọi Zoom, Teams hoặc Discord.
- **Bộ đệm jitter Wi-Fi thích ứng (100–3000 ms)** và hằng số cổng PTP (UDP 319/320).
- **Tự động kết nối lại & chờ thông minh** (sau 30 giây im lặng), bộ phân tích DACP và cờ CLI (`--connect`, `--daemon`).

### Sửa lỗi & Bảo trì (2026-12-30)
- **Hỗ trợ IPv6**: địa chỉ IPv6 có ngoặc vuông (`[::1]:5000`) và trực tiếp trong `--connect` cùng URI RAOP/RTSP.
- **DSP & kết nối lại ổn định hơn**: chống mẫu `NaN`/`Inf` trong EQ, DRC và tự động chờ, kích hoạt giảm âm giọng nói tức thì, giữ nguyên cài đặt DSP khi kết nối lại/đổi loa và số liệu `jitter_ms` trực tiếp.
- **Nhật ký & dò tìm chính xác**: giữ nguyên dấu thời gian UTC khi ẩn IPv6 trong log, kiểm tra chặt chẽ `RTSP/1.0`/`1.1` và giữ dấu chấm trong tên loa mDNS.
- **Hiệu năng & giảm độ trễ**: sao chép khối `memcpy` trong bộ đệm vòng, gộp thay đổi âm lượng nhanh không bị giật, xóa tồn đọng khởi động, DSP/DRC không số denormal, tái sử dụng bộ đệm phát lại, phản hồi định thời RTP (`0x52`/`0x53`) và bộ đếm `retransmits` trực tiếp.
- **Bảo mật & tính năng**: giới hạn HAP TLV8 và mDNS (128 thiết bị), xóa khóa bí mật an toàn (`write_volatile`), kiểm tra đường dẫn khởi động/tường lửa, xử lý an toàn Windows COM (`RPC_E_CHANGED_MODE`), đầy đủ CLI (`--connect`, `--minimized`, `--lang`, `--help`), tự kết nối khi mở app và website chống XSS.
