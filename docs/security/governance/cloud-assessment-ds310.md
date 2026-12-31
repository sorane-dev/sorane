# クラウド選定評価・責任共有・データレジデンシー・出口戦略（`DLV-02` / DS-310 整合）

- **準拠要件**: `SORANE-SEC-GL` `SEC-SYS-12`（クラウド選定評価・責任共有・データレジデンシー・出口戦略）
- **分類**: `TLP:CLEAR`
- **関連文書**: [横断アーキテクチャ設計書](../../architecture.md) / [WORM 監査ログ退避・保全設計書](worm-audit-log-design.md) / [send GCP ISMAP・Confidential Space 運用プロファイル](../../../../send/docs/operations/gcp-ismap-confidential-space-ja.md)

---

## 1. ハイブリッド 3 クラウド役割分担

全面的な単一クラウド移管は行わず、**「平文機密を保持しないエッジ層は Cloudflare、平文・KMS・TEE・WORM・ISMAP 要件のある層は Google Cloud、Bedrock ZDR 推論層は AWS 東京」** の分業により、安全性・遅延・コストを最適化する。

| クラウド基盤 | 対象ワークロード | 扱うデータ分類 | リージョン制約 | 採用理由 |
| --- | --- | --- | --- | --- |
| **Cloudflare** | 静的サイト（`sorane.dev`, `pp2026`, `pqc`, `sites` 出力）、Strict-CSP Wasm ビューア、`docs` エッジ配信、`send` パブリック E2EE リレー、`mikaki` 公開 Worker（UserInfo 本番無効）、`sorane` 隔離 Git ワークスペース（`env.ARTIFACTS`） | `PUBLIC` / 暗号化済み `CONFIDENTIAL`（エッジ層で平文復号しない） | グローバルエッジ（平文非保持） | 低遅延・強固な DDoS 防御・Strict-CSP 静的配信。平文非保持設計により非 TEE エッジ制約（`SEC-SYS-07`）に適合。 |
| **Google Cloud** | WORM 監査ログ保管（`Bucket Lock`）、Cloud KMS / HSM（CMEK）、`send` 規制/ISMAP プロファイル（Cloud Run / Confidential Space AMD SEV-SNP・Intel TDX）、将来 `mikaki` UserInfo 平文復号が必要になった場合の TEE 基盤 | `CONFIDENTIAL` / `RESTRICTED`（監査証跡・鍵管理・TEE 内部限定平文） | **国内限定**: `asia-northeast1`（東京）/ `asia-northeast2`（大阪） | ISMAP 登録・Cloud KMS HSM・Confidential Space によるハードウェア TEE とリモートアテステーション鍵解放（`tee_gcp.rs`）に対応。 |
| **AWS** | `faq` Lambda + Amazon Bedrock 推論バックエンド | `PUBLIC` / 最小化クエリ（ZDR 契約必須・`requireNoInvocationLogging=true` fail-closed） | **国内限定**: `ap-northeast-1`（東京） | Bedrock 呼び出しログ非保存ガードおよび東京リージョン固定で RAG/検索推論の国外流出を抑止。 |

---

## 2. 第三者評価・年次確認台帳

| 基盤 | ISMAP | SOC 2 Type II | ISO/IEC 27017 | ISO/IEC 27018 | 確認周期・担当 |
| --- | :---: | :---: | :---: | :---: | --- |
| **Google Cloud**（対象リージョン/サービス） | 確認対象（登録範囲照合） | 確認対象 | 確認対象 | 確認対象 | 導入前・年次 / Security Owner |
| **AWS**（Lambda / Bedrock `ap-northeast-1`） | 確認対象（登録範囲照合） | 確認対象 | 確認対象 | 確認対象 | 導入前・年次 / Security Owner |
| **Cloudflare**（Workers / Pages / R2 / WAF） | 規制調達要件外（平文非保持層のみ利用） | 確認対象 | 確認対象 | 確認対象 | 導入前・年次 / Security Owner |

> 注記: 本表は確認枠組みの定義であり、個別サービスの最新登録状況・報告書番号・有効期限は毎年のレビュー時に各 CSP 公式トラストセンターで検証し、監査証跡フォルダへ保管する。

---

## 3. 責任共有境界

| 統制領域 | CSP 責任範囲 | Sorane 運用者責任範囲 |
| --- | --- | --- |
| 物理施設・ハイパーバイザ・ネットワーク基盤 | ○ | —（Confidential Space 利用時はメモリ暗号化 + アテステーションで検証） |
| リージョン固定・データレジデンシー設定 | 基盤機能提供 | ○（`asia-northeast1/2`, `ap-northeast-1` 強制、IaC バリデーション） |
| IAM・AAL3 MFA・恒久サービス鍵禁止 | OIDC / WIF 基盤提供 | ○（Workload Identity / 短命トークン / SoD / 四半期棚卸し） |
| アプリケーション・CSP・暗号設定・ZDR | — | ○（Strict-CSP、E2EE、CBOM、Fail-Closed ZDR、Wasm SRI） |
| 監査ログ保管・改ざん防止・バックアップ復元 | Bucket Lock 基盤提供 | ○（別プロジェクト退避、3 年ロック、年次復元訓練） |

---

## 4. データレジデンシーと国外移転抑止

- 監査ログ（`worm_audit_logs` / `edge_app_logs`）、`send` 規制プロファイル（Cloud Run / Confidential Space / Cloud KMS / Firestore / GCS）、`faq`（Lambda / Bedrock）は **日本国内リージョン（東京 / 大阪）のみ** を許可する。
- `variables.tf` および `deploy-confidential-space.sh` のバリデーションにより、許可外リージョンへの配備を機械的に拒否する。
- 静的・ゼロ知識エッジ層（Cloudflare）には平文の個人情報・機密文書を保存しない。

---

## 5. 出口戦略（契約終了・基盤移行手順）

| 対象基盤 | データエクスポート形式 | 消去・鍵破棄手順 | 切替・検証チェックリスト |
| --- | --- | --- | --- |
| **Cloudflare**（静的/R2/D1/Workers） | Git リポ正本再ビルド、R2/S3 互換 API による一括取得、JSON エクスポート | R2/D1/DO データ削除、API トークン失効、Custom Domain 切替、Logpush 停止 | DNS TTL 短縮 → 移行先疎通・Strict-CSP・`security.txt` 確認 → 旧環境撤去 |
| **Google Cloud**（GCS/Firestore/KMS） | GCS オブジェクト（標準 JSON/バイナリ）、Firestore Export、Cloud Logging エクスポート | ロック満了前バケットは移行完了まで保全。通常データ/シークレットは **CMEK 鍵バージョン破棄（Crypto-Shredding）** 後に削除 | `send` はステートレス KVS 抽象化（AWS DynamoDB / Azure Cosmos / OCI NoSQL / さくら Valkey 対応済み）により他 CSP へ移管可能 |
| **AWS**（Lambda/Bedrock） | コンテナ/SAM テンプレート・FAQ 索引（`data/faq.json`） | Lambda / IAM / Secret 削除、Bedrock ログ非保存の再確認 | エンドポイント切替 → ZDR 設定検証 → 旧スタック削除 |

- 移行完了時は、旧プロジェクトの IAM バインディング・DNS レコード・OIDC 信頼関係（WIF Pool）の撤去を確認し、非 PII の消去完了証跡を `worm_audit_logs` へ記録する。
