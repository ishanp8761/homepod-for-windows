# HomePod for Windows

App gratuita de código abierto para Windows (`HomePodForWindows.exe`) en Rust puro para transmitir audio del PC por Wi-Fi a altavoces AirPlay/RAOP. Sin nube, sin telemetría y sin programas extra.

🌐 **[Sitio web y Descarga](https://ishanp8761.github.io/homepod-for-windows/)**

> **Aviso:** "Apple", "HomePod" y "AirPlay" son marcas de Apple Inc. Proyecto independiente.

## Inicio rápido
1. Descarga `HomePodForWindows.exe` desde [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Ábrelo en la misma red Wi-Fi que tu altavoz.
3. Elige tu altavoz en **Speakers** y pulsa **Connect**.

## Compatibilidad (`v1.5.0`)
- **Compatible:** Shairport Sync, AirPort Express, OwnTone y altavoces AirPlay 1 (RAOP).
- **Limitado:** Apple HomePod (OS 14–18+) puede rechazar RAOP con `403 Forbidden` (arquitectura dual AirPlay 2 + 1 con respaldo automático).
- **Funciones:** recuperación tras suspensión, enrutamiento de audio por app y sincronización de volumen/teclas multimedia.

## Licencia
Licencia MIT — consulta [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nuevas funciones (DSP, sincronización y automatización)
- **DSP en tiempo real sin asignaciones**: ecualizador biquad de 5 bandas, balance L/R, Modo Noche (DRC) y ampliación estéreo Mid/Side.
- **Atenuación inteligente de voz**: reduce suavemente la música durante llamadas de Zoom, Teams o Discord.
- **Búfer adaptativo Wi-Fi (100–3000 ms)** y constantes de puertos PTP (UDP 319/320).
- **Reconexión automática y modo en espera inteligente** (tras 30 s de silencio), analizador DACP y opciones CLI (`--connect`, `--daemon`).

### Correcciones y mantenimiento (2026-12-30)
- **Soporte IPv6**: direcciones IPv6 entre corchetes (`[::1]:5000`) y directas en `--connect` y en URI RTSP/RAOP.
- **DSP y reconexión más fiables**: protección contra muestras `NaN`/`Inf` en EQ, DRC y detección de silencio, activación inmediata de atenuación de voz, persistencia de ajustes DSP al reconectar o cambiar de altavoz y métrica `jitter_ms` en vivo.
- **Registros y descubrimiento**: conservación de marcas de tiempo UTC al redactar registros IPv6, validación estricta de `RTSP/1.0`/`1.1` y nombres mDNS con puntos intactos.
- **Rendimiento y menor latencia**: copia contigua (`memcpy`) en el búfer circular, fusión de cambios rápidos de volumen sin cortes, limpieza del retraso inicial, DSP/DRC sin números subnormales, reutilización del búfer de retransmisión, respuestas de sincronización RTP (`0x52`/`0x53`) y contador `retransmits` en vivo.
- **Seguridad y funciones**: límites en HAP TLV8 y mDNS (128 dispositivos), borrado volátil de secretos (`write_volatile`), validación estricta de rutas en inicio automático y firewall, manejo seguro de COM (`RPC_E_CHANGED_MODE`), CLI completa (`--connect`, `--minimized`, `--lang`, `--help`), autoconexión al iniciar y sitio web protegido contra XSS.
