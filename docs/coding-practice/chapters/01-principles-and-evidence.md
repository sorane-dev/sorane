---
title: Chapter 1. Engineering Principles, Claim-Evidence Discipline, and Tier Application
description: Establishes Sorane's subordinate engineering principles, the normative relationship to SORANE-SEC-GL, claim-versus-evidence discipline, and conformance tier application across repositories.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 1. Engineering Principles, Claim-Evidence Discipline, and Tier Application

:::lead
**Sorane Coding & Engineering Practice (`{{practice_id}}` v{{practice_version}})** is the subordinate engineering specification under **{{parent_guideline_id}}** (`AI-Driven Secure-by-Design Architecture & Engineering Guidelines`). Where `{{parent_guideline_id}}` states *what* security properties every system must uphold, this specification defines *how* Sorane engineers and AI coding agents implement, test, review, and ship code across `sorane-dev` repositories.
:::

## 1.1 Document Hierarchy and Authority

This document is normative for all `sorane-dev` repositories within the scope assigned by `{{parent_arch_id}}` (`SORANE-ARCH`). Normative keywords (`MUST`, `MUST NOT`, `SHALL`, `SHOULD`, `MAY`) follow RFC 2119 and RFC 8174.

```d2 alt="Three-tier documentation hierarchy showing SORANE-SEC-GL as the upper normative security standard flowing down to SORANE-ARCH for ecosystem design and SORANE-CODE for engineering practices, with repository AGENTS.md files referencing SORANE-CODE" caption="Figure 1.1 Normative Documentation Hierarchy"
direction: right

sec: "SORANE-SEC-GL (Upper Normative)\nSecurity Charter, POL-*, SEC-*,\nConformance Tiers, DLV-01..23,\nAppendix A/B"
arch: "SORANE-ARCH (Subordinate Design)\n4-Layer Map, Tier Matrix,\nTrust Boundaries, DFD & STRIDE,\nIAM/CBOM & Workbench"
code: "SORANE-CODE (Subordinate Practice)\nRust/TS/Wasm/Worker Rules,\nFuzzing & Contracts, Security CI,\nAI Engineering & AGENTS.md"
repos: "sorane-dev Repositories\nAGENTS.md, Cargo.toml, CI,\nCode & Verification Tests"

sec -> arch: "Tiers & DLV-04/05/07/08"
sec -> code: "SEC-CODE / REM / AI / SC"
arch -> repos: "Boundary & Layer Rules"
code -> repos: "Daily Implementation Rules"
```

1. **Non-contradiction**: `{{practice_id}}` MUST NOT weaken any requirement in `{{parent_guideline_id}}`. Temporary deviations require a time-bounded Waiver (maximum {{exception_max_days}} calendar days) approved under `SEC-GOV-03`.
2. **Traceability**: Every `:::requirement` (`CODE-*`) in this document declares its parent `basis=` identifier in `{{parent_guideline_id}}`. CI verifies these links automatically via `scripts/check-doc-parity.py`.
3. **English-Canonical Rule**: Per ADR-0004, `{{practice_id}}`, `{{parent_arch_id}}`, public Rust/TypeScript APIs, rustdoc, error messages, and repository `AGENTS.md` files are authored in English as the single source of truth.

## 1.2 Core Engineering Principles

1. **Small, Boundary-Aligned Increments**: Keep each pull request narrow and aligned to a single trust or architectural boundary (for example, portable core parser, storage/HTTP adapter, frontend UI, or CI workflow). Combine boundaries only when a safety invariant cannot be tested independently.
2. **Spec-First and Source-of-Truth Discipline**: Before implementing behavior that alters a public API, wire format, authorization boundary, or persistence schema, update or consult the owning specification or ADR. Avoid duplicating architecture diagrams or policy tables across repositories.
3. **Claim-vs-Evidence Separation**: A design note, prose description, or type signature is context—never proof of implemented or deployed behavior. Distinguish three claim states explicitly in PR descriptions, changelogs, and status documents:
   - **Proposed**: Specified in an ADR or design doc; not yet exercised in code.
   - **Locally Verified**: Exercised by automated tests or local harness runs tied to the exact commit SHA and environment tested.
   - **Deployed / Production Qualified**: Verified against the live or staging deployment target with real bindings, hardware, or external providers where applicable.
4. **Fail-Closed by Construction**: Ambiguous input, missing policy configuration, expired tokens, corrupted archives, or unexpected parser states MUST fail closed with typed errors—never silently fall back to permissive defaults.
5. **Clean-Room and License Hygiene**: Core repositories (Layers 0–2) are dual-licensed under `MIT OR Apache-2.0` and MUST remain [[term:clean-room]]. Never copy code from `AGPL-3.0-only` or CLA-encumbered repositories (including `sorane-dev/docs` / `ibis-office`) into Layer 0–2 crates.

## 1.3 Conformance Tier Mapping for Developers

Not every rule carries identical weight for a cryptographic verifier versus a static documentation site. Apply `{{practice_id}}` according to the repository's conformance tier defined in `{{parent_arch_id}}`:

| Tier | Representative Repositories | Mandatory Practice Baseline |
| --- | --- | --- |
| **Tier 1 (High-Assurance Services, Auth, Crypto, AI)** | `mikaki`, `send`, `sorane` (`sorane-mcp` / Studio Worker) | Full Chapters 1–6: Rust `forbid(unsafe_code)` + panic-free core, D1/R2 authorization attack matrix, Gitleaks + zizmor + OSV-Scanner, SBOM/CBOM drift gate, SLSA L3, isolated AI workspace & Passkey approval. |
| **Tier 2 (Core Libraries, CLIs, Wasm Modules)** | `trust`, `pdf`, `xml` (`sorane-xml` / `sorane-gov`), `mark`, `typeset`, `font`, `okfc`, `sorane` (`sorane-cli` / `sorane-workspace`) | Chapters 1, 2, 4, 5, 6 (plus Chapter 3 for `@sorane/*` Wasm loaders and viewers): `forbid(unsafe_code)`, `unwrap_used`/`expect_used` deny, [[term:sans-io]], `wasm32` check, bounded parsers, adversarial fuzzing, SemVer/Schema contracts, locked builds, SHA-pinned CI. CBOM/PQC applies to crypto-bearing crates. |
| **Tier 3 (Static Sites, Domain Content, Downstream Products)** | `sites`, `sorane.dev`, `faq`, `pp2026`, `pqc`, `moji`, `docs` (boundary adapters) | Chapter 1, 3 (Strict-CSP / SHA-384 SRI / security headers), 5 (SHA-pinned CI, dependency audit, verified viewer bundling), 6 (`AGENTS.md` / AI disclosure). Downstream forks (`docs`) apply these strictly at Sorane-maintained boundaries without churning upstream-owned crates. |

## 1.4 Chapter 1 Normative Requirements

:::requirement{id=CODE-PRIN-01 title="Explicit Trust Boundary and Failure Mode in Every Change" level=MUST status=active basis=SEC-GOV-05 since=2026.12 component=all profile=all}
Every pull request modifying runtime behavior, parsing, persistence, authentication, or CI workflows MUST state the user-visible behavior, affected trust boundary, failure (fail-closed) behavior, and verification evidence actually executed.
:::

:::requirement{id=CODE-PRIN-02 title="Separation of Proposed, Locally Verified, and Deployed Claims" level=MUST status=active basis=SEC-GOV-06 since=2026.12 component=all profile=all}
Documentation, PR descriptions, and release notes MUST distinguish proposed designs, locally verified test results, and deployed production verification. Local or synthetic test runs MUST NOT be presented as production or physical-device qualification.
:::

:::requirement{id=CODE-PRIN-03 title="Clean-Room Licensing Boundary Across Layers 0 to 2" level=MUST status=active basis=SEC-SC-04 since=2026.12 component=core profile=all}
Contributors and AI agents MUST NOT copy source code from `AGPL-3.0-only` or CLA-restricted repositories into `MIT OR Apache-2.0` Layer 0–2 crates. Any equivalent capability required in core layers MUST be re-implemented clean-room from public standards or specifications.
:::
