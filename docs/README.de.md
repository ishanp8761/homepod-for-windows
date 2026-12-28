# HomePod for Windows

Eine schlanke, quelloffene, eigenständige Windows-Desktop-Anwendung (`HomePodForWindows.exe`), geschrieben in reinem Rust, um Windows-Systemaudio (Spotify, Browser, Spiele, Discord usw.) drahtlos über lokales WLAN an AirPlay-/RAOP-Lautsprecher zu streamen.

🌐 **[Website & Download](https://ishanp8761.github.io/homepod-for-windows/)**

- **Keine Cloud-Abhängigkeiten, keine Telemetrie, keine Werbung**
- **Keine externen Laufzeitumgebungen** (kein Electron, Node.js, Python oder iTunes)
- **Einzelne native Windows-Binärdatei** mit hellem/dunklem Windows-11-Design und System-Tray-Integration

> **Hinweis:** „Apple“, „HomePod“, „HomePod mini“ und „AirPlay“ sind Marken von Apple Inc. Dieses Projekt ist unabhängige Open-Source-Software und **steht in keiner Verbindung zu Apple Inc.**

---

## Schnellstart (3 Schritte)

1. **`HomePodForWindows.exe`** von der [Website](https://ishanp8761.github.io/homepod-for-windows/) oder den [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) herunterladen.
2. Doppelklicken (im selben WLAN wie dein Lautsprecher).
3. Lautsprecher unter **Speakers** auswählen und auf **Connect** klicken.

Hilfe nötig? Siehe die [FAQ](FAQ.md).

---

## Protokollkompatibilität (AirPlay / RAOP)

Apple **AirPlay 2** verwendet proprietäre HomeKit-Accessory-Protocol-(HAP)-Kopplung/Verschlüsselung und FairPlay-Authentifizierung. **`v1.1.0` implementiert einen echten AirPlay-1-/RAOP-Sender (RTSP + RTP/UDP + ALAC/PCM) in reinem Rust.**

| Gerät | Protokoll | Status v1.1.0 | Hinweise |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Unterstützt | Direkt über mDNS oder manuelle IP (`5000`/`7000`). |
| **AirPort Express** / AirPlay-1-Lautsprecher | RAOP (AirPlay 1) | Unterstützt | Funktioniert mit ALAC oder PCM L16. |
| **OwnTone / AirPlay-1-Empfänger** | RAOP (AirPlay 1) | Unterstützt | Standard-RTSP/RTP/ALAC-Handshake. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Eingeschränkt** | Moderne Firmware lehnt RAOP möglicherweise mit `403 Forbidden` ab. |
| **HomePod-Stereopaare / Multi-Room** | AirPlay 2 (PTP + HAP) | Nicht unterstützt in v1.1.0 | Erfordert PTP-Synchronisierung und HAP-Verschlüsselung. |

---

## Aus dem Quellcode kompilieren

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Die kompilierte Binärdatei liegt unter `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Lizenz

MIT-Lizenz — siehe [LICENSE](../LICENSE) und [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (aktiv gepflegt bis Ende 2027):** Mit dualer AirPlay 2 + AirPlay 1 (RAOP) Architektur und automatischem Fallback, Ruhemodus-/Aufwach-Wiederherstellung, App-spezifischem Audio-Routing, Medien-/Lautstärkesynchronisierung sowie dem Windows-Installer in 8 Sprachen (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
