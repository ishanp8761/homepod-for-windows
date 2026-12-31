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

### Correzioni e manutenzione (2026-12-30)
- **Supporto IPv6**: indirizzi IPv6 tra parentesi quadre (`[::1]:5000`) e diretti in `--connect` e negli URI RTSP/RAOP.
- **DSP e riconnessione più affidabili**: protezione contro campioni `NaN`/`Inf` in EQ, DRC e standby automatico, attivazione immediata di Voice Ducking, impostazioni DSP mantenute durante riconnessioni/cambio altoparlante e valore `jitter_ms` in tempo reale.
- **Log e scoperta**: timestamp UTC preservati nella redazione IPv6 dei log, controllo rigoroso di `RTSP/1.0`/`1.1` e nomi mDNS con punti mantenuti intatti.
- **Prestazioni e bassa latenza**: copia contigua (`memcpy`) nel ring buffer, accorpamento delle variazioni rapide di volume senza scatti, svuotamento del ritardo iniziale, DSP/DRC privo di denormali, riutilizzo dei buffer di ritrasmissione, risposte RTP timing (`0x52`/`0x53`) e contatore `retransmits` in tempo reale.
- **Sicurezza e funzionalità**: limiti su HAP TLV8 e mDNS (128 dispositivi), azzeramento volatile dei segreti (`write_volatile`), percorsi autostart/firewall validati, gestione sicura di Windows COM (`RPC_E_CHANGED_MODE`), CLI completa (`--connect`, `--minimized`, `--lang`, `--help`), connessione automatica all'avvio e sito web protetto da XSS.
