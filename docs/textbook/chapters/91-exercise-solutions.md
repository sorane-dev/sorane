---
title: Appendix B. Solutions & Commentary for All Chapter Exercises
description: Reference answers, common pitfalls, and review criteria for all 12 exercises across Chapters 0–11, designed for self-study, team reviews, and university courses.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Appendix B. Solutions & Commentary for All Chapter Exercises

:::lead
This appendix provides reference solutions and common pitfalls for every exercise in Chapters 0–11. Multiple valid designs exist; the universal grading bar is **whether structure and deterministic verifiers—not human vigilance—block the failure.**
:::

## B.1 Exercise 0.1 (Ch. 0): Auditing Your Team's Verifier Strength
1. **Catching missing authz / catch-all bearer tokens**: typed `VerifiedActor` parameters, atomic SQL `WHERE` predicates, and a CI **negative authorization matrix** rejecting wrong `aud`, `alg: none`, replayed ID tokens, missing DPoP, and cross-tenant IDs.
2. **Oversized/malformed inputs**: boundary tests (input bytes, nesting depth, expanded size) plus **[[term:fuzzing]]** proving `Err`/`4xx` instead of panics.
3. **Irreversible actions forbidden to AI**: listed explicitly in `AGENTS.md` (prod merge, auth/authz edits, CI/test weakening, crypto profiles, non-public egress) and gated behind Passkey **[[term:hitl]]**.

:::{warning} Common Pitfall
"Two engineers review every PR" and "we tell AI to be careful" rely on fallible attention—they are *not* deterministic verifiers. Convert at least one check into an automated CI gate first.
:::

## B.2 Design Exercise 1.1 (Ch. 1): Internal Document RAG Trust Boundaries
1. **Four+ trust boundaries**: (a) Browser → Edge API (Passkey/[[term:dpop]], PDF size/structure); (b) Ingestion/[[term:cdr]] → RAG index (extract inert text, attach tenant/ACL/**[[term:tlp]]**); (c) RAG retrieval → external LLM (pre-retrieval ACL filter, `TLP:CLEAR`/[[term:zdr]] only); (d) LLM output → UI/tools (`textContent`, read-only tools).
2. **Stopping indirect [[term:prompt-injection]]**: enforce ACLs inside the retrieval query *before* chunks enter context. Even if the LLM is hijacked, payroll chunks never reach it.
3. **Tiers**: Auth/ACL/LLM gateway = **Tier 1**; PDF extraction/CDR = **Tier 2**; static help portal = **Tier 3**.
4. **Verifiable RFP requirements**: automated negative tests proving cross-department queries cannot retrieve payroll chunks and `TLP:AMBER` payloads never hit an outbound LLM mock, plus an explicit [[term:shared-responsibility]] matrix.

## B.3 Design Exercise 2.1 (Ch. 2): Flawed Contract-Management SaaS
- **Four critical flaws**: (1) disk encryption alone cannot stop SQLi/[[term:idor]]; (2) Elasticsearch keeps plaintext after DB deletes; (3) plaintext non-expiring share tokens turn any DB leak into instant takeover; (4) `deleted = true` leaves backups intact forever.
- **Hardened design**: per-tenant **[[term:envelope-encryption]] + [[term:crypto-shredding]]** in [[term:cloud-kms]]; isolated/excluded search indexes and cache purges driven by key-destruction events; opaque audit IDs; CSPRNG share tokens stored **SHA-256 hashed only** with atomic `expires_at`/`revoked_at` checks.

## B.4 Design Exercise 3.1 (Ch. 3): Overhauling Omnipotent Bearer + IDOR
- **(a) Three attack chains**: (1) XSS steals 30-day `localStorage` JWT carrying Base64 PII for off-device replay; (2) compromised PDF-conversion service replays forwarded master JWT against Billing/Admin ([[term:confused-deputy]]); (3) `decodeJwt()` allows forged `sub`, and split `SELECT`/`UPDATE` opens [[term:toctou]]/[[term:idor]].
- **(b) Redesign**: **[[term:bff]]** + `__Host-sid` `HttpOnly`/`Secure`/`SameSite=Lax` cookies (+ `Origin`/`Sec-Fetch-Site` CSRF defense); strict JWT verification (`algorithms`, `iss`, `aud`, `exp`, `nbf`, `typ: "at+jwt"`, `scope`, Appendix D.1 TTLs, RT rotation); **[[term:dpop]]**/[[term:mtls]] + **[[term:token-exchange]]** (RFC 8693); **[[term:zsp-jit]]**; atomic SQL predicates taking `VerifiedActor`.
- **(c) Five negative tests**: (1) tampered/`alg: none` → `401`; (2) wrong `aud` or ID token → `401`; (3) missing/mismatched DPoP `ath` → `401`; (4) cross-tenant or non-owner real `docId` update → `404` (row unchanged); (5) un-elevated admin hitting admin API → `403`/`404`.

## B.5 Design Exercise 4.1 (Ch. 4): Five-Layer SSRF Containment
- **Kill chain**: (1) [[term:ssrf]] reads `169.254.169.254` (IMDSv1) or env vars; (2) steals static key + `PowerUserAccess` (also dumped in logs); (3) exfiltrates over open egress; (4) pivots inside `root` container across the cloud account.
- **Five layers**: default-deny **[[term:egress-control]]** + Private Endpoints + IMDSv2 (`hop=1`); **[[term:workload-identity]]** ([[term:oidc]]/[[term:spiffe]]) + least-privilege IAM + SCPs; **[[term:secret-manager]]** + `SecretString` redaction; **Wasm** or non-root/RO-FS/dropped-caps/digest-pinned container; **[[term:iac]]** Policy-as-Code gates.

## B.6 Coding Exercise 5.1 (Ch. 5): Seven Negative Tests
| # | Test Input | Vulnerability | Expected |
| --- | --- | --- | --- |
| 1 | JSON > `MAX_INPUT_BYTES` (e.g., 1 MiB) | Memory exhaustion | `413` / `Err(InputTooLarge)` |
| 2 | Nesting > `MAX_NESTING_DEPTH` (128) | Stack overflow | `Err(NestingTooDeep)` |
| 3 | `http://`, `file://`, `javascript:`, userinfo URL | Scheme abuse / [[term:ssrf]] | `400` reject |
| 4 | `127.0.0.1`, `::1`, `[::ffff:127.0.0.1]`, `10.0.0.1`, `169.254.169.254` | Internal/IMDS access | Blocked pre-connect |
| 5 | Allowlisted host `302` → `169.254.169.254` | Redirect SSRF bypass | Hop re-validated & blocked |
| 6 | `sortBy=CASE WHEN (1=1) THEN title ELSE id END` | Dynamic-identifier [[term:sqli]] | Allowlist `Map` miss → `400` |
| 7 | JSON includes `role: "admin"` | [[term:mass-assignment]] | Strict schema rejects/ignores |

## B.7 Design Exercise 6.1 (Ch. 6): Five Weak Links in Hybrid Migration
1. **AES-CBC fixed key/no IV** → switch to **[[term:aead]]** with context AD binding and unique nonces (or per-object DEK).
2. **Dual-wrap (OR) classical + hybrid** → single hybrid [[term:kem]] profile; time-boxed separate protocol version for legacy clients.
3. **`is_valid: boolean`** → typed `SignatureIntegrity` + `TrustVerdict`.
4. **Grep-and-replace agility** → unified provider + Appendix D profiles + 3-layer **[[term:cbom]]** drift gate & drills.
5. **Untouched `CHAR(40)` SHA-1 hashes** → variable `TEXT` self-describing format: (a) offline `Argon2id(sha1)` + KMS pepper wrap; (b) transparent login upgrade to `v2:argon2id`; (c) dormant sunset & delete legacy SHA-1 branch.

## B.8 Design Exercise 7.1 (Ch. 7): Zero-Bypass Testing & Anti-Tampering
1. **[[term:di]] boundaries**: pass `SessionVerifier`/`HitlApprover` interfaces with zero `if (testMode)` in prod; isolate stubs strictly under `tests/`.
2. **Double guard**: CI bans `ALLOW_TEST_BYPASS`/`SKIP_AUTH`/`FAKE_HITL`; post-deploy **[[term:smoke-test]]** proves live unauthenticated calls return `401`.
3. **Anti-tampering**: `CODEOWNERS` + Passkey **[[term:hitl]]** on `tests/security/`, `fuzz/`, `schemas/`, `.github/workflows/`, `AGENTS.md`; CI diff blocks new `.skip`, `#[ignore]`, `#[allow(...)]`, `eslint-disable`, and Lean `sorry`/`axiom`; require Red–Green proof.

## B.9 Design Exercise 8.1 (Ch. 8): Auditing CI Single Points of Failure
1. Replace mutable `@v4`/`@main` tags with **40-char commit SHAs** (and `@sha256:...` images), enforced by `zizmor`.
2. Avoid `pull_request_target` on fork code; pass event strings via `env:` and quote in shell.
3. Top-level `permissions: contents: read`, `persist-credentials: false`, 3–7 day cooldown, **independent-observer [[term:slsa]] L3 ([[term:in-toto]])**, and **[[term:oidc]]** Trusted Publishing.
4. Publish verification commands (`sha384sum -c`, `gh attestation verify`, pinned-key PQC verify).

## B.10 Design Exercise 9.1 (Ch. 9): PR Audit Agent vs. Product RAG
- **(1) PR Audit Agent**: grant only `pr_diff_read`, `document_or_code_lint`, `pr_comment_draft` (`readOnlyHint: true`, strict JSON Schema, server-side `confinePath`). Forbid `run_shell`, PR approval/merge/branch-protection edits, and prod secrets/egress. Pin external MCP hashes against **[[term:tool-poisoning]]**.
- **(2) Internal RAG Help Desk**: tag every chunk with `tenant_id`, ACL/departments, and **[[term:tlp]]**; filter in vector queries *pre-retrieval*. Negative tests: (i) standard employee asking/injecting for executive payroll gets zero chunks; (ii) untrusted external doc fails ingest isolation check.

## B.11 Operations Exercise 10.1 (Ch. 10): 2 a.m. Anomaly to Recovery
1. **Audit fields**: `timestamp_utc`, `correlation_id`, `tenant_id`, opaque `actor_id`, `action`, `resource_id`, `outcome`, `reason_code` in separate-account **[[term:worm]]** storage.
2. **Containment order**: (i) tenant-scoped **[[term:kill-switch]]**; (ii) revoke token family & sessions; (iii) isolate egress + snapshot before killing suspicious containers; (iv) trace via `correlation_id` and run the 6-step remediation runbook.
3. **[[term:immutable-backup]]** (3-2-1-1-0): separate cloud account & KMS key, WORM Object Lock compliance mode, and timed full restore drills passing smoke tests against **[[term:rpo-rto]]**.

## B.12 Capstone Exercise 11.1 (Ch. 11): One-Page Design Evaluation Rubric
Check internal consistency across four elements: **Conformance Tiers** justified by sensitivity/exposure; **Zones A–E DFD** showing [[term:tlp]], tokens, and local-first choices; **7+ row verifier matrix** using automated checks only; and an **[[term:adr]]** stating rejected trade-offs, verifiers, and review date.
