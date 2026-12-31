---
title: Chapter 2. Dependency Invariants, Licensing, and Clean-Room Boundaries
description: Enforces acyclic Layer 0 crate dependencies, MIT/Apache-2.0 clean-room boundaries, one-way consumption by AGPL downstream docs, and upstream backport minimization rules.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 2. Dependency Invariants, Licensing, and Clean-Room Boundaries

Preserving permissive licensing (`MIT OR Apache-2.0`), clean-room authorship, and strict dependency direction protects the core Sorane stack from copyleft contamination and eliminates circular dependency drift across crates.

## 2.1 Directed Acyclic Crate Dependency Graph

```d2 alt="Directed acyclic dependency graph for Layer 0 core crates showing sorane-trust at the root, sorane-pdf depending only on trust, sorane-xml depending on trust and pdf, sorane-gov depending on xml and trust, and sorane-typeset optionally consuming sorane-mark" caption="Figure 2.1 Layer 0 Acyclic Crate Dependency Graph"
direction: right

trust: "sorane-trust\n(X.509 / PKI / CAdES / PQC)\nNo XML / No PDF deps"
pdf: "sorane-pdf\n(Inspect / CDR / SVG / PAdES)\nNo XML deps"
xml: "sorane-xml\n(XML CDR / XAdES / ASiC)"
gov: "sorane-gov\n(e-Gov / e-Tax / Law API)"
mark: "sorane-mark\n(Markdown / Spec-Suite / Law IR)"
typeset: "sorane-typeset\n(CSS Paged Media -> PDF/EPUB)"

pdf -> trust: "PKI & CMS"
xml -> trust: "PKI & TSL"
xml -> pdf: "PDF audit/embed"
gov -> xml: "XMLDSig & CDR"
gov -> trust: "public CAs"
typeset -> mark: "optional HTML/WebPub"
```

1. **`sorane-trust` MUST NOT depend on `sorane-xml` or `sorane-pdf`.**
2. **`sorane-pdf` MUST NOT depend on `sorane-xml`.** Recursive inspection of XML or XFA embedded inside PDF streams is orchestrated by passing extracted bytes upward to `sorane-xml`.
3. **`sorane-gov` depends only on `sorane-xml` (and optionally `sorane-trust`)**; reverse dependencies from `sorane-xml` to `sorane-gov` are prohibited.
4. **Layers 0–2 MUST NOT depend on `sorane-dev/docs` (`AGPL-3.0-only`).**

## 2.2 Clean-Room & AGPL One-Way Boundary (ADR-0001 / ADR-0002)

- **Core Layers (L0–L2)**: Dual-licensed under `MIT OR Apache-2.0`, authored [[term:clean-room]], `#![forbid(unsafe_code)]`, [[term:sans-io]], and `wasm32-unknown-unknown`-first.
- **Downstream Consumer (`sorane-dev/docs`)**: Fork of `ibisjp/ibis-office` licensed under `AGPL-3.0-only`, with certain modules jointly copyrighted under CLA (`ibis inc. and masanork`).
- **One-Way Consumption Rule**: Dependency flow is strictly `sorane-dev/docs` → published Layer 0/1 crates on `crates.io` or standard protocols (`send`, `mikaki`).
- **No Code Copy from `docs` to Core**: Never copy `AGPL-3.0-only` or CLA-encumbered code into Layers 0–2. Sole-authored (`masanork`) modules without upstream CLA headers (such as `sorane-egov-*` and non-X.509 `sorane-pki` helpers audited in `docs/docs-audit.md`) may be relicensed and migrated only after provenance audit; CLA-shared modules MUST be re-implemented clean-room from public specifications if needed in core.

## 2.3 Backport Cost Minimization in `sorane-dev/docs`

To keep `sorane-dev/docs` (`sorane` branch) synchronized with `upstream/main` (`ibis-office`):

- **Upstream-Owned Crates (Do Not Rewrite)**: Core upstream crates (`ibis-pdf`, `ibis-vc`, `ibis-ooxml`, `ibis-calc`, `ibis-doc-model`, `ibis-odf`, `ibis-jtd`, `ibis-vba*`, `ibis-office-*`, and upstream portions of `ibis-formats`) MUST NOT be wholesale-replaced.
- **Thin Adapter Target**: Migrated Sorane capabilities (`sorane-trust`, `sorane-trust-artifacts`, `sorane-pdf`, `sorane-xml`, `sorane-gov`, `sorane-mark`, `sorane-typeset`) are consumed by `docs` through thin adapter modules (`sorane-send-adapter`, `ibis-formats` wrappers).
- **Deferred Governance Modules**: Governance modules in `docs/crates/ibis-formats/src/` (DLP, anonymization, FOI, classification stamping — ~13.4k LOC) remain deferred pending upstream disposition.

## 2.4 Chapter 2 Normative Requirements

:::requirement{id=ARCH-LIC-01 title="Strict One-Way Dependency Between Permissive Core and AGPL Downstream" level=MUST status=active basis=SEC-SC-04 since=2026.12 component=core profile=all}
No Layer 0, Layer 1, or Layer 2 repository (`MIT OR Apache-2.0`) may depend on, vendor, or copy code from `sorane-dev/docs` (`AGPL-3.0-only`). All sharing with `docs` MUST occur exclusively through one-way consumption of published crates or open protocols.
:::

:::requirement{id=ARCH-LIC-02 title="Acyclic Layer 0 Core Crate Boundaries" level=MUST status=active basis=SEC-CODE-03 since=2026.12 component=core profile=all}
`sorane-trust` MUST remain free of XML and PDF crate dependencies, `sorane-pdf` MUST remain free of XML crate dependencies, and `sorane-gov` MUST depend strictly unidirectionally on `sorane-xml` and `sorane-trust`.
:::
