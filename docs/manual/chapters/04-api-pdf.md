---
title: Chapter 4. PDF Inspection, Rendering, CDR, and PAdES (sorane-pdf & @sorane/pdf)
description: Developer reference for sorane-pdf v0.2.0 Rust API, CLI subcommands, and @sorane/pdf WebAssembly loader with SHA-384 integrity verification, Strict-CSP SVG rendering, CDR disarming, PDF/A-3 embedding, and PAdES.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 4. PDF Inspection, Rendering, CDR, and PAdES (`sorane-pdf` & `@sorane/pdf`)

:::lead
`sorane-pdf` (`v{{pdf_version}}`) is a clean-room, `#![forbid(unsafe_code)]`, pure-Rust PDF 1.4–2.0 stack unifying metadata & Tagged PDF inspection, [[term:strict-csp]]-safe SVG/HTML rendering, static security auditing, [[term:cdr]] disarming, PDF/A-3 associated file embedding, and [[term:pades]] signing/verification.
:::

- **Repository**: [sorane-dev/pdf]({{org_url}}/pdf)
- **Rust API Documentation**: [sorane-pdf on docs.rs](https://docs.rs/sorane-pdf)
- **npm / WebAssembly Package**: `@sorane/pdf` (`full` and `compact` variants)
- **License**: `MIT OR Apache-2.0` · **Direct Upstream Dependency**: `sorane-trust 0.2.x` (zero dependency on `sorane-xml`)

## 4.1 Cargo Feature Matrix

| Feature | Default | Capabilities Enabled |
| --- | --- | --- |
| `default` (`[]`) | Yes | Bounded PDF inspection (Tagged PDF, XMP, PDF/A conformance, AES-128/AES-256/RC4 decryption, embedded files), Strict-CSP SVG/HTML rendering, static security auditing, [[term:cdr]] (`disarm_pdf`), and PDF/A-3 incremental embedding. |
| `pades` | No | Enables `sorane-trust/verification` for [[term:pades]] B-B / B-T / B-LT / B-LTA signature verification (`verify_pdf_signatures`), 2-phase signing (`prepare_pades_signature`, `sign_pdf_pades`), DSS appending (`append_pdf_dss`), and RFC 3161 document timestamps (`prepare_pdf_doc_timestamp`). |
| `jp-trust-anchors` | No | Enables bundled Japanese public-document CA presets (`GPKI`, `LGPKI`, `MOJ CRCA`, `JPKI`) via `sorane-trust/jp-trust-anchors`. |
| `experimental-pqc` | No | Enables `pades` plus `sorane-trust/experimental-pqc` for ML-DSA / SLH-DSA signature verification. |
| `cli` | No | Builds the `sorane-pdf` CLI binary (enables `pades` and `jp-trust-anchors`). |
| `wasm` / `wasm-full` | No | Builds `wasm-bindgen` bindings for `wasm32-unknown-unknown` (`wasm-full` includes `pades` and `jp-trust-anchors`). |

## 4.2 Rust Library API Reference

All stable Rust entry points are re-exported at the crate root `sorane_pdf::*`:

| Domain | Key Functions and Types | Behavior |
| --- | --- | --- |
| **Inspection** | `inspect_pdf`, `inspect_pdf_with_password`, `PdfInspection`, `PdfAConformance`, `PdfOutlineItem`, `PdfStructureNode`, `PdfEmbeddedFile` | Extracts version, page count, encryption state, XMP/PDF-A conformance, outlines, Tagged PDF `/StructTreeRoot`, reading-order text, embedded `/AF` files, and DSS presence. |
| **Strict-CSP Rendering** | `render_pdf_page_svg`, `render_pdf_page_svg_with_password`, `render_pdf_pages_svg`, `render_pdf_pages_html`, `inspect_and_render_first_page`, `PdfRenderedPage` | Renders CFF 1.0 / CFF2 variable fonts, TrueType, Type 1/3, `JPXDecode`, `JBIG2Decode`, CCITT G4, Adobe-Japan1 CMap, vertical writing, transparency groups, Shading Types 1–7, patterns, and AcroForm widgets with zero inline `style="..."` attributes. |
| **Security Audit** | `audit_pdf_security`, `audit_pdf_security_with_options`, `classify_post_signature_bytes`, `PdfSecurityAuditReport`, `PdfFindingCode`, `PostUpdateKind` | Detects JavaScript, `/OpenAction` / `/AA`, XFA, external URIs, embedded files, and classifies post-signature incremental updates (benign LTV/DSS vs. Shadow Attack tampering). |
| **PDF CDR** | `disarm_pdf`, `PdfDisarmOptions`, `DisarmedPdf`, `PdfDisarmReport`, `PdfDisarmActionKind` | Statically strips active scripts, unsafe actions, launch triggers, and dangerous annotations to reconstruct a clean PDF. |
| **PDF/A-3 Embedding** | `embed_pdf_attachments`, `embed_pdf_xmp`, `embed_pdf_a3_hybrid`, `PdfAttachmentSpec`, `PdfAfRelationship` | Performs incremental updates to embed Factur-X / ZUGFeRD / JP PINT / `spec-ir.json` associated files (`/AF`) and XMP metadata streams. |
| **PAdES Signing & Verification** | `verify_pdf_signatures`, `prepare_pades_signature`, `sign_pdf_pades`, `append_pdf_dss`, `prepare_pdf_doc_timestamp`, `PadesSignOptions`, `PdfVisibleSignature`, `PdfDssData` | Verifies CMS/PAdES byte ranges, revision coverage (`PdfCoverage`), and LTV evidence (`PdfLtvInfo`), or prepares 2-phase signatures and RFC 3161 document timestamps. |

### Rust Cookbook: Audit, Disarm, and Embed a PDF/A-3 Associated File

```rust
use sorane_pdf::{
    PdfAfRelationship, PdfAttachmentSpec, PdfDisarmOptions, audit_pdf_security, disarm_pdf,
    embed_pdf_a3_hybrid,
};

fn sanitize_and_attach_ir(untrusted_pdf: &[u8], spec_ir_json: &[u8]) -> Result<Vec<u8>, sorane_pdf::PdfError> {
    let audit = audit_pdf_security(untrusted_pdf);
    let clean_bytes = if audit.safe {
        untrusted_pdf.to_vec()
    } else {
        disarm_pdf(untrusted_pdf, &PdfDisarmOptions::default())?.pdf_bytes
    };

    let attachment = PdfAttachmentSpec {
        filename: "spec-ir.json".into(),
        mime_type: Some("application/json".into()),
        description: Some("Sorane Specification IR".into()),
        relationship: PdfAfRelationship::Data,
        creation_date_unix: None,
        mod_date_unix: None,
    };
    embed_pdf_a3_hybrid(&clean_bytes, spec_ir_json, &attachment, None)
}
```

## 4.3 Standalone `sorane-pdf` CLI Reference

Install or run with `--features cli`:

```sh
# Inspect structure, Tagged PDF tree, XMP metadata, and embedded files
sorane-pdf inspect document.pdf --password secret --json

# Render page 1 to Strict-CSP SVG or multi-page HTML
sorane-pdf render document.pdf --page 1 --format svg --out page1.svg
sorane-pdf render document.pdf --max-pages 5 --format html --out preview.html

# Static security audit and CDR disarmament
sorane-pdf audit untrusted.pdf --json
sorane-pdf disarm untrusted.pdf --out clean.pdf --strict --json

# Offline PAdES signature verification with Japanese public CA presets or custom roots
sorane-pdf verify signed.pdf --jp-public-preset --json
sorane-pdf verify signed.pdf --trust-anchor root-ca.pem --verification-time 1767139200 --json

# Incremental PDF/A-3 associated file and XMP embedding
sorane-pdf embed base.pdf --out hybrid.pdf \
  --attach spec-ir.json --name spec-ir.json --mime application/json \
  --relationship data --desc "Specification IR" --xmp metadata.xmp
```

## 4.4 `@sorane/pdf` WebAssembly API and SHA-384 Integrity

The ESM loader (`loader.mjs` / `loader.d.mts`) supports both `"full"` (with PAdES + Japanese CA presets) and `"compact"` Wasm bundles, enforcing [[term:sri]] verification before instantiating WebAssembly bytes.

### Initialization Options and Integrity Helpers

```ts
export interface InitPdfOptions {
  variant?: "full" | "compact";
  moduleUrl?: string | URL;
  wasmUrl?: string | URL;
  wasmBytes?: BufferSource;
  wasmModule?: WebAssembly.Module;
  wasmIntegrity?: string; // e.g. "sha384-..."
}

export function computeBytesSha384Sri(input: ByteInput): Promise<string>;
export function verifyBytesSha384(
  input: ByteInput,
  expectedSri: string,
  label?: string,
): Promise<string>;
export function initPdf(options?: InitPdfOptions): Promise<Record<string, unknown>>;
```

### Browser Cookbook: SRI-Verified Inspection, Rendering, and WebCrypto PAdES Signing

```ts
import {
  initPdf,
  inspectPdf,
  renderPdfPageSvg,
  auditPdfSecurity,
  disarmPdfBytes,
  signPdfPadesWebCrypto,
  appendPdfDss,
  preparePdfDocTimestamp,
  verifyBytesSha384,
} from "@sorane/pdf";

const EXPECTED_WASM_SRI = "sha384-<pin-from-release-manifest>";

// 1. Initialize Wasm with mandatory SHA-384 verification (or pass pre-compiled wasmModule)
await initPdf({
  variant: "full",
  wasmUrl: "/assets/sorane_pdf_bg.wasm",
  wasmIntegrity: EXPECTED_WASM_SRI,
});

// 2. Audit, optionally disarm, inspect, and render page 1 as Strict-CSP SVG
const audit = await auditPdfSecurity(pdfBytes);
const safeBytes = (audit as { safe: boolean }).safe
  ? pdfBytes
  : await disarmPdfBytes(pdfBytes, { disarm: { strict: true } });

const meta = await inspectPdf(safeBytes);
const page1Svg = await renderPdfPageSvg(safeBytes, 1);

// 3. Sign in-browser using a non-exportable WebCrypto CryptoKey (2-phase PAdES)
const signedPdf = await signPdfPadesWebCrypto(safeBytes, {
  privateKey: webCryptoKey,
  signerCertDer,
  chainCertsDer: [intermediateDer],
  hash: "SHA-256",
  signOptions: {
    signer_name: "Alice Example",
    reason: "Approval",
    doc_mdp_permission: 2,
  },
});

// 4. Optional LTV upgrade: append DSS (certs/CRLs/OCSPs) and prepare RFC 3161 DocTimestamp
const ltvPdf = await appendPdfDss(signedPdf, {
  certs: [signerCertDer, intermediateDer],
  crls: [crlDer],
  ocsps: [ocspDer],
});
const docTs = await preparePdfDocTimestamp(ltvPdf, { field_name: "DocTS1" });
const tsaReqDer = docTs.timestampReqDer("sha256");
// Fetch RFC 3161 response from your TSA proxy, then finalize and free handle:
const archivedPdf = docTs.finalize(tsaTokenDer);
docTs.free();
```

Additional exported Wasm helpers include `inspectPdfJson`, `renderPdfPagesSvg`, `renderPdfPagesSvgJson`, `renderPdfPagesHtml`, `auditPdfSecurityJson`, `disarmPdfJson`, `embedPdfAttachment`, `embedPdfXmp`, `embedPdfA3Hybrid`, `trustPresets`, `ecdsaP1363ToDer`, `verifyPdfSignatures`, `verifyPdfSignaturesJson`, and `preparePadesSignature`.
