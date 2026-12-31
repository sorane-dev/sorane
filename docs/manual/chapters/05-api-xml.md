---
title: Chapter 5. XML Auditing, XSLT, Official Document Viewer, and Schemas (sorane-xml & @sorane/xml)
description: Developer reference for sorane-xml v1.3.0 SemVer-protected Rust API, CLI, @sorane/xml Wasm loader, viewer-strict attributes, embed-sdk.mjs postMessage and MessageChannel contract, and all 8 Draft 2020-12 JSON Schemas.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 5. XML Auditing, XSLT, Official Document Viewer, and Schemas (`sorane-xml` & `@sorane/xml`)

:::lead
`sorane-xml` (`v{{xml_version}}`) is a SemVer-protected (`v1.x`), `#![forbid(unsafe_code)]` suite for XML security auditing, [[term:cdr]] disarming, pure-Rust XSLT 1.0 rendering, XMLDSig / [[term:xades]] / ASiC / [[term:pades]] verification, 3D geospatial/PLATEAU inspection, and the zero-upload [[term:strict-csp]] Official Document Viewer (`viewer.html` and `viewer-strict`).
:::

- **Repository**: [sorane-dev/xml]({{org_url}}/xml)
- **Rust API Documentation**: [sorane-xml on docs.rs](https://docs.rs/sorane-xml)
- **npm / WebAssembly Package**: `@sorane/xml`
- **Stability Policy**: [soraneXML v1.0 Stability Policy]({{org_url}}/xml/blob/main/docs/v1-stability-policy.md)

## 5.1 SemVer-Protected Rust API and Cargo Features

Per the v1.0 stability policy, callers should import from the crate root `sorane_xml::*` rather than internal submodules. Extensible enums (`DocKind`, `GovXmlError`, `SecurityFindingCode`, `DisarmProfile`, `PiiKind`, `Scene3d`, etc.) and report/options structs (`GovDocument`, `DisarmOptions`, `XmlSecurityAuditReport`, `ProcessedDocument`, etc.) are marked `#[non_exhaustive]`.

### Key Cargo Features

| Feature | Default | Purpose |
| --- | --- | --- |
| `xslt`, `zip`, `pdf`, `jp-gov`, `jp-trust-anchors` | Yes | Pure-Rust XSLT 1.0 engine, ZIP inspection/CDR, PDF delegation (`sorane-pdf`), Japanese official document formats, and Japanese CA presets. |
| `signature-verification` | No | XMLDSig / [[term:xades]], ASiC-S/ASiC-E, e-Gov ZIP, LOTL→TSL `TrustListPool`, [[term:lote]]/[[term:jades]], and ETSI TS 119 102-2 XML `ValidationReport`. |
| `pdf-signature-verification` | No | Combines `pdf`, `signature-verification`, and `sorane-pdf/pades`. |
| `experimental-pqc` | No | Enables ML-DSA / SLH-DSA verification across XML and PDF via `sorane-trust/experimental-pqc`. |
| `cli` | No | Builds the `sorane-xml` CLI binary. |
| `wasm` / `local-viewer` | No | Builds `@sorane/xml` Wasm bindings and the full offline viewer bundle. |

### Crate-Root Functional Groups

| Area | Representative `sorane_xml::*` Exports |
| --- | --- |
| **Inspection & IR** | `inspect`, `FormatRegistry`, `GovDocument` / `XmlDocument`, `DocKind`, `analyze_ivs_xml`, `extract_font_coverage_xml`, `diff_xml` |
| **Security Audit & CDR** | `audit_xml_security`, `disarm_xml`, `disarm_zip`, `disarm_pdf`, `detect_pii_in_document`, `redact_document` |
| **Pure-Rust XSLT 1.0** | `PureRustXslt1Engine`, `render_xml_with_xsl`, `render_official_package_with_registry`, `SandboxOptions` (external `document()` disabled by default, bounded steps and output size) |
| **Signatures & Trust Pools** | `verify_xml_signatures`, `verify_pdf_signatures`, `TrustListPool`, `build_ltv_upgrade_request`, `LtvEvidenceBundle` |
| **3D Geospatial / PLATEAU** | `Scene3d`, `Terrain3dScene`, `Plateau3dScene`, `build_3d_scene_from_bytes`, `export_3d_obj_from_bytes`, `export_3d_glb_from_bytes`, `build_plateau_3d_scene` |

## 5.2 `sorane-xml` CLI Quick Reference

```sh
# Static XXE, XInclude, Billion Laughs, UTF-7, XSLT, XSW, and ZIP Slip audit
sorane-xml audit untrusted.xml --json

# Inspect official XML, e-Gov ZIP, or PDF into GovDocument JSON or printable HTML
sorane-xml inspect notice.xml --json
sorane-xml inspect package.zip --print-html

# Verify XMLDSig / XAdES / ASiC / PAdES / e-Gov ZIP with LOTL -> TSL or JAdES LoTE
sorane-xml verify signed.xml --lotl eu-lotl.xml --tsl jp-tsl.xml --lotl-anchor lotl.pem --format json
sorane-xml verify ./documents --format sarif
sorane-xml verify signed.xml --format etsi-xml

# Render official ZIP package with local XSL stylesheet into sandboxed HTML
sorane-xml render package.zip --out-dir dist/rendered

# Semantic diff, IVS/font coverage, PII redaction, hash-only LTV request, and format catalog
sorane-xml diff before.xml after.xml --json
sorane-xml font-coverage notice.xml --json
sorane-xml redact notice.xml --mode pseudonymize --json
sorane-xml ltv-request signed.xml
sorane-xml list-formats --json
```

## 5.3 `@sorane/xml` WebAssembly Loader (`loader.mjs` / `loader.d.mts`)

`@sorane/xml` exposes an async ESM loader with `variant: "full" | "compact"`, [[term:sri]] verification (`wasmIntegrity`, `computeBytesSha384Sri`, `verifyBytesSha384`), and pre-compiled `WebAssembly.Module` support:

```ts
import {
  initXml,
  auditXmlSecurityJson,
  disarmDocumentJson,
  processDocumentJson,
  inspectXmlJson,
  verifyXmlSignaturesJson,
  diffXmlJson,
  redactDocumentJson,
  buildLtvUpgradeRequestJson,
} from "@sorane/xml";

await initXml({
  variant: "full",
  wasmUrl: "/assets/sorane_xml_bg.wasm",
  wasmIntegrity: "sha384-<pin-from-release-manifest>",
});

const audit = JSON.parse(await auditXmlSecurityJson(xmlBytes));
const disarmed = JSON.parse(
  await disarmDocumentJson(xmlBytes, {
    disarm: { profile: "gov_document", include_output_base64: true, include_sarif: true },
  }),
);
const processed = JSON.parse(
  await processDocumentJson(xmlBytes, {
    pipeline: { disarm: true, disarm_profile: "ai_ingest", include_markdown: true, include_ir: true },
  }),
);
```

Additional exported loader functions include `inspectXmlMarkdown`, `inspectXmlHtml`, `inspectXmlPrintableHtml`, `inspectXmlSvg`, `inspectXmlWithViewsJson`, `listFormatsJson`, `validateViewJson`, `matchViewsJson`, `renderXmlWithXslJson`, `renderPackageJson`, `extractFontCoverageXmlJson`, `extractFontCoverageHtmlJson`, `inspect3dSceneJson`, `export3dObj`, `export3dGlb`, `inspectPlateau3dSceneJson`, `renderPlateauIsometricSvg`, `exportPlateauGeojson`, `exportPlateauObj`, `exportPlateauGlb`, `auditPdfSecurityJson`, `inspectPdfJson`, `renderPdfPagesSvgJson`, `renderPdfPageSvg`, and `verifyPdfSignaturesJson`.

## 5.4 `viewer-strict` Configuration and `embed-sdk.mjs` Contract

The split [[term:strict-csp]] viewer (`viewer-strict`, zero `'unsafe-inline'`, optional same-origin asset proxies) is configured declaratively on its root container using nine SemVer-protected `data-*` attributes:

| Attribute | Purpose |
| --- | --- |
| `data-viewer-mode` | Operating mode (e.g., standalone offline vs. embedded strict-CSP host). |
| `data-revocation-proxy` | Optional caller-controlled CRL/OCSP fetch proxy URL for online LTV refresh. |
| `data-tsa-proxy` | Optional RFC 3161 TSA proxy URL for hash-only timestamp acquisition. |
| `data-font-bundle` | Same-origin URL to a SHA-384 signed `font-bundle-manifest.schema.json` manifest (co-locating [[term:ivs]] glyphs). |
| `data-font-proxy` | Optional per-page font subsetting proxy endpoint. |
| `data-xsl-catalog` | Same-origin URL to a SHA-384 signed `xsl-catalog-manifest.schema.json` stylesheet catalog. |
| `data-audit-telemetry` | Optional privacy-safe audit telemetry sink URL. |
| `data-ingest-endpoint` | Optional sanitized document handoff endpoint. |
| `data-embed-parent-origin` | Explicit allowed parent origin for sandboxed `<iframe>` `postMessage` and `MessageChannel` binding. |

### `embed-sdk.mjs` `postMessage` and Protocol v2 `MessageChannel` Contract

Parent applications embed `viewer-strict` inside a sandboxed `<iframe>` using `createEmbeddedViewer` from `embed-sdk.mjs`. Protocol v1 uses strict-origin `postMessage`; Protocol v2 upgrades to a dedicated `MessageChannel` bound to a fresh session nonce and SHA-384 Wasm/trust attestation (`EmbeddedViewerAttestation`).

| Direction | Message Constant (`EMBED_MESSAGES`) | Wire Type | Role |
| --- | --- | --- | --- |
| Parent → Viewer | `CONNECT` | `sorane:connect` | Upgrades to Protocol v2 dedicated `MessageChannel` with session nonce. |
| Parent → Viewer | `LOAD` | `sorane:load` | Transfers raw XML, ZIP, or PDF bytes (`ArrayBuffer`) into the sandboxed viewer. |
| Parent → Viewer | `SELECT_DOCUMENT` | `sorane:select-document` | Selects a specific entry by index or path inside a multi-file package. |
| Parent → Viewer | `DISARM` | `sorane:disarm` | Triggers [[term:cdr]] (`gov_document`, `strict`, or `ai_ingest` profile). |
| Parent → Viewer | `EXPORT_HANDOFF` | `sorane:export-handoff` | Requests a `sorane.handoff.v1` payload separating `trusted_metadata` from `untrusted_content`. |
| Parent → Viewer | `SET_REDACTION` / `PRINT` | `sorane:set-redaction` / `sorane:print` | Toggles PII redaction overlay or opens sanitized print preview. |
| Viewer → Parent | `READY` / `CONNECTED` | `sorane:ready` / `sorane:connected` | Reports viewer protocol capabilities, `wasm_sha384`, and `public_trust_sha384`. |
| Viewer → Parent | `LOADED` / `DISARMED` / `HANDOFF` / `ERROR` | `sorane:loaded`, `sorane:disarmed`, `sorane:handoff`, `sorane:error` | Returns verification summary, CDR hashes, attested `sorane.handoff.v1` bundle, or structured error. |

```ts
import { createEmbeddedViewer } from "@sorane/xml/embed-sdk";

const viewer = createEmbeddedViewer(iframeEl, {
  targetOrigin: "https://viewer.example.org",
  expectedWasmSha384: "sha384-<expected-viewer-wasm-digest>",
});

await viewer.connectChannel();
const loaded = await viewer.loadBytes(fileBytes, "official-notice.zip");
const handoff = await viewer.exportHandoff({
  disarm_profile: "ai_ingest",
  include_markdown: true,
  redact_pii: "mask",
});
// handoff.trust_boundary === "UNTRUSTED_DOCUMENT_CONTENT"
```

## 5.5 Official Draft 2020-12 JSON Schemas (`sorane-xml` v1.x)

All eight schemas are published with canonical `$id` URLs under `https://sorane.dev/schemas/*.schema.json` and enforced by CI contract tests (`json_schema_contracts.rs` and `scripts/test-schemas.mjs`):

| Schema Filename | Canonical `$id` URL | Contract Scope |
| --- | --- | --- |
| `gov-document.schema.json` | [gov-document.schema.json]({{site_url}}/schemas/gov-document.schema.json) | Unified `GovDocument` structured IR emitted by `inspect` and `process_document`. |
| `verification-report.schema.json` | [verification-report.schema.json]({{site_url}}/schemas/verification-report.schema.json) | XMLDSig/[[term:xades]], [[term:pades]], and e-Gov ZIP cryptographic and PKI verification reports. |
| `ltv-evidence-bundle.schema.json` | [ltv-evidence-bundle.schema.json]({{site_url}}/schemas/ltv-evidence-bundle.schema.json) | Hash-only `LtvUpgradeRequest` and offline `LtvEvidenceBundle` v1 format. |
| `cdr-disarm-report.schema.json` | [cdr-disarm-report.schema.json]({{site_url}}/schemas/cdr-disarm-report.schema.json) | Cryptographically bound [[term:cdr]] disarm report (`input_sha256`, `output_sha256`, actions). |
| `semantic-diff.schema.json` | [semantic-diff.schema.json]({{site_url}}/schemas/semantic-diff.schema.json) | Semantic XML diff output emitted by `sorane-xml diff` and `diffXmlJson`. |
| `xsl-catalog-manifest.schema.json` | [xsl-catalog-manifest.schema.json]({{site_url}}/schemas/xsl-catalog-manifest.schema.json) | Same-origin SHA-384 SRI signed XSL and `xml_view` manifest for `viewer-strict`. |
| `font-bundle-manifest.schema.json` | [font-bundle-manifest.schema.json]({{site_url}}/schemas/font-bundle-manifest.schema.json) | Same-origin SHA-384 SRI base-grouped WOFF2 font bundle manifest preserving [[term:ivs]]. |
| `xml-view.schema.json` | [xml-view.schema.json]({{site_url}}/schemas/xml-view.schema.json) | Declarative XML view definition schema (`v1`/`v2`) consumed by `FormatRegistry`. |
