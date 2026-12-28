# HomePod for Windows

Une application de bureau Windows légère, open source et autonome (`HomePodForWindows.exe`), écrite en Rust pur, pour diffuser sans fil l'audio système Windows (Spotify, navigateurs, jeux, Discord, etc.) vers des enceintes AirPlay/RAOP via Wi-Fi local.

🌐 **[Site web et Téléchargement](https://ishanp8761.github.io/homepod-for-windows/)**

- **Zéro dépendance cloud, zéro télémétrie, zéro publicité**
- **Aucun runtime externe** (ni Electron, ni Node.js, ni Python, ni iTunes)
- **Binaire Windows natif unique** avec thème clair/sombre Windows 11 et intégration dans la zone de notification

> **Avis :** « Apple », « HomePod », « HomePod mini » et « AirPlay » sont des marques déposées d'Apple Inc. Ce projet est un logiciel open source indépendant et **n'est pas affilié à Apple Inc.**

---

## Démarrage rapide (3 étapes)

1. Téléchargez **`HomePodForWindows.exe`** depuis le [site web](https://ishanp8761.github.io/homepod-for-windows/) ou [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Double-cliquez dessus (sur le même réseau Wi-Fi que votre enceinte).
3. Choisissez votre enceinte dans **Speakers** et cliquez sur **Connect**.

Besoin d'aide ? Consultez la [FAQ](FAQ.md).

---

## Compatibilité des protocoles (AirPlay / RAOP)

Apple **AirPlay 2** utilise l'appairage/chiffrement propriétaire HomeKit Accessory Protocol (HAP) et l'authentification FairPlay. **`v1.5.0` implémente un émetteur AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) en Rust pur.**

| Appareil | Protocole | État v1.5.0 | Notes |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Pris en charge | Fonctionne via mDNS ou IP manuelle (`5000`/`7000`). |
| **AirPort Express** / Enceintes AirPlay 1 | RAOP (AirPlay 1) | Pris en charge | Compatible ALAC ou PCM L16. |
| **OwnTone / Récepteurs AirPlay 1** | RAOP (AirPlay 1) | Pris en charge | Handshake standard RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Limité** | Le firmware récent peut rejeter RAOP avec `403 Forbidden`. |
| **Paires stéréo HomePod / Multiroom** | AirPlay 2 (PTP + HAP) | Non pris en charge en v1.5.0 | Requiert PTP et chiffrement HAP. |

---

## Compilation depuis les sources

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Le binaire compilé se trouve dans `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Licence

Licence MIT — voir [LICENSE](../LICENSE) et [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (maintenu activement tout au long de 2027) :** Inclut l’architecture double AirPlay 2 + AirPlay 1 (RAOP) avec bascule automatique, la reprise après veille/réveil, le routage audio par application, la synchronisation du volume/touches multimédias et l’installateur Windows en 8 langues (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
