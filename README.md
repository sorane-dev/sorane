# sorane (`sorane-dev/sorane`)

`sorane-dev` エコシステム全体の横断アーキテクチャ設計・ADR の正本であり、将来の **統一 Rust CLI (`sorane`)**・**統合 MCP サーバ (`sorane mcp`)**・**AI ネイティブ文書ワークベンチ (`sorane studio`)**・クロスリポ統合 E2E 検証を収めるアンブレラリポジトリです。

> This repository is the umbrella home for `sorane-dev` cross-repo architecture, ADRs, and the planned unified Rust CLI (`sorane`), integrated MCP server (`sorane mcp`), AI-native document workbench (`sorane studio`), and cross-repo integration tests.

## 現在の構成

| パス | 内容 |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | 横断アーキテクチャ設計書（17 リポジトリ・4 層マップ、統一 CLI、`sorane studio`、Cloudflare Artifacts 統合、`mikaki` / `moji` / `sites` 棲み分け、ロードマップ） |
| [docs/adr/0001-ecosystem-boundaries-and-docs-separation.md](docs/adr/0001-ecosystem-boundaries-and-docs-separation.md) | ADR-0001: エコシステム境界・ライセンス境界・`docs` 分離方針 |
| [docs/adr/0002-phase1b-gov-and-trust-migration.md](docs/adr/0002-phase1b-gov-and-trust-migration.md) | ADR-0002: Phase 1B 移管設計（`crates/sorane-gov`・`sorane-trust` 統合・`docs` 薄いアダプタ化） |
| [docs/docs-audit.md](docs/docs-audit.md) | `sorane-dev/docs`（`sorane` ブランチ `730059b5`）対 `upstream/main`（`ibis-office v0.8.14` / `b500bf0f`）の実測棚卸し・移行計画 |
| [docs/manual/spec-suite.toml](docs/manual/spec-suite.toml) | Sorane Stack マニュアル & API リファレンス（`sorane-mark --spec-suite` + `sorane-typeset` で HTML / PDF/A-3b+UA-1 / EPUB 3.3 を生成） |
| [scripts/build-manual.sh](scripts/build-manual.sh) | マニュアル一括ビルドスクリプト（`./scripts/build-manual.sh dist/manual`） |
| [crates/sorane-workspace](crates/sorane-workspace/Cargo.toml) | `WorkspaceBackend` 抽象（`MemoryBackend`、`LocalFsBackend`、Cloudflare Artifacts 記述子、`wasm32-unknown-unknown` 対応） |
| [crates/sorane-mcp](crates/sorane-mcp/Cargo.toml) | Sans-IO 統合 MCP サーバ `McpServer`（`workspace_list`/`read`, `mark_render`/`lint`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`、`wasm32-unknown-unknown` 対応） |
| [crates/sorane-cli](crates/sorane-cli/Cargo.toml) | 統一 Rust CLI `sorane`（`info`, `audit`, `verify x509`, `render`, `lint`, `mcp`） |
| [.github/workflows/ci.yml](.github/workflows/ci.yml) | ワークスペース CI（`fmt`, `clippy -D warnings`, `rustdoc -D warnings`, `wasm32`, `cargo test`） |

## クイックスタート

```bash
cargo run -p sorane-cli -- info --json
cargo run -p sorane-cli -- audit path/to/doc.xml --json
cargo run -p sorane-cli -- verify x509 path/to/cert.pem --json
cargo run -p sorane-cli -- render path/to/doc.md -o out.html
cargo run -p sorane-cli -- lint path/to/doc.md --json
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
