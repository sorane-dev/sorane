---
title: Appendix B. Technical Parameter Sheet (Current Recommended Profile 2026.12)
description: Consolidates current recommended values for TLS versions, cipher suites, PQC algorithms, sunset deadlines, certificates, HTTP headers, token TTLs, retention periods, parser budgets, and representative CBOM, CDDL, and X.509 samples.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Appendix B. Technical Parameter Sheet (Current Recommended Profile 2026.12)

:::lead
This appendix consolidates concrete technical parameter values for implementing and configuring the principles and normative requirements of the main body under the current recommended profile (`pqc-hybrid-2026.12`). As technology and international standards evolve, this appendix is updated independently without altering the invariant principles in Chapters 1 through 9.
:::

## B.1 TLS and Transport Cryptography Parameters

| Parameter | Current Recommended / Mandatory Setting | Prohibited / Deprecated |
| --- | --- | --- |
| Protocol Version | **TLS 1.3 (RFC 8446) REQUIRED** | TLS 1.2 and earlier (legacy compatibility exceptions require a Waiver), all SSL versions |
| Key Exchange Groups | **`X25519MLKEM768`** / **`SecP256r1MLKEM768`** (hybrid PQC preferred) | Finite-field DH 2048-bit or smaller |
| Cipher Suites | `TLS_AES_256_GCM_SHA384` / `TLS_CHACHA20_POLY1305_SHA256` | CBC, RC4, 3DES, NULL, anonymous ciphers |
| HSTS | `max-age=63072000; includeSubDomains; preload` | Missing HTTPS redirect or short `max-age` |
| Service-to-Service Authentication | mTLS (RFC 8705) or short-lived OIDC | Unauthenticated internal network traffic |

## B.2 Key Exchange / KEM (E2EE / Storage) and Sunset Deadlines

| Use Case | Current Default | Backup / Notes | Classical-Only Sunset Deadline |
| --- | --- | --- | --- |
| E2EE & Data Key Wrapping | **`X-Wing`** (`ML-KEM-768 + X25519 + SHA3-256`) or **`ML-KEM-1024`** (FIPS 203) | Co-resident classical-only KEM wrapping in the same envelope is prohibited | **{{bsi_kem_sunset}}** |
| Agency / Standards Timelines | NSA CNSA 2.0: 2025–2030 / UK NCSC: {{ncsc_high_priority_year}} high-priority migration, {{ncsc_full_pqc_year}} completion | Discovery completion target: {{ncsc_discovery_year}} | — |

## B.3 Digital Signatures, Release Signing, and Code Signing

| Use Case | Current Recommended Value | Multi-Math Backup | Classical-Only Sunset Deadline |
| --- | --- | --- | --- |
| Release & High-Assurance Signing | **`ML-DSA-65`** / **`ML-DSA-87`** (FIPS 204) | **`SLH-DSA-SHAKE-256f`** (FIPS 205) | **{{bsi_sig_sunset}}** |
| Minimum Key Size | ECDSA P-256+ (transitional) / RSA-3072+ (not recommended for new deployments) | Tracked: FN-DSA (FIPS 206) / HQC | New RSA-2048 or smaller prohibited |

## B.4 Symmetric AEAD, Hashing, KDF, and Passwords

| Function | Current Recommended Value | Operational Constraints / Prohibitions |
| --- | --- | --- |
| Symmetric AEAD | `AES-256-GCM` (SPN) / `ChaCha20-Poly1305` (ARX) / `Camellia-256-GCM` (Feistel, CRYPTREC recommended) | 96-bit nonce reuse strictly prohibited; new 128-bit keys deprecated |
| Hash / SRI | `SHA-384` / `SHA-512` / `SHA3-256` / `SHA3-512` (SRI MUST use **`SHA-384` or stronger**) | MD5 and SHA-1 prohibited |
| KDF | `HKDF-SHA-384` / `HKDF-SHA-512` | Raw concatenation or custom hash constructions prohibited |
| Legacy Password Protection | `Argon2id` (migrate new systems to Passkeys) | Plaintext storage or unsalted fast hashes prohibited |

## B.5 Certificates, PKI, and Trust Anchors

| Parameter | Current Recommended Value / Operational Standard |
| --- | --- |
| Public Server Certificate Validity | **Target 47 days or less** (current maximum 90 days; automated renewal via ACME or equivalent REQUIRED) |
| Transparency & Issuance Control | Certificate Transparency (CT) REQUIRED; DNS CAA records configured |
| Trust Anchor Updates | Updates to Japanese public CAs (GPKI / LGPKI / MOJ CRCA / JPKI) and EU LOTL/TSL MUST undergo official fingerprint matching, SHA-256 verification, and change disclosure |

## B.6 HTTP Security Headers and Cookies

| Header / Attribute | Current Recommended Value |
| --- | --- |
| `Content-Security-Policy` | `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'` (offline surfaces MUST add `connect-src 'none'`) |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` or `strict-origin-when-cross-origin` |
| `Permissions-Policy` | Explicitly disable all unneeded device APIs (camera, microphone, geolocation, etc.) |
| Session Cookies | `Secure; HttpOnly; SameSite=Lax/Strict; Path=/` (`__Host-` prefix recommended) |

## B.7 Identity Assurance (IAL/AAL/FAL), Token TTLs, and Operational SLAs

| Item | Current Parameter Value |
| --- | --- |
| Identity Assurance (General Developers) | IAL2 equivalent / AAL2 or higher (synced Passkeys permitted) / FAL2 |
| Identity Assurance (Privileged, Approval, Key Management) | IAL2+ to IAL3 equivalent / **AAL3 (device-bound FIDO2 key)** / FAL3 target |
| Access Token Max TTL | **{{access_token_ttl_minutes}} minutes** (DPoP / mTLS sender-constrained) |
| CI/CD Workload OIDC Max TTL | **{{workload_oidc_ttl_minutes}} minutes** (pinned to repository, branch, and environment claims) |
| AI Isolated-Fork Write Token Max TTL | **{{fork_token_ttl_seconds}} seconds** |
| JIT Privileged Elevation Session | Max **{{jit_session_max_hours}} hours** (idle timeout **{{jit_idle_timeout_minutes}} minutes**) |
| Emergency Offboarding / Inactive Account Freeze | Within **{{offboarding_emergency_minutes}} minutes** (emergency) / freeze after **{{inactive_account_days}} days** of inactivity |
| Dead API Removal / Waiver Maximum Duration | Within **{{dead_api_days}} calendar days** of detection / Waiver max **{{exception_max_days}} calendar days** |
| Vulnerability Remediation MTTR Targets | Critical: **{{critical_mttr_minutes}} minutes** / High: **{{high_mttr_hours}} hours** |

## B.8 Data Retention Periods (TTL) and Parser Budget Limits

| Item | Current Parameter Value |
| --- | --- |
| Client-Side Local Processing (Wasm, etc.) | **0 seconds** (memory released upon tab close) |
| Ephemeral Sessions / AI Isolated Forks | **{{retention_session_hours}} hours** / **{{retention_fork_hours}} hours** |
| Encrypted Relay Temporary Payloads | **{{retention_relay_days}} days** (or immediate upon download completion) + cryptographic erasure |
| Application & WAF Logs / Audit Logs | **{{retention_app_log_days}} days** / **{{retention_audit_log_years}} years** (WORM) |
| XML Parser Budgets | Signature verification 16 MiB / nesting depth 128 / C14N 32 MiB (cumulative 64 MiB) |
| Markdown Parser Budgets | Preview 1 MiB / HTML output 2 MiB / nesting depth 32 / tables 1,000 cells |

## B.9 Representative CBOM Profile (CycloneDX 1.6)

```cyclonedx preview
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.6",
  "version": 1,
  "metadata": {
    "component": {
      "type": "application",
      "name": "secgl-crypto-profile",
      "version": "2026.12"
    }
  },
  "components": [
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:kem:x-wing",
      "name": "X-Wing (ML-KEM-768 + X25519 + SHA3-256)",
      "description": "Default hybrid post-quantum KEM (HNDL mitigation)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "kem",
          "parameterSetIdentifier": "ML-KEM-768+X25519",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 3
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:kem:ml-kem-1024",
      "name": "ML-KEM-1024 (FIPS 203)",
      "description": "High-strength post-quantum KEM aligned with CNSA 2.0",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "kem",
          "parameterSetIdentifier": "1024",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:sig:ml-dsa-87",
      "name": "ML-DSA-87 (FIPS 204)",
      "description": "Post-quantum digital signature for release and high-assurance signing",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "parameterSetIdentifier": "87",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:sig:slh-dsa-shake-256f",
      "name": "SLH-DSA-SHAKE-256f (FIPS 205)",
      "description": "Conservative hash-based backup for lattice signatures",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "parameterSetIdentifier": "SHAKE-256f",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:aes-256-gcm",
      "name": "AES-256-GCM",
      "description": "SPN-based AEAD (quantum-resistant symmetric cipher)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "mode": "gcm",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:chacha20-poly1305",
      "name": "ChaCha20-Poly1305",
      "description": "ARX-based AEAD (non-block-cipher alternative)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:camellia-256-gcm",
      "name": "Camellia-256-GCM",
      "description": "Feistel-based AEAD (CRYPTREC recommended, structural diversity)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "mode": "gcm",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:legacy:ecdh-p256",
      "name": "ECDH-ES-P256 (Legacy Fallback Only)",
      "description": "Migration target (sunset by 2031-12-31; co-resident wrapping prohibited)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "key-agree",
          "curve": "secp256r1",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 0
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:legacy:es256",
      "name": "ECDSA-P256-SHA256 (Legacy Migration Candidate)",
      "description": "Migration target (transition to hybrid/PQC by 2035-12-31)",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "curve": "secp256r1",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 0
        }
      }
    }
  ]
}
```

## B.10 Crypto-Agile Envelope Structure (CDDL Diagram)

```cddl preview layout=diagram alt="CDDL type dependency diagram of a crypto-agile COSE delivery envelope" caption="Figure B.1 Crypto-Agile Envelope CDDL Structure"
crypto-envelope = {
  version: uint,
  profile: tstr,
  kem: kem-wrap,
  aead: aead-block,
  signature: sig-block,
}
kem-wrap = {
  alg: tstr,
  ct: bstr,
}
aead-block = {
  alg: tstr,
  nonce: bstr .size 12,
  ciphertext: bstr,
}
sig-block = {
  alg: tstr,
  kid: bstr,
  value: bstr,
}
```

## B.11 PQC / X.509 Certificate Inspection Sample

```x509 preview
-----BEGIN CERTIFICATE-----
MIHhMIHKoAMCAQICBCAmEicwCwYJYIZIAWUDBAMSMB0xGzAZBgNVBAMMElNvcmFu
ZSBQUUMgUm9vdCBDQTAeFw0yNjAxMDEwMDAwMDBaFw0yNjEyMzEyMzU5NTlaMCAx
HjAcBgNVBAMMFXdhbGxldC5zb3JhbmUuZXhhbXBsZTAbMBMGByqGSM49AgEGCCqG
SM49AwEHAwQABKq7ozIwMDAMBgNVHRMEBTADAQEAMCAGA1UdEQQZMBeCFXdhbGxl
dC5zb3JhbmUuZXhhbXBsZTALBglghkgBZQMEAxIDBQDerb7v
-----END CERTIFICATE-----
```
