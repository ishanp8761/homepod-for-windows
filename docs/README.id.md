# HomePod for Windows

Aplikasi desktop Windows ringan, sumber terbuka, dan mandiri (`HomePodForWindows.exe`) yang ditulis sepenuhnya dengan Rust untuk mengalirkan audio sistem Windows (Spotify, peramban, game, Discord, dll.) secara nirkabel melalui Wi-Fi lokal ke speaker AirPlay/RAOP.

🌐 **[Situs Web & Unduhan](https://ishanp8761.github.io/homepod-for-windows/)**

- **Tanpa ketergantungan cloud, tanpa telemetri, tanpa iklan**
- **Tanpa runtime eksternal** (tanpa Electron, Node.js, Python, atau iTunes)
- **Satu biner Windows native** dengan tema terang/gelap Windows 11 dan integrasi system tray

> **Penafian:** "Apple", "HomePod", "HomePod mini", dan "AirPlay" adalah merek dagang dari Apple Inc. Proyek ini adalah perangkat lunak sumber terbuka independen dan **tidak berafiliasi dengan atau didukung oleh Apple Inc.**

---

## Mulai Cepat (3 Langkah)

1. Unduh **`HomePodForWindows.exe`** dari [situs web](https://ishanp8761.github.io/homepod-for-windows/) atau [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Klik dua kali file tersebut (terhubung ke jaringan Wi-Fi yang sama dengan speaker Anda).
3. Pilih speaker Anda di tab **Speakers** lalu klik **Connect**.

Butuh bantuan? Lihat [FAQ](FAQ.md).

---

## Kompatibilitas Protokol (AirPlay / RAOP)

Apple **AirPlay 2** menggunakan pemasangan/enkripsi HomeKit Accessory Protocol (HAP) eksklusif dan autentikasi FairPlay. **`v1.1.0` mengimplementasikan pengirim AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) murni dalam Rust.**

| Perangkat | Protokol | Status v1.1.0 | Catatan |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Didukung | Berfungsi melalui mDNS atau IP manual (`5000`/`7000`). |
| **AirPort Express** / Speaker AirPlay 1 | RAOP (AirPlay 1) | Didukung | Berfungsi dengan ALAC atau PCM L16. |
| **OwnTone / Penerima AirPlay 1** | RAOP (AirPlay 1) | Didukung | Jabat tangan RTSP/RTP/ALAC standar. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Terbatas** | Firmware modern dapat menolak RAOP dengan `403 Forbidden`. |
| **Pasangan stereo HomePod / Multi-ruang** | AirPlay 2 (PTP + HAP) | Tidak didukung di v1.1.0 | Memerlukan sinkronisasi PTP dan enkripsi HAP. |

---

## Membangun dari Kode Sumber

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Biner hasil kompilasi berada di `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Lisensi

Lisensi MIT — lihat [LICENSE](../LICENSE) dan [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (diperbarui aktif sepanjang 2027):** Mencakup arsitektur ganda AirPlay 2 + AirPlay 1 (RAOP) dengan fallback otomatis, pemulihan sleep/wake, perutean audio per aplikasi, sinkronisasi volume/tombol media, dan installer Windows dalam 8 bahasa (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
