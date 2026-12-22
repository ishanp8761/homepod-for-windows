# HomePod for Windows

Лёгкое автономное настольное приложение с открытым исходным кодом для Windows (`HomePodForWindows.exe`), написанное на чистом Rust для беспроводной потоковой передачи системного аудио Windows (Spotify, браузеры, игры, Discord и др.) на колонки AirPlay/RAOP по локальному Wi-Fi.

- **Без облачных зависимостей, телеметрии и рекламы**
- **Без внешних сред выполнения** (без Electron, Node.js, Python и iTunes)
- **Один нативный исполняемый файл Windows** с тёмной/светлой темой Windows 11 и иконкой в системном трее

> **Примечание:** «Apple», «HomePod», «HomePod mini» и «AirPlay» являются товарными знаками Apple Inc. Этот проект является независимым ПО с открытым исходным кодом и **не аффилирован с Apple Inc.**

---

## Совместимость протоколов (AirPlay / RAOP)

Apple **AirPlay 2** использует проприетарное сопряжение/шифрование HomeKit Accessory Protocol (HAP) и аутентификацию FairPlay. **`v1.1.0` реализует стандартный передатчик AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) на чистом Rust.**

| Устройство | Протокол | Статус v1.1.0 | Примечания |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | Поддерживается | Работает через mDNS или ручной IP (`5000`/`7000`). |
| **AirPort Express** / Колонки AirPlay 1 | RAOP (AirPlay 1) | Поддерживается | Работает с ALAC или PCM L16. |
| **OwnTone / Приёмники AirPlay 1** | RAOP (AirPlay 1) | Поддерживается | Стандартное рукопожатие RTSP/RTP/ALAC. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Ограничено** | Современные прошивки могут отклонять RAOP с `403 Forbidden`. |
| **Стереопары HomePod / Мультирум** | AirPlay 2 (PTP + HAP) | Не поддерживается в v1.1.0 | Требуется синхронизация PTP и шифрование HAP. |

---

## Сборка из исходного кода

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Собранный файл находится по пути `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Лицензия

Лицензия MIT — см. [LICENSE](../LICENSE) и [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
