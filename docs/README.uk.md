# HomePod for Windows

Легкий, автономний застосунок з відкритим вихідним кодом для Windows (`HomePodForWindows.exe`), написаний на чистому Rust для бездротової потокової передачі системного аудіо Windows (Spotify, браузери, ігри, Discord тощо) на колонки AirPlay/RAOP через локальний Wi-Fi.

🌐 **[Сайт і завантаження](https://ishanp8761.github.io/homepod-for-windows/)**

- **Без хмарних залежностей, телеметрії та реклами**
- **Без зовнішніх середовищ виконання** (без Electron, Node.js, Python і iTunes)
- **Єдиний нативний виконуваний файл Windows** зі світлою/темною темою Windows 11 та інтеграцією в системний трей

> **Примітка:** «Apple», «HomePod», «HomePod mini» і «AirPlay» є торговельними марками Apple Inc. Цей проєкт є незалежним ПЗ з відкритим вихідним кодом і **не пов'язаний з Apple Inc.**

---

## Швидкий старт (3 кроки)

1. Завантажте **`HomePodForWindows.exe`** із [сайту](https://ishanp8761.github.io/homepod-for-windows/) або з [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Двічі клацніть файл (ПК і колонка мають бути в одній мережі Wi-Fi).
3. Виберіть колонку на вкладці **Speakers** і натисніть **Connect**.

Потрібна допомога? Дивіться [FAQ](FAQ.md).

---

## Сумісність протоколів (AirPlay / RAOP)

Apple **AirPlay 2** використовує пропрієтарне сполучення/шифрування HomeKit Accessory Protocol (HAP) і автентифікацію FairPlay. **`v1.5.0` реалізує стандартний передавач AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) на чистому Rust.**

| Пристрій | Протокол | Статус v1.5.0 | Примітки |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Підтримується | Працює через mDNS або ручний IP (`5000`/`7000`). |
| **AirPort Express** / Колонки AirPlay 1 | RAOP (AirPlay 1) | Підтримується | Працює з ALAC або PCM L16. |
| **OwnTone / Приймачі AirPlay 1** | RAOP (AirPlay 1) | Підтримується | Стандартне рукостискання RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Обмежено** | Сучасна прошивка може відхиляти RAOP з `403 Forbidden`. |
| **Стереопари HomePod / Мультирум** | AirPlay 2 (PTP + HAP) | Не підтримується в v1.5.0 | Потрібна синхронізація PTP і шифрування HAP. |

---

## Збірка з вихідного коду

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Зібраний файл знаходиться за шляхом `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Ліцензія

Ліцензія MIT — див. [LICENSE](../LICENSE) та [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (активно оновлюється протягом 2027 року):** Містить подвійну архітектуру AirPlay 2 + AirPlay 1 (RAOP) з автоматичним перемиканням, відновлення після сну/пробудження, маршрутизацію аудіо для окремих програм, синхронізацію гучності/медіаклавіш та інсталятор Windows 8 мовами (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
