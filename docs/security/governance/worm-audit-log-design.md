# WORM 監査ログ退避・保全設計書（`DLV-09`）

- **準拠要件**: `SORANE-SEC-GL` `SEC-SYS-13`（必須監査ログ・UTC 同期・改ざん防止保全）
- **分類**: `TLP:CLEAR`
- **関連 IaC**: [gcp-worm-audit/](../infra/gcp-worm-audit/main.tf)
- **イベントスキーマ**: [audit-event.schema.json](../infra/gcp-worm-audit/audit-event.schema.json)（`sorane.audit.event.v1`）

---

## 1. ハイブリッド集約トポロジ

本番ワークロードと **別 GCP プロジェクト・別 IAM 境界**（例: `sorane-audit-worm`、東京リージョン `asia-northeast1`）に GCS Bucket Lock（WORM）バケットを配置し、Cloudflare・GCP・AWS の監査イベントを非同期・追記専用（append-only）で退避する。

```mermaid
flowchart LR
  subgraph CF["Cloudflare (エッジ・平文非保持)"]
    CFW["Workers / WAF / DNS\n(send, mikaki, sites, sorane.dev,\npp2026, pqc, docs)"]
  end
  subgraph GCP_PROD["Google Cloud (本番 / 規制プロファイル)"]
    CR["send Cloud Run / Confidential Space\n(Cloud Logging)"]
  end
  subgraph AWS_PROD["AWS (ap-northeast-1)"]
    FAQ["faq Lambda / Bedrock ZDR\n(CloudWatch Logs)"]
  end
  subgraph AUDIT["専用監査 GCP プロジェクト (asia-northeast1 / SoD 分離)"]
    SA["書込専用 SA\nroles/storage.objectCreator のみ"]
    WORM["GCS WORM 監査ログバケット\nBucket Lock: 1095 日 (3 年)\nCMEK (Cloud HSM / 90 日ローテ)"]
    APP["GCS エッジ/アプリログバケット\nLifecycle Delete: 90 日\nCMEK (Cloud HSM / 90 日ローテ)"]
    AUD["監査人グループ\nroles/storage.objectViewer のみ"]
  end

  CFW -->|"Logpush (非 PII JSON / UTC)"| SA
  CR -->|"Log Sink (構造化 JSON / UTC)"| SA
  FAQ -->|"非同期エクスポート (JSON / UTC)"| SA
  SA --> WORM
  SA --> APP
  AUD --> WORM
  AUD --> APP
```

---

## 2. 2 階層保持ポリシーと時刻・整合性統制

| バケット種別 | 対象ログカテゴリ | 保持期間 | 保護設定 | 暗号化 |
| --- | --- | --- | --- | --- |
| **WORM 監査ログ** (`*-worm-*`) | `auth`, `authz`, `data_access`, `config_change`, `crypto_shred` | **1,095 日（3 年）**（Bucket Lock） | `retention_policy` + `uniform_bucket_level_access` + `public_access_prevention = "enforced"` + `force_destroy = false` | Cloud KMS HSM CMEK（90 日自動ローテ） |
| **エッジ / アプリテレメトリ** (`*-edge-app-*`) | `network_waf`（WAF / DNS / HTTP ステータス / ASN） | **90 日**（Lifecycle Delete） | 同上（`retention_policy` なし、7 日で未完了マルチパート破棄） | Cloud KMS HSM CMEK（90 日自動ローテ） |

- **UTC 時刻同期**: `timestamp_utc` は NTP 同期済み UTC（末尾 `Z` の RFC 3339）のみ受理する。
- **PII 非含有（Fail-Closed）**: `audit-event.schema.json` は `additionalProperties: false` を強制し、メールアドレス・氏名・生 IP・平文ペイロード・認証トークン・Cookie の混入を構造的に拒否する。相関分析が必要な IP は鍵付き `ip_hmac_sha256` のみ記録する。
- **ハッシュ連鎖**: アプリケーション層が発行するバッチ／イベントには `prev_hash_sha384` / `event_hash_sha384` を付与し、順序改ざんや欠落を検知可能とする。
- **メタ監査**: 監査プロジェクト自身の `storage.googleapis.com` および `cloudkms.googleapis.com` に対し、`ADMIN_READ` / `DATA_READ` / `DATA_WRITE` の Cloud Audit Logs を有効化する。

> **注意**: GCS Bucket Lock は **オブジェクトバージョニングと併用不可** のため、`worm_audit_logs` では `versioning` を意図的に無効化している。

---

## 3. 職務分離（SoD）マトリクス

| 主体 | WORM 監査バケット | アプリログバケット | KMS CMEK | 削除・上書き可否 |
| --- | --- | --- | --- | --- |
| 本番ログ書込 SA（Logpush / Sink） | `roles/storage.objectCreator` | `roles/storage.objectCreator` | 権限なし（GCS サービスエージェント経由） | **不可**（追記のみ） |
| 独立監査人グループ | `roles/storage.objectViewer` | `roles/storage.objectViewer` | 権限なし | **不可**（読取のみ） |
| GCS サービスエージェント | 基盤内部利用 | 基盤内部利用 | `roles/cloudkms.cryptoKeyEncrypterDecrypter` | 対象外 |
| 組織セキュリティ管理者（Break-Glass） | 緊急閲覧のみ（2 名承認・AAL3） | 緊急閲覧のみ | `prevent_destroy = true` | **ロック後 1,095 日間は削除・短縮不可** |

---

## 4. Cloudflare Logpush 導入・ロック検証手順

### 4.1 段階適用（不可逆ロック前のドライラン）
1. `docs/security/infra/gcp-worm-audit/terraform.tfvars.example` をコピーし、`lock_worm_policy = false` のまま `terraform apply` を実行する。
2. Cloudflare ダッシュボードまたは API で対象ゾーン／Workers の Logpush ジョブを作成し、宛先に `gs://<worm_audit_bucket_name>/cloudflare/{DATE}`（監査対象）および `gs://<edge_app_bucket_name>/cloudflare-waf/{DATE}`（WAF/HTTP）を設定する。出力フィールドは `audit-event.schema.json` 準拠（生 IP・`Authorization`・`Cookie` 除外）とする。
3. 実オブジェクトの UTC タイムスタンプ・JSON スキーマ準拠・非 PII 性を確認する。
4. 確認完了後に `lock_worm_policy = true` へ変更し、`terraform apply` で Bucket Lock を恒久確定する。

### 4.2 改ざん防止の負の検証（必須証跡）
ロック確定後、テスト用オブジェクト（`smoke-test.json`）に対して削除試行が拒否されることを確認する。

```bash
# 書込専用 SA による削除試行（403 Forbidden を期待）
gcloud storage rm "gs://<worm_audit_bucket_name>/smoke-test.json" \
  --impersonate-service-account="cf-logpush-writer@<audit_project_id>.iam.gserviceaccount.com"

# 保持期間内の管理者削除試行（403 retentionPolicyNotMet を期待）
gcloud storage rm "gs://<worm_audit_bucket_name>/smoke-test.json"
```
