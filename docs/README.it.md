# HomePod for Windows

App Windows gratuita e open source (`HomePodForWindows.exe`) in puro Rust per trasmettere l'audio del PC via Wi-Fi agli altoparlanti AirPlay/RAOP. Zero cloud, zero telemetria, zero software extra.

🌐 **[Sito web e Download](https://ishanp8761.github.io/homepod-for-windows/)**

> **Avviso:** "Apple", "HomePod" e "AirPlay" sono marchi di Apple Inc. Progetto indipendente.

## Avvio rapido
1. Scarica `HomePodForWindows.exe` da [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Aprilo sulla stessa rete Wi-Fi dell'altoparlante.
3. Scegli l'altoparlante in **Speakers** e clicca **Connect**.

## Compatibilità (`v1.5.0`)
- **Supportati:** Shairport Sync, AirPort Express, OwnTone e altoparlanti AirPlay 1 (RAOP).
- **Limitato:** Apple HomePod (OS 14–18+) può rifiutare RAOP con `403 Forbidden` (doppia architettura AirPlay 2 + 1 con fallback automatico).
- **Funzioni:** ripristino da sospensione, routing audio per app e sincronizzazione volume/tasti multimediali.

## Licenza
Licenza MIT — vedi [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nuove funzionalità (DSP, sincronizzazione e automazione)
- **DSP in tempo reale zero-allocazioni**: equalizzatore biquad a 5 bande, bilanciamento L/R, Modalità Notte (DRC) e ampliamento stereo Mid/Side.
- **Voice Ducking intelligente**: abbassa dolcemente la musica durante le chiamate Zoom, Teams o Discord.
- **Buffer jitter Wi-Fi adattivo (100–3000 ms)** e costanti delle porte PTP (UDP 319/320).
- **Riconnessione automatica e standby intelligente** (dopo 30 s di silenzio), parser DACP e flag CLI (`--connect`, `--daemon`).
