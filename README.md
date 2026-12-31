# sorane (`sorane-dev/sorane`)

Umbrella repository for the `sorane-dev` ecosystem: the English-canonical normative specification hierarchy (`SORANE-SEC-GL`, `SORANE-ARCH`, `SORANE-CODE`), Architecture Decision Records (ADRs), the unified Rust CLI (`sorane`), the integrated Sans-IO MCP server (`sorane mcp`), the planned AI-native document workbench (`sorane studio`), and cross-repository integration verification.

> `sorane-dev` エコシステム全体の規範仕様書（英語正本＋セキュリティガイドライン日本語同期版）・ADR・統一 Rust CLI（`sorane`）・統合 MCP サーバ（`sorane mcp`）・AI ネイティブ文書ワークベンチ（`sorane studio`）を収めるアンブレラリポジトリです。

## Normative Specification Hierarchy (ADR-0004)

| Document ID | Source Path | Language | Role | Build Script |
| --- | --- | --- | --- | --- |
| **`SORANE-SEC-GL`** | [`docs/security/`](docs/security/spec-suite.toml) · [`docs/security/ja/`](docs/security/ja/spec-suite.toml) | **EN canonical** + synchronized JA | Upper normative security guideline (`Normative` internally / `Informative` externally) with 25-slide visual deck | `./scripts/build-security-standard.sh` |
| **`SORANE-ARCH`** | [`docs/architecture/`](docs/architecture/spec-suite.toml) | **EN only** | Subordinate ecosystem system architecture, tier assignments, trust boundaries & STRIDE (`DLV-04`/`DLV-05`), IAM/crypto (`DLV-07`/`DLV-08`), and workbench design | `./scripts/build-architecture.sh` |
| **`SORANE-CODE`** | [`docs/coding-practice/`](docs/coding-practice/spec-suite.toml) | **EN only** | Subordinate Rust/TS/Wasm/Workers coding practice, fuzzing/contracts, security CI, and AI engineering / `AGENTS.md` rules | `./scripts/build-coding-practice.sh` |
| **`SORANE-OPS`** | [`docs/operations/`](docs/operations/spec-suite.toml) | **EN only** | Subordinate security operations runbooks (`DLV-14..23`: 42-min IR, PQC/CA drills, SLSA L3 release signing, recertification, restore & Crypto-Shredding) | `./scripts/build-operations.sh` |
| **`SORANE-INTEGRATION`** | [`docs/integration/`](docs/integration/spec-suite.toml) | **EN only** | End-to-end Layer 1–2 cross-service integration guides (`mikaki`, `sites`, `send`, `sorane studio`, `moji`) | `./scripts/build-integration.sh` |
| **`SORANE-MARK-GUIDE`** | [`docs/mark-guide/`](docs/mark-guide/spec-suite.toml) | **EN only** | `sorane-mark` syntax, `[spec-suite]` authoring, and live auto-generated 169-fence & 48-lint-rule catalogs | `./scripts/build-mark-guide.sh` |
| **`SORANE-STACK-MANUAL`** | [`docs/manual/`](docs/manual/spec-suite.toml) · [`docs/manual/ja/`](docs/manual/ja/spec-suite.toml) | **EN canonical** + JA edition | Developer manual & API cookbook (Rust crates, Wasm loaders, CLI, 11-tool MCP, JSON Schemas) | `./scripts/build-manual.sh` |

## Repository Structure

| Path | Description |
| --- | --- |
| [`AGENTS.md`](AGENTS.md) | Repository AI engineering contract referencing `SORANE-SEC-GL`, `SORANE-ARCH`, and `SORANE-CODE` |
| [`docs/adr/`](docs/adr/0004-documentation-hierarchy-and-english-canonical.md) | ADRs (`0001` ecosystem boundaries, `0002` Phase 1B migration, `0003` OKFC & AI FAQ pipeline, `0004` documentation hierarchy & English-canonical policy) |
| [`docs/docs-audit.md`](docs/docs-audit.md) | Empirical inventory and migration plan for `sorane-dev/docs` vs. `ibis-office` upstream |
| [`docs/faq/`](docs/faq/eval.json) | OKF v0.3 onboarding & security FAQ master (`docs/faq/*.md`) and search evaluation golden set |
| [`scripts/check-doc-parity.py`](scripts/check-doc-parity.py) | Automated verifier for `SORANE-SEC-GL` EN/JA ID parity and subordinate `basis=` traceability |
| [`crates/sorane-workspace`](crates/sorane-workspace/Cargo.toml) | `WorkspaceBackend` abstraction (`MemoryBackend`, `LocalFsBackend`, Cloudflare Artifacts descriptors; `wasm32-unknown-unknown` compatible) |
| [`crates/sorane-mcp`](crates/sorane-mcp/Cargo.toml) | Sans-IO integrated `McpServer` (`workspace_*`, `mark_*`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`, `faq_*`; `wasm32-unknown-unknown` compatible) |
| [`crates/sorane-cli`](crates/sorane-cli/Cargo.toml) | Unified Rust CLI `sorane` (`info`, `audit`, `verify x509`, `render`, `lint`, `faq {diff|lint|eval|propose}`, `mcp`) |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Workspace CI (`fmt`, `clippy -D warnings`, `rustdoc -D warnings`, `wasm32`, `cargo test`, `check-doc-parity.py`) |
| [`.github/workflows/faq-nightly.yml`](.github/workflows/faq-nightly.yml) | Nightly & doc-change FAQ verification (`faq lint --require-verified` / `faq eval` / `faq diff`) |

## Quick Start

```bash
# Rust CLI & MCP
cargo run -p sorane-cli -- info --json
cargo run -p sorane-cli -- audit path/to/doc.xml --json
cargo run -p sorane-cli -- verify x509 path/to/cert.pem --json
cargo run -p sorane-cli -- render path/to/doc.md -o out.html
cargo run -p sorane-cli -- lint path/to/doc.md --json
cargo run -p sorane-cli -- faq lint --faq-dir docs/faq --require-verified --json
cargo run -p sorane-cli -- mcp --workspace .

# Verify EN/JA parity and build all specification suites
python3 scripts/check-doc-parity.py
./scripts/build-security-standard.sh dist/security-standard
./scripts/build-architecture.sh dist/architecture
./scripts/build-coding-practice.sh dist/coding-practice
./scripts/build-manual.sh dist/manual
```

## Roadmap Highlights

- **`sorane studio` (Phase 2B/2C)**: Single static Strict-CSP SPA + Wasm frontend running across **Zero-Backend (PWA)**, **Local Web Server**, and **Cloudflare Deploy (`env.ARTIFACTS` + Remote MCP + `mikaki` OIDC)** modes.
- **CLI Extensions**: `sorane gov`, `sorane send`, `sorane moji`, `sorane sites`, `sorane typeset`, `sorane sign` / `disarm`.
- **Cross-Repo Contract E2E**: Version alignment and end-to-end contract suites across Layers 0–2.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
