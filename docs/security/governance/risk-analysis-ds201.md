# ハイブリッドリスク分析書（`DLV-01` / DS-201 整合）

- **準拠要件**: `SORANE-SEC-GL` `SEC-GOV-05`（DS-200 工程ゲート）
- **分類**: `TLP:CLEAR`
- **関連文書**: [DS-310 クラウド評価](cloud-assessment-ds310.md) / [DFD・STRIDE モデル](dfd-and-stride-model.yaml) / [例外承認台帳](waivers.yaml)
- **更新周期**: 大規模構成変更時・年次（保存 3 年）

---

## 1. 分析手法（ベースライン × 事業被害）

1. **ティア別ベースライン適用**: 全 17 リポジトリを Tier 1（高保証サービス・認証・暗号・AI 基盤）、Tier 2（コアライブラリ・Wasm）、Tier 3（静的サイト・下流統合境界）へ分類し、`SORANE-SEC-GL` の該当要件を標準ベースラインとして適用する。
2. **事業被害シナリオ評価**: ベースラインだけでは網羅しきれない重大リスクを発生可能性・影響度（Confidentiality / Integrity / Availability / 法令・調達）で評価し、残存リスクへの統制と検証ゲートを紐づける。

---

## 2. 主要リスク評価マトリクス

| リスク ID | 脅威シナリオ | 影響対象 | 初期リスク | 主な緩和統制 | 検証証跡 | 残存リスク |
| --- | --- | --- | :---: | --- | --- | :---: |
| **RSK-01** | 機密平文の非 TEE エッジ／外部 AI 流出 | `docs`, `mikaki`, `faq`, `send` | **Critical** | `mikaki` UserInfo 本番無効、`docs` Gemini 明示オプトイン・DLP/ZDR/HITL、`faq` fail-closed ZDR、`send` E2EE / Confidential Space | `SEC-SYS-07`, `SEC-AI-06`, `DLV-03` | Low |
| **RSK-02** | サプライチェーン侵害・CI トークン奪取・AGPL 逆流 | 全 17 リポ | **Critical** | 全 Actions 40 桁 SHA 固定、`harden-runner` Egress 制御、`cargo-deny`、`dependabot` 7 日冷却、SLSA Build L3 + `ML-DSA-87`/`SLH-DSA` 二重署名 | `DLV-14..18`, `SEC-SC-01..07` | Low |
| **RSK-03** | 自律型 AI エージェント暴走・Prompt Injection | `sorane-mcp`, `send`, `sites`, `moji`, `mikaki` | **High** | `_meta` 非信頼分離、`annotations`、`additionalProperties: false`、バイト/呼出/連続エラー上限 Kill-on-Anomaly、隔離フォーク `TTL <= 1800s` | `SEC-AI-01..04`, `DLV-08` | Low |
| **RSK-04** | HNDL（Harvest Now, Decrypt Later）・暗号危殆化 | `trust`, `pdf`, `xml`, `send`, `mikaki`, `docs` | **High** | `X-Wing` / `ML-KEM` ハイブリッド、`ML-DSA-87` + `SLH-DSA` 予備、CycloneDX 1.6 CBOM ドリフト・3 段階サンセット検査（KEM `<=2031` / 署名 `<=2035`） | `DLV-15`, `SEC-PQC-01..08` | Low |
| **RSK-05** | 監査ログ改ざん・証拠隠滅・侵入検知遅延 | 全 Tier 1 サービス | **High** | 別プロジェクト GCP GCS Bucket Lock（1,095 日 WORM）、`objectCreator` 追記専用、UTC 非 PII スキーマ、Sigma 振る舞い検知 | `DLV-09`, `SEC-SYS-13`, `SEC-REM-01` | Low |
| **RSK-06** | 静的長期管理者トークン・認証突破 | `send`, `moji`, `mikaki`, `docs` | **Critical** | `mikaki` Passkey (AAL3) OIDC + DPoP（TTL <= 15m）、24h セッション上限、CSRF 検証、静的トークン撤去 | `DLV-08`, `SEC-SYS-02,08,09` | Low |

---

## 3. リスク受容基準

- **Critical / High**: 原則として本番公開・リリース前に是正必須。やむを得ない場合のみ [waivers.yaml](waivers.yaml) へ最長 90 日・AAL3 Passkey 承認・代替緩和策付きで登録する（`SEC-GOV-03`）。
- **Medium / Low**: 次回四半期レビューまたは計画的 PR で解消。
- **見直しトリガ**: ① 新規外部クラウド/AI プロバイダ導入、② 暗号方式変更、③ Critical/High 脆弱性またはインシデント発生、④ 年次定期レビュー。
