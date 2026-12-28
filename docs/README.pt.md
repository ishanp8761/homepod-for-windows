# HomePod for Windows

Um aplicativo desktop leve, de código aberto e independente para Windows (`HomePodForWindows.exe`), escrito em Rust puro para transmitir sem fio o áudio do sistema Windows (Spotify, navegadores, jogos, Discord, etc.) para alto-falantes AirPlay/RAOP via Wi-Fi local.

🌐 **[Site e Download](https://ishanp8761.github.io/homepod-for-windows/)**

- **Sem dependências na nuvem, sem telemetria, sem anúncios**
- **Sem runtimes externos** (sem Electron, Node.js, Python ou iTunes)
- **Binário nativo único para Windows** com tema claro/escuro estilo Windows 11 e ícone na bandeja do sistema

> **Aviso:** "Apple", "HomePod", "HomePod mini" e "AirPlay" são marcas registradas da Apple Inc. Este projeto é um software independente de código aberto e **não é afiliado à Apple Inc.**

---

## Início Rápido (3 passos)

1. Baixe **`HomePodForWindows.exe`** no [site](https://ishanp8761.github.io/homepod-for-windows/) ou em [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Clique duas vezes para abrir (na mesma rede Wi-Fi do seu alto-falante).
3. Escolha seu alto-falante em **Speakers** e clique em **Connect**.

Precisa de ajuda? Veja o [FAQ](FAQ.md).

---

## Compatibilidade de Protocolos (AirPlay / RAOP)

O Apple **AirPlay 2** utiliza emparelhamento/criptografia proprietária HomeKit Accessory Protocol (HAP) e autenticação FairPlay. **`v1.5.0` implementa um transmissor AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) em Rust puro.**

| Dispositivo | Protocolo | Status v1.5.0 | Notas |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Suportado | Funciona via mDNS ou IP manual (`5000`/`7000`). |
| **AirPort Express** / Alto-falantes AirPlay 1 | RAOP (AirPlay 1) | Suportado | Funciona com ALAC ou PCM L16. |
| **OwnTone / Receptores AirPlay 1** | RAOP (AirPlay 1) | Suportado | Handshake padrão RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Limitado** | Firmware moderno pode rejeitar RAOP com `403 Forbidden`. |
| **Pares estéreo HomePod / Multi-room** | AirPlay 2 (PTP + HAP) | Não suportado na v1.5.0 | Requer sincronização PTP e criptografia HAP. |

---

## Compilando a partir do código-fonte

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

O executável compilado fica em `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licença

Licença MIT — veja [LICENSE](../LICENSE) e [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (atualizado ativamente durante 2027):** Inclui arquitetura dupla AirPlay 2 + AirPlay 1 (RAOP) com fallback automático, recuperação de suspensão/retomada, roteamento de áudio por aplicativo, sincronização de volume/teclas de mídia e instalador do Windows em 8 idiomas (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
