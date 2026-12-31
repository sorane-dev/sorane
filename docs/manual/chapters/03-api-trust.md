---
title: Chapter 3. Trust and Cryptographic Foundation (sorane-trust & sorane-trust-artifacts)
description: Developer cookbook for sorane-trust v0.2.1 and sorane-trust-artifacts v0.1.0 covering Cargo features, Sans-IO offline PKI, CAdES, JAdES, C2PA, LoTE, PQC, integrity-vs-trust semantics, and cryptographic artifact inspection.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 3. Trust and Cryptographic Foundation (`sorane-trust` & `sorane-trust-artifacts`)

:::lead
`sorane-trust` (`v{{trust_version}}`) and its companion workspace crate `sorane-trust-artifacts` (`v{{trust_artifacts_version}}`) form the zero-XML, zero-PDF, `#![forbid(unsafe_code)]`, [[term:sans-io]] cryptographic foundation shared by `sorane-pdf`, `sorane-xml`, and `sorane-cli`.
:::

- **Repository**: [sorane-dev/trust]({{org_url}}/trust)
- **Rust API Documentation**: [sorane-trust on docs.rs](https://docs.rs/sorane-trust)
- **License**: `MIT OR Apache-2.0` · **Targets**: Native and `wasm32-unknown-unknown`

## 3.1 Cargo Features and Crate Selection

Enable only the features required by your target binary or WebAssembly bundle:

### `sorane-trust` (`v{{trust_version}}`) Features

| Feature | Default | Capabilities Enabled |
| --- | --- | --- |
| `jp-trust-anchors` | Yes | Embeds pinned Japanese public-document CA DER roots and intermediates (GPKI, LGPKI, MOJ CRCA, JPKI), bridgeable into `TrustListPool` via `VerifiedTrustList::from_jp_bundled_presets`. |
| `verification` | No | Enables offline X.509 path and revocation validation (`certval`), CMS / [[term:cades]] verification & signing, RFC 3161 timestamp verification, [[term:jades]] / [[term:lote]] verification, `COSE_Sign1` verification, and eIDAS signature evaluation. |
| `signing` | No | Convenience alias enabling `verification` for detached CMS / [[term:cades]] 2-phase signing. |
| `experimental-pqc` | No | Enables `verification` plus `certval/pqc` for experimental ML-DSA and SLH-DSA signature verification. |

Minimal `Cargo.toml` configuration for full offline verification without default Japanese CA anchors:

```toml
[dependencies]
sorane-trust = { version = "0.2.1", default-features = false, features = ["verification"] }
```

### `sorane-trust-artifacts` (`v{{trust_artifacts_version}}`) Features

| Feature | Default | Modules and Capabilities |
| --- | --- | --- |
| `keys` | Yes | `keys`: offline read-only inspection of JWK / JWKS and OpenSSH public keys & certificates (private/symmetric key fields are redacted during rendering). |
| `attestation` | Yes | `attestation`: offline inspection of Sigstore Bundles (`v0.1`–`v0.3`, `.intoto.jsonl`), DSSE envelopes, and in-toto / SLSA Provenance statements (delegating embedded X.509 parsing to `sorane_trust::parse_x509_der`). |
| `openpgp-sym` | Yes | `openpgp_armor` / `openpgp_sym`: RFC 9580 OpenPGP v6 SKESK + v2 SEIPD (AES-256-GCM AEAD) symmetric encryption/decryption and ASCII Armor packet inspection. |
| `age` | Yes | `age_crypto`: `age-encryption.org/v1` encryption and decryption supporting `age1...` X25519, `ssh-ed25519`, and hybrid post-quantum `age1pq1...` ML-KEM-768 with caller-injected randomness. |

## 3.2 Separating Cryptographic Integrity from Signer Trust

A core security invariant of `sorane-trust` is that **mathematical signature integrity** and **PKI signer trust** are modeled as distinct types in `sorane_trust::validation`:

- **`SignatureCheck`** (`Match`, `Mismatch`, `Unsupported(String)`, `Unavailable(String)`): reports whether the calculated digest and cryptographic signature over the supplied bytes match what the signature claims.
- **`SignerTrust`** (`NotEvaluated`, `PathValidated`, `Rejected`, `Indeterminate`): reports whether the signing certificate chains to an explicitly supplied trust anchor at the caller-supplied evaluation time and satisfies requested revocation checks.
- **`SignatureValidation<'a>`**: carries separate `signer: Option<&'a CertificateValidator>` and `tsa: Option<&'a TimestampValidator>` validators so document-signing CAs and Timestamp Authorities (TSAs) never conflate EKU policies.

Because `SignatureCheck::Match` with `SignerTrust::NotEvaluated` (or `SignerTrust::Indeterminate`) does not prove issuer identity, downstream callers must always evaluate both fields before presenting a signature as trusted.

## 3.3 Core Modules and Re-Exported API Surface

| Module | Representative Root Re-Exports | Purpose |
| --- | --- | --- |
| `x509` / `certificate` | `parse_x509_der`, `parse_x509_base64`, `X509CertSummary`, `parse_qc_statements_from_der`, `parse_semantic_identifier`, `parse_authority_access_from_der` | Bounded (`MAX_CERT_DER_BYTES`) X.509 DER/Base64 decoding, ETSI EN 319 412-5 `QCStatements`, EN 319 412-1 semantic IDs, and AIA/CDP extraction. |
| `pki` / `validation` | `CertificateValidator`, `TimestampValidator`, `CertificateValidationOptions`, `SigningEkuPolicy`, `VerifyOptions`, `SignatureValidation` | Offline path and CRL/OCSP validation supporting large EU TL pools, direct end-entity trust anchors, revocation freshness, and `VerifyOptions::from_trust_list_pool`. |
| `trust_list` / `lote` | `TrustListSnapshot`, `VerifiedTrustList`, `TrustListPool`, `verify_lotl_pivot_chain`, `verify_pinned_der_entries`, `parse_lote_json`, `verify_and_parse_jades_lote` | Format-agnostic ETSI TS 119 612 (TLv6/LOTL) and TS 119 602 (JSON [[term:lote]]) trust pool management. |
| `eidas` / `eudi` / `preflight` | `determine_certificate_qualification`, `evaluate_eidas_signature`, `determine_timestamp_qualification`, `EidasValidationReport`, `CryptoPolicy`, `inspect_eudi_wallet_cert_profile`, `check_signing_preflight` | eIDAS QES/QESeal qualification engine, ETSI EN 319 102-1 IR, EUDI Wallet certificate profile checks (TS 119 412-6), and pre-signing eligibility checks. |
| `cades` / `cms_sign` | `verify_cades_detached`, `CadesLevel`, `CmsSigner`, `prepare_detached_cms`, `PreparedCmsSignature::finalize_cades`, `upgrade_cms_to_cades_lt_lta`, `build_cades_ats_v3_hash_index` | [[term:cades]] Baseline B-B / B-T / B-LT / B-LTA verification, Sans-IO 2-phase signing (compatible with hardware tokens and WebCrypto), and LTV upgrade. |
| `jades` | `parse_compact_jades`, `verify_compact_jades`, `verify_compact_jades_with_validator`, `prepare_compact_jades`, `PreparedCompactJades` | Compact [[term:jades]] Baseline B verification (including `x5c` PKI chain checks) and 2-phase detached/attached signing. |
| `c2pa` / `cose` | `parse_c2pa_trust_list_pem`, `parse_c2pa_trust_list_json`, `load_c2pa_trust_lists_into_pool`, `inspect_c2pa_cert_profile`, `parse_cose_sign1`, `verify_cose_sign1`, `prepare_cose_sign1` | C2PA Content Credentials PKI profile inspection (`SigningEkuPolicy::C2paClaimSigning`) and zero-dependency RFC 9052 `COSE_Sign1` verification & 2-phase building (`x5chain`, `sigTst2`, `rVals`). |
| `timestamp` / `ltv_bundle` | `build_timestamp_req_der`, `verify_timestamp_token`, `LtvEvidenceBundle`, `LtvUpgradeRequest`, `build_ltv_upgrade_request_bytes` | SHA-2 / SHA-3 RFC 3161 timestamp request/token handling and zero-upload hash-only LTV evidence bundles. |

## 3.4 Developer Cookbook Patterns

### Offline PKI Path and Revocation Validation

`CertificateValidator` performs zero outbound HTTP calls. Fetch or bundle trust anchors, intermediate CA certificates, CRLs, and OCSP responses in the caller layer and inject them alongside an explicit UTC evaluation timestamp:

```rust
use sorane_trust::pki::{
    CertificateValidationOptions, CertificateValidator, SigningEkuPolicy,
};

fn build_validator(
    now_unix_secs: u64,
    trust_anchor_ders: Vec<Vec<u8>>,
    crl_ders: Vec<Vec<u8>>,
    ocsp_ders: Vec<Vec<u8>>,
) -> Result<CertificateValidator, sorane_trust::TrustError> {
    let mut opts = CertificateValidationOptions::new(now_unix_secs, trust_anchor_ders);
    opts.crls = crl_ders;
    opts.ocsp_responses = ocsp_ders;
    opts.require_revocation = true;
    opts.eku_policy = SigningEkuPolicy::StrictDocumentSigning;
    CertificateValidator::new(&opts)
}
```

For European eIDAS compliance presets, apply `CertificateValidationOptions::with_eidas_defaults()` or construct `VerifyOptions::from_trust_list_pool(&pool, now_unix_secs)` after validating the LOTL pivot chain (`verify_lotl_pivot_chain`) and child TSL signatures.

### Sans-IO Two-Phase CAdES Signing

To sign with an external HSM, smart card, or browser WebCrypto key without exposing raw private keys to `sorane-trust`:

```rust
use sorane_trust::{
    CmsSignOptions, DigestAlgorithm, SignatureAlgorithm, prepare_detached_cms,
};

fn two_phase_cades_sign<F>(
    payload: &[u8],
    signer_cert_der: &[u8],
    sign_fn: F,
) -> Result<Vec<u8>, sorane_trust::TrustError>
where
    F: FnOnce(&[u8]) -> Vec<u8>,
{
    let mut opts = CmsSignOptions::default();
    opts.digest_algorithm = DigestAlgorithm::Sha256;
    opts.signature_algorithm = SignatureAlgorithm::EcdsaSha256;

    // Phase 1: build DER-encoded SignedAttributes (ESS signing-certificate-v2 + RFC 6211)
    let prepared = prepare_detached_cms(payload, signer_cert_der, &[], &opts)?;
    let sig_bytes = sign_fn(prepared.signed_attrs_der());

    // Phase 2: assemble detached CMS SignedData (optionally attaching RFC 3161 TST)
    prepared.finalize_cades(&sig_bytes, None, None)
}
```

### Offline JAdES LoTE and C2PA `COSE_Sign1` Verification

`sorane-trust` verifies JSON [[term:lote]] payloads signed with Compact [[term:jades]] and C2PA `COSE_Sign1` envelopes using the same `CertificateValidator` abstraction:

```rust
use sorane_trust::{
    TrustListPool, parse_c2pa_trust_list_pem, verify_and_parse_jades_lote_with_validator,
    verify_cose_sign1,
};

// 1. Verify and parse an ETSI TS 119 602 JAdES-signed JSON LoTE
let verified_lote = verify_and_parse_jades_lote_with_validator(
    lote_jws_bytes,
    &lote_validator,
    now_unix_secs,
)?;

// 2. Parse a C2PA trust list PEM bundle and verify a COSE_Sign1 claim envelope
let c2pa_anchors = parse_c2pa_trust_list_pem(c2pa_pem_text)?;
let cose_report = verify_cose_sign1(cose_bytes, external_aad, &c2pa_validator, now_unix_secs)?;
```

### Experimental Post-Quantum Verification (`experimental-pqc`)

Enable `features = ["experimental-pqc"]` to verify ML-DSA and SLH-DSA X.509 certificates and signatures through `certval/pqc`. Because IETF/NIST CMS and X.509 OID registries for post-quantum algorithms continue to finalize, keep `experimental-pqc` opt-in in production deployments and track cryptographic inventories via your CBOM.

### Unified Cryptographic Artifact Inspection (`sorane-trust-artifacts`)

Use `sorane_trust_artifacts::inspect_artifact` to detect and summarize Sigstore bundles, DSSE / SLSA provenance statements, JWK/JWKS sets, and OpenSSH public keys or certificates offline (bounded to `MAX_INPUT_BYTES = 32 MiB`):

```rust
use sorane_trust_artifacts::inspect_artifact;

if let Some(report) = inspect_artifact(raw_bytes)? {
    println!("Detected {} artifact object(s)", report.objects.len());
    for obj in &report.objects {
        println!("- {:?}: {}", obj.kind, obj.title);
    }
}
```
