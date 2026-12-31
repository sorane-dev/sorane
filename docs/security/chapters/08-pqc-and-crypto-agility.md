---
title: Chapter 8. Cryptographic Agility and Post-Quantum Transition Principles
description: Defines cryptographic abstraction, key usage separation, zero-downtime rotation, emergency cutover drills, three-stage CBOM sunset operations, and normative requirements for rapid response to cryptographic compromise. Specific current algorithms and parameter values are consolidated in Appendix B.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 8. Cryptographic Agility and Post-Quantum Transition Principles

:::lead
Cryptographic compromise can arise not only from the advent of cryptographically relevant quantum computers (CRQCs), but also from novel mathematical breakthroughs against classical primitives or accelerated compute and AI-assisted cryptanalysis. This chapter defines **normative principles, architectural patterns, and operational procedures**. Specific recommended algorithms, key sizes, TLS versions, sunset deadlines, and representative CBOM / CDDL / X.509 samples are consolidated in **Appendix B (Technical Parameter Sheet)**.
:::

## 8.1 Purpose of Cryptographic Agility and the Two Threat Classes (HNDL / TNFL)

- **[[term:hndl]] (Confidentiality and Key Exchange)**: Under [HNDL]{.index}, ciphertext intercepted and recorded today can be decrypted by a future quantum computer. Because past transmissions cannot be re-encrypted retroactively, key exchange (KEM) and long-term data-at-rest encryption take highest priority for migration to hybrid post-quantum schemes.
- **[[term:tnfl]] (Authenticity and Digital Signatures)**: Under [TNFL]{.index}, signature forgery becomes feasible only once a quantum computer exists. Organizations execute a phased transition combining archive timestamp renewal for long-term signatures (CAdES / PAdES / XAdES B-LTA), key rotation, and multi-foundation cryptographic backups.

## 8.2 Four Core Design Principles of Cryptographic Agility

By decoupling algorithm names and key sizes from application code and operating through external profiles (Appendix B) and an abstract provider layer, systems remain capable of rapid algorithm cutover upon compromise without modifying business logic.

```d2 alt="Cryptographic agility architecture diagram showing business applications invoking a unified cryptographic provider abstraction layer configured by Appendix B external profiles to switch hybrid key exchange and multi-foundation signature profiles, while separating signature integrity verification from PKI trust validation" caption="Figure 8.1 Cryptographic Agility Abstraction Architecture (Separation of Principles and Implementation Profiles)"
direction: right

app: "Business App / Protocol Layer\nNo algorithm names or OIDs\nReferences profile IDs only"
provider: "Unified Crypto Provider Abstraction\nPinned key usage & no-downgrade\nNo classical-only co-wrapping"
prof: "Appendix B External Profiles\nCurrent / next-gen algorithm selection\nSunset dates & strength baselines" { shape: cylinder }

suite: "Cryptographic Execution Module\nHybrid post-quantum KEM\nMulti-foundation signatures & AEAD"
sig_int: "Signature Integrity Check\nReturns cryptographic result only\n(Type-level separation)"
pki_trust: "PKI Trust Validation\nCert path & revocation status\nPublic CA / LOTL verification"

app -> provider: "Invoke by profile ID"
prof -> provider: "Inject config / profile"
provider -> suite: "Delegate crypto ops"
suite -> sig_int: "Authenticity & integrity"
suite -> pki_trust: "Trust anchor check"
```

1. **Cryptographic Abstraction Layer and Prohibition of Hardcoding**: Business code and protocol definitions MUST NOT reference concrete algorithm names, key lengths, or OIDs directly; instead, they invoke cryptographic operations through profile identifiers (for example, `pqc-hybrid-2026`) and a unified provider abstraction (such as a core library or [[term:cloud-kms]] wrapper). This minimizes the code surface requiring modification if an algorithm is compromised.
2. **Hybrid-First, Downgrade Rejection, and Prohibition of Co-Wrapping**: Envelopes and transport protocols explicitly pin algorithm identifiers and reject implicit fallback (downgrade) to unknown or deprecated algorithms. Within the same envelope, a Content Encryption Key (CEK) MUST NOT be co-wrapped under both a hybrid post-quantum KEM and a classical-only KEM (because breaking only the weaker classical wrapper nullifies HNDL resistance).
3. **Algorithmic Diversity and Protocol Decoupling**: To prepare for a break in any single mathematical assumption, architectures maintain the ability to switch across distinct mathematical foundations (for example, lattice-based cryptography and hash-based signatures, or symmetric AEAD ciphers with distinct internal constructions) without altering wire formats.
4. **Separation of Signature Integrity Verification from PKI Trust Validation**: Cryptographic signature verification results and certificate-path, revocation, and trust-anchor validation results are separated at the type and API level. Whenever bundled trust anchors such as public CAs or the EU [[term:lotl]]/TSL are updated, operators perform official fingerprint comparison, digest integrity verification, and public change disclosure.

## 8.3 Key Lifecycle, Rotation, and Emergency Cutover Drills

The diagram below illustrates the full key lifecycle—from generation and current operation through zero-downtime dual-verification migration, three-stage sunset deprecation, and cryptographic destruction—together with periodic emergency cutover drills.

```d2 alt="Key lifecycle diagram progressing from HSM/KMS generation and fixed key usage through active profile operation, zero-downtime dual-acceptance migration, CBOM-driven three-stage sunset (warn, CI block, runtime reject), and cryptographic destruction, linked with Crypto-Agility Drills measuring cutover duration" caption="Figure 8.2 Key Lifecycle, Zero-Downtime Rotation, and Three-Stage Sunset"
direction: right

k1: "1. Generate & Bind Usage\nGenerated inside HSM / KMS\nSeparated usage (enc/sign/wrap)"
k2: "2. Active Profile Operation\nRegistered in CBOM ledger\nSingle active key for new outputs"
k3: "3. Zero-Downtime Migration\nNew generation = new key only\nVerifiers = dual old/new accept"
k4: "4. 3-Stage Sunset & Destruction\n(1) Warn → (2) CI block new use\n(3) Runtime reject & destruction proof"

cbom: "CycloneDX 1.6 CBOM\nCI drift gate enforcement\nSunset target-date tracking" { shape: cylinder }
drill: "Emergency Cutover Drill\nCrypto-Agility Drill\nMeasure re-sign / re-encrypt time"

k1 -> k2 -> k3 -> k4
cbom -> k2: "Asset visibility"
cbom -> k4: "Enforce stages 1–3"
drill -> k3: "Semi-annual / annual test"
```

| Control Item | Design and Operational Principle |
| --- | --- |
| **Key Usage Separation** | Do not reuse keys across encryption, signing, authentication, and key-wrapping roles; bind explicit usage constraints (`key_ops` / `KeyUsage`) to each key. |
| **Zero-Downtime Rotation** | During transitions between old and new profiles, restrict **all new generation exclusively to the new key and profile** while providing a dual-verification window on the verifier side that accepts both old and new profiles. |
| **Emergency Cutover Drill (Crypto-Agility Drill)** | Simulate compromise of a specific algorithm in annual or semi-annual drills to empirically measure and verify the time required for profile cutover, re-signing, and re-encryption (or key re-wrapping). |

## 8.4 Cryptographic Asset Management (CBOM) and Three-Stage Sunset Operations

Every repository manages a CycloneDX 1.6 [[term:cbom]] in source control and blocks unregistered cryptographic usage through a CI drift gate. Deprecated algorithms are systematically eliminated across **three stages**:

1. **Stage 1 (Warning and Inventory)**: Set `target-migration-date` in the CBOM, map all call sites and dependencies, and emit warnings.
2. **Stage 2 (Block New Usage)**: Block new code introductions and new key generation for the deprecated algorithm at the CI gate, managing any exceptions solely via time-bounded waivers.
3. **Stage 3 (Runtime Rejection)**: Once the sunset deadline specified in Appendix B is reached, reject runtime generation and acceptance through a profile configuration switch.

```chart alt="Gantt chart of cryptographic agility and international regulatory transition milestones from 2026 to 2035" caption="Figure 8.3 Cryptographic Agility and International Transition Milestones (2026–2035)"
type: gantt
title: Cryptographic Agility & International Regulatory Milestones
tasks:
  - name: "EU CRA Reporting Start → CE Enforcement"
    start: "2026-09-11"
    end: "2027-12-11"
    category: "Regulation"
    progress: 0.35
  - name: "CBOM Inventory & Verification"
    start: "2026-12-01"
    end: "2028-12-31"
    category: "Inventory"
    progress: 0.60
  - name: "Hybrid KEM Transition Complete"
    start: "2026-12-01"
    end: "2031-12-31"
    category: "KEM (HNDL)"
    progress: 0.45
  - name: "Post-Quantum Signature Transition Complete"
    start: "2027-01-01"
    end: "2035-12-31"
    category: "Signature"
    progress: 0.25
```

```adr
title: "ADR-SEC-PQC-01: Five Cryptographic Agility Principles (See Appendix B for Algorithm Selection)"
status: accepted
date: "2026-12-30"
decisions:
  - id: D1
    decision: Hybrid-First & No-Downgrade
    rationale: "Use the Appendix B hybrid post-quantum KEM by default for key exchange, and prohibit co-wrapping the same envelope with a classical-only KEM that undermines HNDL security."
  - id: D2
    decision: Multi-Foundation Backup (Algorithmic Diversity)
    rationale: "Maintain switchable architectures supporting backup signatures based on distinct mathematical foundations and symmetric AEAD ciphers with distinct internal constructions."
  - id: D3
    decision: Cryptographic Abstraction and Profile Switching
    rationale: "Prohibit hardcoding algorithm names in business code so that migration is achieved solely by switching profile identifiers."
  - id: D4
    decision: CBOM-as-Code Three-Stage Sunset
    rationale: "Maintain CycloneDX 1.6 CBOMs across all repositories and block unregistered cryptographic usage through CI drift gates."
  - id: D5
    decision: Separation of Integrity Verification and PKI Trust Validation
    rationale: "Separate signature integrity verification from PKI trust validation and verify official fingerprints whenever trust anchors are updated."
```

## 8.5 Chapter 8 Normative Requirements

:::requirement{id=SEC-PQC-01 title="Hybrid Post-Quantum Key Exchange by Default and Prohibition of Co-Wrapped Classical KEM" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
Newly designed or constructed confidential data encryption and key exchange mechanisms MUST use the hybrid post-quantum KEM specified in Appendix B by default, and MUST NOT co-wrap the same envelope with both a hybrid KEM and a classical-only KEM in a manner that undermines HNDL resistance.
:::

:::requirement{id=SEC-PQC-02 title="Explicit Algorithm Identifier Pinning and Downgrade Rejection" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=core profile=all}
Signing, verification, and key exchange protocols MUST explicitly pin algorithm identifiers and MUST reject implicit fallback (downgrade attacks) to unknown or deprecated algorithms.
:::

:::requirement{id=SEC-PQC-03 title="Maintaining Cutover Readiness for Multi-Foundation Backup Signatures" level=SHOULD status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
Digital signature and release-signing infrastructures requiring long-term trust SHOULD maintain documented cutover procedures to a conservative backup signature scheme grounded in a different mathematical foundation from the primary post-quantum signature algorithm (see Appendix B).
:::

:::requirement{id=SEC-PQC-04 title="Automated CBOM Management and CI Drift Detection Gate Enforcement" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=all}
Every repository handling cryptographic assets MUST maintain a CycloneDX 1.6 [[term:cbom]] under source control, and CI drift detection gates MUST block unregistered cryptographic algorithm usage and unrecorded cryptographic source file additions.
:::

:::requirement{id=SEC-PQC-05 title="Separation of Signature Integrity from PKI Trust Validation and Trust Anchor Verification" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=trust profile=all}
Digital signature verifiers MUST report cryptographic signature integrity checks separately from PKI certificate-path and revocation validation, and operators MUST perform official fingerprint matching and digest verification whenever bundled trust anchors (such as public CAs or the EU [[term:lotl]]/TSL) are updated.
:::

:::requirement{id=SEC-PQC-06 title="Three-Stage Sunset Tracking for Classical-Only Cryptography" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=governance profile=all}
Classical-only cryptographic algorithms slated for migration MUST have a `target-migration-date` recorded in the CBOM (referencing the deadlines in Appendix B) and MUST be tracked to retirement across three stages: warning, CI blocking of new usage, and runtime rejection upon deadline arrival.
:::

:::requirement{id=SEC-PQC-07 title="Cryptographic Abstraction Layer and Prohibition of Hardcoded Algorithm Names" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=core profile=all}
Hardcoding concrete cryptographic algorithm names, key lengths, or OIDs in business logic MUST be prohibited. Cryptographic functionality MUST be invoked through profile identifiers and a cryptographic abstraction layer (such as a [[term:cloud-kms]] wrapper).
:::

:::requirement{id=SEC-PQC-08 title="Key Usage Separation, Zero-Downtime Rotation, and Emergency Cutover Drills" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
Cryptographic keys MUST be separated by usage role, and systems MUST implement zero-downtime key rotation using a dual-verification window during transition periods. Organizations MUST periodically conduct emergency profile cutover drills simulating cryptographic compromise and MUST record the measured cutover duration.
:::

## 8.6 Implementation Example (Sorane Stack)

:::informative[Implementation Example (Informative): Sorane Stack Cryptographic Agility Implementation]
- `soraneSend` operates an early-adopter PoC of `X-Wing`, `ML-KEM-1024`, `ML-DSA-87`, `SLH-DSA`, and `Camellia-256-GCM` alongside a 6,700+-line CBOM drift check (`checkCbomSourceCoverage`).
- `sorane-trust` implements `SignatureCheck` / `SignerTrust` separation and `TrustListPool` (Japanese public CAs and EU LOTL→TSL), while `sorane-mark` provides X.509 PQC OID inspection.
:::
