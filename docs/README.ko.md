# HomePod for Windows

Wi-Fi로 Windows PC 오디오를 AirPlay/RAOP 스피커에 스트리밍하는 순수 Rust 기반 무료 오픈 소스 앱(`HomePodForWindows.exe`). 클라우드·텔레메트리·추가 런타임 없음.

🌐 **[웹사이트 및 다운로드](https://ishanp8761.github.io/homepod-for-windows/)**

> **면책 조항:** "Apple", "HomePod", "AirPlay"는 Apple Inc.의 상표입니다. 독립 오픈 소스 프로젝트입니다.

## 빠른 시작
1. [Releases](https://github.com/ishanp8761/homepod-for-windows/releases)에서 `HomePodForWindows.exe`를 다운로드합니다.
2. 스피커와 같은 Wi-Fi에서 실행합니다.
3. **Speakers**에서 스피커를 선택하고 **Connect**를 클릭합니다.

## 호환성 (`v1.5.0`)
- **지원:** Shairport Sync, AirPort Express, OwnTone, AirPlay 1 (RAOP) 스피커.
- **제한적:** Apple HomePod (OS 14–18+)는 `403 Forbidden`으로 거부할 수 있습니다(자동 폴백 듀얼 AirPlay 2 + 1).
- **기능:** 절전/복귀 자동 복구, 앱별 오디오 라우팅, 볼륨·미디어 키 동기화.

## 라이선스
MIT 라이선스 — [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## 새로운 기능 (DSP, 동기화 및 자동화)
- **제로 할당 실시간 DSP**: 5밴드 바이쿼드 EQ, L/R 밸런스, 야간 모드(DRC), Mid/Side 스테레오 확장.
- **스마트 보이스 더킹**: Zoom, Teams, Discord 통화 중 음악 볼륨을 부드럽게 줄입니다.
- **적응형 Wi-Fi 지터 버퍼(100–3000 ms)** 및 PTP 포트 상수(UDP 319/320).
- **자가 복구 자동 재연결 및 자동 대기**(30초 무음 시), DACP 파서, CLI 플래그(`--connect`, `--daemon`).

### 버그 수정 및 유지보수 (2026-12-30)
- **IPv6 지원**: `--connect` 및 RAOP/RTSP URI에서 대괄호 형식(`[::1]:5000`) 및 일반 IPv6 주소를 지원합니다.
- **DSP 및 재연결 안정화**: EQ, 야간 모드(DRC), 자동 대기 감지에서 `NaN`/`Inf` 샘플 보호, 보이스 더킹 즉시 반영, 재연결·스피커 전환 시 DSP 설정 유지, 실시간 `jitter_ms` 통계 제공.
- **로그 및 검색 정확도 개선**: IPv6 마스킹 시 UTC 타임스탬프 유지, 엄격한 `RTSP/1.0`/`1.1` 검증, 점(`.`)이 포함된 mDNS 스피커 이름 보존.
- **성능 및 저지연 개선**: 링 버퍼 연속 `memcpy` 복사, 빠른 볼륨 조절 병합으로 끊김 방지, 연결 직후 지연 버퍼 정리, 비정규화(denormal) 방지 DSP/DRC, 재전송 버퍼 재사용, RTP 타이밍 응답(`0x52`/`0x53`), 실시간 `retransmits` 표시.
- **보안 및 기능 강화**: HAP TLV8 및 mDNS(최대 128대) 크기 제한, 휘발성 시크릿 삭제(`write_volatile`), 자동 실행/방화벽 경로 검증, Windows COM(`RPC_E_CHANGED_MODE`) 안전 처리, 전체 CLI(`--connect`, `--minimized`, `--lang`, `--help`), 시작 시 자동 연결, XSS 방지 웹사이트.
