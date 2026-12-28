# HomePod for Windows

Een lichte, open-source, zelfstandige Windows-desktopapp (`HomePodForWindows.exe`), geschreven in puur Rust, om Windows-systeemaudio (Spotify, browsers, games, Discord, enz.) draadloos via lokaal Wi-Fi naar AirPlay/RAOP-luidsprekers te streamen.

🌐 **[Website & Download](https://ishanp8761.github.io/homepod-for-windows/)**

- **Geen cloud-afhankelijkheden, geen telemetrie, geen advertenties**
- **Geen externe runtimes** (geen Electron, Node.js, Python of iTunes)
- **Eén native Windows-binary** met licht/donker Windows 11-thema en systeemvak-integratie

> **Disclaimer:** "Apple", "HomePod", "HomePod mini" en "AirPlay" zijn handelsmerken van Apple Inc. Dit project is onafhankelijke open-source software en **niet gelieerd aan Apple Inc.**

---

## Snelstart (3 stappen)

1. Download **`HomePodForWindows.exe`** via de [website](https://ishanp8761.github.io/homepod-for-windows/) of [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Dubbelklik op het bestand (op hetzelfde Wi-Fi-netwerk als je luidspreker).
3. Kies je luidspreker in **Speakers** en klik op **Connect**.

Hulp nodig? Bekijk de [FAQ](FAQ.md).

---

## Protocolcompatibiliteit (AirPlay / RAOP)

Apple **AirPlay 2** gebruikt propriëtaire HomeKit Accessory Protocol (HAP) koppeling/versleuteling en FairPlay-authenticatie. **`v1.1.0` implementeert een echte AirPlay 1 / RAOP-zender (RTSP + RTP/UDP + ALAC/PCM) in puur Rust.**

| Apparaat | Protocol | Status v1.1.0 | Opmerkingen |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Ondersteund | Werkt via mDNS of handmatig IP (`5000`/`7000`). |
| **AirPort Express** / AirPlay 1-luidsprekers | RAOP (AirPlay 1) | Ondersteund | Werkt met ALAC of PCM L16. |
| **OwnTone / AirPlay 1-ontvangers** | RAOP (AirPlay 1) | Ondersteund | Standaard RTSP/RTP/ALAC-handshake. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Beperkt** | Moderne firmware kan RAOP weigeren met `403 Forbidden`. |
| **HomePod stereoparen / Multi-room** | AirPlay 2 (PTP + HAP) | Niet ondersteund in v1.1.0 | Vereist PTP-synchronisatie en HAP-versleuteling. |

---

## Bouwen vanuit broncode

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

De gecompileerde binary bevindt zich op `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licentie

MIT-licentie — zie [LICENSE](../LICENSE) en [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (actief onderhouden gedurende 2027):** Inclusief dual AirPlay 2 + AirPlay 1 (RAOP)-architectuur met automatische fallback, herstel na slaapstand/ontwaken, audioroutering per app, volume-/mediatoetssynchronisatie en het Windows-installatieprogramma in 8 talen (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
