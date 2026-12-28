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
