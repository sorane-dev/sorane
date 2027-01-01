---
title: Chapter 11. End-to-End Case Study, Architecture Decisions (ADR), and Governance
description: Integrating Chapters 0–10 into one complete document-verification, E2EE-sharing, and AI-audit platform; Zones A–E DFD; full layer-by-verifier matrix; six architectural trade-offs and a real ADR example; waiver governance, Security FinOps (six cost domains & Denial of Wallet), international standards mapping, capstone exercise, and afterword.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 11. End-to-End Case Study, Architecture Decisions (ADR), and Governance

:::lead
Across Chapters 0 through 10, we built a complete arc from requirements and data through tokens, cloud, coding, cryptography, testing, supply chains, AI governance, and production resilience. This final chapter weaves every piece into **one coherent platform design—and shows how to anchor real trade-offs inside [[term:adr]] records, Security FinOps, and lasting organizational habits.**
:::

## 11.1 Requirements & Conformance Tiers

Our target system is a next-generation platform handling official and confidential documents across enterprises and public-sector partners:
1. Open public XML/PDF documents and **verify structure & digital signatures safely**.
2. Share confidential documents **end-to-end encrypted** across tenants with verifiable expiry and deletion.
3. Run **AI audit agents ([[term:mcp]]) and internal [[term:rag]]** across documents, configs, and PRs.
4. Publish documentation, specs, and verifiable release artifacts continuously.

Assign **Tier 1 / 2 / 3** per component (Chapter 1):

| Component | Role | Tier | Key Controls |
| --- | --- | --- | --- |
| Auth, BFF & Token Stack (Passkeys / [[term:oidc]]) | Identity, `__Host-` cookie, [[term:dpop]], [[term:token-exchange]] | **Tier 1** | [[term:zsp-jit]], [[term:break-glass]], negative authz matrix |
| E2EE Relay & Sharing API | Ciphertext relay, TTL storage, erasure, RLS | **Tier 1** | Hybrid [[term:pqc]], [[term:crypto-shredding]], [[term:kill-switch]] |
| AI Audit Gateway / MCP / RAG | Isolated workspace, pre-retrieval ACL, doc lint | **Tier 1** | Non-exec IR, minimal schema, [[term:tool-poisoning]], Passkey [[term:hitl]] |
| Audit Logs & Immutable Backups | WORM evidence, Sigma, recovery | **Tier 1** | Separate account, separate KMS key, restore drills |
| Document Parser / Signature Core (Rust + Wasm) | PDF/XML/signature verification, [[term:cdr]] | **Tier 2** | `#![forbid(unsafe_code)]`, [[term:sans-io]], 5 caps, [[term:fuzzing]], reproducible build |
| Public Portal & Static Docs | Static HTML/PDF/EPUB delivery | **Tier 3** | [[term:strict-csp]], HSTS `preload`, SHA-384 [[term:sri]], 40-char SHA CI |

## 11.2 Full-System DFD Across Trust Boundaries (Zones A–E)

```d2 alt="End-to-end architecture across five dashed trust zones: Zone A browser Wasm viewer and static portal, Zone B API GW/BFF edge, Zone C internal auth/token-exchange and RLS/PQC relay, Zone D isolated AI/RAG/MCP and CI/SLSA L3 observer, and Zone E separate-account WORM logs and immutable backups" caption="Figure 11.1 Complete trust boundaries of the document-verification, E2EE-sharing, and AI-audit platform"
direction: down

z_client: "Zone A: Device & Browser (Untrusted)" {
  style.stroke-dash: 4
  viewer: "Wasm Doc Viewer (Tier 2)\nZero-upload verify & CDR\nStrict-CSP + Trusted Types + SRI"
  portal: "Static Portal (Tier 3)\nHSTS preload / security.txt"
}

z_edge: "Zone B: Public Edge / BFF (Tier 1)" {
  style.stroke-dash: 4
  gw: "API GW / BFF\n__Host- cookie + CSRF / DPoP\nRate limits, schemas & idempotency"
}

z_core: "Zone C: Internal Core & Data (Tier 1)" {
  style.stroke-dash: 4
  auth: "AuthZ & Token Exchange\nRFC 8693 downscoping / ZSP\nAtomic predicates + VerifiedActor"
  relay: "E2EE Relay / DB (RLS)\nWorkload Identity & egress allowlist\nHybrid PQC & DEK destruction" { shape: cylinder }
}

z_ai: "Zone D: Isolated AI & Supply Chain (Tier 1–2)" {
  style.stroke-dash: 4
  mcp: "AI Audit & RAG\nAGENTS.md & pre-retrieval ACL\nRead-only MCP & isolated workspace"
  ci: "CI / SLSA L3 Observer\n40-char SHA, OIDC, repro build\nSBOM / CBOM / VEX & PQC sign"
}

z_ops: "Zone E: Independent Audit & Recovery (Separate Account)" {
  style.stroke-dash: 4
  worm: "WORM Audit Logs / Sigma\nImmutable backups (separate KMS)\nKill Switch & FEEL loop" { shape: cylinder }
}

z_client.viewer -> z_edge.gw: "Ciphertext + Cookie / DPoP"
z_edge.gw -> z_core.auth: "Strictly verified token"
z_core.auth -> z_core.relay: "Post-Token-Exchange"
z_ai.mcp -> z_ai.ci: "Patch + Red–Green test"
z_ai.ci -> z_edge.gw: "Deploy after Passkey HITL"
z_core.relay -> z_ops.worm: "Write-only + correlation ID"
```

There is **no single point of failure**: malicious PDFs stay inside zero-capability Wasm (Zone A); XSS or widget compromises hit [BFF]{.index term="BFF (Backend for Frontend)" sort="bff"} `HttpOnly` cookies, [Strict-CSP]{.index term="Strict-CSP" sort="strict-csp"}, and [Trusted Types]{.index term="Trusted Types" sort="trusted types"} (Zone B); leaked tokens hit [DPoP]{.index term="DPoP (RFC 9449)" sort="dpop"} and [Token Exchange]{.index term="Token Exchange (RFC 8693)" sort="token exchange"}, while missed `WHERE` clauses hit `FORCE RLS` and [egress control]{.index term="egress control" sort="egress control"} (Zone C); evidence and recovery stay isolated in Zone E.

## 11.3 Integrated Layer × Deterministic Verifier Matrix

| Chapter | Core Pattern | Automated Verifier That Fails Loudly |
| --- | --- | --- |
| Ch. 1 Threat Model | Tiers, Git DFDs, [[term:shared-responsibility]], [[term:waiver]] | DFD PR review; auto-failing expired waivers |
| Ch. 2 Data & Tenants | Zero-Upload, [[term:tlp]]+TTL, [[term:crypto-shredding]], `FORCE RLS`+`SET LOCAL` | Unclassified save/AI block tests; unprivileged RLS negative tests |
| Ch. 3 Auth & Tokens | Passkeys, BFF+`__Host-`, strict JWT, [[term:dpop]], [[term:token-exchange]], atomic SQL | **Negative authz matrix** (`alg:none`/wrong `aud`/`typ`/DPoP/cross-tenant) |
| Ch. 4 Cloud & Secrets | [[term:egress-control]], [[term:workload-identity]], [[term:secret-manager]], hardened containers | [[term:iac]] Policy-as-Code (OPA/Checkov), [[term:asm-cspm]] drift |
| Ch. 5 Web, API & Code | Data/cmd separation, CORS/CSRF/CSP/SRI, SSRF/DNS rebinding, [[term:sans-io]] | ESLint bans, Clippy `deny(unwrap_used)`, 5 caps, SSRF/ReDoS tests |
| Ch. 6 Crypto & PQC | [[term:aead]]+AD, Argon2id/HKDF, profile IDs, no dual-wrap, typed verdicts | 3-layer [[term:cbom]] drift gate; dual-wrap/downgrade negative tests |
| Ch. 7 Verification | 3-tier pyramid, [[term:fuzzing]], [[term:property-based-testing]], [[term:contract-testing]], DI | `cargo-fuzz`, `fast-check`, `CODEOWNERS`, suppression/sorry diff scans |
| Ch. 8 Supply Chain | 40-char SHA, `persist-credentials: false`, cooldown, [[term:slsa]] L3, VEX | Gitleaks, zizmor, `cargo deny`, `gh attestation verify`, PQC sig check |
| Ch. 9 AI & Agents | `AGENTS.md`, isolation, pre-retrieval [[term:rag]], narrow [[term:mcp]], [[term:aibom]] | MCP hash pins, RAG ACL negative tests, prompt-injection regressions |
| Ch. 10 Ops & DR | WORM logs, [[term:sigma]], auto-rollback, [[term:kill-switch]], immutable backups | Sigma CI tests, negative [[term:smoke-test]], `--verify-decisions-json` |

## 11.4 Six Architectural Trade-Offs and a Real ADR Example

| Trade-Off | Security-First (Option A) | Speed / Cost / UX (Option B) | Recommended Sweet Spot |
| --- | --- | --- | --- |
| **1. Placement** | Local Wasm (Zero-Upload) | Central server (collab/search) | Verify/view locally; relay only shared docs E2EE |
| **2. SPA Tokens** | BFF + `__Host-` cookie | Direct SPA Bearer token | **BFF + cookie** for browsers; **DPoP** for native/CLI/APIs |
| **3. Multi-Tenancy** | Silo (per-tenant DB/account) | Pool (shared DB + RLS) | **Pool + FORCE RLS + per-tenant DEK** default; Silo for Tier 1 |
| **4. PQC Compat** | Hybrid PQC only | Dual-wrap hybrid + classical | Ban dual-wrap; use **time-boxed separate protocol version** |
| **5. Speed vs. Rigor** | Full fuzzing on every PR | Weak checks for fast merges | **3-tier pyramid** (seconds / minutes / nightly) |
| **6. Failure Mode** | Always fail-closed | Fail-open for availability | Auth/authz/crypto **always fail-closed**; buy uptime via redundancy |

Code records *what* runs—only **[[term:adr]]** records prevent future teammates and AI agents from re-introducing a rejected flaw like `localStorage` [JWTs]{.index term="JWT" sort="jwt"}:

```markdown title="docs/adr/0007-bff-session-and-token-exchange.md"
# ADR-0007: Adopt BFF + __Host- Cookies for Web/SPA and Token Exchange Between Services

- **Status**: Accepted (2027-01-01)
- **Review By**: 2028-01-01

## Context
We need auth across a React SPA and four internal microservices (Docs, Billing, Approvals, AI).
Prior prototypes reused a 7-day Bearer JWT in localStorage, exposing logs and Confused Deputy paths.

## Options Considered
1. **Direct SPA OAuth + DPoP**: Avoids a BFF layer, yet cannot fully stop live in-tab XSS signing.
2. **BFF + HttpOnly/__Host- Cookie + RFC 8693 Token Exchange (Chosen)**:
   Eliminates browser-held OAuth tokens and downscopes `aud`/`scope`/TTL per service.
   Adds one BFF tier and requires CSRF defenses (SameSite + Origin + Sec-Fetch-Site).

## Decision
Select Option 2. Removing tokens from browser JS outweighs operating one extra BFF service.
Native CLI/mobile APIs enforce DPoP (RFC 9449) separately.

## Deterministic Verifiers
- `tests/auth/cookie-flags.test.ts`: asserts `HttpOnly`, `Secure`, `SameSite=Lax`, `__Host-`
- `tests/auth/negative-matrix.test.ts`: rejects wrong `aud`, `typ !== "at+jwt"`, and raw forwarding
- `tests/auth/csrf.test.ts`: rejects cross-site / bad-`Origin` POSTs

## Consequences
- Requires redundant BFF session storage and monitoring.
- Same-origin reverse-proxy layout removes CORS complexity entirely.
```

## 11.5 Waivers, International Standards, Security FinOps, and Continuity

Build three organizational habits so rigor endures past launch:
1. **Transparent expiring [[term:waiver]] tracking**: review new [waivers]{.index term="waiver" sort="waiver"} and renewals quarterly; never hide debt behind muted alerts.
2. **Blameless postmortems feeding the verifier loop**: after every incident, ask *"why didn't our [[term:verifier-loop]] turn red?"* and add at least one [regression test]{.index term="regression test" sort="regression test"}, static rule, or [Sigma]{.index term="Sigma detection rules" sort="sigma"} detection.
3. **Clean alignment with international frameworks**:

| Framework / Regulation | Primary Domain | Mapped Chapters & Artifacts |
| --- | --- | --- |
| **NIST SP 800-207 / CISA ZTMM & Secure by Design / NIST SP 800-63-4** | Zero Trust, [[term:device-posture]], [[term:ctem]] ([[term:asm-cspm]]), [[term:ial-aal-fal]] | Ch. 1, 3, 4 & 10 |
| **NIST SSDF (SP 800-218) & SLSA v1.1** | Secure SDLC, independent observer provenance, CI gates | Ch. 5, 7 & 8 ([[term:in-toto]]) |
| **OWASP ASVS / API / Agentic Top 10** | Web, API, token, authz & 5-layer agent defense | Ch. 3, 5 & 9 |
| **EU CRA & GDPR** | Data minimization, erasure, [[term:sbom]]/[[term:vex]], 24h/72h PSIRT reporting | Ch. 2, 8 & 10 |

### Security FinOps and Denial of Wallet (EDoS) Defense

Unbounded metered cloud and AI spend destroys security programs in three ways: **budget cuts that shut controls off**, **[Denial of Wallet]{.index term="Denial of Wallet (EDoS)" sort="denial of wallet"} (EDoS) attacks**, and **missed billing-spike compromise signals.** Manage security costs intentionally across six domains under **[Security FinOps]{.index term="Security FinOps" sort="security finops"}**:

| Cost Domain (Chapters) | Runaway Failure Mode | Resilient FinOps Solution |
| --- | --- | --- |
| **LLM & cyber models (Ch. 9)** | Frontier models check syntax/lints with unlimited retries | Zero-token verifiers first; 4-tier Plan/Execute split; 3–5 retry cap; event-driven P0/Tier 1 runs |
| **Audit logs, WORM & SIEM (Ch. 10)** | Dumping verbose debug logs and headers into long-term SIEM | Split short debug vs. allowlisted WORM streams; lifecycle cold storage |
| **KMS, HSM & shredding (Ch. 2, 6)** | Per-row/per-request KMS API calls causing cost & throttling | Per-tenant envelope encryption + short-TTL Data Key caching |
| **Egress, NAT & endpoints (Ch. 4)** | Image pulls & intra-region calls paying NAT processing fees | Gateway endpoints, registry caches/mirrors, consolidated Private Endpoints |
| **CI, fuzzing & sandboxes (Ch. 4, 7, 8)** | Heavy fuzzing & MicroVMs/TEEs on every PR | 3-tier pyramid (nightly/Tier 1 core for heavy tools); ephemeral/spot runners |
| **[[term:denial-of-wallet]] (Ch. 5, 9, 10)** | Attackers flood expensive LLM/PDF/SMS routes | Per-tenant/API/PR hard caps + billing-spike alerts tied to **[[term:kill-switch]]** |

Treat sudden billing spikes (egress surge, token burn, compute spike) as **first-class intrusion signals** alongside [[term:sigma]] alerts, and document security-vs-cost trade-offs in [[term:adr]] records.

Everything here applies equally to **buyers outsourcing delivery**: retain direct ownership of the verified Git repository, CI gates, and cloud accounts, pre-fund emergency remediation SLAs, and gate handovers on live tests and restores (Chapter 1.5).

## 11.6 Capstone Exercise

:::{tip} Capstone Exercise 11.1: Produce a One-Page Secure Design & ADR
Pick a real or planned system and deliver 1–2 pages covering: **(1) Tier 1/2/3 assignment** (both applied and excluded controls); **(2) Zones A–E DFD** marking [[term:tlp]] labels, tokens, and boundary checks; **(3) a 7+ row verifier matrix** mapping common AI/human mistakes to automated checks; and **(4) one [[term:adr]]** documenting your toughest trade-off, verifiers, and review date.
:::

## 11.7 Afterword — Keeping Resilient Software Alive as a Process

We started this book with one urgent question: *how do we turn [vibe-coded]{.index term="vibe coding" sort="vibe coding"} prototypes into resilient software that teams can actually operate and defend?* From requirements and contracts through data, tokens, cloud, coding, cryptography, testing and formal methods, supply chains, AI governance, risk-based operations, FinOps, and [ADRs]{.index term="ADR (Architecture Decision Record)" sort="adr"}, the answer never changed: **close the loop with conventions and deterministic verifiers.**

A short note on how this book itself was built: it was orchestrated end to end with **Gemini 4 Neon**—spanning architecture, drafting, diagrams, typesetting, and verification—grounded in real engineering lessons from the `sorane-dev` repositories. Even the book's own build pipeline practices what it preaches: deterministic `sorane-mark` / `sorane-typeset` builds, zero-warning SARIF accessibility checks, build-time formal verification of Chapter 10's FEEL decision table, zero-missing-glyph PDF audits, SLSA Build L3 provenance, and post-deploy smoke tests.

Writing it reinforced one humbling lesson: **AI already holds astonishingly broad, up-to-date knowledge—yet without the requester's own mental models and experience, you cannot ask the questions that surface what truly matters in production.** The chapters practitioners value most—two-stage migration of "untouchable" legacy password hashes, pragmatic fallbacks where Workload Identity isn't available, why putting `CODEOWNERS` over all of `/tests/` stalls delivery, CISA BOD 26-04 and Security FinOps, source-scan blind spots in CBOMs and PQC algorithm trade-offs, outsourcing Dev/Ops handover traps, and the honest limits of formal verification like Lean 4—emerged only when human operators articulated real friction and pressed back.

Left to default settings, AI drifts toward clean greenfield ideals. Real architecture holds the ideal firm *while* offering honest compensating controls and staged migrations. That is why strengthening your own drawers—on trust boundaries, operating costs, cryptography, and organizational reality—matters more than ever as models advance.

Securing AI-driven development is not a one-time checklist; it is a **long-haul campaign** as attack automation, models, cryptographic standards, and procurement practices all keep shifting. What endures is never a magic prompt trick—it is the eye for trust boundaries, separating data from instructions, minimizing tokens and privileges, and engineering deterministic verifiers that keep probabilistic tools honest. May this book serve as a steady companion as you build and operate resilient systems by process rather than luck.

## 11.8 References & Primary Standards

- Architecture Decision Records (ADR: https://adr.github.io/)
- NIST SP 800-207, SP 800-63-4, SP 800-218 (SSDF), CISA Zero Trust Maturity Model & Secure by Design
- [SLSA]{.index term="SLSA v1.1" sort="slsa"} v1.1, OWASP ASVS / API / Agentic Top 10
- EU CRA & GDPR; Appendices A–E (Checklists, Exercise Solutions, Templates, Baselines & Glossary)
- FinOps Foundation Framework
