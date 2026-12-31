# HomePod for Windows

Wi-Fi 経由で Windows PC の音声を AirPlay/RAOP スピーカーに送信する、純 Rust 製の無料オープンソースアプリ（`HomePodForWindows.exe`）。クラウド・テレメトリ・追加ソフト不要。

🌐 **[公式サイト・ダウンロード](https://ishanp8761.github.io/homepod-for-windows/)**

> **免責事項：**「Apple」「HomePod」「AirPlay」は Apple Inc. の商標です。本プロジェクトは独立したオープンソースです。

## クイックスタート
1. [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) から `HomePodForWindows.exe` をダウンロードします。
2. スピーカーと同じ Wi-Fi で起動します。
3. **Speakers** でスピーカーを選び、**Connect** をクリックします。

## 互換性 (`v1.5.0`)
- **対応：** Shairport Sync、AirPort Express、OwnTone、AirPlay 1 (RAOP) スピーカー。
- **制限あり：** Apple HomePod (OS 14–18+) は `403 Forbidden` で拒否する場合があります（自動フォールバック付きデュアル AirPlay 2 + 1）。
- **機能：** スリープ復帰リカバリー、アプリ別音声ルーティング、音量・メディアキー同期。

## ライセンス
MIT ライセンス — [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## 新機能（DSP・同期・自動化）
- **ゼロアロケーション・リアルタイム DSP**: 5バンド Biquad EQ、L/R バランス、ナイトモード（DRC）、Mid/Side ステレオ拡張。
- **スマートボイスダッキング**: Zoom / Teams / Discord の通話中に音量を自動でスムーズに下げます。
- **アダプティブ Wi-Fi ジッターバッファ（100–3000 ms）** および PTP ポート定数（UDP 319/320）。
- **自己回復オート再接続・オートスタンバイ**（30秒無音で自動待機）、DACP パーサー、CLI フラグ（`--connect`, `--daemon`）。

### バグ修正・メンテナンス (2026-12-30)
- **IPv6 対応**: `--connect` および RAOP/RTSP URI でブラケット付き（`[::1]:5000`）および生 IPv6 アドレスに対応。
- **DSP・再接続の安定化**: EQ・ナイトモード DRC・自動スタンバイの `NaN`/`Inf` 保護、ボイスダッキングの即時反映、再接続やスピーカー切替時の DSP 設定保持、`jitter_ms` のリアルタイム表示。
- **ログ・検出精度の向上**: IPv6 マスク時の UTC タイムスタンプ保持、`RTSP/1.0`/`1.1` の厳密検証、ドットを含む mDNS スピーカー名の維持。
- **高速化・低遅延**: リングバッファの一括 `memcpy` 転送、急な音量変更の集約による音切れ防止、接続直後の滞留クリア、非正規化数フラッシュ対応 DSP/DRC、再送バッファ再利用、RTP タイミング応答（`0x52`/`0x53`）、リアルタイム `retransmits` 表示。
- **セキュリティ・機能強化**: HAP TLV8・mDNS（最大128台）の上限保護、揮発性メモリ消去（`write_volatile`）、自動起動・ファイアウォール経路検証、Windows COM（`RPC_E_CHANGED_MODE`）対応、完全 CLI（`--connect`, `--minimized`, `--lang`, `--help`）、起動時自動接続、XSS 対策済みサイト。
