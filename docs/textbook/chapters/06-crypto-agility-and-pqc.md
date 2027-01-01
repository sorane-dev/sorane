---
title: Chapter 6. Cryptography, Crypto-Agility, and Post-Quantum (PQC) Migration
description: Modern cryptographic hygiene (AEAD, nonce uniqueness, KDF, CSPRNG), prioritizing HNDL vs. TNFL, four crypto-agility design principles including PQC algorithm diversity (ML-KEM, HQC, ML-DSA, SLH-DSA, FN-DSA, On-Ramp, NIST IR 8547), migrating "untouchable" legacy data structures (irreversible password hashes, fixed-width schemas, blind indexes, long-term signatures), and three-layer CBOM synthesis with three-stage sunsetting.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 6. Cryptography, Crypto-Agility, and Post-Quantum (PQC) Migration

:::lead
[Crypto-agility]{.index term="crypto-agility" sort="crypto-agility"} is not about memorizing quantum-computing math. It is about **engineering software so you can swap cryptographic algorithms safely—without rewriting business code—when primitives break or standards evolve.** This chapter covers modern symmetric hygiene, practical priorities for [post-quantum cryptography]{.index term="post-quantum cryptography (PQC)" sort="post-quantum cryptography"} ([[term:pqc]]), zero-downtime patterns for "untouchable" legacy hashes, fixed-width schemas, search indexes, and long-lived signatures, and three-layer [[term:cbom]] verification.
:::

## 6.1 Incident Scenario: "PQC-Ready" on Paper, Broken in Three Places

An enterprise e-contract platform won a contract requiring a PQC transition roadmap. After six months of engineering, the sales deck proudly read "PQC-Ready." Then a pre-launch third-party audit uncovered three structural flaws:

1. **Dual-wrapped compatibility slot.** To keep old mobile clients working, each envelope stored the content encryption key (CEK) wrapped *twice*—once with hybrid post-quantum [[term:kem]], and once with standalone classical RSA-OAEP. Attackers never need to touch the hybrid slot; cracking the weaker RSA slot yields the exact same plaintext.
2. **Hardcoded algorithm strings in 40+ places.** Years of direct library calls scattered `"RSA-OAEP"`, hash names, and OIDs across microservices, turning any swap into a coordinated rewrite.
3. **Boolean verification API.** `verify_document(doc, sig) -> bool` collapsed cryptographic integrity and PKI trust validation into one boolean, hiding self-signed and expired test certificates even during integration testing.

None of this stemmed from malice—only deadline pressure and backward-compatibility shortcuts that quietly erased both quantum resistance and agility.

## 6.2 Modern Cryptographic Hygiene: AEAD, Nonces, KDFs, and CSPRNGs

Before migrating to PQC, verify your everyday classical primitives. Far more systems break from nonce reuse, unauthenticated modes, weak RNGs, or SHA-256-hashed passwords than from quantum computers.

:::{note} Background Note: Roles of AEAD, Public-Key/KEM, Hash, and KDF
**Symmetric AEAD** encrypts bulk data quickly while detecting tampering. **Public-key / KEM** establishes shared secrets or verifies signatures without pre-shared keys. **Envelope encryption** pairs both (DEK wraps data; KEK/KEM wraps DEK). **Hashes** fingerprint bytes fast; **KDFs** derive safe keys from passwords or shared secrets. Never mix these roles.
:::

### 1. AEAD Only — And Never Reuse a Nonce

Use **[[term:aead]]** (e.g., AES-256-GCM or ChaCha20-Poly1305) combining confidentiality and integrity. Never use ECB or unauthenticated CBC in new designs. Always bind **AD (Associated Data)**—tenant ID, document ID, profile ID—so ciphertext copied between rows fails tag verification:

```rust title="good/aead_envelope.rs"
use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, Nonce,
};

/// Binds ciphertext to tenant, document, and profile context via Associated Data
pub fn seal_document(
    cipher: &Aes256Gcm,
    nonce_bytes: &[u8; 12],
    tenant_id: &str,
    doc_id: &str,
    profile_id: &str,
    plaintext: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let aad = format!("v1|{profile_id}|{tenant_id}|{doc_id}");
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| CryptoError::EncryptionFailed)
}
```

The one unbreakable [AEAD]{.index term="AEAD" sort="aead"} rule: **never reuse a [nonce]{.index term="nonce (uniqueness)" sort="nonce"} under the same key.** One collision in AES-GCM leaks plaintext XORs and authentication subkeys. On distributed replicas or restored snapshots where in-memory counters can repeat, either generate a **fresh DEK per object ([[term:envelope-encryption]])** or use a 192-bit nonce scheme (e.g., XChaCha20-Poly1305) paired with key rotation.

### 2. Never Confuse Hashes With KDFs

Never hash passwords with fast SHA-256 (GPUs crack billions per second). Use memory-hard **[[term:kdf]]** functions such as [Argon2id]{.index term="Argon2id" sort="argon2id"} (or skip passwords entirely with [Passkeys]{.index term="Passkeys (WebAuthn / FIDO2)" sort="passkeys"}). Use **HKDF** with distinct `info` labels for domain separation when deriving subkeys from a high-entropy shared secret.

### 3. CSPRNG Only

Generate session IDs, share tokens, reset codes, keys, and nonces exclusively from OS **[[term:csprng]]** sources (`crypto.getRandomValues()`, `crypto.randomBytes()`, Rust `getrandom`)—never `Math.random()`, timestamps, or sequential IDs.

:::{note} Background Note: Never Roll Your Own Crypto
Security rests on years of public cryptanalysis, not cleverness. Keep concrete algorithm parameters, key lengths, TLS versions, and sunset dates synchronized with Appendix D.2 and current NIST / IETF publications.
:::

## 6.3 Quantum Threat Priorities: HNDL vs. TNFL

| Threat Class | Property Attacked | Practical Priority |
| --- | --- | --- |
| **[[term:hndl]]** (Harvest Now, Decrypt Later) | **Confidentiality** (key exchange & stored ciphertext) | Ciphertext captured *today* can be decrypted later—and cannot be retroactively re-encrypted. Prioritize hybrid PQC KEM for long-lived sensitive data and TLS 1.3 key exchange **first.** |
| **[[term:tnfl]]** (Trust Now, Forge Later) | **Authenticity** (signatures, certificates, code signing) | Forgery only works once CRQCs arrive, *but* PKI, root CAs, embedded devices, and long-term archival formats (B-LTA) take years to migrate. Plan rotation, timestamp re-sealing, and algorithm diversity now. |

Use Mosca's inequality: prioritize systems where *(data confidentiality lifetime + migration time)* threatens to overlap the CRQC horizon, starting with Tier 1 identity and long-term archives.

## 6.4 Four Principles of Crypto-Agility

```d2 alt="Crypto-agility abstraction diagram where business code references only profile IDs, an external profile registry supplies active algorithms and sunset dates, a unified crypto provider enforces key_ops and bans downgrade/dual-wrap, and signature verification returns separate SignatureIntegrity and TrustVerdict types" caption="Figure 6.1 Crypto-agility abstraction separating business logic from algorithm choice"
direction: down

app: "Business App / Protocol Layer\nZero algorithm names or OIDs\nProfile IDs only"
prof: "External Profile Registry\n(Appendix D.2 baselines)\nActive/next suites & sunset dates" { shape: cylinder }
provider: "Unified Crypto Provider\nFixed key_ops per key\nNo downgrade / no dual-wrap"
suite: "Crypto Execution Module\nHybrid PQC KEM\nDiverse signatures & AEAD"
sig_int: "Signature Integrity\nSignatureIntegrity\n(crypto check only)"
pki_trust: "PKI Trust Verdict\nTrustVerdict\n(path, revocation, anchor)"

app -> provider: "Pass profile ID"
prof -> provider: "Inject suite & deadlines"
provider -> suite: "Delegate operation"
suite -> sig_int: "Tamper check"
suite -> pki_trust: "Issuer / trust check"
```

### Principle 1: Abstract Behind Semantic Profile IDs

Ban hardcoded `"X25519"`, `"ML-KEM-768"`, `"RSA-OAEP"`, and OIDs in business logic. Pass semantic IDs like `kem-hybrid-active` or `sig-release-active`, confining algorithm details to a unified provider and [[term:cloud-kms]] wrapper.

### Principle 2: Hybrid (AND) — Never Dual-Wrap (OR) or Silent Downgrade

- **Hybrid PQC (AND)**: combines a classical primitive with a PQC primitive (e.g., [[term:x-wing]]) so attackers must break *both*.
- **Dual-wrap (OR)**: stores the same CEK wrapped under hybrid *and* classical-only slots; attackers break only the weakest slot.

```json title="bad/envelope.json"
{
  "cek_recipients": [
    { "alg": "hybrid-pqc-kem", "wrapped_cek": "..." },
    { "alg": "classical-only-kem", "wrapped_cek": "..." }
  ]
}
```

```json title="good/envelope.json"
{
  "profile_id": "kem-hybrid-active",
  "alg_pinned": true,
  "downgrade_allowed": false,
  "cek_recipients": [
    { "alg": "hybrid-pqc-kem", "wrapped_cek": "..." }
  ]
}
```

Handle old clients using **time-bounded separate protocol versions** retired on a deadline—never by sneaking a weak slot into new envelopes. Reject unknown or deprecated algorithm identifiers fail-closed. Where commercial HSMs, FIPS 140-3 modules, or SDKs lag on hybrid PQC, (1) build the agility abstraction and variable-length self-describing envelopes everywhere now, and (2) apply hybrid PQC to supported TLS and Tier 1/[[term:hndl]] layers while tracking remaining gaps with expiring [[term:waiver]]s.

### Principle 3: Separate Signature Integrity From PKI Trust in Types

Never return a lone `bool`:

```rust title="bad/verify.rs"
// BAD: collapses tampering, expiry, revocation, and trust anchor into one boolean
pub fn verify_document(doc: &[u8], sig: &[u8]) -> bool {
    check_signature(doc, sig)
}
```

```rust title="good/verify.rs"
pub enum SignatureIntegrity {
    Valid,
    InvalidSignature,
    UnsupportedOrDeprecatedAlgorithm,
}

pub enum TrustVerdict {
    TrustedAnchorVerified,
    ExpiredCertificate,
    Revoked,
    UntrustedIssuer,
}

pub struct VerificationReport {
    pub integrity: SignatureIntegrity,
    pub trust: TrustVerdict,
}

/// Sans-IO verifier forcing callers to evaluate both integrity and trust explicitly
pub fn verify_document(doc: &[u8], sig: &[u8], now_unix: u64) -> VerificationReport {
    let _ = (doc, sig, now_unix);
    todo!("Compute cryptographic integrity and PKI path/revocation/anchor trust independently")
}
```

### Principle 4: Algorithmic Diversity & Fixed `key_ops`

Unlike classical RSA/ECDSA, **no single PQC algorithm wins everywhere**—and more standards are coming:

| Algorithm / Standardization | Math Basis | Strengths | Trade-Offs / Limits | Primary Fit |
| --- | --- | --- | --- | --- |
| **ML-KEM (FIPS 203)** | Structured lattice | Fast, balanced (~1 KB key/ciphertext) | Lattice concentration risk | TLS 1.3 & general key exchange |
| **[HQC]{.index term="HQC (code-based KEM)" sort="hqc"}** (selected Mar 2025; standardizing) | Code-based | Independent backup KEM to lattices | Larger keys/ciphertexts than ML-KEM | Lattice fallback & high assurance |
| **ML-DSA (FIPS 204)** | Structured lattice | Fast sign & verify | Multi-KB signatures (~2.4–4.6 KB) | General auth, code signing, certs |
| **SLH-DSA (FIPS 205)** | Stateless hash-based | Minimal hash-only trust assumption | Very large signatures (~8–50 KB), slower sign | Root CAs, B-LTA archives, firmware |
| **[FN-DSA]{.index term="FN-DSA (draft FIPS 206)" sort="fn-dsa"}** (Falcon; drafting FIPS 206) | NTRU lattice | Compact signatures for tight bandwidth | Hard floating-point/side-channel impl; fixed-point work ongoing | DNSSEC, JWT, bandwidth-limited links |
| **NIST Additional Signatures On-Ramp** (Round 3, 9 candidates, May 2026) | Multivariate, isogeny, MPC-in-the-Head, etc. | Non-lattice diversity & tiny signatures (MAYO/UOV/SQIsign/FAEST) | Years of evaluation remain | Future additions (expect ongoing growth) |

**[NIST IR 8547]{.index term="NIST IR 8547 (classical deprecation roadmap)" sort="nist ir 8547"}** (finalized Oct 2026) deprecates classical public-key crypto (RSA/ECDSA/EdDSA) in 2030 and disallows it in 2035. Treat PQC migration **not as a one-time jump to ML-KEM/ML-DSA, but as permanent readiness for evolving, purpose-matched suites.** Always lock `key_ops` per key so signing and encryption keys never cross roles.

## 6.5 Breaking the "Untouchable for Compatibility" Barrier on Legacy Data

The nastiest crypto debt hides in data structures teams fear touching: MD5/SHA-1 password hashes, `CHAR(64)` signature columns, bare SHA-256 search keys, and un-re-signable archived contracts.

### 1. Zero-Downtime Migration of Irreversible Password Hashes

Simple [lazy upgrades]{.index term="lazy upgrade" sort="lazy upgrade"} leave **40–70% of dormant accounts sitting on raw MD5/SHA-1 indefinitely.** Break the deadlock with a **three-stage migration** on self-describing variable-length `TEXT` columns:

```d2 alt="Three-stage password hash migration: raw SHA-1 CHAR(40) wrapped offline in Argon2id(sha1) with KMS pepper eliminating raw hashes immediately, transparent login-time upgrade to pure v2:argon2id, and dormant-account sunset with forced reset and legacy branch deletion" caption="Figure 6.2 Three-stage zero-downtime migration of irreversible password hashes"
direction: down

s0: "Before: Legacy Hash\nCHAR(40) raw SHA-1\nDormant accounts exposed"
s1: "Stage A: Offline Double-Wrap\nVariable TEXT self-describing\nArgon2id(sha1) + KMS pepper"
s2: "Stage B: Lazy Upgrade on Login\nVerify, then atomically rewrite\nas pure v2:argon2id"
s3: "Stage C: Dormant Sunset\nReset / Passkey after deadline\nDelete legacy SHA-1 branch"

s0 -> s1: "Batch convert\n(no plaintext needed)"
s1 -> s2: "Normal login\n(zero user impact)"
s2 -> s3: "Deadline reached\n(e.g., 12–18 months)"
```

1. **Stage A — Offline re-hash wrapping**: compute `Argon2id(new_salt, legacy_sha1_hex)` across *every* row without needing plaintext, wrapped in a [[term:cloud-kms]] **pepper** [[term:aead]] envelope. Raw SHA-1 disappears immediately—even for dormant users.
2. **Stage B — Transparent login-time upgrade**: on valid login, compute pure `v2:argon2id` from the plaintext password and overwrite atomically (nudging Passkey enrollment).
3. **Stage C — Dormant sunset**: after 12–18 months, require reset/Passkey for remaining `v1` accounts and **delete the legacy SHA-1 code path completely.**

```ts title="bad/legacy_password_check.ts"
import { createHash } from "node:crypto";

// BAD: unversioned, non-constant-time, no migration path
export function verifyPassword(inputPassword: string, storedHex: string): boolean {
  const digest = createHash("sha1").update(inputPassword, "utf8").digest("hex");
  return digest === storedHex;
}
```

```ts title="good/agile_password_verifier.ts"
import { createHash } from "node:crypto";

export interface Argon2Service {
  hash(secret: string): Promise<string>; // Returns PHC string "$argon2id$..."
  verify(phcHash: string, secret: string): Promise<boolean>; // Constant-time internally
}

export interface VerifyOutcome {
  ok: boolean;
  upgradedRecord?: string;
  requireReset?: boolean;
}

/** Safely verifies Stage-A v1 wraps and current v2 records, upgrading atomically on login */
export async function verifyAndUpgradePassword(
  inputPassword: string,
  storedRecord: string,
  kdf: Argon2Service,
  legacySunsetReached: boolean,
): Promise<VerifyOutcome> {
  if (storedRecord.startsWith("v2:argon2id$")) {
    const phc = storedRecord.slice("v2:argon2id$".length);
    return { ok: await kdf.verify(phc, inputPassword) };
  }

  if (storedRecord.startsWith("v1:argon2id_over_sha1$")) {
    if (legacySunsetReached) {
      return { ok: false, requireReset: true };
    }
    const phc = storedRecord.slice("v1:argon2id_over_sha1$".length);
    const legacyDigest = createHash("sha1").update(inputPassword, "utf8").digest("hex");
    if (!(await kdf.verify(phc, legacyDigest))) {
      return { ok: false };
    }
    const newPhc = await kdf.hash(inputPassword);
    return { ok: true, upgradedRecord: `v2:argon2id$${newPhc}` };
  }

  // Unknown or raw legacy formats always fail closed
  return { ok: false, requireReset: true };
}
```

### 2. Escaping Fixed-Width Schemas & Wire Formats

Fixed columns (`CHAR(40)`, `CHAR(64)`, `BINARY(64)`) explode when PQC sizes arrive:

| Artifact | Classical Size | Modern / PQC Size | Failure Mode |
| --- | --- | --- | --- |
| Password hash | SHA-1: 20 B (40 hex) | Argon2id PHC: ~100–160 B | Overflows `CHAR(40)`/`CHAR(64)` |
| Digest | SHA-256: 32 B (64 hex) | SHA-384: 48 B (96 hex) | Breaks fixed offsets/columns |
| [[term:kem]] key / ciphertext | X25519: 32 B each | [[term:x-wing]]: 1,216 B / 1,120 B | Breaks fixed binary frames |
| Signature | Ed25519: 64 B | ML-DSA-65: 3,309 B / SLH-DSA: 7,856 B+ | Overflows `BINARY(64)`, cookies, headers |

Store cryptographic artifacts in **bounded variable-length columns (`TEXT`/`BYTEA`/`BLOB`) using self-describing envelopes** (`{ "v": 2, "profile_id": "...", "kid": "...", "nonce": "...", "ct": "..." }`). On size-constrained transports (4 KB cookies, URLs, QR codes), pass only opaque references (e.g., [[term:bff]] session IDs).

### 3. Search Hashes, API Keys, and Blind Indexes

- **API keys / webhook tokens**: format as `sk_live_<key_id>_<secret>`. Index/lookup by the non-secret public `key_id`, and verify `<secret>` via self-describing variable-length hashes/KDFs.
- **Versioned [[term:blind-index]]**: store `(alg_v, kid, tag)` instead of a bare digest. Dual-write `v1` + `v2`, backfill `v2` from [[term:aead]]-encrypted originals, flip reads to `v2`, then drop `v1` and old key `k1`.

### 4. Un-Re-Signable Archives & Audit Logs: Outer Re-Sealing

For historical signed contracts or immutable audit-log chains that cannot be re-signed, apply **outer re-sealing and archive timestamps (RFC 4998 ERS / ETSI CAdES·PAdES·XAdES B-LTA)**: preserve the original bytes, old signature, certificates, and OCSP/CRL evidence completely untouched inside, and seal their Merkle root externally with a stronger hash plus a PQC archive timestamp ([ML-DSA]{.index term="ML-DSA (FIPS 204)" sort="ml-dsa"} / [SLH-DSA]{.index term="SLH-DSA (FIPS 205)" sort="slh-dsa"}) *before* the inner primitive weakens.

| "Untouchable" Area | Blocking Structure | Agile Structure | Zero-Downtime Pattern |
| --- | --- | --- | --- |
| Irreversible password hashes | `CHAR(40)` raw MD5/SHA-1 | Variable `TEXT` self-describing | Offline double-wrap + pepper → login upgrade → sunset |
| Fixed-width columns/frames | `CHAR(64)`, `BINARY(64)`, cookies | Bounded `BYTEA`/`TEXT` envelope | Reference IDs (BFF) + versioned protocol swap |
| Search hashes / indexes | Bare digest in `WHERE` | Public `key_id` / `(alg_v, kid, tag)` | Dual-write → backfill → read flip → drop old |
| Long-lived signatures / logs | Un-re-signable bytes | Inner bundle + Merkle root | RFC 4998 / B-LTA outer re-sealing & PQC anchors |

## 6.6 Zero-Downtime Rollout, Three-Stage CBOM Sunset, and Drills

```d2 alt="Crypto lifecycle from key generation with fixed key_ops through active profile tracked by CycloneDX 1.6 CBOM, zero-downtime dual-verify migration, three-stage sunsetting (warn, block new, deny and shred), and periodic crypto-agility drills" caption="Figure 6.3 Zero-downtime rotation and three-stage CBOM sunset"
direction: down

k1: "1. Generate & Lock key_ops\nInside KMS / HSM"
k2: "2. Active Profile Operation\nRegistered in CBOM"
cbom: "CycloneDX 1.6 CBOM\nCI drift gate blocks unregistered crypto" { shape: cylinder }
k3: "3. Zero-Downtime Migration\nGenerate = new profile only\nVerify = dual-accept old & new"
k4: "4. Three-Stage Sunset\n1) Warn  2) Block New in CI\n3) Runtime Deny & Shred Evidence"
drill: "Crypto-Agility Drill\n(Annual / Semi-Annual)\nMeasure real swap time"

k1 -> k2 -> k3 -> k4
cbom -> k2: "Inventory usage"
cbom -> k4: "Track deadlines"
drill -> k3: "Validate runbook"
```

| Stage | Status | Runtime Behavior | CI Verifier Behavior |
| --- | --- | --- | --- |
| **Stage 1: Warn** | Migration kickoff | Old & new both allowed (usage metered) | Warn on new usage; record `target-migration-date` |
| **Stage 2: Block New** | Late migration | **New writes = new profile only**; reads accept old & new | Fail PRs adding deprecated or unregistered crypto |
| **Stage 3: Deny & Shred** | Sunset reached | Reject old IDs fail-closed (after re-encryption completes) | Block in CI & runtime; destroy old key with audit trail |

### Building Accurate CBOMs — Why Source Scanning Alone Fails

A frequent **[[term:cbom]] anti-pattern** is running a single static source scanner and declaring victory. Four massive crypto layers sit *outside* application source: (1) dynamically linked OS libraries (OpenSSL/BoringSSL/system TLS policies), (2) transitive native FFI/feature-flagged dependencies, (3) infrastructure configs (ALB/Nginx/Envoy ciphers, Cloud KMS/HSM keys, IdP JWT algorithms), and (4) runtime negotiated cipher suites. Build your CycloneDX 1.6 CBOM via **three-layer synthesis**: **(1) build-time source & dependency analysis + (2) IaC/proxy/KMS config inspection + (3) runtime TLS/cert scanning ([[term:asm-cspm]])** (see also Chapter 8.5 for SBOM/CBOM anti-patterns).

### Three Common Practical Questions

1. **Will larger PQC keys/signatures hurt performance?** For typical web APIs and document signing, [ML-KEM]{.index term="ML-KEM (FIPS 203)" sort="ml-kem"} (~1 KB) and ML-DSA (a few KB) fit comfortably within TLS 1.3 and TCP initial windows. Isolate constrained surfaces (cookies, QR codes, IoT) via opaque reference IDs instead of skipping PQC globally.
2. **What if our HSM/KMS lacks PQC support today?** Abstract via profile IDs, inventory everything in CBOM, enable hybrid TLS 1.3 first, and track remaining HSM gaps via expiring [[term:waiver]]s so swapping is painless once vendors ship support.
3. **Will re-encrypting existing data require downtime or huge bills?** Use **lazy re-encryption on read** for hot data and low-priority background jobs for cold data over self-describing [[term:aead]] envelopes.

### Blocking Legacy Crypto AI Loves to Emit

| Verifier / Drill | Defect Caught | Action |
| --- | --- | --- |
| **CBOM drift gate** | Unregistered or deprecated crypto added | Warn (Stage 1) / fail PR (Stage 2+) |
| **Dual-wrap rejection test** | Classical-only + hybrid KEM sharing one envelope | Fail CI unconditionally |
| **Downgrade negative test** | Accepting/falling back on unknown or deprecated alg ID | Must fail closed |
| **Crypto-Agility Drill** | Broken swap procedure or missed SLA | Measure real re-encrypt/re-sign duration |

## 6.7 Design Review & Vendor Acceptance Checklist

- [ ] Is **[[term:aead]]** used with unique nonces and AD binding (tenant/doc/profile), **[[term:kdf]]** (Argon2id/HKDF) for passwords/key derivation, and **[[term:csprng]]** for all secrets?
- [ ] Are **[[term:hndl]]** and **[[term:tnfl]]** prioritized by data lifetime, with zero algorithm names, key sizes, or OIDs hardcoded in business logic?
- [ ] Is hybrid PQC prioritized for Tier 1 / [[term:hndl]] / TLS (tracking HSM/SDK gaps with expiring [[term:waiver]]s), with tests banning **dual-wrap** and **silent downgrade**?
- [ ] Do signature verification APIs separate **`SignatureIntegrity`** from **`TrustVerdict`** in types?
- [ ] Are legacy "untouchable" areas covered by **variable-length self-describing envelopes**, **3-stage password hash migration**, **public `key_id` / versioned [[term:blind-index]]**, and **RFC 4998 / B-LTA outer re-sealing**?
- [ ] Is a **3-layer synthesized CycloneDX 1.6 [[term:cbom]]** wired into CI drift gates, 3-stage sunsetting, annual agility drills, and multi-algorithm PQC extensibility?

:::{tip} Design Exercise 6.1: Spot Five Weak Links in a Hybrid Migration
An e-contract vendor proposes: "(1) Encrypt PDFs with AES-CBC and a fixed key without random IV. (2) Store each CEK wrapped twice—hybrid PQC and legacy RSA. (3) Return `is_valid: boolean` from verification. (4) Swap future algorithms via grep-and-replace. (5) Leave 500k legacy `CHAR(40)` SHA-1 password hashes untouched 'for compatibility.'" Explain **five concrete risks** and design a zero-downtime replacement.
:::

## 6.8 References & Primary Standards

- NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA), HQC (selected KEM), FN-DSA (draft FIPS 206), NISTIR 8610 (Additional Signatures Round 3), NIST IR 8547 (Transition to Post-Quantum Cryptography Standards), NIST SP 800-63B
- IETF `draft-connolly-cfrg-xwing-kem` ([X-Wing]{.index term="X-Wing hybrid KEM" sort="x-wing"}), RFC 9106 (Argon2id), RFC 5869 ([HKDF]{.index term="HKDF" sort="hkdf"}), RFC 4998 (ERS)
- ETSI CAdES / PAdES / XAdES B-LTA & PHC String Format Specification
- CycloneDX 1.6 Specification ([CBOM]{.index term="CBOM (CycloneDX 1.6)" sort="cbom"})
- EU eIDAS / LOTL & Appendix D.2 (Recommended Crypto & PQC Baselines)
