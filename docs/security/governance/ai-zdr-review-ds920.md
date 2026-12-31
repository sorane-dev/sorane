# 高リスク AI 審査・ZDR（学習不使用）確認書（`DLV-03` / DS-920 整合）

- **準拠要件**: `SORANE-SEC-GL` `SEC-AI-06`（高リスク審査・ZDR・入力禁止）・`SEC-AI-01..05`
- **分類**: `TLP:CLEAR`
- **台帳連携**: [asset-inventory.yaml](asset-inventory.yaml)（`ai_assets` 6 リポジトリ）
- **更新周期**: AI モデル／プロバイダ変更時・年次（保存 3 年）

---

## 1. AI BOM 対象 6 リポジトリ審査台帳

| リポ | AI BOM パス | ZDR 要件 | 入力分類ゲート | 破壊的操作・書込統制 | Kill-on-Anomaly / 上限 |
| --- | --- | :---: | --- | --- | --- |
| `sorane` | `sorane/docs/security/aibom.cdx.json` | 必須 | `strict_public_fail_closed`（未分類は `CONFIDENTIAL` 拒否、`:::internal-only` / `[redacted:]` 除外） | 隔離フォークのみ（`TTL <= 1800s`）・`annotations` 必須 | 4 MiB / 呼出回数 / 連続エラー停止 |
| `send` | `send/docs/security/aibom.cdx.json` | 必須 | `untrusted_external_content_framed`（`_meta` 非信頼明示） | HITL ドラフト・承認・送信分離 + Profile E 二重縮小 | `limits` / `isKilled` / `kill` |
| `faq` | `faq/docs/security/aibom.cdx.json` | 必須 | `public_corpus_only` | 読取専用検索 | `requireNoInvocationLogging=true`（fail-closed） |
| `moji` | `moji/docs/security/aibom.cdx.json` | 必須 | `strict_mcp_schema`（`additionalProperties: false`） | 全 21 ツール `annotations` + 短命 OIDC（`<=15m`） | 引数検証・エラー制御 |
| `pp2026` | `pp2026/docs/security/aibom.cdx.json` | 必須 | `public_corpus_only`（公開静的コーパス限定） | 公開閲覧のみ | 静的配信（AI 実行面なし） |
| `docs` | `docs/docs/security/aibom.cdx.json` | 必須 | `opt_in_dlp_zdr_hitl`（4,000 字自動送信廃止・`RESTRICTED`/PII ブロック） | Gemini Live 書込ツール実行前の人間承認 | 明示オプトイン・ZDR 確認ゲート |

---

## 2. 禁止入力区分（全リポ共通）

- `RESTRICTED` 分類データおよび未分類文書（厳格ゲートでは `CONFIDENTIAL` 扱い）
- 生の個人情報（マイナンバー、氏名・住所・メール・電話番号・生 IP）
- 認証情報（秘密鍵、API トークン、セッション Cookie、Passkey 秘密情報）
- 法的保全中（Legal Hold）または公開前脆弱性情報（ゼロデイ再現コード）

---

## 3. ZDR（学習不使用・呼び出しログ非保存）確認チェックリスト

- [ ] API プロバイダ契約において、入力・出力データのモデル学習不使用（Zero Data Retention）が確認済みであること。
- [ ] AWS Bedrock（`faq`, `ap-northeast-1`）でモデル呼び出しログが無効かつ `requireNoInvocationLogging=true` が既定フェイルクローズであること。
- [ ] `docs` の Gemini Live 連携で、接続時の自動コンテキスト送信が無効であり、ZDR 確認フラグおよび PII/秘密検出ブロックが有効であること。
- [ ] AI BOM（CycloneDX 1.6 `aibom.cdx.json`）が `sorane/scripts/check-aibom-policy.mjs` でエラー 0 を維持していること。
- [ ] 年次またはモデル更新時に本確認書を再審査し、WORM 監査ログへ審査完了記録を残すこと。
