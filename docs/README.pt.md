# HomePod for Windows

App gratuito de código aberto para Windows (`HomePodForWindows.exe`) em Rust puro para transmitir áudio do PC via Wi-Fi para alto-falantes AirPlay/RAOP. Sem nuvem, telemetria ou programas extras.

🌐 **[Site e Download](https://ishanp8761.github.io/homepod-for-windows/)**

> **Aviso:** "Apple", "HomePod" e "AirPlay" são marcas registradas da Apple Inc. Projeto independente.

## Início rápido
1. Baixe `HomePodForWindows.exe` em [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Abra na mesma rede Wi-Fi do alto-falante.
3. Escolha o alto-falante em **Speakers** e clique em **Connect**.

## Compatibilidade (`v1.5.0`)
- **Suportados:** Shairport Sync, AirPort Express, OwnTone e alto-falantes AirPlay 1 (RAOP).
- **Limitado:** Apple HomePod (OS 14–18+) pode rejeitar RAOP com `403 Forbidden` (arquitetura dupla AirPlay 2 + 1 com fallback automático).
- **Recursos:** recuperação de suspensão, roteamento de áudio por app e sincronização de volume/teclas de mídia.

## Licença
Licença MIT — veja [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Novos recursos (DSP, sincronização e automação)
- **DSP em tempo real sem alocações**: equalizador biquad de 5 bandas, balanço E/D, Modo Noturno (DRC) e alargamento estéreo Mid/Side.
- **Atenuação inteligente de voz**: reduz suavemente a música durante chamadas do Zoom, Teams ou Discord.
- **Buffer adaptativo Wi-Fi (100–3000 ms)** e constantes de portas PTP (UDP 319/320).
- **Reconexão automática e standby inteligente** (após 30 s de silêncio), parser DACP e opções CLI (`--connect`, `--daemon`).

### Correções e manutenção (2026-12-30)
- **Suporte a IPv6**: endereços IPv6 entre colchetes (`[::1]:5000`) e diretos em `--connect` e em URIs RTSP/RAOP.
- **DSP e reconexão mais estáveis**: proteção contra amostras `NaN`/`Inf` em EQ, DRC e espera automática, ativação imediata da atenuação de voz, preservação dos ajustes DSP ao reconectar/trocar alto-falante e `jitter_ms` em tempo real.
- **Logs e descoberta**: timestamps UTC preservados ao ocultar IPv6 nos logs, validação estrita de `RTSP/1.0`/`1.1` e nomes mDNS com pontos mantidos.
- **Desempenho e menor latência**: cópia contígua (`memcpy`) no buffer circular, agrupamento de ajustes rápidos de volume sem engasgos, limpeza do atraso inicial, DSP/DRC sem subnormais, reutilização do buffer de retransmissão, respostas de temporização RTP (`0x52`/`0x53`) e contador `retransmits` ao vivo.
- **Segurança e recursos**: limites em HAP TLV8 e mDNS (128 dispositivos), limpeza volátil de segredos (`write_volatile`), validação de caminhos de inicialização/firewall, tratamento seguro de COM (`RPC_E_CHANGED_MODE`), CLI completa (`--connect`, `--minimized`, `--lang`, `--help`), conexão automática ao iniciar e site protegido contra XSS.
