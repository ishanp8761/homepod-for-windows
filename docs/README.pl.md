# HomePod for Windows

Darmowa aplikacja open source dla Windows (`HomePodForWindows.exe`) w czystym Rust do przesyłania dźwięku z PC przez Wi-Fi na głośniki AirPlay/RAOP. Zero chmury, telemetrii i dodatkowych programów.

🌐 **[Strona i pobieranie](https://ishanp8761.github.io/homepod-for-windows/)**

> **Zastrzeżenie:** „Apple”, „HomePod” i „AirPlay” są znakami towarowymi Apple Inc. Niezależny projekt.

## Szybki start
1. Pobierz `HomePodForWindows.exe` z [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Uruchom w tej samej sieci Wi-Fi co głośnik.
3. Wybierz głośnik w **Speakers** i kliknij **Connect**.

## Zgodność (`v1.5.0`)
- **Obsługiwane:** Shairport Sync, AirPort Express, OwnTone i głośniki AirPlay 1 (RAOP).
- **Ograniczone:** Apple HomePod (OS 14–18+) może odrzucać RAOP błędem `403 Forbidden` (podwójna architektura AirPlay 2 + 1 z automatycznym fallbackiem).
- **Funkcje:** odzyskiwanie po uśpieniu, routing audio per aplikacja i synchronizacja głośności/klawiszy multimedialnych.

## Licencja
Licencja MIT — zobacz [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## Nowe funkcje (DSP, synchronizacja i automatyzacja)
- **DSP czasu rzeczywistego bez alokacji**: 5-pasmowy EQ biquad, balans L/R, Tryb Nocny (DRC) i poszerzenie stereo Mid/Side.
- **Inteligentne wyciszanie głosu**: płynnie ścisza muzykę podczas rozmów Zoom, Teams lub Discord.
- **Adaptacyjny bufor jittera Wi-Fi (100–3000 ms)** oraz stałe portów PTP (UDP 319/320).
- **Automatyczne ponowne łączenie i tryb czuwania** (po 30 s ciszy), parser DACP i flagi CLI (`--connect`, `--daemon`).

### Poprawki błędów i konserwacja (2026-12-30)
- **Obsługa IPv6**: adresy IPv6 w nawiasach kwadratowych (`[::1]:5000`) i bez nich w `--connect` oraz URI RAOP/RTSP.
- **Stabilniejsze DSP i ponowne łączenie**: ochrona EQ, DRC i wykrywania ciszy przed próbkami `NaN`/`Inf`, natychmiastowe działanie wyciszania głosu, zachowanie ustawień DSP po ponownym połączeniu/zmianie głośnika i bieżąca wartość `jitter_ms`.
- **Dokładniejsze logi i wykrywanie**: zachowanie znaczników czasu UTC przy anonimizacji IPv6, ścisła weryfikacja `RTSP/1.0`/`1.1` oraz zachowanie kropek w nazwach głośników mDNS.
- **Wydajność i niższe opóźnienia**: ciągłe kopiowanie `memcpy` w buforze kołowym, łączenie szybkich zmian głośności bez przycięć, czyszczenie bufora startowego, DSP/DRC bez liczb zdenormalizowanych, ponowne użycie bufora retransmisji, odpowiedzi RTP timing (`0x52`/`0x53`) i licznik `retransmits` na żywo.
- **Bezpieczeństwo i funkcje**: limity HAP TLV8 i mDNS (128 urządzeń), pewne zerowanie sekretów (`write_volatile`), walidacja ścieżek autostartu/zapory, obsługa Windows COM (`RPC_E_CHANGED_MODE`), pełne CLI (`--connect`, `--minimized`, `--lang`, `--help`), auto-łączenie przy starcie i strona odporna na XSS.
