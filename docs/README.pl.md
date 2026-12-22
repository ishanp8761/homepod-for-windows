# HomePod for Windows

Lekka, otwartoźródłowa i samodzielna aplikacja desktopowa dla systemu Windows (`HomePodForWindows.exe`), napisana w czystym Rust, służąca do bezprzewodowego przesyłania dźwięku systemowego Windows (Spotify, przeglądarki, gry, Discord itp.) do głośników AirPlay/RAOP przez lokalne Wi-Fi.

- **Zero zależności od chmury, zero telemetrii, zero reklam**
- **Brak zewnętrznych środowisk uruchomieniowych** (bez Electron, Node.js, Python i iTunes)
- **Pojedynczy natywny plik wykonywalny Windows** z jasnym/ciemnym motywem Windows 11 i ikoną w zasobniku systemowym

> **Zastrzeżenie:** „Apple”, „HomePod”, „HomePod mini” i „AirPlay” są znakami towarowymi firmy Apple Inc. Ten projekt jest niezależnym oprogramowaniem open source i **nie jest powiązany z firmą Apple Inc.**

---

## Zgodność protokołów (AirPlay / RAOP)

Apple **AirPlay 2** wykorzystuje zastrzeżone parowanie/szyfrowanie HomeKit Accessory Protocol (HAP) oraz uwierzytelnianie FairPlay. **`v1.1.0` implementuje standardowy nadajnik AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) w czystym Rust.**

| Urządzenie | Protokół | Status v1.1.0 | Uwagi |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Obsługiwane | Działa przez mDNS lub ręczne IP (`5000`/`7000`). |
| **AirPort Express** / Głośniki AirPlay 1 | RAOP (AirPlay 1) | Obsługiwane | Działa z ALAC lub PCM L16. |
| **OwnTone / Odbiorniki AirPlay 1** | RAOP (AirPlay 1) | Obsługiwane | Standardowy handshake RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Ograniczone** | Nowsze oprogramowanie może odrzucać RAOP błędem `403 Forbidden`. |
| **Pary stereo HomePod / Multi-room** | AirPlay 2 (PTP + HAP) | Nieobsługiwane w v1.1.0 | Wymaga synchronizacji PTP i szyfrowania HAP. |

---

## Kompilacja ze źródeł

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Skompilowany plik binarny znajduje się w `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licencja

Licencja MIT — zobacz [LICENSE](../LICENSE) i [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
