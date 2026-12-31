---
title: Chapter 1. Introduction and Quick Start
description: Overview of the Sorane Stack, core engineering invariants, package and schema registry directory, and quick start build workflow.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 1. Introduction and Quick Start

:::lead
**Sorane Stack** (edition `{{suite_version}}`) is a clean-room, `#![forbid(unsafe_code)]`, `MIT OR Apache-2.0` suite of Rust, WebAssembly, and TypeScript document, trust, and publishing libraries built for software engineers, technical authors, public-sector practitioners, and AI agent operators.
:::

Every Layer 0 core library follows a [[term:sans-io]] and `wasm32-unknown-unknown`-first architecture. The exact same inspection, auditing, cryptographic verification, and typesetting logic runs identically inside native CLIs, [[term:strict-csp]] browser viewers, and Cloudflare Workers without uploading sensitive documents to third-party servers.

## 1.1 Core Design Invariants

Sorane Stack enforces five engineering invariants across all Layer 0 through Layer 2 crates:

1. **Memory Safety and Permissive Licensing**: Every Layer 0–2 Rust crate enforces `#![forbid(unsafe_code)]`, `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`, and dual licensing under `MIT OR Apache-2.0`.
2. **Offline, Zero-Upload [[term:sans-io]] Core**: Core crates never open network sockets, scan host font directories implicitly, or read ambient filesystem state. Callers inject trust anchors, revocation material, HTTP transports, wall-clock timestamps, and cryptographic randomness explicitly.
3. **Wasm Parity and Integrity Verification**: Browser packages (`@sorane/pdf`, `@sorane/xml`, `@sorane/mark`, `@sorane/typeset`) compile to `wasm32-unknown-unknown`, run under [[term:strict-csp]] without `unsafe-inline` or `unsafe-eval`, and verify WebAssembly binaries via [[term:sri]] (`sha384-...`) or pre-compiled `WebAssembly.Module` injection.
4. **Single-Source Multi-Format Publishing**: Git-managed Markdown, OKF, and YAML sources compile deterministically into multi-chapter [[term:webpub]] HTML, machine-readable `spec-ir.json` and `llms-full.txt`, archival **PDF/A-3b + PDF/UA-1**, and reflowable **EPUB 3.3**.
5. **OOXML-Independent Core**: Full WYSIWYG Office (`DOCX` / `XLSX` / `PPTX`) editing is delegated to downstream `sorane-dev/docs` (`soraneDocs`, `AGPL-3.0-only`). The core Sorane Stack operates standalone with zero dependency on `sorane-dev/docs`.

## 1.2 Package, Documentation, and Schema Directory

Use the following registry and schema endpoints to integrate Sorane Stack crates, WebAssembly loaders, and editor validation contracts:

| Crate / Package | Version | Rust (`crates.io` / `docs.rs`) | npm / Wasm | Primary Scope |
| --- | --- | --- | --- | --- |
| `sorane-trust` | `v{{trust_version}}` | [sorane-trust on docs.rs](https://docs.rs/sorane-trust) | — | X.509, offline PKI, [[term:cades]], RFC 3161, eIDAS TLv6 / [[term:lote]], [[term:jades]], C2PA / `COSE_Sign1`, PQC |
| `sorane-trust-artifacts` | `v{{trust_artifacts_version}}` | [sorane-trust-artifacts source]({{org_url}}/trust/tree/main/crates/sorane-trust-artifacts) | — | JWK/JWKS, OpenSSH keys, Sigstore / DSSE / SLSA, OpenPGP v6 AEAD, `age` (incl. ML-KEM-768) |
| `sorane-pdf` | `v{{pdf_version}}` | [sorane-pdf on docs.rs](https://docs.rs/sorane-pdf) | `@sorane/pdf` | PDF 1.4–2.0 inspection, Strict-CSP SVG rendering, audit & [[term:cdr]], PDF/A-3, [[term:pades]] |
| `sorane-xml` | `v{{xml_version}}` | [sorane-xml on docs.rs](https://docs.rs/sorane-xml) | `@sorane/xml` | XML audit & [[term:cdr]], pure-Rust XSLT 1.0, XMLDSig / [[term:xades]] / ASiC, `viewer-strict` |
| `sorane-gov` | `v{{gov_version}}` | [sorane-gov source]({{org_url}}/xml/tree/main/crates/sorane-gov) | — | Sans-IO e-Gov filing API v2, `DataRoot` ZIP, XML-DSig, e-Tax `.xtx` / eLTAX, Law API v2 |
| `sorane-mark` | `v{{mark_version}}` | [sorane-mark on docs.rs](https://docs.rs/sorane-mark) | `@sorane/mark` | Markdown extensions, diagrams, `[spec-suite]`, `spec-ir.json`, SARIF lint, LSP, preview |
| `sorane-typeset` | `v{{typeset_version}}` | [sorane-typeset on docs.rs](https://docs.rs/sorane-typeset) | `@sorane/typeset` | Pure-Rust CSS Paged Media to deterministic PDF/A-2b/3b/4, PDF/X-4, PDF/UA-1, EPUB 3.3 |
| `sorane-font` | `v{{font_version}}` | [sorane-font on docs.rs](https://docs.rs/sorane-font) | — | Per-page WOFF2 font subsetting with ruby and [[term:ivs]] preservation |
| `sorane-okfc` | `v{{okfc_version}}` | [sorane-okfc on docs.rs](https://docs.rs/sorane-okfc) | — | Read-only [[term:okfc]] (SQLite + FTS5) knowledge container library and CLI |
| `sorane` (`sorane-cli` / `sorane-mcp` / `sorane-workspace`) | `v{{sorane_cli_version}}` | [sorane-dev/sorane]({{org_url}}/sorane) | — | Unified CLI, Sans-IO 11-tool [[term:mcp]] server, and `WorkspaceBackend` abstraction |
| `sorane-sites` | `v{{sites_version}}` | — | `@sorane/cli` | OKF-native static site generator, OKFC producer, Viewer Attestation |
| `sorane-send` | `v{{send_version}}` | [sorane-dev/send]({{org_url}}/send) | — | Crypto-agile, capability-based PQC E2EE distributed document delivery |

### Official Machine-Readable Schema Registry

All canonical Draft 2020-12 JSON Schemas and OpenAPI 3.1 contracts are published with CORS enabled at the [Sorane Official Schema Catalog]({{site_url}}/schemas.html) and indexed in JSON at [the machine-readable schema index]({{site_url}}/schemas/index.json):

- **`sorane-mark` schemas**: `sorane-mark.toml.schema.json`, `spec-suite.toml.schema.json`, `options.schema.json`, and `lint.schema.json`.
- **`sorane-xml` v1.x schemas**: all 8 SemVer-protected schemas documented in Chapter 5 (`gov-document.schema.json` through `xml-view.schema.json`).
- **`soraneSend` contracts**: `delivery-protocol-v2.schema.json`, `delivery-relay-v1.openapi.json`, and `employment-v1.schema.json`.

To enable live TOML validation in VS Code or Taplo, add a schema directive to line 1 of `spec-suite.toml` or `sorane-mark.toml`:

```toml
#:schema https://sorane.dev/schemas/spec-suite.toml.schema.json
```

## 1.3 Quick Start: Building This Manual End to End

This manual dogfoods the Sorane publishing toolchain (`sorane-render --spec-suite` and `sorane-typeset`). From a checkout of `sorane-dev/sorane`, build both the canonical English edition (`dist/manual/`) and the synchronized Japanese edition (`dist/manual/ja/`):

```sh
# Build EN (dist/manual/) and JA (dist/manual/ja/) with WebPub, spec-ir.json,
# llms-full.txt, SARIF 2.1.0 lint report, PDF/A-3b + PDF/UA-1, and EPUB 3.3
./scripts/build-manual.sh dist/manual

# Build only the English edition
DOC_LANG=en ./scripts/build-manual.sh dist/manual
```

To invoke the underlying tools directly for a custom specification suite:

```sh
# 1. Generate multi-chapter WebPub HTML, toc.html, publication.json, spec-ir.json, and llms.txt
sorane-render --no-config \
  --spec-suite docs/manual/spec-suite.toml \
  --vars docs/manual/vars.yaml \
  --highlight \
  --out-dir dist/manual

# 2. Typeset deterministic PDF/A-3b + PDF/UA-1 with embedded spec-ir.json associated file
sorane-typeset --webpub --auto-fonts --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach dist/manual/spec-ir.json:application/json:"Sorane Stack Specification IR" \
  -o dist/manual/sorane-manual.pdf dist/manual

# 3. Package deterministic reflowable EPUB 3.3 (requires no font files)
sorane-typeset --webpub --highlight \
  -o dist/manual/sorane-manual.epub dist/manual
```

## 1.4 Companion Specifications and Guides

- [SORANE-SEC-GL Security Guidelines]({{site_url}}/security/toc.html) — Upper normative security standard (English canonical and synchronized Japanese edition).
- [SORANE-ARCH System Architecture]({{site_url}}/architecture/toc.html) — Canonical ecosystem topology, conformance tiers, trust boundaries, and STRIDE threat model.
- [SORANE-CODE Engineering Practice]({{site_url}}/coding-practice/toc.html) — Normative Rust, Wasm, TypeScript, fuzzing, and CI supply-chain engineering rules.
- [SORANE-MARK-GUIDE Authoring Reference]({{site_url}}/mark.html) — Complete syntax and diagram catalog for `sorane-mark`.
- [SORANE-INTEGRATION Ecosystem Guide]({{site_url}}/integration/toc.html) — End-to-end integration patterns spanning Layer 1 services and deployment workflows.
