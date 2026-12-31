# AGENTS.md — `sorane-dev/sorane`

This repository is the canonical umbrella home for `sorane-dev` normative specifications, cross-repository architecture, ADRs, the unified Rust CLI (`sorane`), the Sans-IO MCP server (`sorane-mcp`), and the `sorane-workspace` abstraction.

- **Conformance Tier**: Tier 1 (`sorane-mcp`, future Studio Worker) / Tier 2 (`sorane-workspace`, `sorane-cli`, normative specifications)
- **License**: `MIT OR Apache-2.0` (clean-room only; never copy code from `AGPL-3.0-only` or CLA-restricted repositories such as `sorane-dev/docs`)

## Normative Specification Hierarchy

All changes in this repository—and across `sorane-dev`—follow the three-tier English-canonical hierarchy established in [ADR-0004](docs/adr/0004-documentation-hierarchy-and-english-canonical.md):

1. **Upper Normative Security Guideline (`SORANE-SEC-GL`)**: [docs/security/](docs/security/spec-suite.toml) (English canonical) and [docs/security/ja/](docs/security/ja/spec-suite.toml) (synchronized Japanese edition).
2. **Ecosystem Architecture Specification (`SORANE-ARCH`)**: [docs/architecture/](docs/architecture/spec-suite.toml) (English only).
3. **Coding & Engineering Practice (`SORANE-CODE`)**: [docs/coding-practice/](docs/coding-practice/spec-suite.toml) (English only).

## Core Engineering Rules

- **Rust crates (`crates/*`)**: Preserve `#![forbid(unsafe_code)]`, `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`, Sans-IO external injection, and `wasm32-unknown-unknown` compatibility for `sorane-workspace` and `sorane-mcp`.
- **Documentation parity**: Whenever modifying `docs/security/`, update `docs/security/ja/` in the same change and run `python3 scripts/check-doc-parity.py`. Never add `:::requirement` IDs in `SORANE-ARCH` or `SORANE-CODE` referencing nonexistent parent IDs in `SORANE-SEC-GL`.
- **Claim vs. evidence**: Distinguish proposed designs, locally verified tests, and deployed production state clearly in PRs and docs. Never commit real credentials, PII, or non-synthetic fixtures.
- **No self-approval**: Work on isolated branches or worktrees; never push directly to `main` or bypass failing CI gates.

## Local Verification Commands

```bash
# Rust workspace checks
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo check --locked -p sorane-workspace --target wasm32-unknown-unknown --lib
cargo check --locked -p sorane-mcp --target wasm32-unknown-unknown --lib
cargo test --locked --workspace

# Specification parity & builds
python3 scripts/check-doc-parity.py
./scripts/build-security-standard.sh dist/security-standard
./scripts/build-architecture.sh dist/architecture
./scripts/build-coding-practice.sh dist/coding-practice
```
