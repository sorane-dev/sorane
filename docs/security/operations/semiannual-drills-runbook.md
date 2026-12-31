# 半期セキュリティ訓練ランブック（`DLV-22` / `DLV-23` / `SEC-PQC-08`）

- **準拠要件**: `SORANE-SEC-GL` `SEC-GOV-04`（半期訓練）・`SEC-REM-04`・`SEC-PQC-08`（暗号切替訓練）
- **関連証跡テンプレート**: [drill-record.json](templates/drill-record.json) / [crypto-shred-evidence.json](templates/crypto-shred-evidence.json)
- **実施周期**: 半期ごと（年 2 回、保存 3 年）

---

## 訓練 1: 42 分完結 AI 支援インシデント対応訓練（`DLV-22`）

[05-ai-agile-remediation.md](../chapters/05-ai-agile-remediation.md) 5.5 節のタイムラインに従い、検知から VEX 公開まで **42 分以内** で完了することを実測する。

| 経過目標 | フェーズ | 実施内容 | 完了基準 |
| :---: | --- | --- | --- |
| `+0m` | 検知 | Sigma 高頻度 401/404 バーストアラート発火 | アラート通知・事案 ID 採番 |
| `+3m` | 封じ込め | 対象ルート一時遮断・関連トークン即時失効 | 再現リクエストの 401/403 拒否確認 |
| `+6m` | 分析 | 隔離 Git ワークスペースに一時フォーク作成（`TTL <= 1800s`） | 本流ブランチ非接触を確認 |
| `+18m` | AI 修正 | 修正パッチ・回帰テストを隔離フォークへ push | 差分レビュー可能 |
| `+29m` | 検証 | 4 重ゲート（静的解析・ファズ・`cargo-deny`・CBOM/AI BOM）通過 | 全 CI ジョブ green |
| `+34m` | 承認 | Passkey（AAL3）で `main` 統合承認・フォークトークン破棄 | Cedar/Rego ゲート通過 |
| `+42m` | 復旧 | SLSA Build L3 + PQC 二重署名リリース・CSAF 2.0 / OpenVEX 公開 | `verify` 合格・`drill-record.json` 記録 |

---

## 訓練 2: 暗号学的消去（Crypto-Shredding）・返還完了訓練（`DLV-23`）

1. 検証用の合成データ（非 PII）と専用 CMEK / E2EE 鍵を準備する。
2. Legal Hold 設定時の自己削除拒否（`423 Locked`）を確認したのち、Legal Hold を解除する。
3. 鍵バージョン破棄（Cloud KMS Destroy）またはクライアント鍵消去を実行し、対象暗号文が **復号不能** であることを確認する。
4. 非 PII の消去証跡を `templates/crypto-shred-evidence.json` 形式で記録し、WORM 監査ログへ保管する。

---

## 訓練 3: 暗号緊急切替訓練（`SEC-PQC-08`）

1. テスト用キーリングでリリース署名主力方式（`ML-DSA-87`）から予備方式（`SLH-DSA-SHAKE-256f`）への切替手順を `sorane/scripts/release-pqc-sign.mjs` で実行する。
2. `test-release-pqc-sign.mjs` および `check-cbom-policy.mjs` を実行し、全対象 CBOM が期限内・ドリフト 0 であることを確認する。
3. 所要時間と検出課題を `templates/drill-record.json`（`drill_type: "crypto_switchover"`）へ記録する。
