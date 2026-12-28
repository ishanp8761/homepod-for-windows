# HomePod for Windows

Un'applicazione desktop leggera, open source e autonoma per Windows (`HomePodForWindows.exe`), scritta in puro Rust per trasmettere in modalità wireless l'audio di sistema Windows (Spotify, browser, giochi, Discord, ecc.) agli altoparlanti AirPlay/RAOP tramite Wi-Fi locale.

🌐 **[Sito web e Download](https://ishanp8761.github.io/homepod-for-windows/)**

- **Zero dipendenze cloud, zero telemetria, zero pubblicità**
- **Nessun runtime esterno** (senza Electron, Node.js, Python o iTunes)
- **Un singolo binario nativo per Windows** con tema chiaro/scuro in stile Windows 11 e icona nell'area di notifica

> **Avviso:** "Apple", "HomePod", "HomePod mini" e "AirPlay" sono marchi di Apple Inc. Questo progetto è software open source indipendente e **non è affiliato ad Apple Inc.**

---

## Avvio rapido (3 passaggi)

1. Scarica **`HomePodForWindows.exe`** dal [sito web](https://ishanp8761.github.io/homepod-for-windows/) o da [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Fai doppio clic sul file (sulla stessa rete Wi-Fi dell'altoparlante).
3. Scegli il tuo altoparlante in **Speakers** e clicca **Connect**.

Hai bisogno di aiuto? Leggi le [FAQ](FAQ.md).

---

## Compatibilità dei protocolli (AirPlay / RAOP)

Apple **AirPlay 2** utilizza pairing/crittografia proprietaria HomeKit Accessory Protocol (HAP) e autenticazione FairPlay. **`v1.5.0` implementa un trasmettitore AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) in puro Rust.**

| Dispositivo | Protocollo | Stato v1.5.0 | Note |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Supportato | Funziona via mDNS o IP manuale (`5000`/`7000`). |
| **AirPort Express** / Altoparlanti AirPlay 1 | RAOP (AirPlay 1) | Supportato | Compatibile con ALAC o PCM L16. |
| **OwnTone / Ricevitori AirPlay 1** | RAOP (AirPlay 1) | Supportato | Handshake standard RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Limitato** | Il firmware moderno può rifiutare RAOP con `403 Forbidden`. |
| **Coppie stereo HomePod / Multi-room** | AirPlay 2 (PTP + HAP) | Non supportato in v1.5.0 | Richiede sincronizzazione PTP e crittografia HAP. |

---

## Compilazione dal codice sorgente

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Il binario compilato si trova in `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licenza

Licenza MIT — vedi [LICENSE](../LICENSE) e [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (aggiornato attivamente per tutto il 2027):** Include l'architettura doppia AirPlay 2 + AirPlay 1 (RAOP) con fallback automatico, ripristino da sospensione/riattivazione, routing audio per app, sincronizzazione volume/tasti multimediali e installer Windows in 8 lingue (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
