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

### Bugfixes & onderhoud (2026-12-30)
- **IPv6-ondersteuning**: ondersteuning voor IPv6-adressen tussen haakjes (`[::1]:5000`) en directe adressen in `--connect` en RAOP/RTSP-URI’s.
- **Stabielere DSP & reconnect**: bescherming tegen `NaN`/`Inf`-samples in EQ, DRC en auto-standby, directe activatie van Voice Ducking, behoud van DSP-instellingen bij herverbinden/luidsprekerwissel en live `jitter_ms`.
- **Schone logs & detectie**: UTC-tijdstempels blijven behouden bij IPv6-redactie, strikte `RTSP/1.0`/`1.1`-validatie en punten in mDNS-luidsprekernamen blijven intact.
- **Prestaties & lagere latentie**: aaneengesloten `memcpy`-kopie in de ringbuffer, samenvoegen van snelle volumewijzigingen zonder haperingen, opschonen van startvertraging, denormal-vrije DSP/DRC, herbruikbare retransmit-slots, RTP-timingantwoorden (`0x52`/`0x53`) en live `retransmits`-teller.
- **Beveiliging & functies**: limieten op HAP TLV8 en mDNS (128 apparaten), vluchtig wissen van geheimen (`write_volatile`), gevalideerde autostart-/firewallpaden, veilige Windows COM-afhandeling (`RPC_E_CHANGED_MODE`), volledige CLI (`--connect`, `--minimized`, `--lang`, `--help`), automatisch verbinden bij opstarten en XSS-veilige website.
