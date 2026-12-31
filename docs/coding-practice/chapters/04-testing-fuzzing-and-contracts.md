---
title: Chapter 4. Testing, Adversarial Fuzzing, and Contract Verification
description: Verification practices covering adversarial fuzz tests, SemVer and JSON Schema contracts, authorization attack matrices, synthetic fixtures, and deterministic local verification commands.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 4. Testing, Adversarial Fuzzing, and Contract Verification

Security and reliability properties in Sorane are enforced by deterministic tests running on every pull request—never by manual inspection alone.

## 4.1 Security-Boundary Testing Pyramid

```d2 alt="Four-layer test pyramid progressing from unit and property tests, to adversarial fuzz and CDR regressions, to SemVer and JSON Schema contract suites, to end-to-end authorization attack matrices" caption="Figure 4.1 Sorane Security-Boundary Verification Layers"
direction: right

l1: "1. Unit & Property Tests\nBoundary values (limit-1/0/+1)\nMalformed UTF-8 & control chars\nInjected clock & RNG"
l2: "2. Adversarial Fuzz & CDR\nExpansion bombs & Zip Slip\nXXE / Shadow Attack / ReDoS\nZero panics on untrusted bytes"
l3: "3. Public Contracts\nSemVer surface lock\nDraft 2020-12 JSON Schema\nWasm loader & CLI JSON parity"
l4: "4. Attack Matrices & E2E\nCross-tenant ID guesses\nMid-flight revocation faults\nReal workerd / browser CSP"

l1 -> l2 -> l3 -> l4
```

1. **Adversarial & Robustness Suites**: Every parser, sanitizer, CDR, and signature crate MUST maintain dedicated adversarial integration tests (modeled on `sorane-mark/tests/v1_adversarial_fuzz.rs`, `sorane-mark/tests/security_and_robustness.rs`, and `sorane-xml/tests/v1_adversarial_fuzz.rs`). Every discovered bug or vulnerability MUST gain a permanent regression case before closing.
2. **SemVer & Schema Contract Tests**: Every `1.x` crate MUST lock its crate-root re-exports, `#[non_exhaustive]` attributes, enum wire names, and Draft 2020-12 JSON Schemas with automated contract tests (modeled on `public_api_v1_contract.rs` and `json_schema_contracts.rs`).
3. **Authorization Attack Matrices (Tier 1 Services)**: Identity, vault, and delivery services MUST execute deterministic negative authorization matrices against the real compiled service bundle and disposable local D1/R2 (`workerd`)—covering guessed IDs, spoofed owner headers, cross-tenant namespace collisions, and mid-flight session revocation or epoch invalidation faults (modeled on `mikaki/local/conformance/security-owner-authorization.test.ts`).
4. **Synthetic Fixtures Only**: Never commit real personal data, production credentials, private customer documents, or non-distributable government samples to Git. Generate synthetic or inert fixtures deterministically in tests.

## 4.2 Standard Local Verification Commands

Before opening or updating a pull request, run the checks applicable to the repository tier:

```sh title="Standard Rust Tier 1/2 local verification"
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo check --locked --target wasm32-unknown-unknown --lib
cargo test --locked --workspace
```

```sh title="Standard TypeScript / Worker / Site verification"
npm ci
npm run validate    # OKF / schema / docs checks where present
npm test            # Unit + security hardening tests
```

- **Shell Pipeline Safety**: Whenever CI or local scripts pipe test runners through `tee` or log formatters, enable `set -euo pipefail` so a successful log writer never masks a failing test exit code.
- **No Skipped Gate Pass**: A skipped, cancelled, or bypassed required verification lane MUST NOT qualify a PR for merge or release.

## 4.3 Formal Verification for Critical Protocols

For cryptographic envelopes, key-wrapping state machines, capability delegation, and downgrade-resistance proofs (`send`, `mikaki`, `sorane-trust`), maintain machine-checked formal specifications (TLA+, Lean 4, or executable protocol models) alongside runtime conformance tests. Keep proof assumptions and out-of-scope trust boundaries explicitly documented.

## 4.4 Chapter 4 Normative Requirements

:::requirement{id=CODE-TEST-01 title="Mandatory Adversarial Regression Tests at Every Untrusted Boundary" level=MUST status=active basis=SEC-CODE-07 since=2026.12 component=core profile=all}
Every crate processing untrusted bytes, archives, markup, XML, PDF, or cryptographic envelopes MUST include deterministic adversarial tests covering oversized inputs, deep nesting, expansion bombs, and malformed encodings, and every security fix MUST add a regression test.
:::

:::requirement{id=CODE-TEST-02 title="Automated SemVer and Draft 2020-12 JSON Schema Contract Tests" level=MUST status=active basis=SEC-CODE-02 since=2026.12 component=core profile=all}
Every `1.x` Sorane crate publishing a stable Rust API or JSON wire contract MUST maintain automated contract tests validating public surface compatibility and Draft 2020-12 JSON Schema conformance in CI.
:::

:::requirement{id=CODE-TEST-03 title="Negative Authorization Attack Matrix for Tier 1 Services" level=MUST status=active basis=SEC-REM-06 since=2026.12 component=services profile=all}
Every Tier 1 multi-tenant or owner-scoped service MUST execute an automated negative authorization test matrix covering cross-tenant access, missing/revoked sessions, and mid-flight authority invalidation against the built worker or service artifact.
:::

:::requirement{id=CODE-TEST-04 title="Synthetic Fixtures and Fail-Closed Pipeline Exit Codes" level=MUST status=active basis=SEC-SC-07 since=2026.12 component=all profile=all}
Tests and fixtures committed to Git MUST use synthetic, non-PII data only. Test wrapper scripts MUST enable `set -euo pipefail` and MUST NOT treat skipped or cancelled verification jobs as passing gates.
:::
