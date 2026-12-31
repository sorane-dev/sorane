---
title: Chapter 6. Electronic Filing, e-Tax, and Statute API (sorane-gov)
description: Developer cookbook for sorane-gov v0.1.0 covering Sans-IO e-Gov filing API v2, DataRoot ZIP packaging, pure-Rust XML-DSig signing, e-Tax .xtx and eLTAX envelopes, domain packages, and e-Gov Law API v2.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 6. Electronic Filing, e-Tax, and Statute API (`sorane-gov`)

:::lead
`sorane-gov` (`v{{gov_version}}`) is a standalone clean-room crate inside the `sorane-dev/xml` workspace providing `#![forbid(unsafe_code)]`, [[term:sans-io]], `wasm32-unknown-unknown`-compatible Japanese electronic filing (e-Gov API v2), NTA e-Tax (`.xtx`) and eLTAX envelopes, pure-Rust XML-DSig signing, and e-Gov Law API v2 access with zero downstream `docs` dependencies.
:::

- **Repository**: [sorane-dev/xml (`crates/sorane-gov`)]({{org_url}}/xml/tree/main/crates/sorane-gov)
- **License**: `MIT OR Apache-2.0` · **Core Dependencies**: `miniz_oxide`, `bergshamra-xml`, `bergshamra-c14n`, `roxmltree`, `sha2`

## 6.1 Module Map and Key Re-Exports

| Module | Representative Root Re-Exports | Responsibility |
| --- | --- | --- |
| `http` | `HttpRequest`, `HttpResponse`, `SyncHttpTransport`, `percent_encode_component` | Minimal [[term:sans-io]] HTTP request/response types and caller-injected synchronous transport trait. |
| `client` / `catalog` | `EgovFilingClient`, `EgovApiConfig`, `EgovAuthConfig`, `pkce_s256_challenge`, `build_authorize_url`, `exchange_authorization_code`, `refresh_access_token`, `builtin_procedure_profiles`, `find_procedure_profile`, `search_procedure_profiles` | e-Gov Electronic Filing API v2 client (OAuth 2.0 PKCE S256, submission, status polling, correction notices, official document download) plus 88 built-in procedure profiles. |
| `package` / `zip_writer` | `PackageManifest`, `FormEntry`, `AttachmentEntry`, `BuiltPackage`, `SignatureMode`, `ZipWriter`, `EntryMeta`, `MAX_ZIP_BYTES`, `MAX_SUBDIRECTORIES`, `MAX_FILENAME_WITH_EXT_BYTES` | Deterministic `DataRoot` ZIP packager enforcing UTF-8 filename bit `0x0800`, 100 MiB size cap, and 999-subdirectory limit. |
| `xmldsig_sign` | `XmlSigner`, `sign_enveloped_xml_sha256`, `sign_xml_sha256_with_target` | Pure-Rust Enveloped and `#Id`-targeted XML-DSig (Inclusive C14N + RSA-SHA256), cross-verified against `sorane_xml::verify_xml_signatures`. |
| `skeleton_form` / `xsd` / `preflight` / `mapping` | `DynamicFormSchema`, `FormField`, `fill_skeleton_xml`, `extract_xsd_overrides`, `inspect_submission_file`, `PreflightProfile`, `iso_to_wareki`, `to_full_width`, `infer_vc_claim`, `resolve_claim_value` | Dynamic skeleton XML form IR, XSD constraint extraction, attachment preflight checks, Gregorian-to-Wareki era conversion, full-width conversion, and Verifiable Credential claim mapping. |
| `cals` / `jpo` / `moj` / `pmda` | `CalsDeliveryPackage`, `JpoPatentDraft`, `MojRegistrationDraft`, `EctdSequencePackage`, `FdApplicationDraft` | Domain-specific delivery/filing package builders and preflight validators (CALS/EC, JPO ST.96, MOJ registration, PMDA eCTD). |
| `etax` | `XtxPackage`, `EtaxHeader`, `IncomeTaxDraft`, `ConsumptionTaxDraft`, `CorporateTaxDraft`, `BlueReturnFinancialDraft`, `IncomeExpenseStatementDraft`, `parse_deduction_certificate`, `parse_medical_notice`, `parse_withholding_slip`, `aggregate_deduction_certificates`, `validate_xtx_xml`, `EltaxPackage`, `SalaryPaymentReportDraft`, `LocalCorporateTaxDraft`, `validate_eltax_xml` | NTA e-Tax `.xtx` return builders (`KOA110`, `SHZ010`, `HOZ600`, `KOA210`, `KOA220`), deduction/withholding XML parsers (`TEG800`, medical notices), eLTAX salary/corporate tax builders, and structural validators. |
| `law` | `EGOV_API`, `SearchEgovLawQuery`, `search_egov_law`, `EgovLaw`, `egov_revision_url`, `valid_egov_date` | Sans-IO e-Gov Law API v2 search and historical statute XML retrieval. |

## 6.2 Cookbook: Enveloped and Targeted XML-DSig Signing

Implement the `XmlSigner` trait to delegate RSA-SHA256 signing to a JPKI My Number Card (PC/SC), PKCS#11 HSM, or software test key while `sorane-gov` handles Inclusive C14N and XML-DSig element assembly:

```rust
use sorane_gov::{
    FilingError, XmlSigner, sign_enveloped_xml_sha256, sign_xml_sha256_with_target,
};

struct CardSigner {
    cert_der: Vec<u8>,
}

impl XmlSigner for CardSigner {
    fn sign_rsa_sha256(&self, signed_info_c14n: &[u8]) -> Result<Vec<u8>, FilingError> {
        // Delegate canonicalized <SignedInfo> bytes to JPKI card / PKCS#11 / KMS
        let _ = signed_info_c14n;
        Err(FilingError::Signing("connect hardware signer".into()))
    }

    fn certificate_der(&self) -> &[u8] {
        &self.cert_der
    }
}

fn sign_filing_documents(xml_bytes: &[u8], signer: &CardSigner) -> Result<(Vec<u8>, Vec<u8>), FilingError> {
    // Sign whole document (URI="")
    let enveloped = sign_enveloped_xml_sha256(xml_bytes, signer, Some("Sig1"))?;
    // Sign specific element by Id (URI="#KouseiInfo")
    let targeted = sign_xml_sha256_with_target(xml_bytes, Some("KouseiInfo"), signer, Some("Sig2"))?;
    Ok((enveloped, targeted))
}
```

## 6.3 Cookbook: Building and Preflighting an e-Gov `DataRoot` ZIP

Use `PackageManifest` and `inspect_submission_file` to validate attachments against e-Gov constraints before assembling deterministic ZIP bytes:

```rust
use sorane_gov::{
    AttachmentEntry, FormEntry, PackageManifest, PreflightProfile, SignatureMode,
    find_procedure_profile, inspect_submission_file,
};

fn prepare_egov_submission(
    procedure_id: &str,
    form_xml: Vec<u8>,
    attachment_pdf: Vec<u8>,
) -> Result<Vec<u8>, sorane_gov::FilingError> {
    let _profile = find_procedure_profile(procedure_id);
    let preflight = inspect_submission_file("attachment.pdf", &attachment_pdf, PreflightProfile::Egov);
    if !preflight.passed {
        return Err(sorane_gov::FilingError::Validation("attachment failed preflight".into()));
    }

    let manifest = PackageManifest {
        procedure_id: procedure_id.to_owned(),
        forms: vec![FormEntry {
            filename: "main_form.xml".into(),
            bytes: form_xml,
        }],
        attachments: vec![AttachmentEntry {
            filename: "attachment.pdf".into(),
            bytes: attachment_pdf,
        }],
        signature_mode: SignatureMode::Unsigned,
    };
    let built = manifest.build_zip()?;
    Ok(built.zip_bytes)
}
```

## 6.4 Cookbook: e-Tax `.xtx` Deduction Aggregation and Validation

Parse insurance, donation, medical expense, and withholding XML certificates offline, aggregate totals, build an `.xtx` envelope, and validate structure before signing:

```rust
use sorane_gov::etax::{
    aggregate_deduction_certificates, parse_deduction_certificate, validate_xtx_xml,
};

fn inspect_and_validate_tax_files(
    cert_xmls: &[&[u8]],
    xtx_xml: &[u8],
) -> Result<(), sorane_gov::FilingError> {
    let mut parsed = Vec::new();
    for xml in cert_xmls {
        parsed.push(parse_deduction_certificate(xml)?);
    }
    let aggregated = aggregate_deduction_certificates(&parsed);
    println!("Aggregated deduction certificates: {}", aggregated.certificate_count);

    let report = validate_xtx_xml(xtx_xml);
    if !report.valid {
        return Err(sorane_gov::FilingError::Validation(format!(
            "{} xtx validation issue(s)",
            report.issues.len()
        )));
    }
    Ok(())
}
```

## 6.5 Cookbook: Sans-IO e-Gov Law API v2 Queries

Inject any `SyncHttpTransport` implementation (for example, a native `ureq`/`reqwest` adapter or an offline test fixture harness) to query `https://laws.e-gov.go.jp/api/2` at a specific effective date:

```rust
use sorane_gov::SyncHttpTransport;
use sorane_gov::law::{SearchEgovLawQuery, search_egov_law, valid_egov_date};

fn lookup_statute(
    transport: &dyn SyncHttpTransport,
    as_of: &str,
) -> Result<serde_json::Value, String> {
    if !valid_egov_date(as_of) {
        return Err("as_of must be a valid YYYY-MM-DD date".into());
    }
    search_egov_law(
        transport,
        &SearchEgovLawQuery {
            keyword: "デジタル手続法".into(),
            as_of: as_of.into(),
            limit: Some(10),
            offset: Some(0),
        },
    )
}
```
