---
title: Chapter 6. AI-Assisted Engineering, AGENTS.md Standard, and Review Gates
description: Normative rules for human-AI collaborative development across sorane-dev repositories, covering AGENTS.md templates, isolated Git workspaces, MCP tool governance, and human approval gates.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 6. AI-Assisted Engineering, AGENTS.md Standard, and Review Gates

Sorane is engineered for seamless collaboration between human maintainers and AI coding agents. To preserve security, auditability, and code quality at machine speed, every repository enforces clear operational guardrails for AI-assisted workflows.

## 6.1 Repository `AGENTS.md` Standard

Every active `sorane-dev` repository SHOULD include a concise `AGENTS.md` at the repository root that links upward to `SORANE-SEC-GL`, `SORANE-ARCH`, and `SORANE-CODE`, then declares only repository-specific deltas:

1. **Conformance Tier & License**: State the repository's Tier (`Tier 1`, `Tier 2`, or `Tier 3`) and license (`MIT OR Apache-2.0`, or `AGPL-3.0-only` for `sorane-dev/docs`).
2. **Normative Hierarchy Pointer**: Reference `sorane-dev/sorane` (`docs/security/`, `docs/architecture/`, `docs/coding-practice/`).
3. **Repository-Specific Boundaries**: List protected upstream-owned paths (e.g., `ibis-*` in `docs`), forbidden cross-crate dependencies (e.g., `sorane-trust` MUST NOT depend on XML/PDF), and local verification commands.
4. **Secret & Sample Hygiene**: Prohibit committing real credentials, PII, local PDF/JTD samples, or generated temporary screenshots.

## 6.2 Isolated Workspaces and Least-Privilege MCP Tools

```d2 alt="AI coding agent working in an isolated fork with a short-lived write token and read-only/policy-gated MCP tools, pushing patches to automated 4-stage CI verification before Passkey-authenticated human approval merges to main" caption="Figure 6.1 AI-Assisted Engineering Execution and Approval Boundary"
direction: right

agent: "AI Coding Agent\nReads AGENTS.md & spec-ir\nNo Direct Main Push\nNo Self-Approval"
fork: "Isolated Git Workspace\nEphemeral Fork / Worktree\nShort-Lived Token (1800s)"
ci: "Automated 4-Stage Gate\nfmt / clippy / fuzz / SARIF\nDoc Parity & BOM Check"
human: "Human Maintainer\nDiff & Evidence Review\nPasskey / AAL3 Approval\nMerge & Token Revoke"

agent -> fork: "push minimal patch"
fork -> ci: "trigger checks"
ci -> human: "verified PR & SARIF"
human -> fork: "revoke token"
```

- **Isolated Execution**: AI agents MUST work on dedicated feature branches, local worktrees, or [[term:isolated-git-workspace]] forks (such as Cloudflare Artifacts forks with `ttl={{fork_token_ttl_seconds}}` seconds). Direct pushes to `main` or release tags are prohibited.
- **No Self-Approval**: AI agents MUST NOT merge their own pull requests, approve security waivers, modify trust anchor pins without human sign-off, or bypass failing CI gates.
- **MCP Tool Safety**: Every MCP tool exposed by `sorane mcp`, `send`, or `mikaki` MUST declare `readOnlyHint` and `destructiveHint`, validate arguments against Draft 2020-12 JSON Schema, treat document content strictly as untrusted data (never executable instructions), and gate state-mutating or external-egress actions behind explicit AuthZEN / human consent.
- **Zero-Data-Retention (ZDR) & Input Hygiene**: Never paste `CONFIDENTIAL` (`TLP:AMBER`) or `RESTRICTED` (`TLP:RED`) production secrets, real citizen PII, or private signing keys into non-ZDR external AI endpoints (`SEC-AI-06`).

## 6.3 AI-Generated Content Disclosure and Documentation Synchronization

- **OKF / FAQ Provenance**: AI-drafted FAQ entries and knowledge packs (such as `sorane/docs/faq/*.md`) MUST record `generated.by`, `digitalSourceType`, and `aiDisclosureNote`, and MUST pass human review (`verified.by`) before publication (`sorane faq lint --require-verified`).
- **Specification-First Sync**: When an AI agent changes normative requirements, CLI flags, or schema fields, the same PR MUST update the owning specification, run `scripts/check-doc-parity.py` (when touching `SORANE-SEC-GL` / `SORANE-ARCH` / `SORANE-CODE`), and regenerate verification artifacts.
- **Evidence-Backed Reporting**: AI agents MUST report exact commands executed, observed pass/fail counts, and any unverified limitations (e.g., platform-specific targets not runnable on the current Linux host) rather than claiming untested success.

## 6.4 Master Traceability Summary (`SORANE-CODE` → `SORANE-SEC-GL`)

| `SORANE-CODE` ID | Summary | Parent `SORANE-SEC-GL` Basis |
| --- | --- | --- |
| `CODE-PRIN-01` | Trust boundary & failure mode in every PR | `SEC-GOV-05` |
| `CODE-PRIN-02` | Separation of proposed / verified / deployed claims | `SEC-GOV-06` |
| `CODE-PRIN-03` | Clean-room licensing boundary across Layers 0–2 | `SEC-SC-04` |
| `CODE-RUST-01` | `#![forbid(unsafe_code)]`, panic deny, zero clippy/rustdoc warnings | `SEC-CODE-01` |
| `CODE-RUST-02` | Sans-IO external injection and `wasm32` compilation | `SEC-CODE-03` |
| `CODE-RUST-03` | Explicit resource budgets on untrusted byte entrypoints | `SEC-CODE-04` |
| `CODE-RUST-04` | Constant-time compare, zeroization, integrity/trust type split | `SEC-PQC-05` |
| `CODE-RUST-05` | Deterministic output ordering and `#[non_exhaustive]` contracts | `SEC-CODE-02` |
| `CODE-WEB-01` | Strict-CSP, banned DOM sinks, offline `connect-src 'none'` | `SEC-SYS-01` |
| `CODE-WEB-02` | Cryptographic SRI / SHA verification of Wasm and viewers | `SEC-SC-06` |
| `CODE-WEB-03` | Atomic authorization predicates in D1/R2 edge persistence | `SEC-SYS-09` |
| `CODE-WEB-04` | Realpath confinement, SSRF blocking, secret redaction | `SEC-CODE-06` |
| `CODE-TEST-01` | Adversarial fuzzing and regression tests at untrusted boundaries | `SEC-CODE-07` |
| `CODE-TEST-02` | Automated SemVer and Draft 2020-12 JSON Schema contract tests | `SEC-CODE-02` |
| `CODE-TEST-03` | Negative authorization attack matrix for Tier 1 services | `SEC-REM-06` |
| `CODE-TEST-04` | Synthetic fixtures and `set -euo pipefail` enforcement | `SEC-SC-07` |
| `CODE-TEST-05` | Test-first HITL/IdP substitutes with zero production bypass | `SEC-CODE-08` |
| `CODE-TEST-06` | Unattended E2E and post-deploy synthetic smoke gates | `SEC-REM-07` |
| `CODE-CI-01` | SHA-pinned actions, minimal permissions, locked builds | `SEC-SC-03` |
| `CODE-CI-02` | Gitleaks, zizmor, OSV-Scanner with expiring exact exceptions | `SEC-SC-05` |
| `CODE-CI-03` | OIDC Trusted Publishing, CycloneDX BOMs, SLSA L3 provenance | `SEC-SC-01` |
| `CODE-AI-01` | Repository `AGENTS.md` hierarchy linkage and tier declaration | `SEC-AI-01` |
| `CODE-AI-02` | Isolated workspaces, no self-approval, Passkey human merge gate | `SEC-AI-04` |
| `CODE-AI-03` | MCP schema/hint contracts, ZDR hygiene, and AI disclosure | `SEC-AI-02` |

## 6.5 Chapter 6 Normative Requirements

:::requirement{id=CODE-AI-01 title="Standard Repository AGENTS.md Referencing Normative Hierarchy" level=MUST status=active basis=SEC-AI-01 since=2026.12 component=governance profile=all}
Every active `sorane-dev` repository adopting AI-assisted development MUST maintain a root `AGENTS.md` declaring its conformance tier, license boundary, protected paths, local verification commands, and links to `SORANE-SEC-GL`, `SORANE-ARCH`, and `SORANE-CODE`.
:::

:::requirement{id=CODE-AI-02 title="Isolated AI Execution and Mandatory Human Approval Gate" level=MUST status=active basis=SEC-AI-04 since=2026.12 component=governance profile=all}
AI coding agents MUST execute changes only in isolated branches, worktrees, or ephemeral forks with short-lived credentials, MUST NOT self-approve or push directly to `main`, and MUST submit evidence-backed pull requests for human review.
:::

:::requirement{id=CODE-AI-03 title="MCP Schema/Hint Enforcement, ZDR Input Hygiene, and AI Provenance" level=MUST status=active basis=SEC-AI-02 since=2026.12 component=ai profile=all}
All MCP tools MUST enforce Draft 2020-12 JSON Schema validation and `readOnlyHint`/`destructiveHint` annotations; contributors MUST NOT transmit `CONFIDENTIAL`/`RESTRICTED` secrets or PII to non-ZDR AI endpoints; and AI-drafted public knowledge artifacts MUST record machine-readable provenance and human verification before release.
:::
