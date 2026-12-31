# ADR-0004: Documentation Hierarchy, Subordinate Specifications, and English-Canonical Policy

- **Status**: Accepted
- **Decision Date**: 2026-12-30
- **Scope**: All `sorane-dev` repositories (canonical home: `sorane-dev/sorane`)
- **Related Documents**: [ADR-0001](0001-ecosystem-boundaries-and-docs-separation.md), [ADR-0002](0002-phase1b-gov-and-trust-migration.md), [ADR-0003](0003-okfc-procedure-portal-and-ai-faq-pipeline.md), `SORANE-SEC-GL` (`docs/security/`), `SORANE-ARCH` (`docs/architecture/`), `SORANE-CODE` (`docs/coding-practice/`)

---

## 1. Context

`sorane-dev/sorane` hosts the project's internal normative security guideline (`SORANE-SEC-GL`) together with cross-repository architecture records, ADRs, and the Sorane Stack manual. As the ecosystem expanded across 17+ repositories, two structural gaps emerged:

1. **Missing Subordinate Engineering & System Design Layers**:
   - `SORANE-SEC-GL` intentionally remains stack-neutral so it can serve both as an internal normative baseline (`Normative`) and as an external informative reference (`Informative`).
   - Concrete Sorane-specific engineering conventions (Rust `#![forbid(unsafe_code)]`, panic avoidance, Sans-IO injection, `#[non_exhaustive]` SemVer contracts, Strict-CSP/SRI WebAssembly loaders, Cloudflare Workers D1/R2 authorization invariants, Gitleaks/zizmor/OSV CI gates, and AI agent contribution discipline) were scattered across individual repositories such as `mikaki`, `xml`, `mark`, `send`, and `docs`.
   - Ecosystem-level architecture documentation was split across `docs/architecture.md` and `docs/manual/chapters/02-architecture.md` without machine-checkable linkage to `SORANE-SEC-GL` conformance tiers (`Tier 1`–`Tier 3`) or required security deliverables (`DLV-04`, `DLV-05`, `DLV-07`, `DLV-08`).
2. **Language Asymmetry Across the Ecosystem**:
   - `sorane.dev` (`lang: en`), `mikaki` (190+ English docs), `sites`, `send` (English canonical + `-ja.md` translations), and all Layer 0 crates (`trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc`) use English as their primary technical language.
   - By contrast, `sorane-dev/sorane` authored its specifications exclusively in Japanese, creating friction for international contributors, crates.io / docs.rs consumers, `sorane.dev` visitors, and AI coding agents operating on English codebases and standards terminology.
   - At the same time, `SORANE-SEC-GL` explicitly aligns with Japan's Digital Agency DS series (`DS-200`–`DS-920`) and CRYPTREC, where a high-quality Japanese edition remains essential for domestic public-sector and enterprise readers.

---

## 2. Decision

1. **Adopt a Three-Tier Normative Documentation Hierarchy in `sorane-dev/sorane`**:
   - **Upper Normative Standard — `SORANE-SEC-GL` (`docs/security/`)**: Defines security philosophy, core policies (`POL-*`), lifecycle normative requirements (`SEC-*`), conformance tiers (`Tier 1`–`Tier 3`), deliverables (`DLV-01..23`), international/DS standards mapping (Appendix A), and technical parameter baselines (Appendix B). Remains stack-neutral.
   - **Subordinate Specification 1 — `SORANE-ARCH` (`docs/architecture/`)**: Defines the Sorane ecosystem system architecture, repository-to-tier assignment matrix, licensing/clean-room boundaries, cross-repository trust boundaries and DFD/STRIDE threat models (`DLV-04`/`DLV-05`), identity/crypto/data architecture (`DLV-07`/`DLV-08`), unified CLI/MCP/Studio architecture, and integration roadmap. Supersedes the standalone `docs/architecture.md` (which remains as a compatibility pointer).
   - **Subordinate Specification 2 — `SORANE-CODE` (`docs/coding-practice/`)**: Defines Sorane's normative coding, testing, CI/supply-chain, and AI-assisted engineering practices (`CODE-*`), tracing explicitly to `SORANE-SEC-GL` requirements (`SEC-CODE-*`, `SEC-REM-*`, `SEC-AI-*`, `SEC-SC-*`). Serves as the shared reference linked from repository `AGENTS.md` files.
   - **Product Reference (Separate Track) — `SORANE-STACK-MANUAL` (`docs/manual/`)**: Remains the consumer-facing API and usage manual, summarizing and linking to `SORANE-ARCH` instead of duplicating architecture diagrams.

2. **Standardize on English as the Canonical Source of Truth (Option A)**:
   - All technical specifications, engineering practices, architecture documents, and new ADRs (`ADR-0004` onward) are authored in **English** as the canonical source of truth.
   - **`SORANE-ARCH`** and **`SORANE-CODE`** are maintained in **English only** to eliminate translation drift and maximize alignment with Rust/TypeScript source code, rustdoc, CI tooling, and AI coding agents.
   - **`SORANE-SEC-GL`** uses **English (`docs/security/`) as the canonical source** and maintains a **synchronized Japanese edition (`docs/security/ja/`)** sharing a single `vars.yaml` parameter file and identical requirement/policy/deliverable identifiers (`SEC-*`, `POL-*`, `DLV-*`, `ISS-*`, `ALGO-*`).
   - Japan-specific public portals and domain datasets (`faq`, `pp2026`, `pqc`, `moji`, and Japanese administrative FAQ corpora) naturally remain Japanese.

3. **Enforce Machine-Checkable Parity and Traceability in CI**:
   - `scripts/check-doc-parity.py` verifies on every CI run that:
     1. Every `SEC-*`, `POL-*`, `DLV-*`, `ISS-*`, `ALGO-*`, and `{{var}}` identifier matches 100% between the canonical English `SORANE-SEC-GL` (`docs/security/`) and the Japanese edition (`docs/security/ja/`).
     2. Every parent `SEC-*` / `POL-*` / `DLV-*` identifier referenced by subordinate documents (`SORANE-ARCH` and `SORANE-CODE`) exists in `SORANE-SEC-GL`.
   - All three specification suites build deterministically via `sorane-render --spec-suite` and `sorane-typeset`, exporting WebPub HTML, `spec-ir.json`, `llms-full.txt`, SARIF 2.1.0 lint reports (`gov-accessible --deny-warnings`), PDF/A-3b + PDF/UA-1, and EPUB 3.3.

---

## 3. Consequences

### Positive
- Keeps `SORANE-SEC-GL` clean, portable, and reusable as an external reference while giving Sorane engineers and AI agents concrete, enforceable rules in `SORANE-CODE` and `SORANE-ARCH`.
- Eliminates architecture duplication between `docs/architecture.md` and `docs/manual/`.
- Aligns `sorane-dev/sorane` with `sorane.dev` (`lang: en`), `mikaki`, `send`, `sites`, and all Layer 0 crates.
- Automated parity checks prevent silent drift between English and Japanese editions of `SORANE-SEC-GL` and between parent and subordinate requirements.

### Trade-offs & Mitigations
- Maintaining a synchronized Japanese edition of `SORANE-SEC-GL` requires updating both `docs/security/` and `docs/security/ja/` whenever normative requirements change. Mitigated by sharing `vars.yaml`, keeping identical chapter filenames and IDs, and gating merges on `scripts/check-doc-parity.py`.
- Existing ADR-0001 through ADR-0003 and onboarding FAQs remain in Japanese as historical/localized records; their active normative decisions are consolidated into English `SORANE-ARCH`.

---

## 4. Invariants

1. `SORANE-ARCH` and `SORANE-CODE` MUST NOT contradict `SORANE-SEC-GL`; any relaxation requires a time-bounded Waiver under `SEC-GOV-03`.
2. Every `:::requirement` in `SORANE-CODE` and `SORANE-ARCH` MUST reference a valid parent requirement or policy ID in `SORANE-SEC-GL` via `basis=`.
3. `docs/security/` (EN) and `docs/security/ja/` (JA) MUST pass `scripts/check-doc-parity.py` with zero missing or mismatched IDs.
