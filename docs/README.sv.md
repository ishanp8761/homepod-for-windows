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
