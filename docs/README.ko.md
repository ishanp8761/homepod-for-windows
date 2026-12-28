# HomePod for Windows

로컬 Wi-Fi를 통해 Windows PC 시스템 오디오(Spotify, 브라우저, 게임, Discord 등)를 AirPlay/RAOP 스피커로 무선 스트리밍하는 순수 Rust 기반의 경량 오픈 소스 Windows 데스크톱 앱(`HomePodForWindows.exe`)입니다.

🌐 **[웹사이트 및 다운로드](https://ishanp8761.github.io/homepod-for-windows/)**

- **클라우드 의존성 없음, 원격 분석(텔레메트리) 없음, 광고 없음**
- **외부 런타임 불필요** (Electron, Node.js, Python, iTunes 불필요)
- **단일 네이티브 Windows 바이너리** (Windows 11 스타일 라이트/다크 테마 및 시스템 트레이 통합)

> **면책 조항:** "Apple", "HomePod", "HomePod mini" 및 "AirPlay"는 Apple Inc.의 상표입니다. 이 프로젝트는 독립적인 오픈 소스 소프트웨어이며 **Apple Inc.와 제휴하지 않았습니다.**

---

## 빠른 시작 (3단계)

1. [웹사이트](https://ishanp8761.github.io/homepod-for-windows/) 또는 [Releases](https://github.com/ishanp8761/homepod-for-windows/releases)에서 **`HomePodForWindows.exe`**를 다운로드하세요.
2. 스피커와 같은 Wi-Fi 네트워크에서 파일을 더블 클릭해 실행하세요.
3. **Speakers** 탭에서 스피커를 선택하고 **Connect**를 클릭하세요.

도움이 필요하면 [FAQ](FAQ.md)를 참고하세요.

---

## 프로토콜 호환성 (AirPlay / RAOP)

Apple **AirPlay 2**는 독점적인 HomeKit Accessory Protocol(HAP) 페어링/암호화 및 FairPlay 인증을 사용합니다. **`v1.1.0`은 순수 Rust로 표준 AirPlay 1 / RAOP(RTSP + RTP/UDP + ALAC/PCM) 송신기를 구현합니다.**

| 기기 | 프로토콜 | v1.1.0 상태 | 비고 |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | 지원 | mDNS 또는 수동 IP(`5000`/`7000`)로 작동. |
| **AirPort Express** / AirPlay 1 스피커 | RAOP (AirPlay 1) | 지원 | ALAC 또는 PCM L16 지원. |
| **OwnTone / AirPlay 1 수신기** | RAOP (AirPlay 1) | 지원 | 표준 RTSP/RTP/ALAC 핸드셰이크. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **제한적** | 최신 펌웨어는 `403 Forbidden`으로 거부할 수 있음. |
| **HomePod 스테레오 페어 / 멀티룸** | AirPlay 2 (PTP + HAP) | v1.1.0 미지원 | PTP 동기화 및 HAP 암호화 필요. |

---

## 소스에서 빌드

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

컴파일된 바이너리는 `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`에 생성됩니다.

## 라이선스

MIT 라이선스 — [LICENSE](../LICENSE) 및 [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)를 참조하세요.

---

> **v1.5.0+ (2027년 내내 지속 업데이트):** 자동 폴백을 지원하는 듀얼 AirPlay 2 + AirPlay 1 (RAOP) 아키텍처, 절전/복귀 자동 복구, 앱별 오디오 라우팅, 볼륨/미디어 키 동기화 및 8개 언어(EN, ES, FR, DE, RU, HI, ZH-CN, JA) Windows 설치 프로그램이 포함되었습니다.
