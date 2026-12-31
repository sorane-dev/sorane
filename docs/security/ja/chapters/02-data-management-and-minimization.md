---
id: sec-ch02-data-management
title: 第2章 データ管理・最小化・分類・保存期限
description: データ最小化の 5 原則、情報資産棚卸し、4 段階データ分類と TLP 2.0 ラベル付け、保存期限管理および暗号学的消去（Crypto-Shredding）を定める。
lang: ja
author: Security Architecture Working Group
---

# 第2章 データ管理・最小化・分類・保存期限

:::lead
最も確実に漏えいを防げるデータは、**最初から収集していないデータ、暗号化されて鍵を保持していないデータ、期限到来により確実に消去済みのデータ**である。本章は、[[term:data-minimization]]、全情報資産の棚卸し、データ分類・ラベル付け、保存期限（Retention TTL）および[[term:crypto-shredding]]によるライフサイクル統制を定める。
:::

## 2.1 データ最小化（Data Minimization）の 5 原則

GDPR 第 5 条 (1)(c)・ISO/IEC 27701・NIST Privacy Framework に整合する形で、すべての新規設計・改修は次の 5 原則を適用する。

| 原則 | 設計ルール | 具体的な判断基準・アンチパターン |
| --- | --- | --- |
| **1. 非収集優先（Collect Nothing First）** | 業務上必須でない項目は最初から取得しない。可能な処理はクライアント端末内（Wasm 等）で完結させる。 | NG: 「将来使うかもしれない」という理由で氏名・住所・生ファイル全文をサーバへ送信する。 |
| **2. 目的限定・スキーマ厳格化** | API・フォーム・バッチ入力は許可リスト型の厳格スキーマで受領し、余剰フィールドを拒否または破棄する。 | NG: 任意の JSON ペイロードを無検証のまま DB やログへ丸ごと格納する。 |
| **3. 既定での揮発・短命化** | 処理中データ・一時トークン・作業用フォークは必ず作成時点で有効期限（TTL）を設定する。 | NG: 無期限のセッション Cookie、無期限のリレー添付ファイル、放置された検証環境スナップショット。 |
| **4. 識別子分離・仮名化** | 分析・監査・障害調査で個人識別子（PII）が不要な場合は、不可逆ハッシュまたは分離された仮名 ID を用いる。 | NG: メールアドレスや個人番号をアプリケーションログ・メトリクスラベル・トレース属性へ直接出力する。 |
| **5. 非信頼基盤上の平文ゼロ** | リレー、オブジェクトストレージ、バックアップ、CI ランナーなど侵害を完全には排除できない層に平文機密を置かない。 | NG: 中継サーバの DB へ復号鍵と暗号文を同一権限下に保存する。 |

## 2.2 データ分類とラベル付け（Data Classification & Labeling）

すべての文書・データベーステーブル・オブジェクトストレージバケット・API レスポンス・AI 投入データ・ログには、**機密区分（4 段階）** と **共有範囲（[[term:tlp]]）** のラベルを付与する。下図は 4 区分に応じた保護・処理・消去レベルの対応を示す。

```d2 alt="PUBLIC・INTERNAL・CONFIDENTIAL・RESTRICTED の 4 段階データ分類と、TLP 2.0・暗号化方式・処理環境・消去方式の対応関係図" caption="図 2.1 データ分類 4 区分と TLP・暗号・処理・消去の統制マッピング"
direction: right

pub: "1. PUBLIC / TLP:CLEAR\n公開仕様・公開コード\n改ざん検知・共有自由"
int: "2. INTERNAL / TLP:GREEN\n設計メモ・社内手順\n保管暗号化・外部 LLM 禁止"
conf: "3. CONFIDENTIAL / TLP:AMBER\n顧客データ・監査ログ・脆弱性\nCMEK / E2EE・TEE・ZDR のみ"
rest: "4. RESTRICTED / TLP:RED\n秘密鍵・個人情報原票\nHSM / 端末完結・外部 AI 禁止"

store: "保管・処理統制\n端末完結 (Zero-Upload) 優先\nサーバ平文処理は TEE 隔離"
retire: "期限・消去統制\n全資産を台帳登録し TTL 管理\nCONFIDENTIAL 以上は暗号学的消去"

pub -> store: "改ざん検証"
int -> store: "暗号化・認可"
conf -> store: "CMEK / TEE"
conf -> retire: "TTL + 鍵破棄"
rest -> retire: "HSM・即時鍵破棄"
```

| 機密区分 | TLP 2.0 対応 | 対象例 | 保管・暗号化要件 | 外部送信・AI/RAG 投入 | ログ出力・廃棄 |
| --- | --- | --- | --- | --- | --- |
| **`PUBLIC`** | `TLP:CLEAR` | 公開仕様、公開コード、承認済み技術文書 | 改ざん検知（ハッシュ／署名）、TLS 1.3 | 可（制限なし） | 公開可・版数履歴を保持 |
| **`INTERNAL`** | `TLP:GREEN` | 設計メモ、社内手順、集計済みメトリクス | 保管時暗号化（AES-256）、認可制御 | 組織内および認定委託先のみ（無断外部 LLM 投入は禁止） | 識別子なしなら可・不要時削除 |
| **`CONFIDENTIAL`** | `TLP:AMBER` / `AMBER+STRICT` | 顧客データ、未公開脆弱性、契約書、認証設定、監査ログ | 顧客管理鍵（CMEK）または E2EE、最小権限 RBAC/ABAC（サーバ側で平文処理が不可欠な場合は [[term:confidential-computing]] 上で実行） | 承認済み閉域・ゼロ保持契約環境のみ（原則マスキング） | 平文出力禁止・暗号学的消去 |
| **`RESTRICTED`** | `TLP:RED` | 秘密鍵、ルート証明書、個人情報原本、特権資格情報 | [[term:cloud-kms]] / HSM、[[term:confidential-computing]]（TEE）、または端末内セキュアエレメントのみ | **原則禁止**（必要な場合は本人操作・端末内完結のみ） | 出力厳禁・即時失効＆鍵破棄 |

### 機械可読ラベル付けの標準方式

人手の目視確認に依存せず自動検査（CI / ポリシーエンジン）で統制できるよう、媒体ごとに機械可読ラベルを統一する。

| 媒体・層 | 標準ラベル表現 | マルチ CSP・運用例 |
| --- | --- | --- |
| 仕様書・技術文書 | YAML Front Matter `classification` / `tlp`、本文内 `:::internal-only` / `[redacted:]` | 公開ビルド時に `INTERNAL` 以上を自動除外し、PDF/HTML ヘッダ・フッターへ TLP 帯を描画する |
| クラウドストレージ / DB | キー・バリュータグ `data-class`, `tlp`, `pii`, `retention-days`, `owner` | Google Cloud Labels、AWS Tags、Azure Tags、S3/GCS Object Metadata |
| HTTP / API 応答 | `X-Data-Classification` / 応答スキーマ注釈 | WAF・DLP・プロキシが `CONFIDENTIAL` 以上のキャッシュ・ログ記録を遮断する |
| Git リポジトリ / CI | `CODEOWNERS` / リポジトリトピック / 成果物アノテーション | `RESTRICTED` データの誤コミット検知（シークレットスキャン）と公開ミラー除外 |

:::informative[重要: 「未分類＝安全」の禁止（厳格プロファイル）]
本番データストア・業務文書管理・公開パイプライン・AI 学習/RAG 投入ゲートにおいては、フェイルクローズ原則に従い、分類ラベルが未設定の新規リソースを **`CONFIDENTIAL`（`TLP:AMBER`）相当として制限扱い** とし、ラベル付与が完了するまで本番公開・外部共有・AI 学習/RAG 投入をブロックする。なお、開発者がローカル端末上で公開文書や個人メモを汎用 CLI で変換・検査する通常利用は、本フェイルクローズ制約の対象外とする。
:::

## 2.3 情報資産棚卸し（Information Asset Inventory）

情報資産の把握なくしてデータ最小化も保存期限管理も成立しない。システムオーナーは、次の **5 領域** にわたるすべての情報資産を単一の機械可読台帳で棚卸しし、**最低でも四半期ごと、および新規サービス導入・大規模構成変更時** に更新・突合する。

1. **業務・利用者データ**: 申請書類、利用者プロフィール、添付ファイル、検索インデックス、キャッシュ。
2. **鍵・資格情報・証明書**: ルート/中間 CA、TLS 証明書、署名鍵、API トークン、OAuth クライアント秘密、KMS 鍵。
3. **ソースコード・ビルド成果物・台帳**: Git リポジトリ、コンテナイメージ、配布バイナリ、SBOM / CBOM / AI BOM、SLSA 来歴。
4. **ログ・監査証跡・テレメトリ**: アクセスログ、WAF/エッジログ、認証・認可監査ログ、脆弱性検知・トリアージ記録。
5. **AI 関連資産**: システムプロンプト、評価データセット、RAG インデックス、モデル重み・アダプタ、エージェント実行履歴。

### 情報資産台帳スキーマ（機械可読定義）

CI や棚卸し監査ツールで検証可能な情報資産台帳の最小スキーマと登録例を以下に示す。

| フィールド名 | 型 | 必須 | 許容値・説明 |
| --- | --- | --- | --- |
| `asset_id` | `string` | 必須 | 一意の資産識別子（主キー、例: `AST-2026-001`） |
| `name` | `string` | 必須 | 資産名称（業務上の呼称） |
| `domain` | `enum` | 必須 | `business_data` / `credential_key` / `source_artifact` / `telemetry_log` / `ai_asset` |
| `data_class` | `enum` | 必須 | `PUBLIC` / `INTERNAL` / `CONFIDENTIAL` / `RESTRICTED` |
| `tlp` | `enum` | 必須 | `TLP:CLEAR` / `TLP:GREEN` / `TLP:AMBER` / `TLP:AMBER+STRICT` / `TLP:RED` |
| `contains_pii` | `boolean` | 必須 | 個人情報・要配慮個人情報を含むか |
| `owner` | `string` | 必須 | 管理責任者ロールまたはチーム |
| `storage_location` | `string` | 必須 | 論理保管場所とリージョン（例: `client-only` / `region:asia-northeast1`） |
| `encryption_method` | `string` | 必須 | 暗号化方式（例: `E2EE-X-Wing` / `CMEK-AES-256-GCM`） |
| `retention_policy` | `string` | 必須 | 保存期限と起算日（例: `7d-from-upload` / `3y-from-event`） |
| `erasure_method` | `enum` | 必須 | `no_storage` / `auto_ttl_delete` / `crypto_shredding` / `verified_purge` |
| `last_reviewed_at` | `date` | 必須 | 最終棚卸し確認日（ISO 8601） |

#### 情報資産台帳の登録サンプル

| 資産 ID | 名称 | 分類 / TLP | PII | 保管場所 | 暗号化方式 | 保存期限 / 消去方式 |
| --- | --- | --- | --- | --- | --- | --- |
| `AST-001` | 公文書・申請 XML 入力 | `CONFIDENTIAL` / `AMBER+STRICT` | 有 | クライアント Wasm | メモリのみ | 0 秒 / `no_storage` |
| `AST-002` | 暗号化配送一時保管物 | `CONFIDENTIAL` / `AMBER` | 有 | マルチ CSP ストア | `X-Wing` + AES-256-GCM | 7 日 / `crypto_shredding` |
| `AST-003` | 認証・認可監査ログ | `CONFIDENTIAL` / `AMBER` | 無 | 不変監査ストア | CMEK AES-256-GCM | 3 年 / `auto_ttl_delete` |
| `AST-004` | 署名鍵・KMS 鍵 | `RESTRICTED` / `RED` | 無 | Cloud KMS / HSM | HSM 保護 | ローテ規定 / 監査破棄 |

### シャドーデータ検知と突合

棚卸し台帳の形骸化を防ぐため、次の自動チェックを定期実行する。

- **クラウドリソース棚卸し突合**: CSP のリソース一覧 API（例: Google Cloud Asset Inventory、AWS Config、Cloudflare リソースエクスポート等）から抽出した全バケット・DB・Secret が台帳に登録され、必須ラベル（`data-class`, `retention-days`, `owner`）を欠いていないかを自動検査する。
- **孤立データストアの凍結**: 所有者不明または 90 日以上棚卸し未更新のデータ資産はアラートを発報し、新規書き込み停止および廃棄審査の対象とする。

## 2.4 保存期限管理と確実な消去（Retention Schedules & Cryptographic Erasure）

保存期限の定義がないデータは永久に攻撃対象として残り続ける。すべての情報資産は作成から廃棄までのライフサイクルを自動化する。

```d2 alt="収集要否判定・分類暗号保管・TTL監視論理削除・暗号学的消去のデータ本体トラックと、情報資産台帳登録・シャドーデータ突合・KMS鍵破棄・非PII消去証跡の統制トラックを結ぶ情報資産ライフサイクル図" caption="図 2.2 情報資産（データ）ライフサイクルと暗号学的消去・棚卸しループ"
direction: right

s1: "1. 収集要否・最小化\n非収集を優先\nZero-Upload 適用"
s2: "2. 分類・暗号化保管\n4 区分 + TLP 2.0 付与\nE2EE / CMEK 保護"
s3: "3. TTL 監視・論理削除\n保存期限の自動判定\n鍵ローテーション連動"
s4: "4. 暗号学的消去\nCrypto-Shredding\n復元不能化完了"

g1: "情報資産台帳登録\n所有者・分類・TTL\n消去方式の明記" { shape: cylinder }
g2: "シャドーデータ突合\n四半期棚卸し・自動検知\n未登録資産の是正"
g3: "KMS / HSM 鍵破棄\nDEK ゼロ化・破棄命令\nバックアップも復号不能化" { shape: cylinder }
g4: "非 PII 消去証跡\nWORM 監査ログ記録\n返還・消去完了証明" { shape: cylinder }

s1 -> s2 -> s3 -> s4
s1 -> g1: "登録"
s2 -> g2: "定期照合"
s3 -> g3: "期限満了"
s4 -> g4: "証跡化"
g2 -> g1: "台帳同期"
```

### 資産種別ごとの標準保存期限（TTL）と消去方式

法令・契約・規制により別途長期保存が義務付けられる場合を除き、次の標準上限を適用する。

| 資産種別 | 標準保存期限（上限） | 起算点 | 消去方式 | バックアップ・複製への対応 |
| --- | --- | --- | --- | --- |
| 端末内処理データ（Wasm 等） | **0 秒**（タブ閉鎖で消滅） | 処理終了時 | メモリ解放（`no_storage`） | サーバ送信・バックアップ自体なし |
| 一時認証セッション / トークン | **{{retention_session_hours}} 時間** | 発行時 | 自動 TTL 失効 | 揮発ストアのみ・バックアップ対象外 |
| AI 修正用の一時隔離フォーク / ワークツリー | **{{retention_fork_hours}} 時間** | 作成またはマージ時 | 強制破棄＋トークン失効 | バックアップ対象外 |
| 暗号化リレー・一時共有添付物 | **{{retention_relay_days}} 日**（または DL 完了即時） | アップロード時 | **[[term:crypto-shredding]]**＋オブジェクト削除 | 鍵（DEK）破棄により過去複製も復号不能 |
| アプリケーション・WAF・エッジログ | **{{retention_app_log_days}} 日** | イベント発生時 | ストレージ自動ライフサイクル削除 | 仮名化済み・同一 TTL を適用 |
| 監査ログ・リリース来歴・脆弱性対応証跡 | **{{retention_audit_log_years}} 年** | 会計年度末または公開時 | WORM 期限満了後の自動削除 | 改ざん防止アーカイブ・PII 非含有 |
| 利用者アカウント／契約関連データ | 契約終了・退会要求後 **30 日以内** | 要求受理時 | 論理削除＋DEK 破棄（`verified_purge`） | 法定保存対象のみ別領域へ分離保管 |

### 暗号学的消去（Crypto-Shredding）の設計要件

分散ストレージや不変バックアップから単一レコードを物理上書きすることは現実的に困難である。そこで NIST SP 800-88 Rev.1 に整合する **暗号学的消去** を標準手段とする。

1. **テナント・データセット単位の鍵分離**: データ暗号化鍵（DEK）をデータセット／利用者／共有アイテム単位で生成し、鍵暗号化鍵（KEK）でラップして [[term:cloud-kms]] または端末内鍵で保護する。
2. **復元不能性の担保**: 消去要求または保存期限到来時には、データ本体の削除に加えて対応する DEK（および複製鍵）を KMS / HSM 上でスケジュール削除・破棄し、消去証跡（資産 ID・対象鍵 ID・実施時刻・承認者ロール）を非 PII で監査ログへ記録する。
3. **消去要求のSLA と検証**: 削除権行使（GDPR Art.17 等）は原則 30 日以内に完了し、再インデックス・キャッシュ・検索スナップショットからの除外を定期テストで確認する。

## 2.5 規範要件

:::requirement{id=SEC-DATA-01 title="データ最小化と非収集優先" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=architecture profile=all}
新規システムおよび機能改修は、業務目的の達成に不可欠な最小限の項目のみを収集・処理・保持しなければならない。クライアント端末内で完結可能な処理について、不要なサーバ送信や平文保存をしてはならない。
:::

:::requirement{id=SEC-DATA-02 title="全情報資産の台帳棚卸し" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=governance profile=all}
すべての情報資産（業務データ、鍵・資格情報、ソース・成果物、ログ・テレメトリ、AI 関連資産）は、所有者・機密区分・TLP ラベル・PII 有無・保管場所・暗号化方式・保存期限・消去方式を含む機械可読台帳へ登録し、最低四半期ごとに棚卸ししなければならない。
:::

:::requirement{id=SEC-DATA-03 title="データ分類・TLP ラベル付け強制" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=all profile=all}
すべての本番データストア・業務文書・成果物・API・AI 投入データには 4 段階機密区分（`PUBLIC` / `INTERNAL` / `CONFIDENTIAL` / `RESTRICTED`）と TLP 2.0 ラベルを付与しなければならない。本番公開・業務文書管理・AI/RAG 投入ゲート（厳格プロファイル）では、未分類リソースを既定で `CONFIDENTIAL` 相当として取り扱い、ラベル欠落状態での公開や外部共有を禁止する（ローカル端末における汎用 CLI 変換は除く）。
:::

:::requirement{id=SEC-DATA-04 title="保存期限（TTL）と自動失効" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=operations profile=all}
すべてのデータ資産は作成時に明示的な保存期限（TTL）と起算点を定義し、自動ライフサイクル機能または定期ジョブで失効・削除しなければならない。法令または監査要件のない無期限保持を禁止する。
:::

:::requirement{id=SEC-DATA-05 title="暗号学的消去（Crypto-Shredding）と消去証跡" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=cloud profile=all}
機密区分 `CONFIDENTIAL` 以上の長期保存・バックアップ対象データには、テナントまたはデータ単位の暗号鍵分離を適用し、保存期限到来または削除要求時に暗号学的消去を実施して非 PII の消去証跡を記録しなければならない。
:::

:::requirement{id=SEC-DATA-06 title="クラウドリソース棚卸しの自動突合" level=SHOULD status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=governance profile=cloud}
クラウド基盤上のバケット・データベース・シークレット・ログストアと情報資産台帳を自動で突合し、未登録リソース（シャドーデータ）および必須ラベル欠落リソースを検出・通知する仕組みを導入することを推奨する。
:::

## 2.6 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack におけるデータ管理実装]
以下は、本章の規範要件を満たす具体的な実装例である。

| 規範要件 | 具現化の考え方（汎用） | Sorane Stack における実装例 |
| --- | --- | --- |
| `SEC-DATA-01` データ最小化 | クライアント完結処理でサーバ保持をゼロ化 | `sorane-xml` / `sorane-pdf` の Wasm 検査（`connect-src 'none'` で文書アップロード自体なし） |
| `SEC-DATA-02` 資産台帳棚卸し | 機械可読スキーマによる台帳検証 | `sorane-mark` の `table-schema` / `dcat` / `dpia` フェンスと `spec-ir.json` 抽出 |
| `SEC-DATA-03` 分類・TLP ラベル | 文書メタデータとビルド時自動除外 | `sorane-mark` の `classification`（TLP 2.0 帯表示）、`watermark`、`:::internal-only`、`[redacted:]` 除外 |
| `SEC-DATA-04` 保存期限と自動失効 | 作成時 TTL 設定・自動廃棄 | `soraneSend` の配送添付物 TTL 自動期限切れ、`sorane-sites` の静的成果物世代管理 |
| `SEC-DATA-05` 暗号学的消去 | 鍵分離・復号鍵破棄で復元不能化 | `soraneSend` のアイテム単位 E2EE 鍵破棄、`mikaki` の [[term:owner-vault]]（端末内鍵破棄で暗号文を無効化） |
:::
