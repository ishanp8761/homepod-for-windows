# HomePod for Windows

Kostenlose Open-Source-App für Windows (`HomePodForWindows.exe`) in reinem Rust, um PC-Audio drahtlos per WLAN an AirPlay-/RAOP-Lautsprecher zu streamen. Ohne Cloud, Telemetrie oder Zusatzsoftware.

🌐 **[Website & Download](https://ishanp8761.github.io/homepod-for-windows/)**

> **Hinweis:** „Apple“, „HomePod“ und „AirPlay“ sind Marken von Apple Inc. Unabhängiges Open-Source-Projekt.

## Schnellstart
1. `HomePodForWindows.exe` aus den [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) herunterladen.
2. Im selben WLAN wie der Lautsprecher starten.
3. Lautsprecher unter **Speakers** wählen und **Connect** klicken.

## Kompatibilität (`v1.5.0`)
- **Unterstützt:** Shairport Sync, AirPort Express, OwnTone und AirPlay-1-/RAOP-Lautsprecher.
- **Eingeschränkt:** Apple HomePod (OS 14–18+) lehnt RAOP teils mit `403 Forbidden` ab (duales AirPlay 2 + 1 mit automatischem Fallback).
- **Funktionen:** Ruhemodus-/Aufwach-Wiederherstellung, App-Audio-Routing und Lautstärke-/Mediensynchronisierung.

## Lizenz
MIT-Lizenz — siehe [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Neue Funktionen (DSP, Sync & Automatisierung)
- **Echtzeit-DSP ohne Allokationen**: 5-Band-Biquad-EQ, L/R-Balance, Nachtmodus (DRC-Limiter) und Mid/Side-Stereoverbreiterung.
- **Intelligentes Voice-Ducking**: senkt die Musik bei aktiven Zoom-, Teams- oder Discord-Gesprächen sanft ab.
- **Adaptiver WLAN-Jitter-Puffer (100–3000 ms)** und IEEE-1588-PTP-Portkonstanten (UDP 319/320).
- **Selbstheilendes Auto-Reconnect & Auto-Standby** (nach 30 s Stille), DACP-Parser und CLI-Flags (`--connect`, `--daemon`).
