---
title: 第3章 セキュアシステム構築・本人確認・運用レジリエンス
description: 信頼境界、3 実行モード、マルチ CSP マッピング、Strict-CSP、本人確認（IAL/AAL/FAL）・トークン統制・最小特権、AuthZEN/Rego/Cedar 認可、CDR、硬化コンテナ・Confidential Computing、監査ログ・CRSA・復旧基準を定める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第3章 セキュアシステム構築・本人確認・運用レジリエンス

攻撃者が構成ミス・不要エンドポイント・権限の隙間を高速に探索する前提に立ち、「侵入しにくい」「侵害されても平文データが存在せず横展開できない」トポロジを設計する。本章では、抽象境界・マルチ CSP 対応・ヘッダ・本人確認・トークン・認可ポリシー・コンテナ・監査ログ・復旧基準を定める。

## 3.1 抽象信頼境界とライセンス・隔離アーキテクチャ

下図は 5 ゾーン構成と信頼境界（一方向依存・E2EE ゼロ知識リレー・[[term:isolated-git-workspace]]・[[term:cloud-kms]] 隔離）を表す。

```d2 alt="5 ゾーン信頼境界と Zero-Upload・隔離 Git ワークスペース・Cloud KMS のデータフロー図" caption="図 3.1 抽象信頼境界とデータフロー"
direction: right

client: "Client / Browser Zone\nWasm / Local CLI\nconnect-src 'none'" {
  shape: rectangle
}
edge: "Edge / Serverless Zone\nWAF + Strict-CSP + OIDC\n(Workers / Cloud Run 等)" {
  shape: rectangle
}
relay: "Zero-Knowledge Storage\nE2EE 暗号文 + TTL 自動削除\n(R2 / Cloud Storage / S3)" {
  shape: cylinder
}
gitws: "Isolated Git Workspace\n隔離フォーク + 短命トークン\n(TTL 1800s)" {
  shape: cylinder
}
kms: "Cloud KMS / HSM\n鍵分離・CMEK・Crypto-Shred\n(Cloud KMS / AWS KMS)" {
  shape: rectangle
}

client -> edge: "TLS 1.3 / Passkey"
client -> relay: "E2EE 暗号文のみ"
edge -> gitws: "短命 Bearer Token"
relay -> kms: "DEK ラップ / 破棄"
edge -> kms: "監査済み署名"
```

### 3 実行モード別のデータ境界

| 実行モード | 実行場所・永続先 | 外部通信境界 | 資格情報・鍵の保持先 |
| --- | --- | --- | --- |
| **Mode 1: Zero-Backend (PWA)** | ブラウザ内 Wasm + OPFS / File System Access API | `connect-src 'none'`（外部送信ゼロ） | なし（完全オフライン完結） |
| **Mode 2: Local Workstation** | `127.0.0.1` 限定バインドのローカルサーバ | 原則なし（明示設定時のみローカル MCP） | OS キーチェーン / IC カード（PC/SC） |
| **Mode 3: Multi-CSP Cloud** | サーバレス／エッジ実行基盤 + [[term:isolated-git-workspace]] + Remote MCP | Same-Origin 基本・許可リスト先のみ | TTL {{fork_token_ttl_seconds}} 秒の短命トークン + Passkey |

**Mode 3（クラウド実行）の標準トランザクション手順**:
1. 人間がフィッシング耐性 MFA（Passkey / WebAuthn）で認証し、対象リポジトリに対する AI タスクを開始する。
2. オーケストレータが [[term:isolated-git-workspace]] 上に一時隔離フォークを生成し、TTL {{fork_token_ttl_seconds}} 秒の短命書き込みトークンのみを発行する。
3. AI エージェントは隔離フォークへ Git push する。push イベントを契機に自動 Lint・CDR・差分サマリを生成する。
4. 人間がクライアント側検証環境でレンダリング・署名・差分を確認したうえで、Passkey 承認を実行する。
5. 本流マージ完了後（または失敗・タイムアウト時）、書き込み資格情報を即時失効・破棄する。

## 3.2 マルチ CSP アーキテクチャ対応マッピング

**Google Cloud** を含む複数クラウドおよびオンプレミス環境へ同一の設計原則を適用できるよう、抽象ケイパビリティと各基盤サービスの対応を以下に示す。

| 抽象セキュリティ機能 | Google Cloud 例 | Cloudflare 例 | AWS / オンプレミス例 |
| --- | --- | --- | --- |
| サーバレス／エッジ実行 | Cloud Run / Cloud Run functions | Workers / Pages Functions | AWS Lambda / Fargate / k8s |
| WAF・レート制限・エッジ防御 | Cloud Armor | Cloudflare WAF / Rate Limiting | AWS WAF / Envoy |
| 隔離 Git ワークスペース基盤 | Secure Source Manager（短命 IAM） | Cloudflare Artifacts（隔離フォーク） | CodeCommit / 自前 GitLab / 一時 worktree |
| 鍵管理・HSM・暗号学的消去 | Cloud KMS / Cloud HSM（CMEK） | Keyless / 外部 KMS 連携 | AWS KMS / CloudHSM / Vault |
| ワークロード認証（鍵レス） | Workload Identity Federation | OIDC + 短命 API トークン | IAM Roles Anywhere / OIDC |
| 暗号化ストレージ・TTL 削除 | Cloud Storage（Object Lifecycle） | R2（Lifecycle Rules） | S3（Lifecycle）/ MinIO |
| 監査ログ・WAF テレメトリ | Cloud Logging / Log Bucket Lock | Cloudflare Logs / Logpush | CloudWatch / OpenSearch / Loki |
| リソース棚卸し突合 | Cloud Asset Inventory | API / Terraform State エクスポート | AWS Config / Terraform State |
| 使用中データ保護（[[term:confidential-computing]]） | Confidential GKE Nodes / Confidential Space / Confidential VMs（AMD SEV-SNP・Intel TDX） | 対象外（エッジ層は平文非保持・E2EE 暗号文処理に限定） | AWS Nitro Enclaves / Azure Confidential Containers / SEV-SNP・TDX 対応ホスト |

:::informative[マルチ CSP 設計の不変条件]
どの CSP を選定しても、**① 恒久的な静的サービスアカウント鍵（JSON 鍵ファイル等）の禁止（OIDC / Workload Identity 強制）、② データ分類ラベル・保存期限タグの統一、③ 暗号学的消去可能な CMEK / E2EE 鍵分離、④ ベンダー固有 SDK 依存のアダプタ層封じ込め** を維持する。
:::

### ハイブリッド CSP 分業パターン

単一のクラウド事業者へ全面集約するのではなく、データの機密区分と要求される保証水準に応じて軽量エッジ基盤と高保証クラウド基盤を組み合わせる分業パターンを推奨する。

| 層・ワークロード | 推奨基盤特性 | 理由・統制ポイント |
| --- | --- | --- |
| 静的配信・Strict-CSP Wasm ビューア・ゼロ知識 E2EE リレー・隔離 Git ワークスペース | 軽量エッジ基盤 | 低遅延・低コスト・強固な DDoS 防御。エッジ層に平文機密を保持しない設計により基準に適合する。 |
| 本番での `CONFIDENTIAL` 以上平文処理・HSM/CMEK 鍵管理・WORM 監査ログ退避・公的調達（[[term:ismap]] / 国内リージョン固定） | 高保証クラウド基盤 | [[term:confidential-computing]]（TEE）、[[term:cloud-kms]]、別権限 WORM バケットロック、リソース棚卸し API を利用して厳格統制を満たす。 |

### 3.2.1 クラウド選定・責任共有・データレジデンシー・出口戦略（DS-310 整合）

クラウドサービスの導入・継続利用にあたっては、デジタル庁 **DS-310** に整合し、次の 4 項目を調達・設計レビュー時に文書化する。

1. **責任共有モデルの明文化**: IaaS / PaaS / SaaS の形態ごとに、CSP が担う統制（物理・ハイパーバイザ・マネージド基盤）と利用者が担う統制（IAM・データ分類・設定・監査）の境界を定義する。
2. **第三者セキュリティ評価の確認**: 機密区分 `CONFIDENTIAL` 以上のデータを扱う基盤は、**[[term:ismap]]** 登録状況、SOC 2 Type II、ISO/IEC 27017 等の第三者評価報告書を事前および年次で確認する。
3. **データレジデンシー制約**: 法令・契約・業務要件に基づき、プライマリデータ・バックアップ・監査ログ転送先の保管リージョンを固定し、意図しない越境転送をポリシーで遮断する。
4. **出口戦略（Exit Strategy）**: 恒久的な単一事業者依存を防ぐため、標準フォーマットでのデータエクスポート手順および契約終了時の完全返還・暗号学的消去証明取得の手順を事前に定める。

## 3.3 ブラウザ・静的配信の堅牢化（Strict-CSP と隔離）

公文書ビューアおよび静的公開サイトは、[Strict-CSP]{.index} ヘッダと Subresource Integrity（SRI、強度は付録 B 参照）を必須とする。

```csp preview
Content-Security-Policy:
  default-src 'self';
  script-src 'self' 'wasm-unsafe-eval';
  style-src 'self';
  img-src 'self' data:;
  worker-src 'self';
  connect-src 'none';
  object-src 'none';
  base-uri 'self';
  frame-ancestors 'none'
```

- **変換済み HTML の隔離**: 非信頼 XML / XSLT 等から生成した HTML フォームは必ず `sandbox` 属性付き `iframe`（`default-src 'none'`、スクリプト実行禁止、リンクの安全書き換え）内で描画し、親オリジンの DOM・Cookie・OPFS へアクセスさせない。
- **PDF Shadow Attack 検知**: 署名後の増分更新バイト列を検査し、正当な長期署名（LTV）証跡追加と、表示内容改ざん（Shadow Attack）を厳密に区別する。
- **ローカルプレビューサーバの防護**: ループバック（`127.0.0.1`）のみにバインドし、起動時生成のランダムケイパビリティトークン、`Referrer-Policy: no-referrer`、および状態変更リクエストに対する CSRF 検証を強制する。

## 3.4 認証・認可・本人確認・トークン統制・最小特権

認証基盤はフィッシング耐性 MFA（Passkey / WebAuthn + OpenID HAIP）へ統一し、恒久的な静的 API キーを排除する。認可判断はアプリケーションコードへ埋め込まず、[[term:authzen]] / OPA Rego / Cedar で宣言的かつ単体テスト可能に外出しする。

### 3.4.1 開発者・運用者の本人確認（DS-511 / DS-512・NIST SP 800-63-4 整合）

デジタル庁 **DS-511 / DS-512** および **NIST SP 800-63-4** に基づき、本人確認を **身元確認（Identity Proofing: IAL）**・**当人認証（Authentication: AAL）**・**フェデレーション（Federation: FAL）** の 3 要素に分解し、[[term:ial-aal-fal]] をロールのリスクに応じて割り当てる。

| ロール区分 | 身元確認（IAL） | 当人認証（AAL） | フェデレーション（FAL） | 認証器紛失・再登録時のリカバリ |
| --- | --- | --- | --- | --- |
| **一般開発者・レビューア** | IAL2 相当（公的身分証＋雇用/契約台帳突合） | AAL2 以上（フィッシング耐性 MFA、同期パスキー可） | FAL2（署名＋暗号化アサーション） | 初回と同等以上の再身元確認＋上長承認 |
| **特権運用者・リリース承認者・鍵管理者** | IAL2+ / IAL3 相当（対面または厳格検証） | **AAL3**（ハードウェア・デバイス固定 FIDO2 キー） | **FAL3 指向**（鍵保持者検証付き） | 対面またはライブネス検証＋ディープフェイク対策＋2 名承認 |
| **外部委託・一時参画者** | IAL2 相当（所属法人契約確認含む） | AAL2 以上（特権作業は AAL3） | FAL2（有効期限・案件スコープ限定） | 契約責任者立会いの再確認（電話・チャット単独リセット禁止） |

### 3.4.2 トークンのスコープ最小化・送信者制限・種別別有効期限（RFC 9700 等）

OAuth 2.0 / OIDC を利用する全システムは **RFC 9700（BCP 240）** に従い、**Implicit グラントおよび ROPC グラントを禁止**し、すべてのクライアント種別で **PKCE** と **リダイレクト URI 完全一致** を必須とする。

- **スコープと対象（Audience）の最小化**: 1 トークン 1 目的とし、ワイルドカードスコープを禁止する。受信側は `aud` / `resource` クレームを必ず検証し、サービス間委譲時は権限を縮小したトークン交換（**RFC 8693**）を用いる。
- **送信者制限（Sender-Constrained Tokens）**: 高権限 API・特権操作・ブラウザ SPA 等の漏洩リスクが高い経路では、ベアラートークンの単体利用を避け、**[[term:dpop]]（RFC 9449）** または **mTLS（RFC 8705）** でクライアント秘密鍵・証明書へ暗号学的に紐付ける。

| トークン種別 | 最大有効期限（TTL） | スコープ・対象制約 | 送信者制限・失効ルール |
| --- | --- | --- | --- |
| アクセストークン（API 利用） | **{{access_token_ttl_minutes}} 分** | 単一 `aud`・最小スコープ | DPoP / mTLS（特権系必須） |
| リフレッシュトークン | 短命（特権操作は**不使用**） | 認可済みクライアント固定 | 1 回限りローテーション＋再利用検知で全系即時失効 |
| CI/CD・ワークロード OIDC | **{{workload_oidc_ttl_minutes}} 分**（ジョブ寿命） | 特定リポ・ブランチ・環境条件固定 | 静的鍵禁止・条件不一致は拒否 |
| AI 隔離フォーク書き込み | **{{fork_token_ttl_seconds}} 秒** | 隔離フォーク単一・既定ブランチ不可 | 承認・失敗・タイムアウト時即時失効 |
| JIT 特権昇格セッション | **{{jit_session_max_hours}} 時間**（アイドル **{{jit_idle_timeout_minutes}} 分**） | チケット・対象リソース限定 | 時間満了で自動剥奪・監査ログ記録 |

### 3.4.3 最小特権・常時特権ゼロ（ZSP）・職務分離（SoD）・Break-Glass

NIST SP 800-53 Rev. 5（AC-2 / AC-5 / AC-6）および NIST SP 800-207（ゼロトラスト）に整合し、以下の権限統制を強制する。

- **[[term:zsp-jit]]**: 本番変更・鍵管理・機密データ閲覧の常時特権をゼロにし、チケット紐付け＋別担当者承認＋時間限定の JIT 昇格でのみ付与する。
- **職務分離（Separation of Duties）**: ① コード作成者と本番リリース承認者の分離、② 暗号鍵管理者と監査ログ管理者の分離、③ 権限申請者と承認者の分離を技術的に強制する。
- **アカウントライフサイクル（JML）と権限棚卸し**: 異動時は旧ロール権限を自動剥奪し、退職・契約終了時は当日中（緊急時は **{{offboarding_emergency_minutes}} 分以内**）に IdP・Git・クラウド・全アクティブトークンを一括失効する。全権限は **四半期ごとの再認証（Access Recertification）** を実施し、**{{inactive_account_days}} 日**未使用のアカウントは自動凍結する。
- **[[term:break-glass]]（緊急口座）**: 通常運用から分離し、物理セキュリティキーを 2 名分割保管する。使用時は即座に最高優先度アラートを発報し、使用後 24 時間以内の事後監査と資格情報ローテーションを実施する。

### 3.4.4 端末健全性検証と動的アクセス制御（DS-210 整合）

デジタル庁 **DS-210**（ゼロトラストアーキテクチャ適用方針）に整合し、利用者の ID 検証に加えてアクセス元の **[[term:device-posture]]** を毎回検証する。

- **検証項目**: フルディスク暗号化有効、OS・ブラウザ最新セキュリティパッチ適用、EDR / MDM 稼働、および組織発行の管理端末証明書の保持。
- **動的制御**: 未管理端末・非準拠端末（パッチ未適用、暗号化無効等）からのソースコードリポジトリ、本番クラウド管理画面、機密データストアへのアクセスを動的に拒否または読み取り専用へ制限する。

下図は、本人確認（IAL3 / AAL3）・端末健全性検証（DS-210）・送信者制限トークン発行（DPoP / mTLS）・常時特権ゼロ（ZSP）下での一時的特権昇格（JIT / Break-Glass）と監査記録の標準シーケンスを示す。

```mermaid alt="開発者・運用者が厳格本人確認とPasskey認証、端末健全性検証を経て送信者制限トークンを取得し、職務分離と2名承認を伴うJIT特権昇格で短命権限を得て本番基盤やKMSへアクセスし、全操作をWORM監査ログへ記録するシーケンス図" caption="図 3.2 本人確認（IAL/AAL）・端末健全性・送信者制限トークン・JIT/ZSP 特権昇格シーケンス"
sequenceDiagram
  actor User as 開発者 / 運用者
  participant IdP as 本人確認 / IdP (IAL3・AAL3)
  participant PDP as 動的認可 / JIT (Rego・Cedar)
  participant Target as 本番基盤 / Cloud KMS

  User->>IdP: 1. 厳格本人確認 + Passkey (FIDO2)
  Note over IdP: 端末健全性 (DS-210) 検証・非準拠端末拒否
  IdP-->>User: 2. 送信者制限トークン (DPoP / mTLS・短命 TTL)
  User->>PDP: 3. JIT 特権昇格 / Break-Glass 申請
  Note over PDP: 常時特権ゼロ (ZSP)・職務分離 (SoD)・2 名承認
  PDP-->>Target: 4. 最小スコープ一時権限発行 (TTL 1h)
  Target-->>User: 5. 実行結果返却 & WORM 監査ログ記録
```

### OPA Rego 認可ポリシー（隔離フォーク・Passkey 承認ゲート）

```rego preview
package secstd.authz.workspace

default allow := false

# 読み取りはフィッシング耐性 MFA 済みかつ対象リポジトリ権限保持者のみ許可
allow if {
  input.action == "repo:read"
  input.authenticated == true
  input.mfa_phishing_resistant == true
  input.repo in input.principal.allowed_repos
}

# AI エージェントの書き込みは隔離フォークかつ TTL 1800 秒以下の短命トークンのみ許可
allow if {
  input.action == "fork:push"
  input.principal.kind == "ai_agent"
  input.target.is_isolated_fork == true
  input.target.is_default_branch == false
  input.token.ttl_seconds <= 1800
}

# 本流マージ・本番公開・鍵ローテーションは人間の Passkey 承認が必須
allow if {
  input.action in {"main:merge", "release:publish", "key:rotate"}
  input.principal.kind == "human"
  input.mfa_phishing_resistant == true
  input.approval.webauthn_verified == true
}
```

### Cedar 認可ポリシー（本番操作保護）

```cedar preview
@id("POL-MAIN-RELEASE-GATE")
permit(
  principal,
  action in [Action::"MergeMain", Action::"PublishRelease"],
  resource
) when {
  principal.kind == "human" &&
  context.passkey_verified == true &&
  context.ci_all_gates_passed == true &&
  context.slsa_attestation_verified == true
};
```

## 3.5 IAM 権限マトリクスとネットワーク境界マトリクス

```iam-matrix
title: 主体別権限マトリクス
rules:
  - principal: Operator
    read_source: allow
    push_isolated_fork: allow
    merge_main_or_release: "allow (Passkey)"
    access_prod_keys: "allow (KMS/HSM/OIDC)"
    execute_content: deny
  - principal: Author (Human)
    read_source: allow
    push_isolated_fork: allow
    merge_main_or_release: "deny (PR review required)"
    access_prod_keys: deny
    execute_content: deny
  - principal: AI Agent (MCP/Remediation)
    read_source: "allow (edition-filtered)"
    push_isolated_fork: "allow (TTL 1800s)"
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
  - principal: Encrypted Relay Service
    read_source: "deny (E2EE ciphertext only)"
    push_isolated_fork: deny
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
  - principal: Reader / Browser
    read_source: "allow (public static only)"
    push_isolated_fork: deny
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
```

```network-matrix
title: 通信・Egress 境界マトリクス
rules:
  - id: NET-01
    source: Offline Viewer / Mode 1
    destination: Any External Host
    protocol: "*"
    action: deny
    control: "connect-src 'none' + Zero-Upload"
  - id: NET-02
    source: Local Preview Server
    destination: "127.0.0.1"
    protocol: HTTP/1.1
    action: allow
    control: "Loopback only + Capability Token + CSRF check"
  - id: NET-03
    source: Cloud Orchestrator (Mode 3)
    destination: Isolated Git Workspace API
    protocol: TLS 1.3
    action: allow
    control: "Scoped short-lived token (TTL 1800s)"
  - id: NET-04
    source: Cloud Orchestrator (Mode 3)
    destination: Arbitrary User-Supplied URL
    protocol: HTTP/HTTPS
    action: deny
    control: "SSRF Guard (no arbitrary outbound fetch)"
  - id: NET-05
    source: Encrypted Relay Service
    destination: Push / Webhook Endpoint
    protocol: TLS 1.3 (HTTPS)
    action: "allow (allowlist)"
    control: "Private IP / Metadata IP block + Signed payload"
```

### Dead API 棚卸し・撤去手順

全 API ゲートウェイ・サーバレス関数は OpenAPI / ルート定義ファイルから公開エンドポイント一覧を自動抽出し、① 90 日間トラフィックゼロ、② オーナー未登録、③ 廃止バージョン残存のいずれかに該当するルートを検知後 {{dead_api_days}} 暦日以内に `410 Gone` 応答化またはルート削除する。

## 3.6 硬化コンテナ構築基準と Confidential Computing（TEE）適用

コンテナで稼働するコンポーネントは、マルチステージビルド、非 `root` 実行、最小ベースイメージ（`distroless`）、`HEALTHCHECK` を必須とし、本番マニフェストでは SHA-256 ダイジェスト固定を CI で検証する。

```dockerfile preview
FROM rust:1.96-slim AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --locked --release --bin relay-service

FROM gcr.io/distroless/cc-debian12:nonroot
USER nonroot
COPY --from=builder /src/target/release/relay-service /usr/local/bin/relay-service
HEALTHCHECK CMD ["/usr/local/bin/relay-service", "--health"]
ENTRYPOINT ["/usr/local/bin/relay-service"]
```

### Confidential Computing（使用中データ保護）の適用条件

本基準の第一原則は **端末内完結（Zero-Upload）および E2EE による平文非保持** である。Cloudflare Workers 等の軽量エッジ実行基盤ではハードウェア TEE を直接選択できないため、**エッジ層は静的配信・認可プロキシ・暗号文リレーに限定して平文を保持しないことで適合とする**。

一方、業務要件上やむを得ずサーバ側コンテナ内で **`CONFIDENTIAL` 以上の平文データ**（復号・集計・署名鍵操作・機密 AI 推論等）を処理する場合は、通信時（TLS 1.3）・保管時（CMEK / E2EE）に加えて、**使用中データ（Data-in-Use）を [[term:confidential-computing]] で保護する**。

1. **ハードウェアメモリ暗号化（TEE）**: AMD SEV-SNP / Intel TDX（または同等のハードウェア TEE）対応ノード・エンクレーブ上でコンテナを実行し、ハイパーバイザおよびクラウド事業者運用者からのメモリ読み出しを遮断する。
2. **リモートアテステーション連動の鍵解放**: TEE のハードウェア計測値と SHA-256 ダイジェスト固定されたコンテナイメージの真正性を検証したワークロードに限り、Workload Identity Federation / [[term:cloud-kms]]（例: Google Cloud Confidential Space + Workload Identity Pool、AWS Nitro Enclaves KMS 条件）経由で復号鍵を払い出す。
3. **運用・デバッグ面の遮断**: 機密ワークロードに対して SSH・デバッグシェル・シリアルコンソール閲覧・非暗号化コアダンプ取得を無効化する。

```d2 alt="利用者の暗号化データをハードウェア隔離TEEコンテナ内で復号・処理する際、リモートアテステーションで測定値とコンテナダイジェストを検証したワークロードに限りCloud KMSから復号鍵を解放し、非PII監査イベントをWORM記録する構成図" caption="図 3.3 Confidential Computing（TEE）リモートアテステーションと条件付き KMS 鍵解放フロー"
direction: right

client: "クライアント / 呼出元\n機密ペイロード送信\n(通信時暗号化 TLS)"
tee: "ハードウェア隔離 TEE\n暗号化メモリ (SEV-SNP / TDX 等)\nSSH・デバッグ面無効化"
attest: "リモートアテステーション\nハードウェア計測値 &\nコンテナダイジェスト検証"
kms: "Cloud KMS / HSM\n条件付き鍵解放ポリシー\n(Attestation 合格時のみ)" { shape: cylinder }
audit: "WORM 監査ログ\n鍵解放・実行証跡\n(別権限アカウント隔離)" { shape: cylinder }

client -> tee: "暗号化データ"
tee -> attest: "ハードウェア証跡提出"
attest -> kms: "真正性確認トークン"
kms -> tee: "DEK 解放 (TEE 内部限定)"
tee -> audit: "非 PII 監査イベント"
```

## 3.7 監査ログ設計・常時診断（CRSA）・復旧レジリエンス（DS-211 / DS-220 / DS-222 整合）

侵入の早期発見・公開面リスクの常時削減・万一の侵害時における確実な事業復旧を、下図の 4 段階レジリエンス循環ループとして統合運用する。

```d2 alt="別権限WORM監査ログ収集（DS-222）からASM/CSPMによる常時リスク診断CRSA（DS-211）、振る舞い検知とDead API撤去・自動封じ込め、イミュータブルバックアップからの年次クリーン復旧訓練（DS-220）へ循環する運用レジリエンス図" caption="図 3.4 運用レジリエンス循環ループ（WORM 監査ログ → CRSA → 封じ込め → 復旧訓練）"
direction: right

log: "1. WORM 監査ログ\n構造化 JSON・UTC 同期\n別権限アカウント隔離 (DS-222)" { shape: cylinder }
crsa: "2. 常時リスク診断 (CRSA)\nASM 公開資産自動発見\nCSPM 構成逸脱検知 (DS-211)"
contain: "3. 検知・封じ込め・撤去\nSigma 異常検知・自動遮断\nDead API 14 日以内撤去"
recover: "4. 復旧・レジリエンス\nイミュータブルバックアップ\n年次クリーン復旧訓練 (DS-220)" { shape: cylinder }

log -> crsa: "SIEM 集約・相関分析"
crsa -> contain: "逸脱・異常アラート"
contain -> recover: "侵害時クリーン復元"
recover -> log: "RTO 実測・設計改善還流"
```

### 監査ログ取得・改ざん防止（DS-222）

侵入検知と事後フォレンジックを可能にするため、すべてのシステムは構造化 JSON 形式で以下の必須ログを取得し、**UTC 時刻同期（NTP）** を維持する。ログは本番運用権限から分離された **別アカウント／別権限の改ざん防止ストア（WORM / Object Lock 等）** へリアルタイム転送し、SIEM 等へ集約する。

| ログ種別 | 必須記録項目（PII 非含有） | 改ざん防止・保全 |
| --- | --- | --- |
| 認証・MFA ログ | 仮名主体 ID、認証方式（AAL）、成否、端末健全性結果、UTC 時刻 | WORM 転送・3 年保存 |
| 認可・特権操作ログ | 主体 ID、対象リソース、要求/許可結果、JIT チケット ID | WORM 転送・ハッシュ連鎖 |
| データアクセス・消去ログ | 資産 ID、データ分類、操作種別、暗号学的消去の鍵 ID | WORM 転送・監査記録 |
| 構成変更・CI/CD ログ | 変更差分参照、承認者 MFA 結果、ビルド来歴 ID | WORM 転送・改ざん検知 |
| ネットワーク・WAF/DNS/Egress | 送信元 IP/ASN、宛先、HTTP ステータス、遮断ルール ID | 集約分析・90 日保存 |

### 常時リスク診断・対処（DS-211: [[term:crsa]]）

- **[[term:asm-cspm]] の継続運用**: 外部公開資産（ドメイン・IP・API・証明書）を自動発見し、クラウド構成ミス・公開バケット・過剰 IAM・設定ドリフトを常時検出する。
- **Dead API 撤去・是正連動**: 検出された未登録公開資産や重大構成逸脱は自動的にチケット起票し、Dead API は {{dead_api_days}} 暦日以内に撤去・無効化する。

### サイバーレジリエンスと復旧（DS-220 / NIST CSF 2.0 Recover）

- **RPO / RTO とイミュータブルバックアップ**: 重要システムごとに許容データ損失時間（RPO）と目標復旧時間（RTO）を定義し、本番管理者権限では削除・暗号化解除できない **イミュータブル（WORM）バックアップ** を別リージョン／別アカウントへ隔離保管する。
- **クリーン環境へのリストア訓練**: 年 1 回以上、本番と隔離されたクリーン環境へバックアップから復元し、整合性検証・所要時間測定（RTO 達成確認）を実施する。

## 3.8 第3章 規範要件

:::requirement{id=SEC-SYS-01 title="Strict-CSP と SRI 整合性検証の強制" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=viewer profile=web}
すべての公開 HTML および公文書ビューアは `'unsafe-inline'`・`'unsafe-eval'`・`object-src` を禁止した [[term:strict-csp]] ヘッダと Subresource Integrity（SRI、強度は付録 B 参照）属性を付与して配信しなければならない。
:::

:::requirement{id=SEC-SYS-02 title="フィッシング耐性 MFA と鍵レス認証の必須化" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=cloud}
運用者権限・本流ブランチ統合・本番リリース署名・鍵ローテーションには、フィッシング耐性 MFA（WebAuthn Passkey）を必須とし、ワークロード間認証には短命 OIDC / Workload Identity を用いること。静的パスワードおよび恒久的サービス鍵の配布を禁止する。
:::

:::requirement{id=SEC-SYS-03 title="隔離フォークと短命書き込みトークン" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=studio profile=cloud}
AI エージェントへ発行するリポジトリ書き込み資格情報は、[[term:isolated-git-workspace]] 上の隔離フォークに限定し、有効期限（TTL）を {{fork_token_ttl_seconds}} 秒以下に設定しなければならない。
:::

:::requirement{id=SEC-SYS-04 title="CDR 無害化パイプラインと iframe 隔離" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=xml-pdf profile=all}
外部由来の XML・PDF・ZIP を描画または変換する処理は、静的セキュリティ監査および [[term:cdr]] 無害化パイプラインを通過したデータのみを下流レンダラへ渡し、HTML 描画は `sandbox` 付き `iframe` 内に隔離しなければならない。
:::

:::requirement{id=SEC-SYS-05 title="硬化コンテナとダイジェスト固定" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=container}
本番稼働コンテナはマルチステージビルド・非 `root` 実行ユーザー・`HEALTHCHECK` 定義・SHA-256 ダイジェストピン留め済みベースイメージを使用し、ビルドツールチェーンまたはシェルを実行イメージへ残存させることを禁止する。
:::

:::requirement{id=SEC-SYS-06 title="ローカルプレビューのループバック限定と CSRF 防御" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=preview profile=local}
ローカルプレビューサーバはループバックアドレス `127.0.0.1` のみにバインドし、ランダムケイパビリティトークン、`Referrer-Policy: no-referrer`、および状態変更リクエストに対する CSRF 検証を強制しなければならない。
:::

:::requirement{id=SEC-SYS-07 title="機密平文処理コンテナの Confidential Computing 適用" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=container}
業務要件上サーバ側コンテナ内で `CONFIDENTIAL` 以上の平文データ処理（復号・集計・署名鍵操作・機密 AI 推論等）を本番稼働させる場合は、[[term:confidential-computing]]（AMD SEV-SNP / Intel TDX 等のハードウェア TEE）上で実行し、リモートアテステーションで検証されたダイジェスト固定コンテナのみへ復号鍵を解放しなければならない。TEE を利用できない軽量エッジ実行基盤では、機密平文を保持・復号する本番機能を有効化してはならない（必要な場合は TEE 基盤への移管、クライアント端末からの直接提示への転換、または `SEC-GOV-03` に基づく期限付き例外承認を要する）。
:::

:::requirement{id=SEC-SYS-08 title="開発者・運用者の本人確認・認証保証・リカバリ統制" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=all}
開発者および運用者のオンボーディング時には DS-511 / NIST SP 800-63-4 に整合する身元確認（IAL2 以上）を実施し、特権運用者・リリース承認者・鍵管理者にはハードウェア固定のフィッシング耐性認証（AAL3 相当）を必須とする。認証器紛失時のリカバリは初回と同等以上の再身元確認とディープフェイク対策を経なければならず、電話やチャット単独での MFA リセットを禁止する。
:::

:::requirement{id=SEC-SYS-09 title="トークン最小スコープ・種別別 TTL・送信者制限" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=cloud}
OAuth 2.0 / OIDC を利用するシステムは RFC 9700 に準拠し（Implicit・ROPC 禁止、PKCE 必須、リダイレクト URI 完全一致）、ワイルドカードスコープの禁止・`aud` 検証・種別別 TTL 上限（アクセストークン {{access_token_ttl_minutes}} 分、ワークロード OIDC {{workload_oidc_ttl_minutes}} 分、隔離フォーク {{fork_token_ttl_seconds}} 秒）を強制しなければならない。高権限 API のトークンは [[term:dpop]]（RFC 9449）または mTLS（RFC 8705）による送信者制限を適用しなければならない。
:::

:::requirement{id=SEC-SYS-10 title="常時特権ゼロ・職務分離・権限棚卸し・Break-Glass 統制" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=all}
本番・鍵管理権限には [[term:zsp-jit]] と職務分離（作成者・承認者・監査管理者の分離）を適用し、退職・契約終了時は当日中（緊急時 {{offboarding_emergency_minutes}} 分以内）に全アクセスとトークンを失効させなければならない。四半期ごとの権限再認証、{{inactive_account_days}} 日未使用アカウントの凍結、および [[term:break-glass]] 口座の分割保管・利用時即時アラート・24 時間以内ローテーションを必須とする。
:::

:::requirement{id=SEC-SYS-11 title="開発者・運用者端末の健全性検証と動的アクセス制御" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=cloud}
特権運用者およびソースコード・機密データへアクセスする開発者の端末は [[term:device-posture]]（ディスク暗号化・OS/ブラウザ更新・EDR/MDM 稼働・管理端末証明書）をアクセス時に検証し、非準拠端末からのアクセスを動的に拒否または制限しなければならない。
:::

:::requirement{id=SEC-SYS-12 title="クラウド選定評価・責任共有・データレジデンシー・出口戦略" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=cloud profile=cloud}
`CONFIDENTIAL` 以上のデータを扱うクラウド基盤は、責任共有境界の文書化、第三者評価（[[term:ismap]]・SOC 2 Type II・ISO/IEC 27017 等）の事前・年次確認、データ・ログ・バックアップのリージョン制約、および契約終了時の返還・消去を含む出口戦略を整備しなければならない。
:::

:::requirement{id=SEC-SYS-13 title="必須監査ログの取得・UTC 時刻同期・改ざん防止保全" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=all}
すべての本番システムは認証・認可・特権操作・データアクセス/消去・構成変更・WAF/DNS/Egress の必須ログを UTC 時刻同期済みの構造化形式で取得し、本番権限から分離された改ざん防止ストア（WORM 等）へ即時転送しなければならない。
:::

:::requirement{id=SEC-SYS-14 title="ASM/CSPM 常時診断とイミュータブルバックアップ復旧訓練" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
外部公開面とクラウド構成は [[term:asm-cspm]] による [[term:crsa]] で常時監視しなければならない。また重要システムごとに RPO/RTO を定め、隔離されたイミュータブルバックアップからのクリーン環境リストア訓練を年 1 回以上実施しなければならない。
:::

## 3.9 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack におけるシステム構築例]
- **4 層分離とライセンス隔離**: Layer 0 コア（MIT/Apache-2.0、Rust/Wasm）、Layer 1 サービス（`soraneSend`, `mikaki`, `sorane-sites`, `moji`）、Layer 2 ワークベンチ（`sorane` CLI / MCP / Studio）を下流の `AGPL-3.0-only` 製品群から一方向分離している。
- **マルチ CSP ハイブリッド実装**: Cloudflare を静的配信（`sorane-sites` / `sorane.dev` / `faq` / `pp2026` / `pqc`）・ゼロ知識 E2EE リレー（`soraneSend` パブリック）・隔離 Git ワークスペース（`sorane studio` Mode 3 / `env.ARTIFACTS`）の主軸とし、Google Cloud は ① 別プロジェクト／別権限の WORM 監査ログ退避先、② `soraneSend` の規制・[[term:ismap]]・国内リージョン適合プロファイル（Cloud Run / Confidential Space + Cloud KMS）、③ 将来本番で `CONFIDENTIAL` 以上の平文復号を有効化する場合（例: `mikaki` UserInfo 復号）の TEE 実行基盤として分業する。
:::
