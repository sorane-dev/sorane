# sorane (`sorane-dev/sorane`)

`sorane-dev` エコシステム全体の横断アーキテクチャ設計・ADR の正本であり、将来の **統一 Rust CLI (`sorane`)**・**統合 MCP サーバ (`sorane mcp`)**・**AI ネイティブ文書ワークベンチ (`sorane studio`)**・クロスリポ統合 E2E 検証を収めるアンブレラリポジトリです。

> This repository is the umbrella home for `sorane-dev` cross-repo architecture, ADRs, and the planned unified Rust CLI (`sorane`), integrated MCP server (`sorane mcp`), AI-native document workbench (`sorane studio`), and cross-repo integration tests.

## 現在の構成

| パス | 内容 |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | 横断アーキテクチャ設計書（17 リポジトリ・4 層マップ、統一 CLI、`sorane studio`、Cloudflare Artifacts 統合、`mikaki` / `moji` / `sites` 棲み分け、ロードマップ） |
| [docs/adr/0001-ecosystem-boundaries-and-docs-separation.md](docs/adr/0001-ecosystem-boundaries-and-docs-separation.md) | ADR-0001: エコシステム境界・ライセンス境界・`docs` 分離方針 |
| [docs/adr/0002-phase1b-gov-and-trust-migration.md](docs/adr/0002-phase1b-gov-and-trust-migration.md) | ADR-0002: Phase 1B 移管設計（`crates/sorane-gov`・`sorane-trust` 統合・`docs` 薄いアダプタ化） |
| [docs/adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md](docs/adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md) | ADR-0003: OKFC 手続きポータル連携・定期再ビルド・AI FAQ 調製パイプライン（`okfc` / `sites` / `send` / `sorane` 責任分界） |
| [docs/faq/eval.json](docs/faq/eval.json) | Sorane Project 参加案内向け OKF v0.3 FAQ マスター（`docs/faq/*.md`）と検索評価ゴールデンセット |
| [docs/docs-audit.md](docs/docs-audit.md) | `sorane-dev/docs`（`sorane` ブランチ `730059b5`）対 `upstream/main`（`ibis-office v0.8.14` / `b500bf0f`）の実測棚卸し・移行計画 |
| [docs/manual/spec-suite.toml](docs/manual/spec-suite.toml) | Sorane Stack マニュアル & API リファレンス（`sorane-mark --spec-suite` + `sorane-typeset` で HTML / PDF/A-3b+UA-1 / EPUB 3.3 を生成） |
| [scripts/build-manual.sh](scripts/build-manual.sh) | マニュアル一括ビルドスクリプト（`./scripts/build-manual.sh dist/manual`） |
| [docs/security/spec-suite.toml](docs/security/spec-suite.toml) | AI駆動型セキュア設計・開発ガイドライン `SORANE-SEC-GL`（表紙＋まえがき＋本編全9章＋付録 A・B、Sorane 内部規範・DS/国際標準参照・守るべき基準一覧・納品成果物一覧・技術パラメータシート） |
| [scripts/build-security-standard.sh](scripts/build-security-standard.sh) | セキュリティ基準一括ビルド & 検証スクリプト（WebPub / `spec-ir.json` / 依存グラフ / AI Markdown / FEEL 決定表検証 / SARIF / PDF/A-3b+UA-1 / EPUB 3.3 / スライドデッキ） |
| [docs/security/slides/deck.yaml](docs/security/slides/deck.yaml) | `SORANE-SEC-GL` ビジュアルスライドデッキ定義（表紙＋全 24 図・16:9 PDF / Strict-CSP Web デッキ / Marp Markdown） |
| [scripts/build-security-slides.sh](scripts/build-security-slides.sh) | スライドデッキ単体ビルドスクリプト（ビルド済みガイドライン HTML から DADS SVG 図版を抽出して 16:9 PDF・Web デッキを生成） |
| [crates/sorane-workspace](crates/sorane-workspace/Cargo.toml) | `WorkspaceBackend` 抽象（`MemoryBackend`、`LocalFsBackend`、Cloudflare Artifacts 記述子、`wasm32-unknown-unknown` 対応） |
| [crates/sorane-mcp](crates/sorane-mcp/Cargo.toml) | Sans-IO 統合 MCP サーバ `McpServer`（`workspace_list`/`read`, `mark_render`/`lint`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`, `faq_diff_sources`/`lint`/`eval`/`propose`、`wasm32-unknown-unknown` 対応） |
| [crates/sorane-cli](crates/sorane-cli/Cargo.toml) | 統一 Rust CLI `sorane`（`info`, `audit`, `verify x509`, `render`, `lint`, `faq {diff|lint|eval|propose}`, `mcp`） |
| [.github/workflows/ci.yml](.github/workflows/ci.yml) | ワークスペース CI（`fmt`, `clippy -D warnings`, `rustdoc -D warnings`, `wasm32`, `cargo test`） |
| [.github/workflows/faq-nightly.yml](.github/workflows/faq-nightly.yml) | 深夜 Cron・設計書更新時 FAQ 検証ワークフロー（`faq lint --require-verified` / `faq eval` / `faq diff`） |

## クイックスタート

```bash
cargo run -p sorane-cli -- info --json
cargo run -p sorane-cli -- audit path/to/doc.xml --json
cargo run -p sorane-cli -- verify x509 path/to/cert.pem --json
cargo run -p sorane-cli -- render path/to/doc.md -o out.html
cargo run -p sorane-cli -- lint path/to/doc.md --json
cargo run -p sorane-cli -- faq lint --faq-dir docs/faq --require-verified --json
cargo run -p sorane-cli -- faq eval --faq-dir docs/faq --eval docs/faq/eval.json --json
cargo run -p sorane-cli -- faq diff --faq-dir docs/faq --since HEAD~1 --json
cargo run -p sorane-cli -- mcp --workspace .
```

## 今後の実装対象（予定）

- **`sorane studio`（Phase 2B/2C）**: 1 つの静的 Strict-CSP SPA + Wasm フロントエンドを **Zero-Backend (PWA)** / **Local Web Server** / **Cloudflare Deploy (`env.ARTIFACTS` + Remote MCP + `mikaki` OIDC)** の 3 モードで動かす AI ネイティブ文書ワークベンチ
- **CLI サブコマンド拡張**: `sorane gov`, `sorane send`, `sorane moji`, `sorane sites`, `sorane typeset`, `sorane sign` / `disarm`
- **クロスリポ統合・E2E 検証**: Layer 0/1 クレート群のバージョン整合・契約テスト

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
