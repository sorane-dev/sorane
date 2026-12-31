---
title: Chapter 4. Identity, Cryptography, PQC Placement, and Data Architecture
description: Defines unified mikaki Passkey/OIDC authentication, cryptographic algorithm and trust-anchor placement, CBOM governance, and data classification/retention mapping (DLV-07, DLV-08).
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 4. Identity, Cryptography, PQC Placement, and Data Architecture

This chapter maps `SORANE-SEC-GL` deliverables **`DLV-07` (Information Asset Classification & Retention)** and **`DLV-08` (IAM, IAL/AAL/FAL, Token TTL & Crypto Architecture)** onto the concrete Sorane stack.

## 4.1 Unified Identity and Human Approval Plane (`mikaki`, `DLV-08`)

`sorane-dev/mikaki` (`auth.mikaki.org`) serves as the single Passkey / WebAuthn / OIDC identity and human-approval plane across Mode 3 `sorane studio`, Remote MCP, `send`, and administrative surfaces:

- **Assurance Levels (DS-511 / NIST SP 800-63-4)**:
  - Standard user and contributor sessions: IAL2 equivalent / **AAL2+** (synced passkeys permitted) / FAL2.
  - Privileged release approvers, trust-anchor maintainers, and AI merge gates: IAL2+ / **AAL3 (device-bound FIDO2 hardware keys)** / FAL3 target.
- **Token & Session Controls (RFC 9700 / RFC 9449)**:
  - Authorization Code + PKCE (`S256`) only; Implicit and ROPC grants are forbidden.
  - Sender-constrained access tokens (DPoP or mTLS) capped at **{{access_token_ttl_minutes}} minutes**.
  - CI/CD workload OIDC tokens capped at **{{workload_oidc_ttl_minutes}} minutes** and bound to exact repository, branch, and environment claims.
  - AI isolated fork tokens capped at **{{fork_token_ttl_seconds}} seconds** and revoked immediately upon human approval or anomaly detection.
- **Authorization Engine**: High-risk actions (MCP destructive tools, `send` delivery release, Studio branch promotion) evaluate explicit policy decisions via AuthZEN / Rego and require human confirmation for non-idempotent external effects.

## 4.2 Cryptographic Stack, PQC Placement, and Trust Anchors

```d2 alt="Cryptographic architecture mapping sorane-trust as the Sans-IO PKI/PQC core feeding sorane-pdf PAdES, sorane-xml XAdES/LOTL, sorane-gov Japanese CA anchors, send X-Wing/ML-DSA envelopes, and mikaki WebAuthn/Owner Vault" caption="Figure 4.1 Ecosystem Cryptographic and Trust-Anchor Placement"
direction: right

trust: "sorane-trust (L0)\nX.509 / CAdES / RFC 3161\nC2PA COSE / eIDAS TLv6\nJP Public CAs & PQC"
pdfxml: "sorane-pdf / xml / gov (L0)\nPAdES / XAdES / XMLDSig\nTrustListPool (LOTL->TSL)\nValidationReport (ETSI)"
send: "sorane-send (L1)\nX-Wing / ML-KEM-1024 E2EE\nML-DSA-87 Key Pinning\nCBOM (cbom.cdx.json)"
mikaki: "mikaki (L1)\nWebAuthn FIDO2 / OIDC\nOwner Vault Client AEAD\nPassport CSCA / HAIP"

trust -> pdfxml: "signature & path verify"
trust -> mikaki: "X.509 / CSCA CRL"
trust -> send: "cert & PQC profiles"
```

| Domain | Cryptographic Mechanism (Appendix B `pqc-hybrid-2026.12`) | Owning Repository | Sunset / Agility Control |
| --- | --- | --- | --- |
| **Transport** | TLS 1.3 (`X25519MLKEM768` / `SecP256r1MLKEM768`), HSTS `preload` | Cloudflare Edge, `mikaki`, `send`, `sorane.dev` | Automated ACME <= 47d cert lifetime target |
| **E2EE Delivery & Vault** | `X-Wing` (`ML-KEM-768 + X25519 + SHA3-256`) or `ML-KEM-1024` + `AES-256-GCM` | `send`, `mikaki` | No co-wrapping with classical-only KEM; classical KEM sunset {{bsi_kem_sunset}} |
| **Release & Manifest Signing** | `ML-DSA-65` / `ML-DSA-87` (backup `SLH-DSA-SHAKE-256f`), SHA-384 SRI | `send`, `sites`, `sorane`, CI release workflows | Dual-family diversity; classical signature sunset {{bsi_sig_sunset}} |
| **Official Document & Public PKI** | GPKI / LGPKI / MOJ CRCA / JPKI + EU LOTL/TSL, CAdES/PAdES/XAdES + RFC 3161 LTV | `trust`, `pdf`, `xml`, `gov` | Quarterly fingerprint verification & transparent update logs |
| **CBOM Drift Tracking** | CycloneDX 1.6 [[term:cbom]] (`cbom.cdx.json`) | `send`, `trust`, `mikaki` | Automated CI drift gate (`SEC-PQC-04`) |

## 4.3 Ecosystem Data Classification, Retention, and Erasure (`DLV-07`)

Every data store across `sorane-dev` is mapped to the four classification levels (`PUBLIC` / `INTERNAL` / `CONFIDENTIAL` / `RESTRICTED`) and TLP 2.0 labels defined in `SORANE-SEC-GL` Chapter 2:

| Data Asset / Store | Classification / TLP | Hosting Plane | Maximum Retention (TTL) | Erasure Method |
| --- | --- | --- | --- | --- |
| Public docs, specs, OKFC, FAQ | `PUBLIC` / `TLP:CLEAR` | GitHub, Cloudflare Pages (`sorane.dev`, `faq`, `pp2026`, `pqc`) | Versioned archival | Git history / static rebuild |
| `sorane.dev` contact inbox | `CONFIDENTIAL` / `TLP:AMBER` | Cloudflare Worker inbox | 30 days (per privacy notice) | Automated expiry + purge |
| `send` relay encrypted envelopes | `CONFIDENTIAL` / `TLP:AMBER+STRICT` | Cloudflare R2 / D1 (ciphertext only) | {{retention_relay_days}} days (or recipient pull) | Automated TTL delete + client key discard |
| `mikaki` Owner Vault ciphertext | `RESTRICTED` / `TLP:RED` | Cloudflare R2 / D1 (client-encrypted) | User-controlled / revocation | Crypto-Shredding (DEK destruction) |
| Studio AI ephemeral forks & tokens | `INTERNAL`–`CONFIDENTIAL` | [[term:artifacts]] (`env.ARTIFACTS`) | {{retention_fork_hours}} hours (token {{fork_token_ttl_seconds}}s) | Token revoke + fork deletion |
| Auth / session tokens | `CONFIDENTIAL` / `TLP:AMBER+STRICT` | `mikaki` D1 / browser memory | {{retention_session_hours}} hours (access {{access_token_ttl_minutes}}m) | Atomic revocation + expiry |
| Application & security audit logs | `INTERNAL`–`CONFIDENTIAL` | WORM / immutable log store | App {{retention_app_log_days}}d / Audit {{retention_audit_log_years}}y | TTL expiry; secrets redacted at ingress |

## 4.4 Chapter 4 Normative Requirements

:::requirement{id=ARCH-IAM-01 title="Centralized mikaki Passkey/OIDC Authentication for Hosted Surfaces" level=MUST status=active basis=SEC-SYS-08 since=2026.12 component=iam profile=all}
Hosted Sorane control planes (Mode 3 `sorane studio`, Remote MCP, `send`, and administrative portals) MUST authenticate human operators via `mikaki` Passkey/OIDC (AAL2+ standard, AAL3 for privileged approvals) using RFC 9700 + DPoP sender-constrained tokens.
:::

:::requirement{id=ARCH-IAM-02 title="Single-Source Trust Verification Through sorane-trust" level=MUST status=active basis=SEC-PQC-07 since=2026.12 component=core profile=all}
X.509 certificate parsing, path validation, revocation checks, and Japanese/EU trust-anchor handling across `sorane-pdf`, `sorane-xml`, `sorane-gov`, `mikaki`, and `sorane` MUST converge on `sorane-trust` rather than maintaining duplicate PKI implementations.
:::

:::requirement{id=ARCH-DATA-01 title="Explicit Classification, Bounded TTL, and Crypto-Shredding for Every Store" level=MUST status=active basis=SEC-DATA-02 since=2026.12 component=services profile=all}
Every persistent store deployed by a `sorane-dev` service MUST be recorded in Section 4.3 (or its repository asset register) with a classification/TLP label, explicit maximum TTL, and verified erasure mechanism (Crypto-Shredding for encrypted personal or confidential records).
:::
