# HomePod for Windows

ローカル Wi-Fi 経由で Windows PC のシステム音声（Spotify、ブラウザ、ゲーム、Discord など）を AirPlay/RAOP スピーカーへワイヤレス送信する、純粋な Rust 製の軽量・オープンソース Windows デスクトップアプリ（`HomePodForWindows.exe`）です。

🌐 **[公式サイト・ダウンロード](https://ishanp8761.github.io/homepod-for-windows/)**

- **クラウド依存なし、テレメトリなし、広告なし**
- **外部ランタイム不要**（Electron、Node.js、Python、iTunes 不要）
- **単一のネイティブ Windows バイナリ**（Windows 11 風ライト/ダークテーマ、システムトレイ対応）

> **免責事項：**「Apple」「HomePod」「HomePod mini」「AirPlay」は Apple Inc. の商標です。本プロジェクトは独立したオープンソースソフトウェアであり、**Apple Inc. とは提携していません。**

---

## クイックスタート（3ステップ）

1. [公式サイト](https://ishanp8761.github.io/homepod-for-windows/) または [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) から **`HomePodForWindows.exe`** をダウンロードします。
2. スピーカーと同じ Wi-Fi ネットワークでファイルを実行します。
3. **Speakers** タブでスピーカーを選び、**Connect** をクリックします。

困ったときは [FAQ](FAQ.md) をご覧ください。

---

## プロトコル互換性 (AirPlay / RAOP)

Apple **AirPlay 2** は独自の HomeKit Accessory Protocol (HAP) ペアリング/暗号化および FairPlay 認証を使用します。**`v1.5.0` は純粋な Rust で標準的な AirPlay 1 / RAOP（RTSP + RTP/UDP + ALAC/PCM）送信機を実装しています。**

| デバイス | プロトコル | v1.5.0 状況 | 備考 |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | 対応 | mDNS または手動 IP（`5000`/`7000`）で動作。 |
| **AirPort Express** / AirPlay 1 スピーカー | RAOP (AirPlay 1) | 対応 | ALAC または PCM L16 に対応。 |
| **OwnTone / AirPlay 1 レシーバー** | RAOP (AirPlay 1) | 対応 | 標準 RTSP/RTP/ALAC ハンドシェイク。 |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **制限あり** | 最新ファームウェアは `403 Forbidden` で拒否する場合があります。 |
| **HomePod ステレオペア / マルチルーム** | AirPlay 2 (PTP + HAP) | v1.5.0 非対応 | PTP 同期と HAP 暗号化が必要です。 |

---

## ソースコードからのビルド

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

ビルドされたバイナリは `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe` に出力されます。

## ライセンス

MIT ライセンス — [LICENSE](../LICENSE) および [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) を参照してください。

---

> **v1.5.0+（2027年を通じて継続更新）：** 自動フォールバック対応のデュアル AirPlay 2 + AirPlay 1 (RAOP) アーキテクチャ、スリープ／復帰リカバリー、アプリ別オーディオルーティング、音量・メディアキー同期、および8言語対応（EN / ES / FR / DE / RU / HI / ZH-CN / JA）の Windows インストーラーを搭載しています。
