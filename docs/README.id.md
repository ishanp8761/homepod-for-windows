# HomePod for Windows

Aplikasi Windows gratis sumber terbuka (`HomePodForWindows.exe`) dalam Rust murni untuk streaming audio PC lewat Wi-Fi ke speaker AirPlay/RAOP. Tanpa cloud, telemetri, atau software tambahan.

🌐 **[Situs Web & Unduhan](https://ishanp8761.github.io/homepod-for-windows/)**

> **Penafian:** "Apple", "HomePod", dan "AirPlay" adalah merek dagang Apple Inc. Proyek independen.

## Mulai Cepat
1. Unduh `HomePodForWindows.exe` dari [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Jalankan di jaringan Wi-Fi yang sama dengan speaker Anda.
3. Pilih speaker di **Speakers** lalu klik **Connect**.

## Kompatibilitas (`v1.5.0`)
- **Didukung:** Shairport Sync, AirPort Express, OwnTone, dan speaker AirPlay 1 (RAOP).
- **Terbatas:** Apple HomePod (OS 14–18+) dapat menolak RAOP dengan `403 Forbidden` (arsitektur ganda AirPlay 2 + 1 dengan fallback otomatis).
- **Fitur:** pemulihan sleep/wake, perutean audio per aplikasi, dan sinkronisasi volume/tombol media.

## Lisensi
Lisensi MIT — lihat [LICENSE](../LICENSE) · [FAQ](FAQ.md)
