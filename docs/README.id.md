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

## Fitur Baru (DSP, Sinkronisasi & Otomatisasi)
- **DSP real-time tanpa alokasi**: EQ biquad 5-band, keseimbangan L/R, Mode Malam (DRC), dan pelebaran stereo Mid/Side.
- **Smart Voice Ducking**: menurunkan volume musik secara halus saat panggilan Zoom, Teams, atau Discord aktif.
- **Buffer jitter Wi-Fi adaptif (100–3000 ms)** dan konstanta port PTP (UDP 319/320).
- **Auto-reconnect mandiri & auto-standby** (setelah 30 detik hening), parser DACP, dan opsi CLI (`--connect`, `--daemon`).

### Perbaikan Bug & Pemeliharaan (2026-12-30)
- **Dukungan IPv6**: alamat IPv6 bertanda kurung siku (`[::1]:5000`) maupun langsung di `--connect` serta URI RAOP/RTSP.
- **DSP & Reconnect lebih stabil**: perlindungan terhadap sampel `NaN`/`Inf` pada EQ, DRC, dan deteksi hening, aktivasi instan Voice Ducking, pengaturan DSP tetap aktif saat reconnect/ganti speaker, dan statistik `jitter_ms` langsung.
- **Log & penemuan lebih akurat**: cap waktu UTC tetap utuh saat menyensor IPv6 di log, validasi ketat `RTSP/1.0`/`1.1`, dan nama speaker mDNS bertitik tetap terjaga.
- **Performa & latensi lebih rendah**: salinan blok `memcpy` di ring buffer, penggabungan perubahan volume cepat tanpa tersendat, pembersihan antrean awal, DSP/DRC bebas denormal, penggunaan ulang slot retransmit, respons RTP timing (`0x52`/`0x53`), dan statistik `retransmits` langsung.
- **Keamanan & fitur**: batas aman HAP TLV8 & mDNS (128 perangkat), penghapusan rahasia volatil (`write_volatile`), validasi jalur autostart/firewall, penanganan COM Windows (`RPC_E_CHANGED_MODE`), CLI lengkap (`--connect`, `--minimized`, `--lang`, `--help`), auto-connect saat mulai, serta situs web aman dari XSS.
