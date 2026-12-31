# HomePod for Windows

Wi-Fi üzerinden Windows PC sesini AirPlay/RAOP hoparlörlere aktaran ücretsiz, açık kaynaklı Rust uygulaması (`HomePodForWindows.exe`). Bulut, telemetri veya ek yazılım yok.

🌐 **[Web Sitesi ve İndirme](https://ishanp8761.github.io/homepod-for-windows/)**

> **Sorumluluk Reddi:** "Apple", "HomePod" ve "AirPlay", Apple Inc. markalarıdır. Bağımsız projedir.

## Hızlı Başlangıç
1. [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) sayfasından `HomePodForWindows.exe` indirin.
2. Hoparlörle aynı Wi-Fi ağında çalıştırın.
3. **Speakers** sekmesinde hoparlörü seçip **Connect** tıklayın.

## Uyumluluk (`v1.5.0`)
- **Desteklenir:** Shairport Sync, AirPort Express, OwnTone ve AirPlay 1 (RAOP) hoparlörler.
- **Sınırlı:** Apple HomePod (OS 14–18+) `403 Forbidden` dönebilir (otomatik geri dönüşlü çift AirPlay 2 + 1).
- **Özellikler:** uyku/uyanma kurtarma, uygulama başına ses yönlendirme ve ses/medya tuşu senkronizasyonu.

## Lisans
MIT Lisansı — [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Yeni Özellikler (DSP, Senkronizasyon ve Otomasyon)
- **Sıfır bellek tahsisli gerçek zamanlı DSP**: 5 bant biquad EQ, L/R denge, Gece Modu (DRC) ve Mid/Side stereo genişletme.
- **Akıllı Ses Bastırma**: Zoom, Teams veya Discord aramalarında müziği yumuşakça kısar.
- **Uyarlanabilir Wi-Fi gecikme tamponu (100–3000 ms)** ve PTP port sabitleri (UDP 319/320).
- **Otomatik yeniden bağlanma ve bekleme modu** (30 sn sessizlikten sonra), DACP ayrıştırıcı ve CLI bayrakları (`--connect`, `--daemon`).

### Hata Düzeltmeleri ve Bakım (2026-12-30)
- **IPv6 Desteği**: `--connect` ve RAOP/RTSP URI’lerinde köşeli parantezli (`[::1]:5000`) ve yalın IPv6 adresleri.
- **Daha Kararlı DSP ve Yeniden Bağlanma**: EQ, DRC ve otomatik beklemede `NaN`/`Inf` koruması, ses bastırmanın anında devreye girmesi, yeniden bağlanma/hoparlör değişiminde DSP ayarlarının korunması ve canlı `jitter_ms`.
- **Daha Temiz Günlükler ve Keşif**: IPv6 gizlemede UTC zaman damgalarının korunması, katı `RTSP/1.0`/`1.1` doğrulaması ve noktalı mDNS hoparlör adlarının korunması.
- **Performans ve Düşük Gecikme**: halka tamponunda blok `memcpy` kopyalama, takılmasız ses düzeyi birleştirme, başlangıç gecikmesi temizliği, denormal-serbest DSP/DRC, yeniden kullanılabilir tekrar gönderim tamponu, RTP zamanlama yanıtı (`0x52`/`0x53`) ve canlı `retransmits` sayacı.
- **Güvenlik ve Özellikler**: HAP TLV8 ve mDNS sınırları (128 cihaz), uçucu gizli veri silme (`write_volatile`), otomatik başlatma/güvenlik duvarı yol doğrulaması, güvenli Windows COM (`RPC_E_CHANGED_MODE`), tam CLI (`--connect`, `--minimized`, `--lang`, `--help`), açılışta otomatik bağlanma ve XSS korumalı web sitesi.
