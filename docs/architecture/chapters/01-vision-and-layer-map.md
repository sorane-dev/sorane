---
title: Chapter 1. Ecosystem Vision, Four-Layer Topology, and Conformance Tiers
description: Defines the Sorane ecosystem vision, four-layer architecture across 17 repositories, and normative SORANE-SEC-GL Conformance Tier assignments.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 1. Ecosystem Vision, Four-Layer Topology, and Conformance Tiers

:::lead
**Sorane Ecosystem System Architecture & Trust Design (`{{arch_id}}` v{{arch_version}})** is the canonical cross-repository system design subordinate to **{{parent_guideline_id}}** (`SORANE-SEC-GL`) and companion to **{{sibling_practice_id}}** (`SORANE-CODE`). It consolidates ADR-0001 through ADR-0004 and serves as the ecosystem-level master record for `SORANE-SEC-GL` deliverables `DLV-04` (System Architecture & Trust Boundaries), `DLV-05` (DFD & STRIDE Threat Model), `DLV-07` (Data Classification Mapping), and `DLV-08` (IAM & Crypto Placement).
:::

## 1.1 Vision and Scope

`sorane-dev` builds a standalone, **AI-native document and trust environment** that operates independently without requiring `sorane-dev/docs` (`soraneDocs` / `ibis-office` fork):

- **Primary Users**: Engineers, technical authors, public-sector document specialists, and AI agent operators.
- **Explicit Out-of-Scope (Delegated to `sorane-dev/docs`)**: Full WYSIWYG editing of OOXML office suites (`DOCX` / `XLSX` / `PPTX`) remains the responsibility of `sorane-dev/docs` (`AGPL-3.0-only`).
- **Primary Source Formats**: Git-managed Markdown, OKF, Lawtext, YAML, and structured form schemas.
- **Primary Outputs**:
  - Deterministic PDF/A-3b + PDF/UA-1 and EPUB 3.3 (including Japanese vertical writing, ruby annotations, and IVS).
  - [[term:strict-csp]] static websites, [[term:okfc]] knowledge containers, and AI machine-readable artifacts (`*.ai.md`, `spec-ir.json`, `catalog.jsonld`, `llms.txt`).
  - Audited, [[term:cdr]]-disarmed, and digitally signed PDF, XML, and ASiC packages.
  - Capability-based end-to-end encrypted (E2EE) document delivery.

## 1.2 Four-Layer Ecosystem Topology

```d2 alt="Four-layer Sorane ecosystem topology showing Layer 0 pure-Rust Sans-IO Wasm core crates, Layer 1 domain services and public sites, Layer 2 unified sorane CLI/MCP/Studio workbench, and one-way consumption by the downstream AGPL docs repository" caption="Figure 1.1 Sorane Ecosystem Four-Layer Architecture"
direction: down

l0: "Layer 0: Pure-Rust / Sans-IO / Wasm Core (MIT OR Apache-2.0)\nsorane-trust | sorane-pdf | sorane-xml (+ sorane-gov) | sorane-mark | sorane-typeset | sorane-font | sorane-okfc"
l1: "Layer 1: Domain Platforms & Public Services (MIT OR Apache-2.0)\nsorane-send (E2EE Delivery) | mikaki (Passkey/OIDC/Vault) | sorane-sites (OKF SSG) | moji (Bunsen Fonts/KAGE)"
l2: "Layer 2: Unified Entrypoint & Workbench (MIT OR Apache-2.0)\nsorane-dev/sorane: Unified CLI `sorane` | Integrated `sorane mcp` | `sorane studio` (PWA / Local / Artifacts)"
down: "Downstream Consumer (AGPL-3.0-only)\nsorane-dev/docs (ibisOffice OOXML/GPUI + thin sorane bridge)"

l0 -> l1: "crates.io / npm / protocol"
l0 -> l2: "workspace & crates.io"
l1 -> l2: "OIDC / delivery / fonts / OKFC"
l0 -> down: "one-way crates.io consumption"
l1 -> down: "one-way protocol/crate consumption"
```

## 1.3 Repository Inventory and `SORANE-SEC-GL` Conformance Tier Matrix

Every active repository in `sorane-dev` is assigned an explicit layer, license, and `SORANE-SEC-GL` Conformance Tier (`Tier 1`, `Tier 2`, or `Tier 3` per `SORANE-SEC-GL` Section 1.1):

| Layer | Repository | Version / Status | License | `SORANE-SEC-GL` Tier | Primary Responsibility |
| --- | --- | --- | --- | --- | --- |
| L0 | `sorane-dev/trust` | `v{{trust_version}}` (`sorane-trust` + `sorane-trust-artifacts`) | `MIT OR Apache-2.0` | **Tier 2** (Crypto/CBOM) | [[term:sans-io]] X.509, PKI, CMS/CAdES B-LT/LTA, RFC 3161, eIDAS TLv6/LoTE, JAdES, C2PA/`COSE_Sign1`, PQC, Japanese public CAs, OpenPGP/age/attestation inspection |
| L0 | `sorane-dev/pdf` | `v{{pdf_version}}` | `MIT OR Apache-2.0` | **Tier 2** (Crypto/CBOM) | PDF inspection, Strict-CSP SVG rendering, audit/CDR, PDF/A-3, PAdES, CFF2/AcroForm, `@sorane/pdf` Wasm with SHA-384 integrity |
| L0 | `sorane-dev/xml` | `v{{xml_version}}` (`sorane-xml` + `sorane-gov` `v{{gov_version}}`) | `MIT OR Apache-2.0` | **Tier 2** (Crypto/CBOM) | XML audit/CDR, XSLT 1.0, XMLDSig/XAdES, ASiC, `TrustListPool` / LOTL→TSL, ETSI TS 119 102-2, Strict-CSP viewer, e-Gov / e-Tax / Law API (`sorane-gov`) |
| L0 | `sorane-dev/mark` | `v{{mark_version}}` | `MIT OR Apache-2.0` | **Tier 2** | Markdown, diagrams, `[spec-suite]`, legal XML/IR (`src/spec/law.rs`), FEEL decision verifier, SARIF lint, LSP, preview |
| L0 | `sorane-dev/typeset` | `v{{typeset_version}}` | `MIT OR Apache-2.0` | **Tier 2** | Pure-Rust CSS Paged Media → deterministic PDF/A-3b+UA-1 and EPUB 3.3 |
| L0 | `sorane-dev/font` | `v{{font_version}}` | `MIT OR Apache-2.0` | **Tier 2** | Per-page WOFF2 font subsetting with ruby and IVS coverage |
| L0 | `sorane-dev/okfc` | `v{{okfc_version}}` | `MIT OR Apache-2.0` | **Tier 2** | [[term:okfc]] (SQLite + FTS5) knowledge container reader and CLI |
| L1 | `sorane-dev/send` | `v{{send_version}}` (prep) | `MIT OR Apache-2.0` | **Tier 1** | Crypto-agile capability-based E2EE document delivery, relay, MCP AuthZEN PDP, SSF interop, ML-DSA-87 pinning |
| L1 | `sorane-dev/mikaki` | Active production | `MIT OR Apache-2.0` | **Tier 1** | Passkey/WebAuthn, OIDC, [[term:owner-vault]], AI delegation & consent, passport CSCA/HAIP |
| L1 | `sorane-dev/sites` | `v{{sites_version}}+` | `MIT OR Apache-2.0` | **Tier 2 / Tier 3** | OKF-native SSG, Cloudflare Workers (`admin-worker`/`ssg-worker`/`public-worker`), SHA-384 viewer attestation |
| L1 | `sorane-dev/moji` | Bunsen Mincho 1.0 RC / Gothic preview | `MIT OR Apache-2.0` / OFL | **Tier 3** | Japanese standard character search/review, Bunsen typeface family, Rust KAGE engine |
| L1 | `sorane-dev/sorane.dev` | `@sorane/* 1.0.0` | `MIT OR Apache-2.0` | **Tier 3** | Official English project portal (`sorane.dev`), verified viewer hosting, manual & normative spec publishing |
| L1 | `sorane-dev/faq` | `@sorane/* 1.0.0` | `MIT OR Apache-2.0` | **Tier 3** | Japanese municipal / citizen life FAQ (`faq.sorane.dev`) |
| L1 | `sorane-dev/pp2026` | CI checkout | `MIT OR Apache-2.0` | **Tier 3** | 2026 Digital Priority Plan portal (`pp2026.sorane.dev`) |
| L1 | `sorane-dev/pqc` | CI checkout | `MIT OR Apache-2.0` | **Tier 3** | PQC migration notes & daily intelligence portal |
| L2 | `sorane-dev/sorane` | Active umbrella | `MIT OR Apache-2.0` | **Tier 1** (MCP/Studio) / **Tier 2** (CLI/Specs) | Normative specs (`SORANE-SEC-GL`, `SORANE-ARCH`, `SORANE-CODE`), ADRs, unified `sorane` CLI, `sorane-mcp`, `sorane studio` |
| Down | `sorane-dev/docs` | `sorane` branch (`ibis-office` fork) | `AGPL-3.0-only` | **Tier 3** (Boundary) | OOXML/GPUI office suite + thin adapter bridge consuming Layer 0/1 packages |

## 1.4 Chapter 1 Normative Requirements

:::requirement{id=ARCH-TOP-01 title="Explicit Layer and Conformance Tier Assignment for Every Repository" level=MUST status=active basis=SEC-GOV-02 since=2026.12 component=governance profile=all}
Every active repository in `sorane-dev` MUST be registered in Section 1.3 with an explicit architectural layer (L0, L1, L2, or Downstream), license classification, and `SORANE-SEC-GL` Conformance Tier before entering production or crates.io/npm publication.
:::

:::requirement{id=ARCH-TOP-02 title="Minimal Repository Proliferation Policy" level=MUST status=active basis=SEC-GOV-05 since=2026.12 component=governance profile=all}
New repositories MUST NOT be created unless domain boundaries and release cycles clearly diverge. Japanese public-sector XML domains belong in the `sorane-dev/xml` Cargo workspace (`crates/sorane-gov`), and non-X.509 cryptographic artifact inspection belongs in `sorane-dev/trust` (`crates/sorane-trust-artifacts`).
:::
