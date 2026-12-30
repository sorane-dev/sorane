# Sorane エコシステム横断アーキテクチャ設計書

- **最終更新**: 2026-12-30
- **正本リポジトリ**: `sorane-dev/sorane`
- **関連文書**: [ADR-0001: エコシステム境界と `docs` 分離方針](adr/0001-ecosystem-boundaries-and-docs-separation.md) / [ADR-0002: Phase 1B 移管設計](adr/0002-phase1b-gov-and-trust-migration.md) / [ADR-0003: OKFC 手続きポータル連携・AI FAQ 調製パイプライン](adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md) / [`docs` 棚卸し・移行監査](docs-audit.md)

---

## 1. ビジョンと対象ユーザー

`sorane-dev` は、`docs`（`soraneDocs` / `ibis-office` フォーク）に依存せず単独で完結する **AI ネイティブ文書環境** を構築する。

- **主対象ユーザー**: 技術者、文書制作者、AI エージェント運用者
- **スコープ外（`docs` 側へ委譲）**: OOXML（DOCX / XLSX / PPTX）の本格的な WYSIWYG 編集はコア `sorane` エコシステムには含めず、`sorane-dev/docs`（`ibisOffice` ベース）の責務とする。
- **一次ソース形式**: Git 管理された Markdown / OKF / Lawtext / YAML / 構造化フォーム
- **主要アウトプット**:
  - 決定的な PDF/A・PDF/UA・EPUB 3.3（日本語縦書き・ルビ・IVS 対応）
  - Strict-CSP Web サイト・OKFC 知識コンテナ・AI 機械可読データ（`*.ai.md`, `catalog.jsonld`, `llms.txt`）
  - 検証・CDR 無害化・電子署名済み PDF / XML / ASiC
  - ケイパビリティベースの E2E 暗号化文書配送

---

## 2. エコシステム全体構成（17 リポジトリ・4 層マップ）

```mermaid
flowchart TB
  subgraph L0["Layer 0: Pure-Rust / Sans-IO / Wasm コア (MIT OR Apache-2.0)"]
    trust["sorane-trust v0.2.1\nX.509 / PKI / CAdES B-LT・LTA\nRFC 3161 / eIDAS・LoTE / JAdES / C2PA・COSE"]
    pdf["sorane-pdf v0.2.0\nInspect / Strict-CSP SVG / Audit\nCDR / PDF/A-3 / PAdES / CFF2・AcroForm"]
    xml["sorane-xml v1.3.0\nXML Audit / CDR / XSLT 1.0\nXMLDSig・XAdES / ASiC / 公文書IR\n(+ Phase 1B sorane-gov)"]
    mark["sorane-mark v1.1.0 (v1.2.0 prep)\nMarkdown / 図表 / 法務XML / Spec-suite / LSP"]
    typeset["sorane-typeset v1.3.0\nCSS Paged Media → PDF / EPUB 3.3"]
    font["sorane-font v0.1.0\nWOFF2 サブセット (ルビ・IVS)"]
    okfc["sorane-okfc v0.1.0\nOKFC (SQLite + FTS5) リーダ"]
  end

  subgraph L1["Layer 1: ドメイン基盤・公開サービス (MIT OR Apache-2.0)"]
    send["send v0.1.0 (prep)\nE2E 文書配送 / Relay / MCP AuthZEN"]
    mikaki["mikaki\nPasskey / OIDC / Owner Vault\n旅券CSCA・HAIP / AI同意"]
    sites["sites v1.0.0+\nOKF-native SSG / Viewer Attestation\n(sorane.dev / faq / pp2026 / pqc)"]
    moji["moji (明朝 1.0 RC / ゴシック v0.25-preview.2)\n文選書体 / 外字検索・レビュー / KAGE"]
  end

  subgraph L2["Layer 2: 統合エントリポイント・ワークベンチ (新設: MIT OR Apache-2.0)"]
    sorane["sorane-dev/sorane (本リポ)\n統一 Rust CLI `sorane` / 統合 `sorane mcp`\n`sorane studio` (Web+Wasm / Local / Artifacts)"]
  end

  subgraph Down["下流コンシューマ (AGPL-3.0-only)"]
    docs["sorane-dev/docs (sorane branch)\nibisOffice (OOXML/GPUI) + 薄い sorane bridge"]
  end

  pdf --> trust
  xml --> trust
  xml --> pdf
  xml -.-> mark
  typeset -.-> mark
  L0 --> L1
  L0 --> L2
  L1 --> L2
  L0 -.->|"crates.io 一方向消費"| Down
  L1 -.->|"crates.io / プロトコル消費"| Down
```

### 全 17 リポジトリ一覧（2026-12-30 時点）

| 層 | リポジトリ | 現行版 / 状態 | 主な役割 |
| --- | --- | --- | --- |
| L0 | `sorane-dev/trust` | `v0.2.1`（crates.io `0.2.1`） | Sans-IO X.509 / PKI / CMS・CAdES B-LT/B-LTA / RFC 3161 / eIDAS TLv6・LoTE / JAdES / C2PA・`COSE_Sign1` 2-phase builder / PQC / 日本公的 CA（`#7`–`#8`） |
| L0 | `sorane-dev/pdf` | `v0.2.0`（crates.io `0.2.0`） | PDF 検査・Strict-CSP SVG 描画・監査/CDR・PDF/A-3・PAdES・CFF2/pattern/AcroForm（`sorane-trust 0.2.0` 依存、`#5` で SHA-384 `wasmIntegrity` 追加） |
| L0 | `sorane-dev/xml` | `v1.3.0`（crates.io `1.3.0`） | XML 監査/CDR・XSLT 1.0・XMLDSig/XAdES・ASiC・TrustListPool / 2段 LOTL→TSL・ETSI TS 119 102-2 ValidationReport・Strict-CSP WASM SHA-384 & Embed Protocol v2（`sorane-trust 0.2.0` + `sorane-pdf 0.2.0` 依存、`#44`–`#47`）。ワークスペース内に `sorane-gov` 追加予定 |
| L0 | `sorane-dev/mark` | `v1.1.0`（crates.io `1.1.0`、`v1.2.0` 準備済み） | Markdown + 図表/仕様書/`glyph-table`/`ivs-map`/`[spec-suite]`/PDF/A-3/Typst IR/LSP/preview（`#156` で内部ワークスペース分割 ADR-001 追加、`src/spec/law.rs` に法務データモデル・e-Gov/Akoma Ntoso XML を実装済み） |
| L0 | `sorane-dev/typeset` | `v1.3.0`（crates.io `1.3.0`） | Pure Rust CSS Paged Media → 決定的 PDF 生成 + EPUB 3.3（W3C EPUBCheck 監査・自動目次・`target-counter(s)`・縦書きリーダー、`#20`–`#23`） |
| L0 | `sorane-dev/font` | `v0.1.0` | ルビ・IVS 対応のページ別 WOFF2 サブセット生成 |
| L0 | `sorane-dev/okfc` | `v0.1.0` | OKFC（SQLite + FTS5）知識コンテナリーダ / CLI |
| L1 | `sorane-dev/send` | `v0.1.0` 準備（`#215`–`#221`） | 暗号アジリティ・ケイパビリティベースの分散文書配送（MCP AuthZEN PDP・SSF interop・Android マイナ Wallet preview・ML-DSA-87 公開鍵ピン） |
| L1 | `sorane-dev/mikaki` | タグ未付与（12/20 移管、`#399`） | Passkey / WebAuthn / OIDC / 暗号化 Owner Vault / AI 権限委譲・同意 / 旅券 CSCA・HAIP |
| L1 | `sorane-dev/sites` | `v1.0.0+`（`#111`–`#115`） | OKF ネイティブ SSG（空音）+ Cloudflare Workers 群 + SHA-384 viewer authenticity / `sorane verify-viewer`（Ed25519/ML-DSA manifest 署名）/ `soraneDocs` attestation & Pre-handoff Gate。※ `@sorane/cli` は外部利用が少ないため統一 Rust CLI `sorane` の命名制約にしない |
| L1 | `sorane-dev/moji` | 文選明朝 1.0 RC / `bunsen-gothic-v0.25.0-preview.2` | 行政事務標準文字・外字検索/レビュー・文選書体ファミリー・Rust 版 KAGE Engine（`#145`–`#147`） |
| L1 | `sorane-dev/sorane.dev` | `@sorane/{cli,search} 1.0.0` | 公式サイト |
| L1 | `sorane-dev/faq` | `@sorane/{core,okf,search} 1.0.0` | くらしの行政 FAQ（`faq.sorane.dev`） |
| L1 | `sorane-dev/pp2026` | CI checkout (`sites`/`mark`) | 2026 年デジタル重点計画サイト（`pp2026.sorane.dev`） |
| L1 | `sorane-dev/pqc` | CI checkout (`sites`/`mark`) | PQC 移行メモ・日次ニュース |
| L2 | `sorane-dev/sorane` | 新設（本リポ） | 横断設計・ADR の正本、統一 Rust CLI `sorane`、統合 `sorane mcp`、`sorane studio`、統合 E2E |
| 下流 | `sorane-dev/docs` | `sorane` branch（`730059b5`） | `ibis-office` フォーク（`AGPL-3.0-only`）。OOXML / GPUI Office + `sorane-xml 1.2.0` / `sorane-mark 1.1.0` / `sorane-typeset 1.2.0` 統合（`#636`） |

> 補足: `sorane-dev/mark` には既に `src/spec/law.rs`（法務データモデルおよび e-Gov / Akoma Ntoso XML 出力・改正差分ロジック）が実装されているため、`docs/crates/ibis-lawtext` を無条件にコア側へ再実装する必要性は低い。

---

## 3. 不変条件とライセンス・Clean-Room 境界

1. **コア層の品質・移植性不変条件（Layer 0–2）**
   - ライセンスは **`MIT OR Apache-2.0`**
   - Clean-room 実装、**`#![forbid(unsafe_code)]`**
   - **Sans-IO**、**`wasm32-unknown-unknown` ファースト**（ネットワーク・FS・時刻・乱数は上位層が注入）
2. **一方向依存の徹底（AGPL 汚染防止）**
   - `sorane-dev/docs` は `AGPL-3.0-only` であり、一部クレートは `ibis inc. and masanork` の CLA 共同著作である。
   - **依存方向は必ず `docs` → crates.io（Layer 0/1）の一方向**とする。
   - **AGPL / ibis CLA 付きコードをコアリポへコピーしない**。`masanork` 単独著作領域は本人の判断で再ライセンス・移管可能だが、CLA 共同著作領域をコアへ取り込む場合は**仕様ベースで clean-room 実装**する。
3. **最小リポジトリ方針**
   - 新リポは関心ドメイン・リリースサイクルが明確に分離する場合のみ作成する（現時点での新設は **`sorane-dev/sorane` の 1 リポのみ**）。
   - XML 系ドメイン（電子申請・e-Tax・法令 API 等）は **`sorane-dev/xml` の Cargo workspace** にサブクレートとして収容する。
   - 非 X.509 暗号成果物検査（OpenPGP / age / Sigstore / JWK / OpenSSH 等）は **`sorane-dev/trust` の workspace または optional feature** に収容する。

---

## 4. `docs`（soraneDocs）の整理と backport cost 最小化

詳細インベントリは [docs-audit.md](docs-audit.md) を参照。

- **絶対ルール**: `upstream/main`（`ibis-office v0.8.14` / `b500bf0f`）に取り込み済みの仕組み（`ibis-pdf`, `ibis-vc`, `ibis-ooxml`, `ibis-calc`, `ibis-formats` コア, `ibis-office-*` 等）は **触らない・全面置換しない**。
- **移行対象**: `upstream/main` からはみ出している `sorane` 独自クレート群および `ibis-formats/src/` の重複追加ファイル（`sorane-pki`, `sorane-egov-filing`, `sorane-etax`, `sorane-egov-law`, `ibis-c2pa-web`, `pdfa_validation`, `pdf_redaction`, `xml_signature`, `xmldsig`, `gov_trust_anchors`, `c2pa_inspect`, `epub`, `okf` 等）を Layer 0/1 へ集約し、`docs` 側は薄いアダプタへ縮退させる。
- **保留（Deferred）**: ガバナンス系（`content_dlp`, `tabular_anonymize`, `foi_workflow`, `classification_stamp`, `classification_taxonomy`, `sensitivity`, `static_triage`, `delivery_preflight`, `verifier_batch`, `sanitization_text`, `sanitize`, `ai_disclosure`, `agent_skill` 等、計 13,391 LOC）は当面追って判断する（`ibisOffice` 本体に取り込まれる場合はなおさら触らない）。

---

## 5. 統一 `sorane` CLI と統合 `sorane mcp`

既存 `@sorane/cli`（`sites`）の名称制約は外し、**Rust 統一バイナリ `sorane`** をエコシステムの正面玄関とする。

```text
sorane                        # Rust 統一 CLI (sorane-dev/sorane)
  ├── sorane studio           # ローカル Web サーバ起動 (編集 + Wasm プレビュー + 監査 + 承認)
  ├── sorane mcp              # 統合 MCP サーバ (ローカル stdio/HTTP; Cloudflare 版は Streamable HTTP)
  ├── sorane build / typeset  # Markdown/OKF/Lawtext → HTML / PDF/A / EPUB 3.3 / WOFF2 / OKFC
  ├── sorane audit / disarm   # XML / PDF / ZIP セキュリティ監査 & CDR 無害化
  ├── sorane verify / sign    # XAdES / PAdES / CAdES / ASiC / C2PA / 証明書検証・署名
  ├── sorane gov              # e-Gov 申請 / e-Tax / 法令 API (sorane-gov)
  ├── sorane send             # E2E 文書配送 (sorane-send)
  ├── sorane moji             # 文選フォント連携・IVS/異体字チェック
  └── sorane sites            # 公開サイト生成 (sorane-dev/sites 呼び出し)
```

---

## 6. `sorane studio` と Cloudflare Artifacts 統合設計

### 1 つのフロントエンド × 3 実行モード

UI は **1 本の静的 Strict-CSP SPA + Wasm**（`mark`, `typeset`, `pdf`, `xml`, `trust`, `moji` をブラウザ内で実行）とし、薄い **`WorkspaceBackend` 抽象**（`BrowserFsBackend` / `LocalGitBackend` / `ArtifactsBackend`）でバックエンドを差し替える。

| モード | 配信・バックエンド | 主な用途・強み |
| --- | --- | --- |
| **Mode 1: Zero-Backend** | Cloudflare Pages 静的配信 / オフライン PWA + OPFS・File System Access API | 文書をサーバへ一切送らず完全ローカル完結（公文書ビューア思想の継承） |
| **Mode 2: Local Web Server** | `sorane studio` CLI（ローカル Git リポ直読・ファイル監視） | ローカル AI エージェント連携（stdio/HTTP MCP）、高速ネイティブ組版、PC/SC IC カード・OS キーチェーン |
| **Mode 3: Cloudflare Deploy** | Pages + Worker + **`env.ARTIFACTS`** + Remote MCP + `mikaki` OIDC | チーム・クラウド AI 連携、URL 共有レビュー・微修正・Passkey 承認、push 契機の自動検査 |

### 人間向け編集のスコープ
- 対象は **Markdown / OKF / Lawtext / YAML / 構造化フォーム + AI 差分レビュー** に絞る（OOXML の WYSIWYG 編集は持たない）。
- 軽量テキストエディタ部品（CodeMirror 6 等）と `sorane-mark` Wasm の診断・アウトライン・ソースマップを連動させ、日本語 IME とリアルタイム組版/公文書プレビューを両立する。

### Cloudflare Artifacts 統合ワークフロー

```mermaid
sequenceDiagram
  participant Agent as AI エージェント (ローカル/クラウド)
  participant Worker as Studio Worker (env.ARTIFACTS)
  participant Art as Cloudflare Artifacts (Git)
  participant UI as Studio UI (ブラウザ内 Wasm)
  participant Human as 人間 (mikaki Passkey / 編集)

  Human->>Worker: 対象文書リポで AI タスク開始
  Worker->>Art: repo.fork("doc-agent-run-42")
  Worker->>Art: fork.createToken("write", ttl=1800)
  Worker-->>Agent: 隔離フォーク URL + 短命トークン + MCP
  Agent->>Art: git push (Markdown / OKF / Lawtext / 申請XML)
  Art-->>Worker: cf.artifacts.repo.pushed イベント
  Worker->>Worker: 自動 lint / CDR / 差分サマリ生成
  Human->>UI: Studio でフォークを開く (repo.readFile / log)
  UI->>UI: Wasm で PDF/EPUB/公文書/署名/IVS プレビュー
  Human->>UI: 気になる箇所を直接編集・コミット (Smart-HTTP)
  Human->>Worker: mikaki Passkey で承認 (本流統合 / send 配送 / sites 公開)
  Worker->>Art: fork.revokeToken()
```

#### 実装上の設計ポイント（読み書き分離）
- **`env.ARTIFACTS` Worker バインディング**: `create` / `get` / `list` / `import` / `fork`、`createToken('read' | 'write', ttl)` / `revokeToken`、`readFile` / `readTree` / `readBlob` / `readCommit` / `log` / `listRefs` を利用し、**clone 不要** で履歴閲覧・ファイル取得・隔離フォーク・短命トークン発行を行う。
- **Studio からの書き込み経路**: ブラウザ編集の保存時は、Git Smart-HTTP（`POST .../git-receive-pack`）へ Bearer トークン付きで軽量 packfile を送信する Wasm/Rust ヘルパを `ArtifactsBackend` 内に用意する（Worker 上に Git CLI コンテナを立てない）。
- **ローカル ↔ クラウド同型性**: ローカル `.git` と Cloudflare Artifacts はどちらも標準 Git リポジトリなので、`git pull` / `git push` でそのまま往復できる。

---

## 7. `mikaki`・`moji`・`sites` との統合と棲み分け

### `mikaki`（認証・承認・隔離作業基盤）
- Studio（Cloudflare 版）・Remote MCP・`send` の **OIDC / Passkey ログインおよび人間承認ゲート** を `mikaki`（`auth.mikaki.org`）へ統一する。
- `mikaki/crates/work-git-host-worker`（現行コンテナベース）について、バックエンドを **Cloudflare Artifacts（`env.ARTIFACTS` の `fork` + 短命 `createToken`）** で置き換え・裏付けできるか評価し、厳格な同意・監査モデルを `studio` の AI ワークスペースと共有する。
- `mikaki/crates/identity` の X.509 / CSCA CRL 検証を `sorane-trust` に寄せ、`mikaki/package.json` の `@sorane/{cli,core,okf}: 0.5.0` を `1.0.0` 系へ更新する。

### `moji`（文選書体組込と外字管理 UI の棲み分け）
- **標準書体組込**: **文選明朝**（および文選ゴシック）を `typeset` / `studio` プレビュー / `sorane-font`（ルビ・IVS 付き WOFF2 サブセット）の既定フォントとして組み込み、追加設定なしで行政事務標準文字・IVS を正しく扱えるようにする。
- **Studio 側の最小 UI**: `sorane-mark` の `glyph-table` / `ivs-map` と連動し、文書内の IVS・異体字・欠字を一覧・確認・差し替えできる**薄い参照・監査パネルのみ**を置く（`moji-search-core` Wasm または `moji.sorane.dev` API）。
- **外字管理基盤 UI は作らない（ハンドオフ）**: 外字受付、KAGE 作字、出典台帳レビュー、GlyphWiki・行政標準への提出支援は **`moji.sorane.dev` / `moji-kage-editor` / `review-mcp`** へ委譲し、Studio 側にはフル管理 UI を作り込まない。本格 SaaS UI への投資は文選 1.0 完了後に実需要を見て判断する。

### `sites`（公開サイト生成・CMS との棲み分け）
- `sites`（`admin-worker` / `ssg-worker` / `public-worker`）は **公開静的サイト生成・CMS 運用** に専念させる。
- [ADR-0003](adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md) に基づき、`sites` が OKF FAQ／手続き定義マスターの編集・承認・深夜／リリース時再ビルド・未署名 `.okfc` パック生成を担い、`send` は主催者署名・`/app/guide/` 対話申請・E2EE 提出・台帳回収に専念する。
- `studio` は Git / Artifacts ベースの **汎用 AI 文書ワークベンチ** として棲み分け、`admin-worker` を置き換えない。

---

## 8. 実行ロードマップ（Track 1 / Track 2）

### Track 1: スタック統一と `docs` スリム化（新リポなし）
- **Phase 1A（足元のバージョン整合）**
  - [x] `sorane-dev/pdf` の `sorane-trust` 依存を `0.1.0 → 0.2.0` へ更新（`pdf#3` / `v0.2.0`）。
  - [x] `sorane-dev/xml` の `sorane-trust` / `sorane-pdf` 依存を `0.2.0` へ更新し `TrustListPool`・2段 LOTL→TSL・CAdES・eIDAS を統合（`xml#44` / `v1.3.0`）。
  - [x] `sorane-dev/docs` を `sorane-xml 1.2.0` / `sorane-mark 1.1.0` / `sorane-typeset 1.2.0` へ更新（`docs#636`）。
  - [ ] `sorane-dev/docs` を `sorane-xml 1.3.0` / `sorane-typeset 1.3.0` へ更新し、`sorane-trust 0.2.x` 系へ一本化する（`docs#638` CI 確認中）。
  - [x] `sorane-dev/mikaki` の `@sorane/*` を `0.9.1 → 1.0.0` 系へ更新（`mikaki#401` マージ済み）。
- **Phase 1B（はみ出しクレートの既存リポ移管 — 詳細は [ADR-0002](adr/0002-phase1b-gov-and-trust-migration.md)）**
  - [x] `sorane-dev/xml` ワークスペースに `crates/sorane-gov` を追加し、`egov-filing` / `etax` / `egov-law` を移管（`xml#48` マージ済み）。
  - [x] `sorane-dev/trust` ワークスペースに `crates/sorane-trust-artifacts` を追加し、`sorane-pki` 由来の非 X.509 検査・暗号化（`keys` / `attestation` / `openpgp-sym` / `age`）を収容（`trust#9` マージ済み）。
  - [ ] `sorane-dev/pdf` に `pdfa_validation` / `pdf_redaction` 相当を取り込む（`docs` の `ibis-pdf` 本体は触らない）。
- **Phase 1C（`docs` 内の重複削減）**
  - 移管完了した `docs` 側の重複クレート・`ibis-formats/src/` 独自モジュールを crates.io 公開後に薄いアダプタに縮退させ、`upstream/main` との差分面積を最小化する。

### Track 2: `sorane-dev/sorane`（統一 CLI / MCP / Studio）
- **Phase 2A（基盤 — 初期実装完了）**: 本リポに Rust workspace（`sorane-workspace`, `sorane-mcp`, `sorane-cli`）および CI を構築し、Layer 0 クレート（`mark` / `pdf` / `trust` / `xml`）を束ねる統一 CLI `sorane` と Sans-IO 統合 `sorane mcp`、`WorkspaceBackend` 抽象（`MemoryBackend` / `LocalFsBackend` / Cloudflare Artifacts 記述子）を実装した。
- **Phase 2B（ローカル + PWA Studio）**: 静的 Strict-CSP SPA + Wasm UI（軽量 Markdown/OKF/Lawtext 編集 + `mark`/`typeset`/`pdf`/`xml`/`trust`/`moji` プレビュー・監査・文選明朝組込）と `sorane studio` ローカル Web サーバを実装する。
- **Phase 2C（Cloudflare Deploy）**: `env.ARTIFACTS` バインディング、Git Smart-HTTP 書き込みヘルパ、`cf.artifacts.repo.pushed` 自動検査パイプライン、`mikaki` OIDC / Passkey 承認ゲートを統合する。
