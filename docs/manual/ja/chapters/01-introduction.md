# 第1章 Sorane Stack 入門

**Sorane Stack**（版: {{suite_version}}）は、技術者・文書制作者・AI エージェント運用者を対象にした、clean-room・`#![forbid(unsafe_code)]`・`MIT OR Apache-2.0` のオープンソース文書・トラスト基盤群です。

すべてのコアライブラリが **Sans-IO** かつ **`wasm32-unknown-unknown`** ファーストで設計されており、ネイティブ CLI・ブラウザ内 Strict-CSP WebAssembly・Cloudflare Workers のすべてで同一の検証・組版・変換ロジックが動作します。

## 設計原則

- **安全第一**: Layer 0–2 の全 Rust クレートで `#![forbid(unsafe_code)]` および `MIT OR Apache-2.0` を維持します。
- **オフライン・ゼロアップロード**: ネットワークやファイル I/O をクレート内部に持ち込まず（`Sans-IO`）、機密文書や公文書を端末・ブラウザ内だけで検査・描画・署名検証できます。
- **単一ソース・多形式出力**: Git 管理された Markdown / OKF / YAML から、Web（HTML / `llms.txt` / `spec-ir.json`）、組版済み **PDF/A-3b + PDF/UA-1**、および **EPUB 3.3** を決定的に生成します。
- **OOXML 非依存コア**: Word / Excel / PowerPoint の本格的な編集は下流の `sorane-dev/docs`（`soraneDocs` / `AGPL-3.0-only`）に委ね、Sorane 本体スタックは `docs` 抜きで完結します。

## クイックスタート

本マニュアル自身が `sorane-mark --spec-suite` と `sorane-typeset` でビルドされています。

```sh
# 1. 多章 WebPub + spec-ir.json + llms.txt を生成
sorane-render --no-config \
  --spec-suite docs/manual/spec-suite.toml \
  --out-dir dist/manual

# 2. 決定的 PDF/A-3b + PDF/UA-1（spec-ir.json を /AF 添付）を生成
sorane-typeset --webpub --auto-fonts --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach dist/manual/spec-ir.json:application/json:"Sorane Stack Specification IR" \
  -o dist/manual/sorane-manual.pdf dist/manual

# 3. EPUB 3.3 電子書籍を生成
sorane-typeset --webpub --highlight \
  -o dist/manual/sorane-manual.epub dist/manual
```

またはリポジトリ同梱のスクリプト一発で全形式を出力できます。

```sh
./scripts/build-manual.sh dist/manual
```

## リポジトリ一覧（現行バージョン）

| クレート / リポジトリ | バージョン | 主な責務 |
| --- | --- | --- |
| `sorane-trust` | `v{{trust_version}}` | X.509 / PKI / CAdES B-LT・LTA / RFC 3161 / eIDAS TLv6・LoTE / JAdES / C2PA・`COSE_Sign1` / PQC |
| `sorane-pdf` | `v{{pdf_version}}` | PDF 検査 / Strict-CSP SVG 描画 / 監査・CDR / PDF/A-3 埋込 / PAdES / `@sorane/pdf` Wasm |
| `sorane-xml` | `v{{xml_version}}` | XML 監査・CDR / XSLT 1.0 / XMLDSig・XAdES / ASiC / TrustListPool / 公文書ビューア |
| `sorane-gov` | `v{{gov_version}}` | Sans-IO e-Gov 申請 API v2 / `DataRoot` ZIP / XML-DSig 署名 / e-Tax (`.xtx`)・eLTAX / 法令 API v2 |
| `sorane-mark` | `v{{mark_version}}` | Markdown / 図表 / 仕様抽出 / `[spec-suite]` / LSP / ライブプレビュー |
| `sorane-typeset` | `v{{typeset_version}}` | Pure Rust CSS Paged Media → 決定的 PDF/A・PDF/UA / EPUB 3.3 |
| `sorane-font` | `v{{font_version}}` | ルビ・`IVS` 対応ページ別 WOFF2 サブセット生成 |
| `sorane-okfc` | `v{{okfc_version}}` | `OKFC`（SQLite + FTS5）知識コンテナリーダ / CLI |
| `sorane-sites` | `v{{sites_version}}` | OKF ネイティブ SSG（空音）+ Viewer Attestation |
| `sorane-send` | `v{{send_version}}` | 暗号アジリティ・ケイパビリティベースの分散文書配送 |
