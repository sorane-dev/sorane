---
title: Appendix D. Recommended Technical Parameter Baselines
description: Self-contained baseline parameters for authentication TTLs, cryptography/TLS/PQC suites, parser bounds, supply-chain cooldowns, RBVM/BOD 26-04 SLAs, WORM retention, and waiver expirations.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Appendix D. Recommended Technical Parameter Baselines

:::lead
Concrete starting values for translating Chapters 1–11 into specs, configs, and acceptance tests. Adjust stricter or proportionally for your Conformance Tier and regulatory requirements, recording deviations in an [[term:adr]]. Review periodically against NIST, IETF, and OWASP updates.
:::

## D.1 Authentication, Sessions & Tokens (Ch. 3)

| Parameter | Baseline (Tier 1 Focus) | Notes / Rationale |
| --- | --- | --- |
| **Access token TTL** | **5–15 min** | Minimizes revocation window even on stateless JWTs; bans long-lived bearer tokens |
| **Refresh token (standard)** | **1–7 days idle / 30 days max** | Rotation mandatory; reuse revokes entire token family |
| **Web session cookie (BFF)** | **15–60 min idle / 8–24 h max** | `HttpOnly`, `Secure`, `SameSite=Lax` (`Strict` admin), `__Host-` required |
| **Step-up re-auth window** | **5–10 min** | Privileged ops, keys, recovery, Passkey [[term:hitl]] approvals |
| **JIT privileged session ([[term:zsp-jit]])** | **1–4 h** | Linked to ticket, reason, and approver; auto-expires |
| **[[term:break-glass]] review** | **Instant alert / audit ≤ 24 h** | Rotate credentials after every use |
| **JWT clock skew** | **≤ 30 s** | Enforce `iss`, `aud`, `exp`, `nbf`, `typ: "at+jwt"`, `algorithms` allowlist |

## D.2 Cryptography, TLS & Post-Quantum Baselines (Ch. 6)

| Parameter | Baseline | Notes / Prohibited Legacy |
| --- | --- | --- |
| **Transport (TLS)** | **TLS 1.3** (hybrid KEM e.g., X25519MLKEM768) | Ban TLS 1.0/1.1; TLS 1.2 only as expiring exception |
| **Symmetric (at rest / envelope)** | **[[term:aead]]**: AES-256-GCM / ChaCha20-Poly1305 / XChaCha20-Poly1305 | Ban ECB, unauth CBC, nonce reuse; bind context AD |
| **Password protection ([[term:kdf]])** | **Argon2id** (prefer Passkeys) | Ban bare SHA-256 / MD5 / SHA-1 |
| **Key derivation ([[term:kdf]])** | **HKDF-SHA-256 / HKDF-SHA-384** | Domain-separate via `info` label |
| **Hashes / integrity ([[term:sri]])** | **SHA-256 / SHA-384 / SHA3-256** | Ban new MD5 / SHA-1 |
| **Hybrid PQC KEM** | **[[term:x-wing]]** (ML-KEM-768 + X25519, FIPS 203); keep upgrade path for **HQC** | Ban classical + hybrid dual-wrap in same envelope |
| **PQC signatures** | **ML-DSA** (FIPS 204 general) / **SLH-DSA** (FIPS 205 root/B-LTA); variable-length readiness for **FN-DSA** (FIPS 206 draft) & future standards | Aligns with NIST IR 8547 (2030 deprecated / 2035 disallowed) |
| **Randomness ([[term:csprng]])** | OS CSPRNG (`getrandom` / Web Crypto / `crypto.randomBytes`) | Ban `Math.random()` and timestamp seeds |
| **Crypto inventory** | **CycloneDX 1.6 [[term:cbom]]** (**3-layer synthesis**: source/deps + IaC/KMS/TLS + runtime) | Wired to CI drift gates and `target-migration-date` |
| **Legacy hashes & long-term data** | **Self-describing variable format + offline double-wrap + login upgrade + outer re-sealing (RFC 4998 / B-LTA)** | Ban `CHAR(40)`/`CHAR(64)`, dormant raw hashes, permanent legacy branches |

## D.3 Parser Bounds, Supply Chain & Operations (Ch. 5, 7, 8 & 10)

| Parameter | Baseline | Notes / Rationale |
| --- | --- | --- |
| **Untrusted input size cap** | Explicit per route (e.g., 1 MiB JSON, 16 MiB doc) | Return `413` / `Err(InputTooLarge)` without panic |
| **Nesting depth cap** | **64–128 levels** | Return `Err(NestingTooDeep)` |
| **Expanded size ratio (ZIP, etc.)** | **10–50× max + hard byte cap** | Stops compression bombs |
| **Dependency cooldown** | **3–7 days** (excl. urgent CVEs) | Avoids early poisoned releases |
| **Post-deploy smoke watch** | **30 minutes** | Negative probes (`401`/`404`) + CSP/HSTS headers |
| **Active-exploit / major incident** | **≤ 24 h early warning & containment** | Aligns with EU CRA 24h/72h/[[term:vex]] timelines |
| **RBVM patch SLA ([[term:bod-26-04]] / [[term:ssvc]])** | **Exposed×KEV×Total: ≤ 3 d + [[term:forensic-triage]] · P1: ≤ 14 d · P2: ≤ 60 d · Non-reachable/low: next refresh** | Combine exposure, [[term:kev]], automation, [[term:epss]], and [[term:vex]]—never raw [[term:cvss]] alone |
| **[[term:worm]] audit retention** | **Tier 1: 1–7 years minimum** (per law/contract) | Separate-account write-only; zero PII/secrets |
| **[[term:waiver]] lifetime** | **30–90 days typical** (no perpetual waivers) | Auto-fails CI upon expiration |

:::{note} Using These Baselines
Treat this table as a healthy starting point rather than rigid dogma: static Tier 3 sites skip token TTLs and PQC KEMs, while financial, healthcare, or regulated public platforms enforce stricter statutory thresholds.
:::
