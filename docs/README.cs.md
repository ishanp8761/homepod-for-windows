# HomePod for Windows

Lehká, open-source, samostatná desktopová aplikace pro Windows (`HomePodForWindows.exe`), napsaná čistě v jazyce Rust, která umožňuje bezdrátově streamovat systémový zvuk Windows (Spotify, prohlížeče, hry, Discord atd.) přes místní Wi-Fi do reproduktorů AirPlay/RAOP.

🌐 **[Web & Stažení](https://ishanp8761.github.io/homepod-for-windows/)**

- **Žádné cloudové závislosti, žádná telemetrie, žádné reklamy**
- **Žádné externí běhové prostředí** (bez Electronu, Node.js, Pythonu nebo iTunes)
- **Jediný nativní Windows binární soubor** se světlým/tmavým motivem Windows 11 a integrací do oznamovací oblasti

> **Prohlášení:** „Apple“, „HomePod“, „HomePod mini“ a „AirPlay“ jsou ochranné známky společnosti Apple Inc. Tento projekt je nezávislý open-source software a **není spojen se společností Apple Inc.**

---

## Rychlý start (3 kroky)

1. Stáhněte **`HomePodForWindows.exe`** z [webu](https://ishanp8761.github.io/homepod-for-windows/) nebo z [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Dvakrát klikněte na soubor (na stejné Wi-Fi síti jako reproduktor).
3. Vyberte reproduktor na kartě **Speakers** a klikněte na **Connect**.

Potřebujete poradit? Podívejte se do [FAQ](FAQ.md).

---

## Kompatibilita protokolů (AirPlay / RAOP)

Apple **AirPlay 2** používá proprietární párování/šifrování HomeKit Accessory Protocol (HAP) a ověřování FairPlay. **`v1.5.0` implementuje skutečný vysílač AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) v čistém Rustu.**

| Zařízení | Protokol | Stav v1.5.0 | Poznámky |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Podporováno | Funguje přes mDNS nebo ruční IP (`5000`/`7000`). |
| **AirPort Express** / Reproduktory AirPlay 1 | RAOP (AirPlay 1) | Podporováno | Funguje s kodekem ALAC nebo PCM L16. |
| **OwnTone / Přijímače AirPlay 1** | RAOP (AirPlay 1) | Podporováno | Standardní RTSP/RTP/ALAC handshake. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Omezeno** | Moderní firmware může odmítnout RAOP chybou `403 Forbidden`. |
| **Stereo páry HomePod / Multi-room** | AirPlay 2 (PTP + HAP) | Nepodporováno ve v1.5.0 | Vyžaduje synchronizaci PTP a šifrování HAP. |

---

## Sestavení ze zdrojového kódu

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Zkompilovaný binární soubor naleznete na cestě `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licence

Licence MIT — viz [LICENSE](../LICENSE) a [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (aktivně udržováno po celý rok 2027):** Obsahuje duální architekturu AirPlay 2 + AirPlay 1 (RAOP) s automatickým záložním přepnutím, obnovu po spánku/probuzení, směrování zvuku pro jednotlivé aplikace, synchronizaci médií a hlasitosti a instalátor pro Windows v 8 jazycích (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
