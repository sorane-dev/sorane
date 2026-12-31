---
title: Chapter 6. Domain Service Boundaries and Execution Roadmap
description: Defines clean boundaries with mikaki, moji, sites, send, and docs, together with the Track 1 and Track 2 ecosystem execution roadmap.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 6. Domain Service Boundaries and Execution Roadmap

To avoid duplicated user interfaces and conflicting ownership across 17 repositories, each Layer 1 domain service maintains a sharp boundary with `sorane studio` and Layer 0 crates.

## 6.1 Domain Service Separation of Concerns

### `mikaki` (Identity, Consent, and Isolated Work Infrastructure)
- Unifies Passkey/OIDC authentication and human approval gates across Studio (Mode 3), Remote MCP, and `send`.
- Evaluates backing `mikaki/crates/work-git-host-worker` with [[term:artifacts]] (`fork` + short-lived `createToken`) to share a single strict consent and audit model with `sorane studio`.
- Consolidates `mikaki/crates/identity` X.509 / CSCA CRL verification onto `sorane-trust` and tracks `@sorane/*` `1.0.0+` packages.

### `moji` (Bunsen Typefaces vs. Gaiji Management UI)
- **Built-In Standard Fonts**: Embed **Bunsen Mincho** (and Bunsen Gothic) as default typefaces across `sorane-typeset`, Studio preview, and `sorane-font` (ruby + IVS WOFF2 subsetting) so Japanese administrative standard characters work out of the box.
- **Thin Studio Panel Only**: Pair `sorane-mark` `glyph-table` / `ivs-map` with a lightweight IVS, variant-character, and missing-glyph audit panel (`moji-search-core` Wasm or `moji.sorane.dev` API).
- **Explicit Handoff**: Gaiji intake, KAGE glyph authoring, citation-ledger review, and GlyphWiki/standards submission remain delegated to `moji.sorane.dev`, `moji-kage-editor`, and `review-mcp`—never rebuilt inside `sorane studio`.

### `sites` and `send` (Publishing vs. Interactive Delivery, ADR-0003)
- `sites` (`admin-worker`, `ssg-worker`, `public-worker`) owns public static site generation, OKF FAQ and procedure definition authoring/approval, scheduled rebuilds, and unsigned `.okfc` knowledge-pack production.
- `send` owns organizer cryptographic signing, `/app/guide/` interactive procedure applications, E2EE submission, and encrypted ledger collection.
- `sorane studio` serves as the Git/Artifacts-based AI document workbench and does not replace `sites`'s public CMS `admin-worker`.

## 6.2 Execution Roadmap (Track 1 / Track 2)

### Track 1: Stack Unification & `docs` Slimming (No New Repositories)
- **Phase 1A (Version Alignment — Mostly Complete)**:
  - `sorane-dev/pdf` updated to `sorane-trust 0.2.0` (`v0.2.0`).
  - `sorane-dev/xml` updated to `sorane-trust 0.2.0` + `sorane-pdf 0.2.0` with `TrustListPool`, LOTL→TSL, CAdES, eIDAS (`v1.3.0`).
  - `sorane-dev/mikaki` updated `@sorane/*` to `1.0.0`.
  - Remaining: complete `sorane-dev/docs` alignment to `sorane-xml 1.3.0` / `sorane-typeset 1.3.0` / `sorane-trust 0.2.x`.
- **Phase 1B (Migration of Overflow Crates — ADR-0002)**:
  - Completed: `crates/sorane-gov` added to `sorane-dev/xml`; `crates/sorane-trust-artifacts` added to `sorane-dev/trust`.
  - Remaining: absorb `pdfa_validation` and `pdf_redaction` cleanly into `sorane-dev/pdf` without modifying upstream `ibis-pdf`.
- **Phase 1C (Thin Adapter Slimming in `docs`)**:
  - Replace migrated duplicate crates and `ibis-formats/src/` modules with thin adapters over crates.io releases to minimize `upstream/main` delta.

### Track 2: `sorane-dev/sorane` (Normative Specs, Unified CLI, MCP, Studio)
- **Phase 2A (Foundation — Complete)**: Workspace (`sorane-workspace`, `sorane-mcp`, `sorane-cli`), CI, ADR-0003 AI FAQ curation pipeline, and the three-tier English-canonical specification suite (`SORANE-SEC-GL` + `ja/`, `SORANE-ARCH`, `SORANE-CODE`, ADR-0004).
- **Phase 2B (Local + PWA Studio)**: Strict-CSP SPA + Wasm frontend with Bunsen Mincho, real-time preview/audit, and `sorane studio` local server.
- **Phase 2C (Cloudflare Deploy)**: `env.ARTIFACTS` Worker binding, Git Smart-HTTP Wasm write helper, push-triggered audit pipeline, and `mikaki` Passkey approval gate.

## 6.3 Master Traceability Summary (`SORANE-ARCH` → `SORANE-SEC-GL`)

| `SORANE-ARCH` ID | Summary | Parent `SORANE-SEC-GL` Basis | Fulfilled Deliverable |
| --- | --- | --- | --- |
| `ARCH-TOP-01` | Layer & Conformance Tier registry for every repository | `SEC-GOV-02` | Governance Scope |
| `ARCH-TOP-02` | Minimal repository proliferation policy | `SEC-GOV-05` | Governance Gate |
| `ARCH-LIC-01` | One-way dependency between permissive core and AGPL `docs` | `SEC-SC-04` | `DLV-14` |
| `ARCH-LIC-02` | Acyclic Layer 0 crate boundaries (`trust` / `pdf` / `xml` / `gov`) | `SEC-CODE-03` | `DLV-04` |
| `ARCH-TRUST-01` | Zero-Upload default for confidential inspection | `SEC-ARCH-01` | `DLV-04`, `DLV-05` |
| `ARCH-TRUST-02` | Ciphertext-only edge relays (`send`) and Owner Vault (`mikaki`) | `SEC-ARCH-03` | `DLV-04`, `DLV-05` |
| `ARCH-TRUST-03` | Non-executable IR isolation and no standing AI prod push | `SEC-AI-01` | `DLV-05` |
| `ARCH-IAM-01` | Centralized `mikaki` Passkey/OIDC + DPoP for hosted surfaces | `SEC-SYS-08` | `DLV-08` |
| `ARCH-IAM-02` | Single-source PKI / trust verification via `sorane-trust` | `SEC-PQC-07` | `DLV-15` |
| `ARCH-DATA-01` | Classification, bounded TTL, and Crypto-Shredding per store | `SEC-DATA-02` | `DLV-07`, `DLV-23` |
| `ARCH-WB-01` | Three-mode `sorane studio` portability over `WorkspaceBackend` | `SEC-ARCH-01` | `DLV-04` |
| `ARCH-WB-02` | Ephemeral `env.ARTIFACTS` fork + Passkey approval in Mode 3 | `SEC-SYS-03` | `DLV-04`, `DLV-08` |

## 6.4 Chapter 6 Normative Requirements

:::requirement{id=ARCH-DOM-01 title="Clear Separation Between Studio, Sites CMS, Send Delivery, and Moji Gaiji UI" level=MUST status=active basis=SEC-GOV-05 since=2026.12 component=governance profile=all}
`sorane studio` MUST remain a Git/Artifacts document workbench with only thin audit panels for external domains; public CMS operations MUST remain in `sites`, E2EE interactive delivery in `send`, identity/consent in `mikaki`, and full gaiji ledger authoring in `moji`.
:::
