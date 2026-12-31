# HomePod for Windows

Gratis open-source Windows-app (`HomePodForWindows.exe`) i ren Rust för att strömma PC-ljud via Wi-Fi till AirPlay/RAOP-högtalare. Inget moln, ingen telemetri, inga extra program.

🌐 **[Webbplats & Nedladdning](https://ishanp8761.github.io/homepod-for-windows/)**

> **Ansvarsfriskrivning:** "Apple", "HomePod" och "AirPlay" är varumärken som tillhör Apple Inc. Oberoende projekt.

## Snabbstart
1. Ladda ner `HomePodForWindows.exe` från [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Kör den på samma Wi-Fi-nätverk som högtalaren.
3. Välj högtalare under **Speakers** och klicka på **Connect**.

## Kompatibilitet (`v1.5.0`)
- **Stöds:** Shairport Sync, AirPort Express, OwnTone och AirPlay 1 (RAOP)-högtalare.
- **Begränsat:** Apple HomePod (OS 14–18+) kan avvisa RAOP med `403 Forbidden` (dubbel AirPlay 2 + 1 med automatisk fallback).
- **Funktioner:** återställning efter vila, app-ljuddirigering och synkning av volym/mediatangenter.

## Licens
MIT-licens — se [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nya funktioner (DSP, synk & automatisering)
- **Realtids-DSP utan allokeringar**: 5-bands biquad-EQ, L/R-balans, Nattläge (DRC) och Mid/Side-stereobreddning.
- **Smart Voice Ducking**: sänker musiken mjukt under Zoom-, Teams- eller Discord-samtal.
- **Adaptiv Wi-Fi-jitterbuffert (100–3000 ms)** och PTP-portkonstanter (UDP 319/320).
- **Självläkande auto-återanslutning & auto-standby** (efter 30 s tystnad), DACP-parser och CLI-flaggor (`--connect`, `--daemon`).

### Buggfixar & underhåll (2026-12-30)
- **IPv6-stöd**: hakparentes- (`[::1]:5000`) och direkta IPv6-adresser i `--connect` samt RAOP/RTSP-URI:er.
- **Stabilare DSP & återanslutning**: skydd mot `NaN`/`Inf`-samplingar i EQ, DRC och auto-standby, direkt aktivering av Voice Ducking, bibehållna DSP-inställningar vid återanslutning/högtalarbyte och live `jitter_ms`.
- **Bättre loggar & upptäckt**: UTC-tidsstämplar bevaras vid IPv6-maskering, strikt `RTSP/1.0`/`1.1`-kontroll och punkter i mDNS-högtalarnamn bevaras.
- **Prestanda & lägre latens**: sammanhängande `memcpy` i ringbufferten, sammanslagning av snabba volymändringar utan hack, rensning av startfördröjning, denormal-fri DSP/DRC, återanvända retransmit-buffertar, RTP-timing-svar (`0x52`/`0x53`) och live `retransmits`-räknare.
- **Säkerhet & funktioner**: gränser för HAP TLV8 och mDNS (128 enheter), volatil nollställning av hemligheter (`write_volatile`), validerade autostart-/brandväggssökvägar, säker Windows COM (`RPC_E_CHANGED_MODE`), fullständig CLI (`--connect`, `--minimized`, `--lang`, `--help`), auto-anslutning vid start och XSS-säker webbplats.
