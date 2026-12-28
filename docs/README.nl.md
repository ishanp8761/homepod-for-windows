# HomePod for Windows

Gratis open-source Windows-app (`HomePodForWindows.exe`) in puur Rust om pc-audio via wifi naar AirPlay/RAOP-luidsprekers te streamen. Geen cloud, geen telemetrie, geen extra runtimes.

🌐 **[Website & Download](https://ishanp8761.github.io/homepod-for-windows/)**

> **Disclaimer:** "Apple", "HomePod" en "AirPlay" zijn handelsmerken van Apple Inc. Onafhankelijk project.

## Snelstart
1. Download `HomePodForWindows.exe` via [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Start de app op hetzelfde wifi-netwerk als je luidspreker.
3. Kies je luidspreker in **Speakers** en klik op **Connect**.

## Compatibiliteit (`v1.5.0`)
- **Ondersteund:** Shairport Sync, AirPort Express, OwnTone en AirPlay 1 (RAOP)-luidsprekers.
- **Beperkt:** Apple HomePod (OS 14–18+) kan RAOP weigeren met `403 Forbidden` (dual AirPlay 2 + 1 met automatische fallback).
- **Functies:** herstel na slaapstand, audioroutering per app en volume-/mediatoetssynchronisatie.

## Licentie
MIT-licentie — zie [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nieuwe functies (DSP, synchronisatie & automatisering)
- **Real-time DSP zonder allocaties**: 5-bands biquad EQ, L/R-balans, Nachtmodus (DRC) en Mid/Side-stereoverbreding.
- **Slimme Voice Ducking**: verlaagt muziek soepel tijdens Zoom-, Teams- of Discord-gesprekken.
- **Adaptieve Wi-Fi-jitterbuffer (100–3000 ms)** en PTP-poortconstanten (UDP 319/320).
- **Zelfherstellende auto-reconnect & auto-standby** (na 30 s stilte), DACP-parser en CLI-opties (`--connect`, `--daemon`).
