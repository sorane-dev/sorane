---
title: Appendix A. Vendor Design Review & Acceptance Master Checklist
description: Master 40-item security review and acceptance checklist across 8 phases distilled from Chapters 1–11, paired with a Tier-aware reading guide and an international standards cross-reference.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Appendix A. Vendor Design Review & Acceptance Master Checklist

:::lead
This appendix condenses Chapters 1–11 into **40 verifiable checklist items across 8 lifecycle phases** ready for RFPs, design reviews, PR audits, and acceptance sign-off. Verify every item against **concrete evidence—diagrams, code, CI output, verification commands, and ADRs**—never verbal promises.
:::

:::{important} How to Read This Checklist: Tier-Aware Application
Do not enforce every maximal control on every system from day one. Apply items proportionally using Chapter 1's **Conformance Tiers (Tier 1 / 2 / 3)**:

- **Tier 1 (High-Assurance Cores & Distributed Artifacts)**: satisfy all items. Where platform limits delay an item, document compensating controls and deadlines in **[[term:waiver]]** and **[[term:adr]]** records.
- **Tier 2 (Core Libraries, CLIs, Standard B2B SaaS)**: prioritize AuthN/AuthZ, crypto-agility, secrets hygiene, and baseline CI gates; phase in heavier controls (SLSA L3, separate audit accounts, Trusted Types, hybrid PQC).
- **Tier 3 (PoCs & Low-Risk Static Sites)**: enforce minimal public boundaries, zero leaked secrets, data minimization, and dependency scanning.
:::

## A.1 Master Checklist (8 Phases, 40 Items)

### Phase 1: Threat Model, Tiers & Shared Responsibility (Ch. 1)
- [ ] **1.1** Are 3–5 critical assets named and **Tier 1 / 2 / 3** assigned per component (including promotion triggers for prototypes and shadow business utilities)?
- [ ] **1.2** Is the DFD text-managed in Git with explicit trust boundaries, classifications, and boundary checks?
- [ ] **1.3** Does every realistic STRIDE threat map to an **automated test or static rule**?
- [ ] **1.4** Do unexpected errors, missing config, and dependency outages **fail closed**?
- [ ] **1.5** Are **verifiable requirements**, a **[[term:shared-responsibility]] matrix**, and **continuous Dev/Ops ownership** agreed (when separated: 5 mandatory clauses, interim mitigation / out-of-scope cost criteria, and end-of-contract AI derivative deletion reports), with expiring **[[term:waiver]]s** and **[[term:adr]]s** recorded?

### Phase 2: Data Lifecycle & Multi-Tenancy (Ch. 2)
- [ ] **2.1** Is local-first processing (e.g., Wasm) used where feasible instead of unnecessary server uploads?
- [ ] **2.2** Does stored data carry **[[term:tlp]] labels and retention policies (TTL or documented legal/account class)**, rejecting unclassified writes/AI egress?
- [ ] **2.3** Do **[[term:crypto-shredding]]** (Tier 1 / per-tenant DEKs) or scheduled hard-purge SLAs prevent plaintext or derivatives lingering in **search indexes, DWHs, caches, and AI memory / RAG embeddings & indexes** (with deletion completion reports on exit)?
- [ ] **2.4** Are audit logs free of bodies, PII, and secrets so erasure never conflicts with retention?
- [ ] **2.5** Is multi-tenancy (Pool + **[[term:rls]]** / Bridge / Silo) ADR-documented and negative-tested using unprivileged roles (including pooled-connection reuse)?

### Phase 3: Authentication, Tokens & Authorization (Ch. 3)
- [ ] **3.1** Are admin/privileged paths protected by **Passkeys / WebAuthn** and **[[term:ial-aal-fal]]** step-up auth?
- [ ] **3.2** Are **omnipotent [[term:bearer-token]]s** eliminated—using **[[term:bff]] + hardened cookies (`HttpOnly`, `Secure`, `SameSite`, `__Host-`) + CSRF** for web, and **[[term:dpop]] / [[term:mtls]]** (or scoped short-TTL transitional controls) for APIs?
- [ ] **3.3** Does [[term:jwt]] validation check **`algorithms`, `iss`, `aud`, `exp`, `nbf`, `typ: "at+jwt"`, and `scope`**, with **[[term:token-exchange]] (RFC 8693)** or narrowed internal tokens across services?
- [ ] **3.4** Are **[[term:zsp-jit]]**, monitored **[[term:break-glass]]** accounts, **[[term:pkce]]**, and exact `redirect_uri` matching enforced?
- [ ] **3.5** Do mutations use **atomic authorization predicates** with typed `VerifiedActor`, tested by a CI **negative authorization matrix**?

### Phase 4: Cloud Boundaries, Isolation & Secrets (Ch. 4)
- [ ] **4.1** Are **[[term:egress-control]] (default deny + allowlist)**, **Private Endpoints + TLS 1.3** (**[[term:mtls]]** / IAM internally), and IMDSv1 blocking enforced?
- [ ] **4.2** Are static keys replaced by **[[term:workload-identity]] ([[term:oidc]] / [[term:spiffe]])** where supported (5 compensating controls where legacy keys remain) plus org IAM guardrails?
- [ ] **4.3** Are prod secrets kept out of Git/`.env`, managed in **[[term:secret-manager]]**, wrapped in redacting types, and rotated with zero downtime?
- [ ] **4.4** Are workloads isolated via **Wasm / hardened containers / MicroVMs / [[term:confidential-computing]]** (non-root, read-only FS, dropped caps, digest-pinned)?
- [ ] **4.5** Is infra codified in **[[term:iac]]** with Policy-as-Code gates and continuous **[[term:asm-cspm]]** / **[[term:ctem]]** drift detection?

### Phase 5: Web, API & Secure Coding (Ch. 5)
- [ ] **5.1** Are data and instructions separated across SQL values, dynamic identifiers (`ORDER BY`), OS commands, and templates?
- [ ] **5.2** Is [[term:cors]] allowlisted (never reflected), with 3-layer [[term:csrf]], **[[term:strict-csp]]**, **[[term:trusted-types]]**, and SHA-384 **[[term:sri]]** (or phased `Report-Only` + `sandbox` iframes)?
- [ ] **5.3** Do APIs enforce strict DTO schemas (**[[term:mass-assignment]]**), path confinement, **[[term:ssrf]] / [[term:dns-rebinding]]**, linear regex, rate limits, **[[term:idempotency]]**, and safe errors?
- [ ] **5.4** Do cores enforce memory safety, panic bans, **[[term:sans-io]]**, constant-time comparison, and equivalent non-Rust linter/type invariants?
- [ ] **5.5** Do untrusted parsers enforce **5 hard bounds** (bytes, depth, expanded size, elements, steps) and uploaded files pass through **[[term:cdr]]**?

### Phase 6: Cryptography, Agility & PQC (Ch. 6)
- [ ] **6.1** Are **[[term:aead]]** + AD binding + unique nonces, **[[term:kdf]]** (Argon2id/HKDF), and **[[term:csprng]]** used exclusively?
- [ ] **6.2** Are algorithm names/OIDs excluded from app code behind **profile IDs, a unified provider, and variable-length self-describing envelopes**?
- [ ] **6.3** Is hybrid **[[term:pqc]]** prioritized for Tier 1 / [[term:hndl]] / TLS (gaps tracked via waivers), with negative tests banning **dual-wrap** and **silent downgrade**?
- [ ] **6.4** Do verification APIs separate **`SignatureIntegrity`** from **`TrustVerdict`**?
- [ ] **6.5** Is a **3-layer CycloneDX 1.6 [[term:cbom]]** wired to CI drift gates, 3-stage sunsetting, agility drills, **2-stage legacy hash migration**, and **outer re-sealing (RFC 4998 / B-LTA)**?

### Phase 7: Verification, Supply Chain & AI Governance (Ch. 7–9)
- [ ] **7.1** Are the 3-tier CI pyramid, **[[term:fuzzing]]** (locked **[[term:regression-test]]s**), **[[term:property-based-testing]]**, and `additionalProperties: false` **[[term:contract-testing]]** running?
- [ ] **7.2** Is production free of test bypasses (**[[term:di]]**), with security tests (`tests/security/`), CI configs, suppression diffs, and `sorry`/`axiom` diffs protected by `CODEOWNERS` + Passkey **[[term:hitl]]**?
- [ ] **7.3** Are Actions **40-char SHA pinned**, minimal-permission, `persist-credentials: false`, injection-safe, cooldown-gated, and scanned by **Gitleaks / zizmor / OSV / `cargo deny`**?
- [ ] **7.4** Are artifact-scanned **[[term:sbom]]s** emitted everywhere, and **[[term:reproducible-builds]]**, independent-observer **[[term:slsa]] L3 ([[term:in-toto]])**, **[[term:cbom]]/[[term:vex]]**, and PQC signatures provided for Tier 1 releases (with zero-CDN offline bundles and an approved import gate + offline SBOM matching for air-gapped networks)?
- [ ] **7.5** Are `AGENTS.md`, **[[term:isolated-git-workspace]]**/DevContainer, opt-out/**[[term:zdr]]** + TLP, 4-tier model tiering & spend caps, pre-retrieval ACL **[[term:rag]]**, end-of-contract AI memory / RAG deletion reports, narrow **[[term:mcp]]** (**[[term:tool-poisoning]]** pinned), **[[term:aibom]]**, and **[[term:a2a]]** downscoping active?

### Phase 8: Observability, Remediation & Resilience (Ch. 10–11)
- [ ] **8.1** Are allowlisted JSON audit logs (`correlation_id`, zero PII/secrets) shipped to separate-account **[[term:worm]]** storage (or write-only + Object Lock initially)?
- [ ] **8.2** Are **[[term:sigma]]** rules (including egress/API/token cost spikes) CI-tested with Page/Ticket separation and runbooks?
- [ ] **8.3** Do post-deploy **[[term:smoke-test]]s** run negative auth probes & header checks with safe Expand-and-Contract auto-rollback?
- [ ] **8.4** Are the 6-step runbook, RBVM priority tiers (**[[term:kev]]/[[term:epss]]/[[term:bod-26-04]]/[[term:ssvc]]**), **[[term:forensic-triage]]**, verified **[[term:feel]]**/OPA rules, Red–Green tests, and Passkey **[[term:hitl]]** active?
- [ ] **8.5** Are **[[term:kill-switch]]**, **[[term:immutable-backup]]** (3-2-1-1-0), **[[term:rpo-rto]]** drills, and **[[term:psirt]]** (`security.txt`, VEX, CRA/statutory reporting) operational?

## A.2 International Standards Cross-Reference

| Chapter | Primary International Standards |
| --- | --- |
| Ch. 0 PoC Chasm & Closed Loop | NIST SP 800-218 (SSDF), deterministic verification principles |
| Ch. 1 Threat Model, Tiers & Contracts | FIRST TLP 2.0, CISA / UK NCSC Secure by Design, STRIDE |
| Ch. 2 Data, Shredding & Multi-Tenancy | NIST SP 800-88 Rev.1, SP 800-57, EU GDPR Art. 5/17, PostgreSQL RLS |
| Ch. 3 AuthN, Tokens & AuthZ | W3C WebAuthn, NIST SP 800-63-4, RFC 6750/7636/8693/8705/9068/9449, AuthZEN, **App. D.1** |
| Ch. 4 Cloud, Egress, Isolation & Secrets | NIST SP 800-207 / 800-137, SPIFFE/SPIRE, Confidential Computing, K8s NetworkPolicy |
| Ch. 5 Web, API & Secure Coding | OWASP ASVS / API Top 10, W3C CSP3 / Trusted Types / SRI, MDN SOP/CORS |
| Ch. 6 Crypto, Agility & PQC | NIST FIPS 203/204/205, NIST IR 8547, RFC 9106/5869, X-Wing, CycloneDX 1.6 CBOM, **App. D.2** |
| Ch. 7 Verification, Fuzzing & Formal | `cargo-fuzz`, `proptest`, `fast-check`, JSON Schema 2020-12, OpenAPI 3.1, Lean 4 / TLA+ |
| Ch. 8 Supply Chain & Repro Builds | SLSA v1.1, in-toto, Reproducible Builds, CycloneDX 1.6 SBOM, OASIS CSAF 2.0 VEX |
| Ch. 9 AI Dev & Agentic Security | OWASP LLM / Agentic Top 10 (`ASI01–ASI10`), MCP, A2A, CycloneDX ML-BOM, NIST AI RMF |
| Ch. 10 Observability, RBVM & Resilience | NIST SP 800-92 / 800-34, CISA BOD 26-04 / KEV / SSVC, FIRST EPSS, Sigma, DMN/FEEL, PSIRT, RFC 9116, EU CRA, **App. D.3** |
| Ch. 11 Case Study, ADR & FinOps | ADR (`adr.github.io`), NIST SSDF, FinOps Framework, EU CRA / GDPR |

:::{note} Practical Usage
Combine these 40 items with **Appendix B** (solutions for all 12 exercises), **Appendix C** (templates), **Appendix D** (parameter baselines), and **Appendix E** (glossary & attack reference).
:::
