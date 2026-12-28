# HomePod for Windows

Лёгкое автономное настольное приложение с открытым исходным кодом для Windows (`HomePodForWindows.exe`), написанное на чистом Rust для беспроводной потоковой передачи системного аудио Windows (Spotify, браузеры, игры, Discord и др.) на колонки AirPlay/RAOP по локальному Wi-Fi.

🌐 **[Сайт и загрузка](https://ishanp8761.github.io/homepod-for-windows/)**

- **Без облачных зависимостей, телеметрии и рекламы**
- **Без внешних сред выполнения** (без Electron, Node.js, Python и iTunes)
- **Один нативный исполняемый файл Windows** с тёмной/светлой темой Windows 11 и иконкой в системном трее

> **Примечание:** «Apple», «HomePod», «HomePod mini» и «AirPlay» являются товарными знаками Apple Inc. Этот проект является независимым ПО с открытым исходным кодом и **не аффилирован с Apple Inc.**

---

## Быстрый старт (3 шага)

1. Скачайте **`HomePodForWindows.exe`** с [сайта](https://ishanp8761.github.io/homepod-for-windows/) или из [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Дважды щёлкните файл (ПК и колонка должны быть в одной сети Wi-Fi).
3. Выберите колонку во вкладке **Speakers** и нажмите **Connect**.

Нужна помощь? Смотрите [FAQ](FAQ.md).

---

## Совместимость протоколов (AirPlay / RAOP)

Apple **AirPlay 2** использует проприетарное сопряжение/шифрование HomeKit Accessory Protocol (HAP) и аутентификацию FairPlay. **`v1.5.0` реализует стандартный передатчик AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) на чистом Rust.**

| Устройство | Протокол | Статус v1.5.0 | Примечания |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Поддерживается | Работает через mDNS или ручной IP (`5000`/`7000`). |
| **AirPort Express** / Колонки AirPlay 1 | RAOP (AirPlay 1) | Поддерживается | Работает с ALAC или PCM L16. |
| **OwnTone / Приёмники AirPlay 1** | RAOP (AirPlay 1) | Поддерживается | Стандартное рукопожатие RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Ограничено** | Современные прошивки могут отклонять RAOP с `403 Forbidden`. |
| **Стереопары HomePod / Мультирум** | AirPlay 2 (PTP + HAP) | Не поддерживается в v1.5.0 | Требуется синхронизация PTP и шифрование HAP. |

---

## Сборка из исходного кода

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Собранный файл находится по пути `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Лицензия

Лицензия MIT — см. [LICENSE](../LICENSE) и [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

---

> **v1.5.0+ (активно обновляется в течение 2027 года):** Включает двойную архитектуру AirPlay 2 + AirPlay 1 (RAOP) с автоматическим переключением, восстановление после сна/пробуждения, маршрутизацию звука по приложениям, синхронизацию громкости/медиа-клавиш и установщик Windows на 8 языках (EN, ES, FR, DE, RU, HI, ZH-CN, JA).
