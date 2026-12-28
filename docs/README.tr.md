# HomePod for Windows

Yerel Wi-Fi üzerinden Windows PC sistem sesini (Spotify, tarayıcılar, oyunlar, Discord vb.) AirPlay/RAOP hoparlörlere kablosuz olarak aktarmak için saf Rust ile yazılmış hafif, açık kaynaklı, bağımsız bir Windows masaüstü uygulaması (`HomePodForWindows.exe`).

🌐 **[Web Sitesi ve İndirme](https://ishanp8761.github.io/homepod-for-windows/)**

- **Bulut bağımlılığı yok, telemetri yok, reklam yok**
- **Harici çalışma zamanı yok** (Electron, Node.js, Python veya iTunes gerektirmez)
- **Tek yerel Windows yürütülebilir dosyası** — Windows 11 açık/koyu tema ve sistem tepsisi entegrasyonu

> **Sorumluluk Reddi:** "Apple", "HomePod", "HomePod mini" ve "AirPlay", Apple Inc. şirketinin ticari markalarıdır. Bu proje bağımsız bir açık kaynak yazılımıdır ve **Apple Inc. ile bağlantılı değildir.**

---

## Hızlı Başlangıç (3 Adım)

1. **`HomePodForWindows.exe`** dosyasını [web sitesinden](https://ishanp8761.github.io/homepod-for-windows/) veya [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) sayfasından indirin.
2. Hoparlörünüzle aynı Wi-Fi ağındayken dosyaya çift tıklayın.
3. **Speakers** sekmesinden hoparlörünüzü seçin ve **Connect** düğmesine tıklayın.

Yardıma mı ihtiyacınız var? [SSS (FAQ)](FAQ.md) sayfasına bakın.

---

## Protokol Uyumluluğu (AirPlay / RAOP)

Apple **AirPlay 2**, özel HomeKit Accessory Protocol (HAP) eşleştirme/şifreleme ve FairPlay kimlik doğrulaması kullanır. **`v1.1.0`, saf Rust ile standart AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) vericisi uygular.**

| Cihaz | Protokol | v1.1.0 Durumu | Notlar |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Destekleniyor | mDNS veya manuel IP (`5000`/`7000`) ile çalışır. |
| **AirPort Express** / AirPlay 1 Hoparlörler | RAOP (AirPlay 1) | Destekleniyor | ALAC veya PCM L16 ile çalışır. |
| **OwnTone / AirPlay 1 Alıcıları** | RAOP (AirPlay 1) | Destekleniyor | Standart RTSP/RTP/ALAC el sıkışması. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Sınırlı** | Modern yazılım RAOP bağlantısını `403 Forbidden` ile reddedebilir. |
| **HomePod Stereo Çiftleri / Çoklu Oda** | AirPlay 2 (PTP + HAP) | v1.1.0'da desteklenmiyor | PTP senkronizasyonu ve HAP şifrelemesi gerektirir. |

---

## Kaynak Koddan Derleme

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Derlenen dosya `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe` konumunda oluşturulur.

## Lisans

MIT Lisansı — [LICENSE](../LICENSE) ve [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) dosyalarına bakın.

---

> **v1.5.0+ (2027 boyunca aktif olarak güncellenir):** Otomatik geri dönüşlü çift AirPlay 2 + AirPlay 1 (RAOP) mimarisi, uyku/uyanma kurtarma, uygulama başına ses yönlendirme, ses/medya tuşu senkronizasyonu ve 8 dilli Windows yükleyicisi (EN, ES, FR, DE, RU, HI, ZH-CN, JA) içerir.
