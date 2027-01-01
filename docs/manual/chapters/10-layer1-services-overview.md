---
title: Chapter 10. Layer 1 Domain Services and Integration Surfaces
description: Integration overview for Layer 1 services sorane-sites, mikaki, soraneSend, and moji, showing how they connect to Layer 0 crates and linking to SORANE-INTEGRATION.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 10. Layer 1 Domain Services and Integration Surfaces

:::lead
Layer 1 services compose Layer 0 pure-Rust and WebAssembly crates into complete publishing, identity, encrypted delivery, and CJK typography platforms. For end-to-end deployment topologies and cross-service runbooks, consult the dedicated [SORANE-INTEGRATION Ecosystem Guide]({{site_url}}/integration/toc.html).
:::

## 10.1 Layer 1 Service Matrix

| Service | Repository | Primary Stack | Integration Surface with Layer 0 & Layer 2 |
| --- | --- | --- | --- |
| **空音 (`sorane-sites`)** | [sorane-dev/sites]({{org_url}}/sites) | TypeScript (`@sorane/cli` `v{{sites_version}}`, Node.js `>=22.18.0`) | OKF v0.3 static site generator (`preset: blog \| okf-site \| gov`), `sorane-mark` native fences, `sorane-typeset` PDF export, `sorane-xml` `viewer-strict` embedding, `sorane-okfc` container packing (`okf/site.okfc`), and `llms.txt` / `catalog.jsonld` / DCAT-AP 3.0.1 outputs. |
| **`mikaki`** | [sorane-dev/mikaki]({{org_url}}/mikaki) | Rust + Cloudflare Workers | Portable WebAuthn / Passkey verifier, shared OIDC Provider (OP), Passkey PRF-encrypted Owner Vault, separately consented AI export workflows, and Passkey human-in-the-loop (HITL) approval gates for `sorane studio`. |
| **`soraneSend`** | [sorane-dev/send]({{org_url}}/send) | Rust & TypeScript (`v{{send_version}}` prototype) | Crypto-agile, capability-based E2EE document delivery (`/api/delivery/v1`), COSE Sign-then-Encrypt (`X-Wing` ML-KEM-768+X25519 / `ML-KEM-1024`, `ML-DSA-65`/`87`), 3-tier `did:jwk` social graph (`Invite`/`Knock`), 3-layer delivery receipt VCs, and Profile E agent delegation (`AgentDelegationCredential`). |
| **`moji`** | [sorane-dev/moji]({{org_url}}/moji) | Rust KAGE Engine + Leptos Wasm + Cloudflare Worker | Bunsen Mincho & Bunsen Gothic variable/static OTC fonts (IPAmj + GJ + JIS X 0213:2004 + `jp90` + backward-compat PUP), Rust KAGE Engine, glyph search & fit-gap audit viewers (`moji.sorane.dev`), and Web KAGE editor (文選箱). |

## 10.2 `sorane-sites` (`@sorane/cli`) Publishing and Verification Surface

Sites keep OKF Markdown under `content/` and configuration in `sorane.yaml`. Key integration commands:

```sh
# Initialize, validate (with optional sorane-mark lint profiles), and build an OKF site
npx @sorane/cli init my-site --preset okf-site
npx @sorane/cli validate --cwd ./my-site --json --mark-lint --mark-lint-profile gov-accessible
npx @sorane/cli build --cwd ./my-site --clean

# Pack an OKFC SQLite + FTS5 knowledge container readable by sorane-okfc
npx @sorane/cli okfc pack --cwd ./my-site --out dist/okf/site.okfc

# Export Markdown or HTML directly to PDF/A-2b + PDF/UA-1 via sorane-typeset
npx @sorane/cli export --format pdf --engine typeset --pdf-standard pdf-a2b-ua1 \
  --cwd ./my-site --file content/index.md --out dist/index.pdf
```

For Cloudflare Pages deployments, `@sorane/core/pages-adapter` exposes RFC 9110 content negotiation (`.md` / `.ai.md` alternates) and a read-only Remote [[term:mcp]] endpoint (`/_mcp`), while strict `_headers` and SHA-256-verified `viewer.html` packaging enforce [[term:strict-csp]].

## 10.3 `mikaki` Passkey, OIDC, and Consent Integration

`mikaki` provides the identity and human-approval plane for Layer 2 (`sorane studio`) and downstream relying parties (RPs):

- **OIDC & WebAuthn**: Standard OpenID Connect authorization flows backed by phishing-resistant Passkey authentication (native public clients and web RPs).
- **Owner Vault & AI Consent**: Encrypted personal records under device-bound Passkey PRF keys, separating work preparation, copy consent, and AI export gates.
- **Current Maturity Note**: `mikaki` is an active development prototype; review [mikaki project status]({{org_url}}/mikaki/blob/main/docs/status.md) before connecting production user accounts.

## 10.4 `soraneSend` Distributed Delivery and Agent Delegation Surface

`soraneSend` exposes a composable protocol starting from **Core** (`/challenge`, `/auth/session`, `/manifests/*`, `/submit`, `/inbox`, `/inbox/ack`, `/blobs/*`) with five optional profiles (**A** Directory, **B** Realtime WebSocket/WebRTC, **C** 3-layer eDelivery Receipt VCs & Threads, **D** OID4VCI/OID4VP authorization, and **E** `AgentDelegationCredential` with `seq++` instant revocation, Passkey HITL `ApprovalAttestation`, and `OrgOpenAuditEntry` v2 hash chains).

Machine-readable protocol contracts are hosted alongside `sorane-mark` and `sorane-xml` schemas at the [Sorane Official Schema Catalog]({{site_url}}/schemas.html):

- [delivery-protocol-v2.schema.json]({{site_url}}/schemas/delivery-protocol-v2.schema.json)
- [delivery-relay-v1.openapi.json]({{site_url}}/schemas/delivery-relay-v1.openapi.json)
- [employment-v1.schema.json]({{site_url}}/schemas/employment-v1.schema.json)

## 10.5 `moji` Typography and Gaiji Integration

`moji` supplies the open Japanese font families (`BunsenMincho-VF.otc`, `BunsenGothic-VF.otc`, `BunsenKAGEMincho-VF.otc`, `BunsenKAGEGothic-VF.otc`) covering administrative standard characters (行政事務標準文字), JIS X 0213:2004 defaults, `GSUB jp90`, and backward-compatible PUP codepoints. Combine `moji` OTC fonts with:

- `sorane-typeset --font-collection` for deterministic Japanese PDF/A-3b + PDF/UA-1 typesetting with Format 14 [[term:ivs]] preservation.
- `sorane-font` for per-page WOFF2 subsetting of web pages containing rare kanji and ruby annotations.
- `sorane-xml` `viewer-strict` (`data-font-bundle`) for SHA-384-verified JIS-tiered font bundles inside official document viewers.

## 10.6 Manual Dogfooding and Site Deployment Pipeline

`scripts/build-manual.sh` in `sorane-dev/sorane` acts as an end-to-end integration smoke test across the publishing stack:

1. `sorane-render --spec-suite` builds multi-chapter [[term:webpub]] HTML, `toc.html`, `publication.json`, `spec-ir.json`, and `llms.txt` using the DADS design system tokens (`dads.yaml`, `dads-tokens.css`).
2. `sorane-render --llms-full-txt` and `--lint-sarif --lint-profile gov-accessible --deny-warnings` emit AI-ready full-text markdown and zero-warning SARIF 2.1.0 accessibility/security diagnostics.
3. `sorane-typeset --webpub --pdf-standard pdf-a3b-ua1` emits deterministic PDF/A-3b + PDF/UA-1 (`sorane-manual.pdf`) with `spec-ir.json` attached as an `/AF` file and Noto CJK font coverage, followed by deterministic EPUB 3.3 (`sorane-manual.epub`).
4. `sorane-dev/sorane.dev` (`scripts/postbuild.mjs`) publishes both English (`/manual/`) and Japanese (`/manual/ja/`) outputs alongside [SORANE-INTEGRATION]({{site_url}}/integration/toc.html), [SORANE-ARCH]({{site_url}}/architecture/toc.html), and [SORANE-SEC-GL]({{site_url}}/security/toc.html).
