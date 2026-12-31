---
title: Chapter 2. Key Rotation, CBOM Drift Remediation, PQC Failover, and Trust Anchors
description: Operational runbook fulfilling SORANE-SEC-GL DLV-15 and DLV-19 for zero-downtime key rotation, CycloneDX 1.6 CBOM drift remediation, semi-annual emergency PQC profile cutover drills, and quarterly Japanese CA / EU LOTL trust-anchor verification.
lang: en
author: Sorane Security Operations Working Group
date: "2026-12-30"
status: draft
---

# Chapter 2. Key Rotation, CBOM Drift Remediation, PQC Failover, and Trust Anchors

This chapter operationalizes `{{parent_guideline_id}}` Chapter 8 and Appendix B to produce and maintain **`DLV-15` (CBOM & Emergency PQC Failover Evidence)** and the quarterly trust-anchor verification records of **`DLV-19`**. Cryptographic operations preserve strict separation between abstract profile identifiers (`pqc-hybrid-2026.12`) and concrete primitives so keys and algorithms rotate without rewriting application business logic.

## 2.1 Key Usage Separation and Zero-Downtime Rotation Runbook

Every operational key is generated inside a hardware-backed KMS or HSM with immutable usage constraints (`key_ops` / `KeyUsage`) separating encryption (`encrypt`/`decrypt`), signing (`sign`/`verify`), authentication, and key-wrapping (`wrapKey`/`unwrapKey`). Cross-role key reuse is strictly prohibited.

### Standard Zero-Downtime Rotation Steps

1. **Pre-Rotation Validation**: Verify that the target key's active profile matches Appendix B (`X-Wing` / `ML-KEM-1024` for KEM; `ML-DSA-65`/`ML-DSA-87` for signing; `AES-256-GCM` / `ChaCha20-Poly1305` / `Camellia-256-GCM` for AEAD) and confirm no classical-only KEM co-wrapping exists on any envelope.
2. **Stage New Key Version**: Generate key version `K(n+1)` inside KMS/HSM with identical role binding and record its key identifier and creation timestamp in the repository [[term:cbom]].
3. **Enable Dual-Verification Window**: Publish `K(n+1)`'s public verification key (or KEK reference) alongside `K(n)` in verifier trust stores and JWKS / out-of-repository pinned key manifests while continuing to verify existing artifacts signed or wrapped under `K(n)`.
4. **Cut Over New Generation Exclusively to `K(n+1)`**: Switch the active signing/wrapping pointer to `K(n+1)` so 100% of newly generated signatures, tokens, and wrapped DEKs use `K(n+1)`.
5. **Re-Wrap / Expire Legacy Artifacts and Retire `K(n)`**: After the configured dual-acceptance window elapses (or all active DEKs are re-wrapped under `K(n+1)`), remove `K(n)` from active generation, disable or destroy `K(n)` per retention rules, and archive the rotation log in WORM storage.
6. **Public Server TLS Certificates**: Maintain automated ACME issuance targeting **<= {{cert_max_days}} days** certificate lifetime, with TLS 1.3 (`X25519MLKEM768` / `SecP256r1MLKEM768`), Certificate Transparency (CT), and DNS CAA verification on every renewal.

## 2.2 CBOM Drift Detection and Three-Stage Sunset Remediation

Every cryptographic-bearing repository (`sorane-trust`, `sorane-send`, `mikaki`, `sorane-pdf`, `sorane-xml`, `sorane-gov`) maintains a version-controlled CycloneDX 1.6 [[term:cbom]] (`cbom.cdx.json`) validated in CI against actual source coverage (e.g., `checkCbomSourceCoverage` / `npm run bom:check`).

### Handling a CBOM Drift Gate Failure

1. **Triage the Drift Finding**: Inspect the CI diff identifying either (a) an unregistered cryptographic source file, (b) a newly introduced algorithm/OID missing from `cbom.cdx.json`, or (c) an algorithm approaching or past its `target-migration-date`.
2. **Remediate Approved Changes**: If the addition conforms to Appendix B (`pqc-hybrid-2026.12`), update `cbom.cdx.json` with full `cryptoProperties` (`primitive`, `parameterSetIdentifier`, `classicalSecurityLevel`, `nistQuantumSecurityLevel`, and sunset date), re-run the drift gate, and obtain Crypto Owner review.
3. **Reject Unapproved or Downgraded Primitives**: If the drift introduces a prohibited algorithm (MD5, SHA-1, RSA-2048 or smaller, TLS 1.2 without waiver, classical-only KEM co-wrapping, or hardcoded algorithm OIDs in business code), reject the PR and refactor through the cryptographic provider abstraction layer.
4. **Enforce Three-Stage Classical Sunset**:

| Sunset Stage | Scope & Trigger | Operational Enforcement | Classical Deadlines |
| --- | --- | --- | --- |
| **Stage 1: Warn & Inventory** | `target-migration-date` registered in `cbom.cdx.json` | Enumerate all call sites and transitive crates; emit non-blocking CI warnings | Discovery target {{ncsc_discovery_year}} |
| **Stage 2: CI Block New Use** | High-priority migration window | Fail CI on any new code reference or new key generation using the deprecated primitive; temporary exceptions require a `<= {{exception_max_days}}`-day MFA-signed waiver | High-priority target {{ncsc_high_priority_year}} |
| **Stage 3: Runtime Reject** | Sunset deadline reached | Flip profile configuration to reject runtime generation and verification; destroy retired keys | KEM: **{{bsi_kem_sunset}}**; Signatures: **{{bsi_sig_sunset}}** |

## 2.3 Semi-Annual Emergency PQC Profile Switch Drill (`DLV-15`)

Figure 2.1 illustrates the integrated loop connecting zero-downtime key rotation, CI CBOM drift gating, and semi-annual emergency cryptographic failover drills.

```d2 alt="Cryptographic operations diagram connecting KMS/HSM key generation and zero-downtime dual-acceptance rotation with CycloneDX 1.6 CBOM CI drift gates and a semi-annual emergency PQC profile switch drill that fails over from ML-DSA-87 to hash-based SLH-DSA-SHAKE-256f by swapping profile configuration only, then measures cutover, re-signing, and key re-wrapping duration for DLV-15 archival" caption="Figure 2.1 Zero-Downtime Key Rotation, CBOM Drift Remediation, and Emergency PQC Profile Failover Flow"
direction: right

kms: "1. HSM / KMS Key Gen\nRole-Separated Keys\n(enc / sign / wrap)" { shape: cylinder }
rot: "2. Dual-Accept Rotation\nNew Output -> K(n+1)\nVerifier Accepts K(n), K(n+1)"
cbom: "3. CBOM Drift Gate\nCycloneDX 1.6 cbom.cdx.json\n3-Stage Classical Sunset" { shape: cylinder }
drill: "4. Emergency PQC Drill\nSwap Profile ID Only\nML-DSA-87 -> SLH-DSA"
evid: "5. DLV-15 Evidence\nMeasured Cutover Timing\nWORM Archive (3 Years)" { shape: cylinder }

kms -> rot -> cbom -> evid
drill -> rot: "Semi-Annual Failover Test"
drill -> evid: "Record Cutover & Re-Sign Duration"
```

### Emergency Failover Drill Procedure (Semi-Annual)

1. **Scenario Selection**: Alternate each half-year between (a) **Lattice Signature Compromise Simulation** (failing release and manifest signing over from primary `ML-DSA-65`/`ML-DSA-87` to conservative hash-based backup `SLH-DSA-SHAKE-256f`), and (b) **KEM / AEAD Profile Swap** (switching `X-Wing` ↔ `ML-KEM-1024` or `AES-256-GCM` ↔ `ChaCha20-Poly1305` / `Camellia-256-GCM`).
2. **Configuration-Only Cutover**: Execute the switch in an isolated staging environment solely by changing the external profile identifier and out-of-repository verification key bundle—confirming zero business-logic code changes are required (`SEC-PQC-07`).
3. **Verify Downgrade Rejection**: Submit synthetic payloads tagged with the simulated compromised algorithm identifier and confirm verifiers fail closed with explicit algorithm-pin rejection (`SEC-PQC-02`).
4. **Measure & Archive (`DLV-15`)**: Record elapsed minutes for (a) profile deployment, (b) verification key distribution, (c) test artifact re-signing, and (d) DEK re-wrapping. Archive the updated `cbom.cdx.json` snapshot and drill timing report for **{{retention_audit_log_years}} years**.

## 2.4 Quarterly Japanese Public CA and EU LOTL/TSL Verification (`DLV-19`)

Because `sorane-trust` (and downstream `sorane-pdf`, `sorane-xml`, `sorane-gov`, and `mikaki`) bundles public-sector trust anchors, operators MUST execute a quarterly verification and public disclosure procedure covering both Japanese public CAs and European Union trusted lists.

### Covered Trust Anchor Sets

- **Japanese Public CAs**:
  - **GPKI** (Government Public Key Infrastructure — Bridge CA and Application CAs)
  - **LGPKI** (Local Government Public Key Infrastructure)
  - **MOJ CRCA** (Ministry of Justice Commercial Registration Certification Authority)
  - **JPKI** (Japanese Public Key Infrastructure — My Number Card signing/authentication CAs)
- **European Union Trusted Lists**:
  - **[[term:lotl]]** (`eu-lotl.xml`) and referenced Member State **TSLs** (ETSI TS 119 612 TLv6) loaded via `sorane-trust` `TrustListPool`.

### Quarterly Verification and Disclosure Checklist

1. **Out-of-Band Retrieval**: Fetch current official CA certificates and the signed EU LOTL pivot/signing certificates directly from authoritative government publication endpoints over verified TLS 1.3.
2. **Cryptographic Fingerprint & Digest Matching**: Compute `SHA-256` and `SHA-384` fingerprints for every CA certificate and LOTL/TSL XML artifact, and compare byte-for-byte against official published fingerprint tables (never trusting unverified mirrors).
3. **Integrity vs. Trust Separation Test**: Run `sorane-trust` verification tests confirming `SignatureCheck` (cryptographic math validity) and `SignerTrust` (certificate path, expiration, CRL/OCSP revocation, and trust-anchor match) remain cleanly separated and fail closed on expired, revoked, or unknown anchors.
4. **Transparent Change Disclosure (`DLV-19`)**: Commit updated anchor manifests via a two-person reviewed PR (Passkey-approved), publish a human- and machine-readable Trust Anchor Verification Record listing verified fingerprints, added/retired CAs, UTC verification timestamp, and reviewer identity, and retain the record for **{{retention_audit_log_years}} years**.

## 2.5 Chapter 2 Normative Requirements

:::requirement{id=OPS-CRYPTO-01 title="Key Usage Separation and Zero-Downtime Dual-Acceptance Rotation" level=MUST status=active basis=SEC-PQC-08 since=2026.12 component=crypto profile=all}
Operational keys MUST be generated in KMS/HSM with immutable usage bindings separating encryption, signing, authentication, and key-wrapping roles, and MUST rotate with zero downtime by restricting new generation exclusively to `K(n+1)` while maintaining a bounded dual-acceptance verifier window.
:::

:::requirement{id=OPS-CRYPTO-02 title="CBOM Drift Gate Enforcement and Three-Stage Classical Sunset Operations" level=MUST status=active basis=SEC-PQC-04 since=2026.12 component=ci-cd profile=all}
Every cryptographic-bearing repository MUST enforce an automated CycloneDX 1.6 CBOM drift gate in CI, block unregistered cryptographic source files or prohibited primitives, and retire classical-only cryptography through Stage 1 (Warn), Stage 2 (CI Block), and Stage 3 (Runtime Reject) by {{bsi_kem_sunset}} (KEM) and {{bsi_sig_sunset}} (signatures).
:::

:::requirement{id=OPS-CRYPTO-03 title="Semi-Annual Emergency PQC Profile Cutover Drill (ML-DSA to SLH-DSA)" level=SHOULD status=active basis=SEC-PQC-03 since=2026.12 component=crypto profile=all}
Security operations SHOULD conduct semi-annual emergency failover drills switching cryptographic profiles (including `ML-DSA-65`/`ML-DSA-87` to backup `SLH-DSA-SHAKE-256f`) solely via profile configuration without business-logic edits, verifying downgrade rejection and archiving measured timings under `DLV-15`.
:::

:::requirement{id=OPS-CRYPTO-04 title="Quarterly Japanese Public CA and EU LOTL/TSL Fingerprint Verification and Disclosure" level=MUST status=active basis=SEC-PQC-05 since=2026.12 component=trust profile=all}
Operators MUST verify official `SHA-256`/`SHA-384` fingerprints and digests of bundled Japanese public CAs (GPKI, LGPKI, MOJ CRCA, JPKI) and EU LOTL/TSL trust lists at least quarterly, validate `SignatureCheck` / `SignerTrust` separation, and publish a transparent Trust Anchor Verification Record (`DLV-19`).
:::
