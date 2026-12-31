# 第7章 組版・出版・認証・配送・ワークベンチ

Layer 0 の組版・検索資産と Layer 1 の公開サービス群が組み合わさることで、`soraneDocs` 抜きでも文書ライフサイクル全体が完結します。

## `sorane-mark`（`v{{mark_version}}`）

- Rust / Wasm 共通の Markdown レンダラ。ルビ・図表（Mermaid / PlantUML / Charts / DBML）・`glyph-table` / `ivs-map`・仕様抽出（`spec-ir.json`）・マルチリポジトリ統合ビルド（`--spec-suite`）・法務 XML（e-Gov / Akoma Ntoso）・Typst / `xml2rfc` 出力・LSP・ライブプレビュー（`sorane-preview`）を備えます。
- `Draft 2020-12` JSON Schema（`sorane-mark.toml.schema.json`, `spec-suite.toml.schema.json` 等）で単一ソース検証を行います。

## `sorane-typeset`（`v{{typeset_version}}`）

- ブラウザ非依存の Pure Rust CSS Paged Media 組版エンジンです。
- **PDF 出力**: `pdf-a2b`, `pdf-a3b`, `pdf-a4`, `pdf-x4`, `pdf-ua1`, `pdf-a2b-ua1`, `pdf-a3b-ua1`。`--attach` で `spec-ir.json` 等を `/AF` 関連ファイルとして埋め込めます。
- **EPUB 3.3 出力**: フォント不要・決定的生成。日本語縦書き（`vertical-rl`）、`target-counter(s)`、自動目次、リーダー、W3C EPUBCheck 監査済み。

## `sorane-font` / `sorane-okfc`

- **`sorane-font`（`v{{font_version}}`）**: HTML 本文（ルビ・`IVS` を含む）から使用グリフを抽出し、WOFF2 サブセットと `@font-face` CSS を生成します。
- **`sorane-okfc`（`v{{okfc_version}}`）**: `OKFC`（SQLite + FTS5）知識コンテナの検査・全文検索 CLI / Rust ライブラリです。

## Layer 1 サービス群との連携

| サービス | リポジトリ | 役割 |
| --- | --- | --- |
| **空音 (`sorane-sites`)** | [sorane-dev/sites]({{org_url}}/sites) | OKF ネイティブ SSG（`v{{sites_version}}`）、`llms.txt` / `catalog.jsonld` / `OKFC` 出力、`sorane verify-viewer`（Ed25519 / ML-DSA マニフェスト署名検証） |
| **`mikaki`** | [sorane-dev/mikaki]({{org_url}}/mikaki) | Passkey / WebAuthn / OIDC 認証、PRF 暗号化 Owner Vault、AI エクスポート同意、`sorane studio` の承認ゲート |
| **`soraneSend`** | [sorane-dev/send]({{org_url}}/send) | 暗号アジリティ・ケイパビリティベースの分散文書配送（MCP AuthZEN PDP・ML-DSA-87 公開鍵ピン・SSF interop） |
| **`moji`** | [sorane-dev/moji]({{org_url}}/moji) | 文選明朝 / 文選ゴシック書体ファミリー、行政事務標準文字・異体字検索、`review-mcp` による外字共同レビュー |

## マニュアルビルドの仕組み（ドッグフーディング）

本マニュアルのビルドパイプライン（`scripts/build-manual.sh`）は、Sorane 自身の公開ツールチェーンをそのまま検証する統合スモークテストも兼ねています。

1. `sorane-render --no-config --spec-suite docs/manual/spec-suite.toml` → `WebPub`（HTML + `toc.html` + `publication.json` + `spec-ir.json` + `llms.txt`）
2. `sorane-typeset --webpub --auto-fonts --highlight --pdf-standard pdf-a3b-ua1 --attach spec-ir.json` → 決定的 PDF/A-3b + PDF/UA-1
3. `sorane-typeset --webpub --highlight` → 決定的 EPUB 3.3
4. `sorane-dev/sorane.dev`（`.github/workflows/site.yml` + `scripts/postbuild.mjs`）→ `/manual.html` と `/manual/*`、および SHA-256 検証済み `viewer.html`（`v{{xml_version}}`）を統合配信

## 統一 CLI `sorane` と統合 `sorane mcp`（Phase 2A）

`sorane-dev/sorane` の Rust ワークスペース（`sorane-workspace` / `sorane-mcp` / `sorane-cli`）が、Layer 0 クレートを横断して操作する統一エントリポイントを提供します。

- `sorane info [--json]` — 同梱スタックのバージョン・機能一覧を表示
- `sorane audit <file> [--json]` — PDF / XML を自動判定し静的セキュリティ監査を実行（リスク検出時は終了コード `2`）
- `sorane verify x509 <file> [--json]` — PEM / Base64 / DER 形式の X.509 証明書メタデータを検査
- `sorane render <input.md> [-o <output.html>]` / `sorane lint <input.md> [--json]` — `sorane-mark` による変換・静的検査
- `sorane mcp [--workspace <dir>]` — stdio JSON-RPC 2.0 経由で 7 つのツール（`workspace_list`, `workspace_read`, `mark_render`, `mark_lint`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`）を提供。同じ `McpServer` は `wasm32-unknown-unknown` 互換で Cloudflare Workers 版 Remote MCP にも再利用されます。
