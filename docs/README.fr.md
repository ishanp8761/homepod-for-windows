# HomePod for Windows

Application Windows gratuite et open source (`HomePodForWindows.exe`) en Rust pur pour diffuser l'audio du PC en Wi-Fi vers des enceintes AirPlay/RAOP. Zéro cloud, zéro télémétrie, zéro logiciel supplémentaire.

🌐 **[Site web et Téléchargement](https://ishanp8761.github.io/homepod-for-windows/)**

> **Avis :** « Apple », « HomePod » et « AirPlay » sont des marques d'Apple Inc. Projet indépendant.

## Démarrage rapide
1. Téléchargez `HomePodForWindows.exe` depuis [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Lancez-le sur le même Wi-Fi que votre enceinte.
3. Choisissez votre enceinte dans **Speakers** et cliquez sur **Connect**.

## Compatibilité (`v1.5.0`)
- **Pris en charge :** Shairport Sync, AirPort Express, OwnTone et enceintes AirPlay 1 (RAOP).
- **Limité :** Apple HomePod (OS 14–18+) peut rejeter RAOP avec `403 Forbidden` (double architecture AirPlay 2 + 1 avec bascule automatique).
- **Fonctions :** reprise après veille/réveil, routage audio par application et synchronisation volume/touches multimédias.

## Licence
Licence MIT — voir [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nouvelles fonctionnalités (DSP, synchronisation et automatisation)
- **DSP temps réel sans allocation** : égaliseur biquad 5 bandes, balance G/D, mode Nuit (DRC) et élargissement stéréo Mid/Side.
- **Atténuation vocale intelligente** : baisse automatiquement la musique pendant les appels Zoom, Teams ou Discord.
- **Tampon adaptatif Wi-Fi (100–3000 ms)** et constantes de ports PTP (UDP 319/320).
- **Reconnexion automatique et veille intelligente** (après 30 s de silence), analyseur DACP et options CLI (`--connect`, `--daemon`).

### Correctifs et maintenance (2026-12-30)
- **Prise en charge IPv6** : adresses IPv6 entre crochets (`[::1]:5000`) et directes dans `--connect` et les URI RTSP/RAOP.
- **DSP et reconnexion fiabilisés** : protection contre les échantillons `NaN`/`Inf` (EQ, mode Nuit DRC, veille auto), activation immédiate de l’atténuation vocale, maintien des réglages DSP lors des reconnexions/changements d’enceinte et suivi `jitter_ms` en direct.
- **Journaux et découverte** : conservation des horodatages UTC lors de la rédaction IPv6, validation stricte de `RTSP/1.0`/`1.1` et préservation des points dans les noms mDNS.
- **Performance et latence réduite** : copie contiguë (`memcpy`) du tampon circulaire, fusion des changements rapides de volume sans coupures, purge du retard au démarrage, DSP/DRC sans dénormaux, réutilisation du tampon de retransmission, réponses de synchronisation RTP (`0x52`/`0x53`) et compteur `retransmits` en direct.
- **Sécurité et fonctionnalités** : limites HAP TLV8 et mDNS (128 appareils), effacement volatile des secrets (`write_volatile`), chemins autostart/pare-feu durcis, gestion COM sécurisée (`RPC_E_CHANGED_MODE`), CLI complète (`--connect`, `--minimized`, `--lang`, `--help`), reconnexion au lancement et site web protégé contre XSS.
