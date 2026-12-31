# HomePod for Windows

Bezplatná open-source aplikace pro Windows (`HomePodForWindows.exe`) v čistém Rustu pro bezdrátové streamování zvuku přes Wi-Fi do reproduktorů AirPlay/RAOP. Bez cloudu, telemetrie i externích závislostí.

🌐 **[Web & Stažení](https://ishanp8761.github.io/homepod-for-windows/)**

> **Prohlášení:** „Apple“, „HomePod“ a „AirPlay“ jsou ochranné známky společnosti Apple Inc. Nezávislý projekt.

## Rychlý start
1. Stáhněte `HomePodForWindows.exe` z [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Spusťte jej na stejné Wi-Fi síti jako reproduktor.
3. Vyberte reproduktor v **Speakers** a klikněte **Connect**.

## Kompatibilita (`v1.5.0`)
- **Podporováno:** Shairport Sync, AirPort Express, OwnTone a reproduktory AirPlay 1 (RAOP).
- **Omezeno:** Apple HomePod (OS 14–18+) může odmítnout RAOP chybou `403 Forbidden` (duální AirPlay 2 + 1 s automatickým fallbackem).
- **Funkce:** obnova po spánku/probuzení, směrování zvuku pro jednotlivé aplikace a synchronizace hlasitosti/médií.

## Licence
Licence MIT — viz [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nové funkce (DSP, synchronizace a automatizace)
- **Real-time DSP bez alokací**: 5pásmový biquad EQ, vyvážení L/R, noční režim (DRC) a rozšíření sterea (Mid/Side).
- **Chytré ztišení při hovoru**: plynulé ztišení hudby při aktivitě Zoom, Teams nebo Discord.
- **Adaptivní vyrovnávací paměť (100–3000 ms)** a konstanty portů PTP (UDP 319/320).
- **Automatické znovupřipojení a úsporný režim** (po 30 s ticha), parser DACP a CLI režim (`--connect`, `--daemon`).

### Opravy a údržba (2026-12-30)
- **Podpora IPv6**: podpora adres IPv6 (v hranatých závorkách i bez nich) v `--connect` a při sestavování RAOP/RTSP URI.
- **Stabilnější DSP a znovupřipojení**: ochrana EQ, nočního režimu (DRC) a detekce ticha před hodnotami `NaN`/`Inf`, okamžité uplatnění `VoiceDucking`, zachování nastavení DSP při opětovném připojení i přepnutí reproduktoru a živý ukazatel `jitter_ms`.
- **Přesnější logy a zjišťování**: zachování časových značek UTC při anonymizaci IPv6 logů, striktní kontrola `RTSP/1.0`/`1.1` a zachování teček v názvech mDNS reproduktorů.
- **Výkon a nižší latence**: blokové kopírování kruhového bufferu (`memcpy`), slučování rychlých změn hlasitosti bez zasekávání, vyčištění počátečního zpoždění, DSP/DRC bez denormálních čísel, opakované použití bufferu přenosů, odpovědi na RTP časování (`0x52`/`0x53`) a živý čítač `retransmits`.
- **Bezpečnost a funkce**: limity HAP TLV8 a mDNS (128 zařízení), bezpečné mazání tajemství (`write_volatile`), ověřování cest autostartu/firewallu, bezpečná obsluha Windows COM (`RPC_E_CHANGED_MODE`), plné CLI (`--connect`, `--minimized`, `--lang`, `--help`), auto-připojení při startu a ochrana webu před XSS.
