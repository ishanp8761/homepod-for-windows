# HomePod for Windows

Una aplicación de escritorio ligera, de código abierto e independiente para Windows (`HomePodForWindows.exe`), escrita en Rust puro para transmitir de forma inalámbrica el audio del sistema de Windows (Spotify, navegadores, juegos, Discord, etc.) a altavoces AirPlay/RAOP a través de Wi-Fi local.

🌐 **[Sitio web y Descarga](https://ishanp8761.github.io/homepod-for-windows/)**

- **Sin dependencias en la nube, sin telemetría, sin anuncios**
- **Sin entornos de ejecución externos** (sin Electron, Node.js, Python ni iTunes)
- **Un único binario nativo independiente de Windows** con interfaz clara/oscura estilo Windows 11 e integración en la bandeja del sistema

> **Aviso:** "Apple", "HomePod", "HomePod mini" y "AirPlay" son marcas comerciales de Apple Inc. Este proyecto es software independiente de código abierto y **no está afiliado ni respaldado por Apple Inc.**

---

## Inicio rápido (3 pasos)

1. Descarga **`HomePodForWindows.exe`** desde el [sitio web](https://ishanp8761.github.io/homepod-for-windows/) o [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Haz doble clic (en la misma red Wi-Fi que tu altavoz).
3. Elige tu altavoz en **Speakers** y pulsa **Connect**.

¿Necesitas ayuda? Consulta las [FAQ](FAQ.md).

---

## Compatibilidad de Protocolos (AirPlay / RAOP)

Apple **AirPlay 2** utiliza emparejamiento/cifrado propietario HomeKit Accessory Protocol (HAP) y autenticación FairPlay. **`v1.5.0` implementa un emisor AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) en Rust puro**, sin simular AirPlay 2 ni inventar criptografía.

| Dispositivo | Protocolo | Estado v1.5.0 | Notas |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Compatible | Funciona directamente vía mDNS o IP manual (`5000`/`7000`). |
| **AirPort Express** / Altavoces AirPlay 1 | RAOP (AirPlay 1) | Compatible | Funciona con ALAC o PCM L16. |
| **OwnTone / Receptores AirPlay 1** | RAOP (AirPlay 1) | Compatible | Handshake estándar RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Limitado / Requiere autenticación** | El firmware moderno puede rechazar RAOP con `403 Forbidden`. |
| **Pares estéreo HomePod / Multi-habitación** | AirPlay 2 (PTP + HAP) | No compatible en v1.5.0 | Requiere sincronización PTP y cifrado HAP. |

---

## Compilación desde el código fuente

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

El binario compilado se encuentra en `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licencia

Licencia MIT — consulta [LICENSE](../LICENSE) y [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (mantenimiento activo durante 2027):** Incluye arquitectura dual AirPlay 2 + AirPlay 1 (RAOP) con respaldo automático, recuperación tras suspensión/reactivación, enrutamiento de audio por aplicación, sincronización de volumen/teclas multimedia e instalador de Windows en 8 idiomas (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
