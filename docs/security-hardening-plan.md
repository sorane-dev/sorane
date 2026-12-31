# Sorane Stack 堅牢化計画（`SORANE-SEC-GL` 適合ロードマップ）

- **準拠基準**: `SORANE-SEC-GL` v0.1.0-draft（[spec-suite.toml](security/spec-suite.toml) / 全 9 章・付録 A/B・全 61 規範要件・全 23 納品成果物）
- **対象範囲**: `sorane-dev` 全 17 リポジトリ（Layer 0: 7 / Layer 1: 8 / Layer 2: 1 / 下流 `docs`: 1）
- **制約・関連設計**: [横断アーキテクチャ設計書](architecture.md) / [ADR-0001: エコシステム境界・ライセンス境界・`docs` 分離方針](adr/0001-ecosystem-boundaries-and-docs-separation.md) / [ADR-0002: Phase 1B 移管設計](adr/0002-phase1b-gov-and-trust-migration.md) / [ADR-0003: OKFC 手続きポータル連携・AI FAQ 調製パイプライン](adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md)
- **策定・監査基準日**: 2026-12-30
- **ステータス**: Wave 0〜4.4 実装・ローカル検証完了（未コミット・段階反映待ち）

---

## 1. 基本戦略

全 17 リポジトリを `SORANE-SEC-GL` に照らして実測監査した結果、個々のリポジトリ単位では高水準な実装資産がすでに揃っている一方、横断的な標準化が未了で「局所的な強み」と「具体的な欠陥・空白」が混在している状態にある。

本計画では **3 つの柱** で無駄な再実装や過剰設計を避けながら、実効性の高い堅牢化を段階的に進める。

1. **既存 4 拠点のゴールドスタンダード資産を再発明せず横展開する**
   - `send`: 独立 SLSA v1.1 Build L3 Observer、`ML-DSA-87` / `SLH-DSA` リリース署名、CBOM ドリフト検知（`checkCbomSourceCoverage`）、`deny.toml`、RFC 9116 `security.txt`、Crypto-Shredding + ハッシュ連鎖監査ログ、SSRF ガード、GCP TEE プリミティブ（`tee_gcp.rs`）
   - `mikaki`: SHA-256 固定セキュリティ CI（`gitleaks` / `zizmor` / `osv-scanner`）、7 日クールダウン付き Dependabot、Passkey / DPoP OIDC、ASVS 5.0.0 ベースの保証計画
   - `sites` + `pp2026` / `pqc`: `viewer-strict`、`sorane verify-viewer`、`site-build-evidence.mjs`、SLSA L3 静的配備 + 配備後バイト比較（`cmp -s`）
   - `sorane`: `SORANE-SEC-GL` 正本、FEEL 決定表自動検証、統一 CLI / MCP、スタック横断ガバナンス成果物（`DLV-01..23`）のハブ
2. **3 ティア適合モデル（`SORANE-SEC-GL` 1.1 節）で適用濃淡を明確化する**
   - **Tier 1（高保証サービス・認証・暗号・AI 基盤）**: `mikaki`, `send`, `sorane`（`sorane-mcp` / `studio`）, `sites`（`admin-worker`）, `moji`（認証・レビュー）, `faq`（AI 検索バックエンド）。全 `MUST` 要件を完全適用。
   - **Tier 2（コアライブラリ・ローカル CLI・Wasm モジュール）**: `trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc`。`SEC-CODE`（メモリ安全・パニック回避・境界上限・CDR・ファジング）と `SEC-SC`（`deny.toml`・SHA 固定・ロックビルド・SLSA L3・組織共通 PQC 署名）を厳格適用。暗号・PQC 実行要件は暗号モジュール（`trust`, `pdf`, `xml`, `mark` X.509）に限定し、非暗号ユーティリティ（`font`, `typeset`, `okfc`）は対象外とする。`okfc` は読取専用防御設定・上限付きのネイティブ SQLite アダプタ枠として管理する。
   - **Tier 3（静的公開サイト・下流統合製品）**: `sorane.dev`, `pp2026`, `pqc`, `sites` 静的出力, 下流 `docs`。Strict-CSP、HSTS `preload`、SHA-384 SRI、`/.well-known/security.txt`、外部トラッキング JS 排除、CI SHA 固定、配備来歴検証を適用。下流 `docs`（`AGPL-3.0-only`）は `sorane` 保守境界（`www/`, `worker/`, Gemini/AI ゲート, CI/BOM, `crates/sorane-*`）へ厳格適用し、`upstream/main` 由来の `ibis-*` 本体は ADR-0001 に従い非改変とする。
3. **Cloudflare 主軸 + Google Cloud ハイブリッド分業を維持する**
   - 全面的な単一クラウド移管は行わず、**「平文を持たない層は Cloudflare、平文・KMS・TEE・WORM・ISMAP が要る層だけ Google Cloud」** の役割分担で安全性・コスト・遅延を両立する。

```mermaid alt="Cloudflare エッジ平文非保持層と Google Cloud WORM 監査ログ退避・規制プロファイル・将来 TEE 層のハイブリッド分業構成図" caption="図 1 Cloudflare と Google Cloud のハイブリッド分業"
flowchart LR
  subgraph CF["Cloudflare (エッジ・平文非保持)"]
    CF1["静的サイト / Strict-CSP Wasm ビューア"]
    CF2["ゼロ知識 E2EE リレー (send パブリック)"]
    CF3["隔離 Git ワークスペース (env.ARTIFACTS)"]
  end

  subgraph GCP["Google Cloud (高保証・TEE・監査保管)"]
    GCP1["WORM 監査ログ退避 (Bucket Lock / 別権限)"]
    GCP2["send 規制 / ISMAP / 国内固定プロファイル (Cloud Run / KMS)"]
    GCP3["将来の平文復号 TEE (Confidential Space / SEV-SNP・TDX)"]
  end

  CF1 -->|"監査ログ非同期退避"| GCP1
  CF2 -->|"監査ログ非同期退避"| GCP1
  CF3 -->|"監査ログ非同期退避"| GCP1
  CF2 -.->|"規制調達時切替"| GCP2
  CF3 -.->|"平文処理が必要になった場合"| GCP3
```

---

## 2. 確定した設計判断（Open Decisions 解消記録）

計画策定時に論点となった 6 項目について、利用者影響・運用負担・基準整合を踏まえて以下の方針を確定した。

| # | 論点 | 確定方針 | 根拠・利用者影響 |
| :-: | --- | --- | --- |
| **1** | `mikaki/crates/userinfo-claim-worker` のエッジ平文復号（`SEC-SYS-07`） | **本番では共有ポリシー無効を維持（現行違反ゼロ）。** 将来本番で OIDC `/userinfo` の平文復号が必要になった段階で、Google Cloud Confidential Space（TEE）+ Cloud KMS へ移管するか、ブラウザ端末内から RP へ直接提示（OID4VP 等）へ転換する。 | 非 TEE エッジ上で機密平文を復号しない原則を守りつつ、現時点で過剰な TEE 投資や OIDC 互換性の喪失を回避する。 |
| **2** | `pqc` / `sorane.dev` の外部アナリティクス vs Strict-CSP（`SEC-SYS-01`, `SEC-DATA-01`） | **`pqc/sorane.yaml` の Google Analytics (`G-9NGPSGN9HD`) および `sorane.dev` の Cloudflare Web Analytics JS を撤去** し、全公開サイトを `csp_profile: strict` に統一する。集計が必要な場合はエッジ／サーバ側の匿名集計へ切り替える。 | 利用者への不利益はゼロ（高速化・トラッカー消滅でプラス）。CSP 例外が消滅し保守も単純化する。 |
| **3** | `sorane-okfc` の C SQLite 同梱（`SEC-CODE-01`, `SEC-CODE-03`） | **Pure-Rust SQLite 再実装は行わず、境界制限付きネイティブ専用アダプタ枠として管理する。** 読取専用防御設定に加え、`SQLITE_LIMIT_*`・`progress_handler`・クエリ長/トークン上限・`classification` / `:::internal-only` / `[redacted:]` フィルタを徹底する。ブラウザ配布は ADR-0003 どおり `data/faq.json` を維持する。 | 利用者影響ゼロ。再実装による莫大な保守コストと新規バグ混入を回避しつつ攻撃面を局所化する。 |
| **4** | `sorane-dev/docs` の堅牢化スコープ（ADR-0001 整合） | **`www/`・`worker/`・Gemini/AI ゲート（明示オプトイン・4,000 字自動送信廃止・ZDR/DLP ガード・書込前承認）・CI/BOM・`crates/sorane-*` を厳格適合対象** とし、`upstream/main` 由来の `ibis-*` コア（`unwrap` 1,447 件や FFI `unsafe` 等）は差分最小化のため対象外／特例扱いとする。 | 初回 AI 送信の明示クリックのみ増えるが、公文書・機密文書の無断外部送信リスクを構造的に排除できる。 |
| **5** | 17 リポジトリ共通 CI/CD の配布方式 | **`sorane-dev/.github`（または `sorane-dev/sorane`）に再利用ワークフローを集約**（`security-checks`, `rust-deny-cbom`, `slsa-pqc-release`, Egress 制御, IaC 検査）し、全 17 リポから 40 桁コミット SHA でピン留め参照する。 | 利用者影響ゼロ。17 リポ間の設定ドリフトを防ぎ保守コストを大幅に下げる。 |
| **6** | `ML-DSA-87` リリース署名鍵の保管単位（`SEC-SC-02`） | **組織共通 1 鍵（または L0 コア / L1 サービスの 2 鍵構成）** を隔離環境／HSM で管理し、`SLH-DSA-SHAKE-256f` をバックアップ署名方式として併用、公開鍵を固定配布する。 | 17 個の個別鍵運用を回避し、利用者側も 1〜2 個の公開鍵ピン留めで検証できる。 |

---

## 3. 全 17 リポジトリ ティア分類・現状ギャップマトリクス

凡例: `○` 適合 / `△` 部分適合 / `×` 未適合・重大ギャップ / `—` 適用外

| 層 | リポ | ティア | `SEC-CODE` (安全/上限/fuzz) | `SEC-SYS-01/05/06` (CSP/コンテナ) | `SEC-SYS-02/07..11` (IAM/TEE) | `SEC-AI` (MCP/RAG/ZDR) | `SEC-SC-03/04/07` (SHA/deny/Egress) | `SEC-SC-01/02/05` (SLSA/PQC/SBOM) | `SEC-PQC` (CBOM/移行) | `SEC-DATA/REM/GOV` (`sec.txt`/運用) |
| :---: | --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| L0 | `trust` | Tier 2 | ○ (fuzz 無) | — | ○ (OIDC pub) | — | △ (deny/Egress 無) | × | △ (co-wrap 可・zeroize 無) | × |
| L0 | `pdf` | Tier 2 | ○ (fuzz 無) | △ (SRI 任意) | ○ (OIDC pub) | — | △ (deny/Egress 無) | × | △ (PQC 任意・CBOM 無) | × |
| L0 | `xml` | Tier 2 | △ (bin lint・`gov` 漏えい) | △ (manifest 未署名) | △ (`gov` PKCE 任意) | — | △ (deny/Egress 無) | △ (SBOM 有) | △ (`gov` RSA 固定・CBOM 無) | × |
| L0 | `mark` | Tier 2 | △ (unwrap 304 件) | △ (preview `==`・`innerHTML`) | △ (VSCE PAT) | △ (厳格モード未実装) | △ (deny/VSCE 未固定) | △ (SBOM 有) | △ (CBOM 無) | × |
| L0 | `typeset` | Tier 2 | △ (unwrap 13 件) | △ (Wasm SRI 無) | ○ (OIDC pub) | — | △ (veraPDF 未検証) | △ (SBOM 有) | — | × |
| L0 | `font` | Tier 2 | △ (lint/上限無) | △ (CSS URL 検証弱) | — | — | △ (deny/persist 無) | × | — | × (`SECURITY.md` 無) |
| L0 | `okfc` | Tier 2 (限定枠) | × (上限・防御不足) | — | — | × (TLP/`internal-only` 未対応) | △ (deny/persist 無) | × | — | × (`SECURITY.md` 無) |
| L1 | `send` | Tier 1 | △ (unsafe 1 件・lint 無) | △ (HSTS/PP/HC 無) | × (静的 admin token) | △ (annotations/kill 無) | △ (zizmor/Egress 無) | ○ (基準実装) | ○ (基準実装) | △ (`sec.txt`/Shred 有) |
| L1 | `mikaki` | Tier 1 | △ (unwrap lint 無) | × (root Dockerfile・inline style) | △ (UserInfo 本番無効維持) | △ (`destructiveHint` 差異) | △ (deny/Egress 無) | △ (SLSA L3/PQC 無) | △ (非 hybrid・drift 無) | △ (ASVS 計画有・`sec.txt` 無) |
| L1 | `sites` | Tier 1 / 3 | ○ | △ (既定 standard・preview token 無) | ○ (`mikaki` OIDC) | △ (remote MCP 無注釈) | △ (SLSA 旧 tag・Egress 無) | △ (SLSA v1.0・PQC 無) | △ (sunset 日付無) | × (`security.txt` 無) |
| L1 | `moji` | Tier 1 | △ (unsafe 1 件・lint 無) | × (全体 `/*` ヘッダ無) | × (30d/90d 静的 token) | △ (`mcp.rs` 注釈無・AIBOM 無) | × (Actions 6 件未固定) | × | × | × (`SECURITY.md` 無) |
| L1 | `faq` | Tier 1 | ○ | × (Dockerfile root/未固定) | ○ | △ (ZDR 既定 false・AIBOM 無) | △ (pip hash/IaC 無) | △ (SBOM 有) | — | △ (診断実績有・`sec.txt` 無) |
| L1 | `sorane.dev` | Tier 3 | ○ | △ (standard CSP・viewer 未署名) | — | — | × (`ref: main` 浮動) | × | — | × (`security.txt` 無) |
| L1 | `pp2026` | Tier 3 | ○ | △ (standard CSP・SRI 無) | — | △ (AIBOM 無) | △ (audit/Egress 無) | △ (SLSA L3 有・PQC 無) | △ (CBOM 有) | × (`security.txt` 無) |
| L1 | `pqc` | Tier 3 | ○ | × (GA 読込・standard CSP) | — | △ (AI 開示有) | △ (audit/Egress 無) | △ (SLSA L3 有・PQC 無) | △ (CBOM 有) | × (`security.txt` 無) |
| L2 | `sorane` | Tier 1 | × (symlink 脱出・ref 注入) | — | × (TTL > 1800 許容) | × (11 ツール注釈無・無制限) | △ (deny/SEC-GL CI 無) | × | × | × (`DLV-01..23` 実体無) |
| 下流 | `docs` | Tier 3 (境界) | △ (`sorane-*` lint 無) | × (`_headers` 空白・sandbox 無・`innerHTML`) | △ (30d セッション・CSRF 無) | × (Gemini 4,000 字自動送信・ZDR 無) | × (17 WF/92 件未固定・`deny` 未実行) | △ (一部 attest・PQC 無) | △ (CBOM 未 attest・VC 古典) | × (`SECURITY.md` 上流のみ) |

> 注記: `okfc` の C SQLite 同梱は上記判断 #3 のとおりネイティブ限定枠として境界上限とフィルタを適用する。`docs` の `upstream/main` 由来クレートは判断 #4 のとおり改修対象外とし、表は `sorane` 保守境界の評価を示す。

---

## 4. 段階的実行ロードマップ（Wave 0〜4）

### Wave 0: 緊急・重大欠陥（P0）の即時是正（1〜2 週間）

実攻撃面や設計不変条件に直接抵触する欠陥を最優先で解消する。

| # | 対象リポ | 修正内容（実測ファイル根拠） | 対応要件 | 完了条件（検証基準） |
| :-: | --- | --- | --- | --- |
| **0.1** | `sorane` | **シンボリックリンク脱出・引数注入・TTL 未強制の修正**<br>- `crates/sorane-workspace/src/local.rs`: `resolve_for_write` で全祖先ディレクトリを `symlink_metadata` で逐次検査し、未作成親やダングリングリンク経由のルート外書込を拒否。`delete_file` のリンク先削除も禁止。<br>- `crates/sorane-cli/src/main.rs`: `git_changed_paths` の `since_ref` で先頭 `-` 拒否・許可文字制限（`faq-nightly.yml` 入力対策）。`--write-proposal` も安全書込へ統一。<br>- `crates/sorane-workspace/src/artifacts.rs`: `ScopedToken::new` で `ttl_seconds <= 1800` を型強制＋`Zeroizing<String>` 化。`account_id`/`namespace`/`repo`/`service` の文字検証と非デフォルトブランチ強制。 | `SEC-CODE-05`<br>`SEC-CODE-06`<br>`SEC-SYS-03`<br>`SEC-SYS-09` | 敵対的テスト（ダングリング symlink・未作成親 symlink・`-` 注入・TTL=1801 拒否）が `cargo test --locked` で通過 |
| **0.2** | `sorane` | **`sorane-mcp` ツール契約・入力上限・キルスイッチ導入**<br>- `crates/sorane-mcp/src/lib.rs`: 全 11 ツールへ `annotations: { readOnlyHint: true, destructiveHint: false }` と `additionalProperties: false` を付与、`faq.rs` へ `#[serde(deny_unknown_fields)]` を追加。<br>- `McpServer` / `sorane mcp` に JSON-RPC 1 行バイト上限（4 MiB）、最大呼出回数・時間上限、異常時停止スイッチ、非信頼文書コンテンツの構造分離メタデータ付与を実装。 | `SEC-AI-01`<br>`SEC-AI-02`<br>`SEC-AI-04` | MCP 契約テストで全ツールの `annotations`・未知フィールド拒否・過大入力拒否・上限到達停止を検証 |
| **0.3** | `docs` | **Web/WASM ヘッダ・XSS・Gemini Live 機密漏えい防止**<br>- `www/_headers` および `worker/index.ts`: Strict-CSP、HSTS (`preload`)、`X-Content-Type-Options: nosniff`、`Referrer-Policy`、`Permissions-Policy`、`frame-ancestors 'none'` を設定。`www/index.html`・`www/editor.html` のインライン `<style>` を外部化。<br>- `www/ifc-workspace.ts`: `iframe` に `sandbox` を追加。`worker/google-vault.ts` の `GET /api/google/drive/file` に `nosniff` + `Content-Disposition: attachment` + `CSP: sandbox` を付与。<br>- `www/sorane-webcrypto-vc.ts`・`www/sorane-github-vault.ts`: `innerHTML` を安全な DOM API へ置換。<br>- `www/sorane-gemini-live.ts`・`worker/google-vault.ts`: WS 接続時の 4,000 字自動送信と `geminiCheck` 既定チェックを廃止（明示オプトイン化）、`RESTRICTED`/秘密・PII 検出時の送信ブロック、ZDR 契約確認ゲート、書込ツール実行前の人間承認を追加。セッション上限を 30 日から 24 時間へ短縮し状態変更 CSRF を検証。 | `SEC-SYS-01`<br>`SEC-SYS-04`<br>`SEC-SYS-09`<br>`SEC-DATA-04`<br>`SEC-AI-01/02/06` | Playwright/Worker テストでセキュリティヘッダ・`sandbox`・Gemini 非自動送信・機密送信ブロック・CSRF 拒否を確認 |
| **0.4** | `docs` / `moji` / `sorane.dev` | **CI Actions SHA 固定と浮動 `ref: main` の解消**<br>- `docs`: 未固定 17 ワークフロー（計 92 箇所、`dtolnay/rust-toolchain@master` 等）を 40 桁 SHA 固定。<br>- `moji`: `ci.yml` / `deploy-site.yml` / `release-fonts.yml` の未固定 6 箇所を 40 桁 SHA 固定。<br>- `sorane.dev`: `.github/workflows/site.yml` の `sorane`/`mark`/`typeset` checkout を `ref: main` から 40 桁 SHA 固定へ変更。 | `SEC-SC-03` | 全 17 リポで `zizmor` / SHA 検査が未固定 0 件となること |
| **0.5** | `send` / `moji` | **静的長期管理者トークン・30d/90d トークンの排除**<br>- `send` `worker/relay-admin-routes.ts`: 静的 `adminAuthToken` と自己申告 `x-admin-actor` を廃止し、`mikaki` Passkey (AAL3) OIDC + DPoP（TTL <= 15 分）＋トークン `sub` 由来アクター記録へ移行。<br>- `moji` `site/reviews.mjs`: 招待コード発 30 日 Cookie・90 日静的 MCP トークンを廃止し、`mikaki` OIDC/Passkey（セッション <= 24h、MCP トークン <= 15m + スコープ限定）へ移行。`site/public/_headers` に全体 `/*` ヘッダブロックを追加。 | `SEC-SYS-01`<br>`SEC-SYS-02`<br>`SEC-SYS-08/09`<br>`SEC-DATA-04` | 静的トークン拒否テスト・TTL 上限テスト・`/*` 応答ヘッダテストが通過すること |
| **0.6** | `mikaki` / `faq` | **`root` コンテナ・CSP・ZDR 既定オフの是正と UserInfo 方針確定**<br>- `mikaki`: `crates/userinfo-claim-worker` は本番の共有ポリシー無効を維持（必要時に GCP Confidential Space 移管または OID4VP 直接提示）。`crates/work-git-host-worker/Dockerfile` へ非 root `USER` 追加、`services/android-attestation-verifier/Dockerfile` の `FROM` を `@sha256:` 固定。3 ハンドラの `style-src 'unsafe-inline'` を除去。<br>- `faq`: `aws/handler.mjs` の `requireNoInvocationLogging` を既定 `true`（フェイルクローズ）へ変更し `aws/template.yaml` に明記。`aws/Dockerfile` をマルチステージ・`@sha256:` 固定・非 root・`.dockerignore` 付きへ改修。 | `SEC-SYS-01`<br>`SEC-SYS-05`<br>`SEC-SYS-07`<br>`SEC-AI-06` | Dockerfile 検査合格、`faq` ZDR フェイルクローズ単体テスト通過、`mikaki` CSP テスト通過 |
| **0.7** | `xml` / `trust` | **`sorane-gov` の秘密漏えい・PKCE 任意・`age` 併存ラップの是正**<br>- `xml` `crates/sorane-gov/src/client.rs`: `EgovAuthConfig` / `TokenResponse` の `Debug` で `client_secret` / `*_token` を `[REDACTED]` マスク＋`Zeroizing` 化。`build_authorize_url` で PKCE `code_challenge` を必須化。`base_url`/`token_url` へ HTTPS + SSRF ガードを追加。<br>- `trust` `crates/sorane-trust-artifacts/src/age_crypto.rs`: ハイブリッド `MlKem768X25519` と古典 `X25519`/`SshEd25519` の同一エンベロープ併存ラップを拒否し、秘密鍵バッファを `Zeroizing` 化。 | `SEC-CODE-05`<br>`SEC-CODE-06`<br>`SEC-SYS-09`<br>`SEC-PQC-01`<br>`SEC-PQC-08` | `Debug` 非漏えい、PKCE 欠落拒否、`age` 併存ラップ拒否のテストが `cargo test --locked` で通過 |

---

### Wave 1: 公開 Web・Viewer・静的サイトの一括堅牢化（2〜3 週間）

`sites` を単一チョークポイントとして改修し、配下の全公開サイトと Wasm ビューアを一括で Strict-CSP へ統一する。

| # | 対象リポ | 実施内容 | 対応要件 | 完了条件 |
| :-: | --- | --- | --- | --- |
| **1.1** | `sites` | **ヘッダ既定厳格化と `/.well-known/security.txt` 自動生成**<br>- `packages/core/src/security-headers.ts`: `csp_profile` 既定値を `"strict"` へ変更、HSTS に `; preload` を追加、ビルド出力 HTML の `<script>`/`<link>` へ SHA-384 SRI を自動付与。<br>- `buildViewerContentSecurityPolicy` / `buildStandaloneOfflineViewerContentSecurityPolicy` / `admin-worker/vendor/mikaki/oidc.ts` から `'unsafe-inline'` を除去。<br>- `sorane.yaml` から RFC 9116 `/.well-known/security.txt` を自動生成。<br>- `packages/core/src/preview-server.ts` にランダムケイパビリティトークン + CSRF 検証を追加。`packages/core/src/mcp-protocol.ts` の全ツールに `readOnlyHint`/`destructiveHint` と `additionalProperties: false` を付与。 | `SEC-SYS-01`<br>`SEC-SYS-06`<br>`SEC-SC-06`<br>`SEC-AI-02`<br>7.5 節 | `security.test.ts`, `security-rc2-hardening.test.ts`, `verify-viewer` が 0 `'unsafe-inline'`・SHA-384 SRI・`security.txt` 出力で通過 |
| **1.2** | `sorane.dev` / `faq` / `pp2026` / `pqc` | **全公開サイトの Strict-CSP 統一・外部トラッカー撤去・`sorane.dev` SLSA L3 化**<br>- 4 サイトすべてで `csp_profile: strict` を有効化し `/.well-known/security.txt` を配信。<br>- `pqc/sorane.yaml` の `google_analytics_id` および `sorane.dev` の `cloudflare.web_analytics` を撤去（判断 #2）。<br>- `sorane.dev`: `/viewer.html` を `viewer-strict` + `sorane verify-viewer` へ移行し、ワークフローを `pp2026`/`pqc` 型の `site-build-evidence.mjs` + 独立 SLSA L3 Observer + 配備後 `cmp -s` 検証へ統一。<br>- `send` / `mikaki` / `moji` の公開 Web にも HSTS (`preload`)、`Permissions-Policy`、`/.well-known/security.txt`、SHA-384 SRI を整備。 | `SEC-ARCH-01`<br>`SEC-DATA-01`<br>`SEC-SYS-01`<br>`SEC-SC-01`<br>`SEC-SC-06`<br>7.5 節 | 全公開ドメインの `_headers` と配備済み HTML が Strict-CSP + HSTS `preload` + SRI + `security.txt` を満たすこと |
| **1.3** | `xml` / `pdf` / `mark` / `typeset` / `docs` | **全 Wasm ローダ・Viewer の SHA-384 SRI 必須化と署名付きマニフェスト**<br>- `pdf/wasm/loader.mjs` の `wasmIntegrity` を既定必須（fail-closed）化。<br>- `mark/wasm/loader.mjs`・`typeset/wasm/loader.mjs` に SHA-384 SRI 検証を追加。<br>- `xml/crates/sorane-xml/wasm/viewer/assemble.mjs`・`pdf/wasm/build.sh`・`docs/www/wasm-loader.ts` を SHA-384 + Ed25519/ML-DSA マニフェスト署名検証（`sorane verify-viewer` 互換）へ移行。<br>- `mark` ローカルプレビュー（`src/bin/preview/mod.rs` / `index.html`）で定数時間トークン比較（`ConstantTimeEq` + `Zeroizing`）・`Origin` 検証・`style-src 'unsafe-inline'` 撤廃・iframe サンドボックス描画へ移行。 | `SEC-SYS-01`<br>`SEC-SYS-04`<br>`SEC-SYS-06`<br>`SEC-SC-06` | 各リポの Wasm E2E テストで改ざんバイト注入時の fail-closed 拒否を確認 |

---

### Wave 2: 組織共通サプライチェーン・CI/CD・コンテナ標準化（3〜4 週間）

判断 #5・#6 に基づき、再利用ワークフローと組織／層別リリース署名鍵を整備して全 17 リポへ一括展開する。

| # | 対象リポ | 実施内容 | 対応要件 | 完了条件 |
| :-: | --- | --- | --- | --- |
| **2.1** | 全 Rust 12 リポ | **`deny.toml` 統一配備と AGPL 逆流遮断ゲート**<br>- `send/deny.toml` を基にした Layer 0–2 共通 `deny.toml`（`MIT`/`Apache-2.0` 等のみ許可、`AGPL-3.0-only`/`GPL-*` 明示拒否、RustSec 遮断、90 日失効期限付き ignore）を `trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc`, `mikaki`, `moji`, `sorane` に配備し、CI で `cargo deny check` を必須化。<br>- `docs`: 既存 `deny.toml` の `cargo deny check` を CI 接続し、2 件の ignore に 90 日失効期限を付与。`sorane-xml 1.3.0` / `sorane-typeset 1.3.0` への更新（`sorane-trust 0.2.x` 一本化）と `scripts/build-bom.py` の Phase 1C 削除済みファイル参照修正を完了。 | `SEC-SC-04`<br>`SEC-GOV-03`<br>ADR-0001 | 全 Rust リポの CI で `cargo deny check` がエラー 0 で実行され、AGPL クレート混入テストが遮断されること |
| **2.2** | `sorane-dev/.github`（or `sorane`）→ 全 17 リポ | **組織共通再利用ワークフロー（SHA 固定）の構築・展開**<br>- `mikaki/.github/workflows/security-checks.yml`（SHA-256 固定 `gitleaks` / `zizmor` / `osv-scanner`）をベースに再利用ワークフロー化し、全 17 リポから 40 桁 SHA ピン留めで呼び出す。<br>- CI ランナー Egress 許可リスト制御（`step-security/harden-runner` 等）と IaC 静的検査（Dockerfile / `wrangler*.jsonc` / `aws/template.yaml`）および SARIF 2.1.0 集約を組み込む。<br>- 全 17 リポに 7 日クールダウン付き `.github/dependabot.yml` を配備。<br>- 個別 CI 衛生是正: `mark`（VS Code 拡張 `npm ci` + `vsce` 固定、`fuzz` `--locked`、`pypdf` ハッシュ固定）、`typeset`（veraPDF / EPUBCheck SHA-256 固定）、`faq`/`moji`（`pip --require-hashes`）、`font`/`okfc`（`persist-credentials: false`）。 | `SEC-SC-03`<br>`SEC-SC-04`<br>`SEC-SC-07`<br>`SEC-REM-02` | 全 17 リポで `zizmor`・`gitleaks`・`osv-scanner`・Egress 監視・IaC 検査が CI 通過し SARIF が出力されること |
| **2.3** | `send` / `mikaki` / `sites` / `faq` | **全 6 Dockerfile の `SEC-SYS-05` 硬化**<br>- `send/deploy/{container,rust}/Dockerfile`、`mikaki/crates/work-git-host-worker/Dockerfile`、`mikaki/services/android-attestation-verifier/Dockerfile`、`sites/Dockerfile`、`faq/aws/Dockerfile` をマルチステージ + `@sha256:` 固定 + 最小/非シェルベース（不可の場合は理由を文書化）+ 非 root `USER` + `HEALTHCHECK` へ統一。 | `SEC-SYS-05` | 全 6 Dockerfile が Trivy / ポリシー検査で `SEC-SYS-05` 適合となること |
| **2.4** | 全リリース対象リポ | **SLSA v1.1 Build L3 + 組織/層別 `ML-DSA-87` 署名統一**<br>- 組織共通再利用リリースワークフロー（`slsa-framework/actions` 40 桁 SHA 固定独立 Observer + `SHA384SUMS.txt` + `ML-DSA-87` 主力 / `SLH-DSA-SHAKE-256f` 予備署名 + CycloneDX 1.6 SBOM/CBOM Attestation）を構築（判断 #6: Org 共通 1 鍵または L0/L1 の 2 鍵構成、公開鍵固定）。<br>- Layer 0 全 7 リポ、`mikaki`、`sites`（旧 `@v2.1.0` から移行）、`moji`、`faq`、`sorane.dev`、`pp2026`、`pqc`、`sorane`、`docs`（CBOM attestation 追加）へ横展開。<br>- 全 17 リポの GitHub Rulesets（`main` 保護・署名コミット必須・`v*.*.*` タグ保護・Actions 既定 Read-only・Secret scanning + Push protection）を点検・有効化。 | `SEC-SC-01`<br>`SEC-SC-02`<br>`SEC-SC-05`<br>`SEC-PQC-03` | 次期タグリリースで `slsa-verifier`・`gh attestation verify`・`release-pqc-sign.mjs verify` が全通過すること |

---

### Wave 3: セキュア実装・暗号アジリティー・AI/データ統治の徹底（4〜6 週間）

| # | 対象リポ | 実施内容 | 対応要件 | 完了条件 |
| :-: | --- | --- | --- | --- |
| **3.1** | Layer 0–2 + `send` / `mikaki` / `moji` | **Rust メモリ安全・パニック回避・境界上限・ファジング統一**<br>- 対象クレート（bin 含む）で `[workspace.lints.rust] unsafe_code = "forbid"` および非テスト `clippy::unwrap_used` / `clippy::expect_used` を有効化（`docs` は `crates/sorane-*` のみ対象）。<br>- `moji/crates/moji-kage-engine/src/svg.rs` と `send/crates/send-relay-bin/src/tee_gcp.rs` の `unsafe` を安全コード（`from_utf8` / `zeroize`）へ置換。<br>- `typeset`（17 件）→ `mark`（430 件）の非テスト `unwrap`/`expect`/`panic!` を段階解消。<br>- `font`: `MAX_INPUT_BYTES` / HTML 深度上限、`FontFace::to_css` の URL スキーム許可リスト、`wasm32-unknown-unknown` CI 追加。<br>- `okfc`（判断 #3）: クエリ長/トークン数上限、`SQLITE_LIMIT_*`、`progress_handler` ステップ予算、パス封じ込めを追加。<br>- `xml`/`mark`/`typeset`: コア lib 内の `std::fs`/`SystemTime::now()` をホスト/CLI アダプタへ分離。<br>- `trust`, `pdf`, `typeset`, `font`, `okfc`, `sorane`: `fuzz/` ハーネスまたは敵対的ファズ回帰テストを追加し CI 実行。 | `SEC-CODE-01`<br>`SEC-CODE-02`<br>`SEC-CODE-03`<br>`SEC-CODE-04`<br>`SEC-CODE-06`<br>`SEC-CODE-07` | 対象クレートで `forbid(unsafe_code)` + `deny(unwrap_used, expect_used)` + `clippy -D warnings` + 敵対的テスト/ファズ通過 |
| **3.2** | 暗号関連リポ（`trust`, `pdf`, `xml`, `mark`, `send`, `mikaki`, `sites`, `docs`） | **暗号アジリティー・CBOM ドリフト検知・3 段階サンセット統一**<br>- `sorane-trust`: `pqc-hybrid-2026.12` プロファイル抽象層を導入し COSE / JAdES へ ML-DSA / SLH-DSA を追加、`openpgp_sym.rs` へ Argon2id 対応。<br>- `sorane-gov` (`xml`): `xmldsig_sign.rs` の RSA-SHA256 ハードコードをプロファイル抽象化＋C14N 上限追加。<br>- `mikaki`: `vault-recipient-envelope.ts` を純 ML-KEM-768 + HKDF-SHA256 から `X-Wing`（または `ML-KEM-1024`）+ `HKDF-SHA-384/512` へ移行。<br>- `docs`: `sorane-webcrypto-vc.ts` の古典 `ECDH-ES+A256GCM` と `worker/oauth-client.ts` の `HKDF-SHA-256`（ゼロソルト）を付録 B 推奨へ更新。<br>- `send` の `checkCbomSourceCoverage` + `ca:target-migration-date`（KEM `2031-12-31` / 署名 `2035-12-31`）検査を暗号関連全リポへ展開（非暗号 `font`/`typeset`/`okfc` は対象外）。 | `SEC-PQC-01..08`<br>付録 B | 暗号関連全リポで CycloneDX 1.6 CBOM がソース管理され、未登録/期限超過暗号を CI が自動遮断すること |
| **3.3** | `mark` / `okfc` / `sites` / `send` / `mikaki` / `moji` / `faq` / `sorane` | **分類・TLP 2.0 厳格モードと AI/MCP 統治完遂**<br>- `mark` / `okfc` / `sites` / `sorane-mcp`: 本番公開・業務文書管理・AI/RAG 投入ゲート（厳格プロファイル）で未分類を `CONFIDENTIAL` 扱い（フェイルクローズ）とし、`:::internal-only` / `[redacted: ...]` を `okfc` 読取・`sites` 出力・`sorane-mcp workspace_read` でも 100% 除外（汎用ローカル CLI 変換は除外）。<br>- 全 MCP サーバ（`sorane-mcp`, `send/mcp`, `sites/mcp-protocol`, `moji/preview/src/mcp.rs`, `mikaki/work-webmcp.ts`）で `readOnlyHint`/`destructiveHint`、`additionalProperties: false`、破壊的操作の AuthZEN/Rego 認可、ステップ/予算/時間上限・Kill-on-Anomaly スイッチを統一。<br>- AI/ML を利用するリポ（`sorane`, `send`, `faq`, `moji`, `pp2026`, `docs`）に CycloneDX 1.6 AI BOM（`aibom.cdx.json`）を整備。 | `SEC-DATA-03`<br>`SEC-AI-01..06` | 厳格モードの未分類・内部情報混入 0 件テスト、全 MCP 契約テスト、AI BOM スキーマ検証通過 |

---

### Wave 4: ハイブリッド監査基盤・ガバナンス・納品成果物（`DLV-01..23`）定着（継続サイクル）

| # | 領域 | 配置先・実装内容 | 対応要件 / DLV |
| :-: | --- | --- | --- |
| **4.1** | **`SORANE-SEC-GL` 自動ビルド・検証 CI** | `sorane/.github/workflows/security-standard.yml` を新設し、PR/push ごとに `scripts/build-security-standard.sh`（FEEL `DT-VULN-TRIAGE` 検証、`gov-accessible` SARIF Lint、`spec-ir.json`、PDF/A-3b+UA-1・EPUB 3.3 生成）を実行。 | `SEC-REM-05`<br>`SEC-GOV-01`<br>`SEC-STD-03` |
| **4.2** | **GCP WORM 監査ログ退避と `send` 規制プロファイル** | Cloudflare（Workers / WAF / `send` / `mikaki` / `sites`）の重要監査ログを **別プロジェクト／別権限の Google Cloud Storage（Bucket Lock / WORM）** へ非同期退避（90 日アプリログ / 3 年 WORM 監査ログ、UTC 同期・PII 非含有）。`send` の Cloud Run / Confidential Space + Cloud KMS 配備（`tee_gcp.rs` ベース）を ISMAP・国内リージョン固定プロファイルとして文書化・検証。 | `SEC-SYS-07`<br>`SEC-SYS-12`<br>`SEC-SYS-13`<br>`DLV-02,09` |
| **4.3** | **機械可読台帳・ポリシーバンドル・VEX/CRA 運用** | `sorane/docs/security/governance/` および `policies/` 配下に整備:<br>- `asset-inventory.yaml`（17 リポ・Cloudflare/GCP/AWS リソース・AI 資産）＋設定ファイル自動突合 CI（`SEC-DATA-06`）<br>- `api-inventory.yaml`（公開 API 一覧＋90 日無通信 Dead API の 7 日撤去フロー）<br>- `waivers.yaml`（最長 90 日失効・代替緩和策・Passkey 承認の期限自動検査）<br>- OPA Rego / Cedar ポリシーバンドル＋CI 単体テスト<br>- Sigma 振る舞い検知ルール（Cloudflare/WAF ログ正規化連携）<br>- 全 17 リポ横断 `SECURITY.md` + CSAF 2.0 / OpenVEX 発行手順 + EU CRA 24h/72h/14d ランブック | `SEC-ARCH-04`<br>`SEC-DATA-02/04/06`<br>`SEC-GOV-03`<br>`SEC-REM-01/04`<br>`SEC-SC-05`<br>`DLV-07,08,19` |
| **4.4** | **工程ゲート・IAM 運用・年次診断・半期訓練** | DS-201 ハイブリッドリスク分析・DS-310 クラウド評価・DPIA・DFD/STRIDE・DS-920 高リスク AI/ZDR 審査書（`DLV-01..06`）、IAL/AAL/FAL・端末健全性（DS-210）・ZSP/JIT・SoD・Break-Glass・四半期権限再認証・90 日非アクティブ凍結チェックリスト（`DLV-21`）、Tier 1 公開サービスの年次／リリース前脆弱性診断＋再診断（`mikaki` ASVS 計画を横展開、`DLV-13`）、半期訓練（42 分 AI 修正・Crypto-Shredding・暗号緊急切替）＋年次イミュータブルバックアップ復元訓練（`DLV-20,22,23`）。 | `SEC-SYS-08..14`<br>`SEC-REM-06`<br>`SEC-GOV-04..06`<br>`DLV-01..06,13,20..23` |

---

## 5. `DLV-01..23` 納品成果物配置サマリ

| DLV ID | 成果物 | 正本・保管先 | 自動検証・更新周期 |
| --- | --- | --- | --- |
| `DLV-01..03, 06` | ハイブリッドリスク分析・DS-310 評価・AI ZDR 審査・DPIA | `sorane/docs/security/governance/` | `sorane-mark` 検証・変更時／年次 |
| `DLV-04, 05` | 基盤構成図・信頼境界図・DFD・STRIDE | `sorane/docs/architecture.md` + 各 Tier 1 リポ `docs/` | D2/Mermaid + `stride` 検証・構成変更時 |
| `DLV-07` | 情報資産棚卸し台帳 | `sorane/docs/security/governance/asset-inventory.yaml` | Schema 検証 + `wrangler`/SAM 突合・四半期 |
| `DLV-08, 09` | IAM/トークン設計・Rego/Cedar・WORM 監査ログ設計 | `sorane/docs/security/policies/` + `mikaki`/`send` | `opa test` / `cedar validate`・権限変更時 |
| `DLV-10, 11, 12` | SARIF 静的解析・IaC 検査・ファズ/FEEL 検証 | 全 17 リポ CI Artifacts / GitHub Code Scanning | 全 PR / リリース時 |
| `DLV-13` | 脆弱性診断・再診断（リテスト）合格書 | `sorane/docs/security/assessments/`（非公開は別保管） | 初回公開前・年次 |
| `DLV-14, 15, 16` | CycloneDX 1.6 SBOM / CBOM / AI BOM | 各対象リポ `docs/security/` + Release + Attestation | `generate-bom.mjs` + drift gate・全リリース |
| `DLV-17, 18` | SLSA v1.1 Build L3 Provenance + `ML-DSA-87` 署名 | 各リリースリポ GitHub Releases | `attest_actions.yml` + `release-pqc-sign.mjs` |
| `DLV-19` | CSAF 2.0 / OpenVEX・トラストアンカー照合記録 | `sorane` + `trust` + 各リリースリポ | 脆弱性公表時（72h）・四半期 |
| `DLV-20..23` | RPO/RTO 復旧・権限棚卸し・42 分訓練・Crypto-Shred 証跡 | `sorane/docs/security/operations/` | 四半期／半期／年次（非 PII JSON） |
