# HomePod for Windows

En lättviktig, fristående Windows-skrivbordsapp med öppen källkod (`HomePodForWindows.exe`), skriven i ren Rust, för att trådlöst strömma systemljud från Windows (Spotify, webbläsare, spel, Discord m.m.) till AirPlay/RAOP-högtalare över lokalt Wi-Fi.

🌐 **[Webbplats & Nedladdning](https://ishanp8761.github.io/homepod-for-windows/)**

- **Inga molnberoenden, ingen telemetri, inga annonser**
- **Inga externa körmiljöer** (ingen Electron, Node.js, Python eller iTunes)
- **En enda inbyggd Windows-binär** med ljust/mörkt Windows 11-tema och integrering i systemfältet

> **Ansvarsfriskrivning:** "Apple", "HomePod", "HomePod mini" och "AirPlay" är varumärken som tillhör Apple Inc. Detta projekt är oberoende programvara med öppen källkod och är **inte anslutet till eller godkänt av Apple Inc.**

---

## Snabbstart (3 steg)

1. Ladda ner **`HomePodForWindows.exe`** från [webbplatsen](https://ishanp8761.github.io/homepod-for-windows/) eller [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Dubbelklicka på filen (ansluten till samma Wi-Fi-nätverk som högtalaren).
3. Välj högtalare under **Speakers** och klicka på **Connect**.

Behöver du hjälp? Se [FAQ](FAQ.md).

---

## Protokollkompatibilitet (AirPlay / RAOP)

Apple **AirPlay 2** använder proprietär HomeKit Accessory Protocol (HAP)-parkoppling/kryptering och FairPlay-autentisering. **`v1.5.0` implementerar en äkta AirPlay 1 / RAOP-sändare (RTSP + RTP/UDP + ALAC/PCM) i ren Rust.**

| Enhet | Protokoll | Status v1.5.0 | Anteckningar |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Stöds | Fungerar via mDNS eller manuell IP (`5000`/`7000`). |
| **AirPort Express** / AirPlay 1-högtalare | RAOP (AirPlay 1) | Stöds | Fungerar med ALAC eller PCM L16. |
| **OwnTone / AirPlay 1-mottagare** | RAOP (AirPlay 1) | Stöds | Standard RTSP/RTP/ALAC-handskakning. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Begränsat** | Modern firmware kan avvisa RAOP med `403 Forbidden`. |
| **HomePod-stereopar / Multi-room** | AirPlay 2 (PTP + HAP) | Stöds ej i v1.5.0 | Kräver PTP-synkronisering och HAP-kryptering. |

---

## Bygga från källkod

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Den kompilerade binären finns på `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licens

MIT-licens — se [LICENSE](../LICENSE) och [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (underhålls aktivt under hela 2027):** Inkluderar dubbel AirPlay 2 + AirPlay 1 (RAOP)-arkitektur med automatisk fallback, återställning efter vila/väckning, app-specifik ljuddirigering, synkronisering av volym/mediatangenter och Windows-installationsprogram på 8 språk (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
