---
title: Chapter 3. Web, WebAssembly, TypeScript, and Cloudflare Workers Practice
description: Engineering standards for Strict-CSP frontends, Wasm loader synchronization, SRI verification, Cloudflare Workers, D1/R2 authorization atomicity, path confinement, and SSRF defense.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 3. Web, WebAssembly, TypeScript, and Cloudflare Workers Practice

Sorane delivers browser-local viewers, static documentation sites (`sites`, `sorane.dev`), and edge services (`mikaki`, `send`, `sorane studio` Worker) on Cloudflare Pages and Workers. This chapter codifies the defensive patterns required across browser UI, WebAssembly bridges, and TypeScript/Rust Worker runtimes.

## 3.1 Browser UI, Strict-CSP, and DOM Sink Prohibition

1. **Zero Inline Scripts or Styles**: All web applications and viewers MUST ship under [[term:strict-csp]] without `'unsafe-inline'` or `'unsafe-eval'`. Use `'wasm-unsafe-eval'` only on pages that instantiate WebAssembly modules.
2. **Offline / Zero-Upload Enforcement**: Standalone viewers (such as `sorane-xml` `viewer.html` and Mode 1 `sorane studio`) MUST enforce `connect-src 'none'` so client-side document inspection cannot exfiltrate plaintext over the network.
3. **Banned DOM Sinks**: Never assign untrusted data (document text, metadata, filenames, diagnostic messages, URL query parameters) to `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, or `new Function`. Construct nodes with `document.createElement`, `textContent`, and `replaceChildren`.
4. **Sandboxed Preview**: Untrusted HTML output MUST render inside an `<iframe sandbox>` without `allow-same-origin` + `allow-scripts` combined.
5. **Embed PostMessage Validation**: Cross-origin embed bridges (such as `embed-sdk.mjs`) MUST validate `event.origin` against an explicit allowlist before acting on any message and MUST reject `javascript:` or unvalidated `data:` URLs.

## 3.2 WebAssembly Loaders and Artifact Integrity (SRI)

Packages exposing Rust cores to browsers (`@sorane/xml`, `@sorane/pdf`, `@sorane/mark`, `@sorane/typeset`) MUST maintain verifiable loader parity and integrity:

- **Synchronized Loaders**: Keep ESM loader code (`loader.mjs`) and TypeScript declarations (`loader.d.mts`) checked in CI (for example, `scripts/sync-wasm-loaders.mjs --check`).
- **SHA-384 / Cryptographic Integrity**: Verify remote or bundled Wasm binaries, scripts, and viewer HTML against pinned SHA-384 [[term:sri]] hashes or Ed25519/ML-DSA release manifests (`sorane verify-viewer`, `postbuild.mjs` SHA-256 verification).
- **Wasm Memory Isolation**: Bound JS-to-Wasm byte array inputs before copying into linear memory, and return structured JSON error objects rather than letting Wasm traps crash host pages.

## 3.3 Cloudflare Workers, D1/R2 State Atomicity, and Authorization

Lessons proven in `mikaki` and `send` apply across all Sorane edge workers:

```d2 alt="Request entering Worker with authentication, explicit authorization check, transactional D1 mutation with epoch/revocation guard, and redacted structured logging" caption="Figure 3.1 Edge Worker Authorization and State-Transition Guard"
direction: right

req: "Incoming Request\nCookie / DPoP Bearer\nStrict Schema Input"
auth: "1. Auth & Session Guard\nVerify Token/Session\nCheck Account Epoch"
authz: "2. Explicit Authorization\nNamespace / Owner Check\nAuthZEN / Policy Gate"
state: "3. Atomic Persistence\nD1 Conditional SQL Guard\nNo Blind Rust-Type Trust"
resp: "4. Redacted Response & Log\nStrip Tokens & Secrets\nExplicit Error Mapping"

req -> auth -> authz -> state -> resp
```

1. **Never Treat Rust Types Alone as Proof of Database Atomicity**: A Rust authorization check performed before a SQL `UPDATE` or `DELETE` can race with session revocation, account-epoch rotation, or credential deactivation. Bind authorization predicates (`owner_id`, `account_epoch`, `revoked_at IS NULL`) directly into the SQL `WHERE` clause or atomic batch transaction so stale authority fails closed at commit time.
2. **Namespace Isolation**: Never trust client-supplied owner headers, query parameters, or foreign operation receipts. Derive the acting principal exclusively from verified server-side session or DPoP-bound token state.
3. **Explicit Mutation Retries**: Design write endpoints with idempotency keys or operation IDs so retries neither duplicate side effects nor resurrect tombstoned records.
4. **Strict Headers & Cookies**: Apply `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` (or `strict-origin-when-cross-origin`), `frame-ancestors 'none'`, restrictive `Permissions-Policy`, and `__Host-` prefixed `Secure; HttpOnly; SameSite=Lax` (or `Strict`) session cookies.

## 3.4 Path Confinement, SSRF Guards, and Log Redaction

For Node.js scripts, local web servers (`sorane studio`), build tooling, and serverless handlers:

```ts title="Standard TypeScript confinement and redaction guards"
import { realpathSync } from "node:fs";
import { resolve, sep } from "node:path";

export function resolveContainedPath(baseDir: string, userRelPath: string): string {
  const realBase = realpathSync(baseDir);
  const candidate = resolve(realBase, userRelPath);
  const realTarget = realpathSync(candidate);
  if (realTarget !== realBase && !realTarget.startsWith(realBase + sep)) {
    throw new Error("path escapes workspace root");
  }
  return realTarget;
}

const SENSITIVE_HEADERS = new Set([
  "authorization",
  "cookie",
  "set-cookie",
  "x-api-key",
  "proxy-authorization",
]);

export function redactHeader(name: string, value: string): string {
  return SENSITIVE_HEADERS.has(name.toLowerCase()) ? "[REDACTED]" : value;
}
```

- **Path Confinement**: Always canonicalize both base and target via `realpath` (preventing symlink escapes) and confirm prefix containment before reading or writing workspace files.
- **SSRF Defense**: Enforce `https:`, reject `localhost`, loopback, RFC 1918, link-local (`169.254.169.254`), cloud metadata hosts (`metadata.google.internal`), `.internal`/`.local` suffixes, and re-validate every HTTP redirect target and resolved IP address.
- **Subprocess Hygiene**: When invoking external binaries from tooling scripts (as in `mikaki/scripts/check-dependency-advisories.ts`), pass absolute verified executable paths, avoid shell interpolation (`execFile` instead of `exec`), and use a fixed minimal `PATH=/usr/bin:/bin`.
- **Log & Error Redaction**: Never emit Bearer tokens, cookies, signing keys, capability URLs, or raw private payloads to stdout, structured logs, or client error bodies.

## 3.5 Chapter 3 Normative Requirements

:::requirement{id=CODE-WEB-01 title="Strict-CSP and Banned DOM Sinks Across All Web Surfaces" level=MUST status=active basis=SEC-SYS-01 since=2026.12 component=web profile=all}
All Sorane web apps, sites, and viewers MUST enforce Strict-CSP without `unsafe-inline` or `unsafe-eval`, MUST prohibit `innerHTML`/`outerHTML`/`document.write`/`eval`/`new Function` on untrusted data, and MUST enforce `connect-src 'none'` on offline local-first viewers.
:::

:::requirement{id=CODE-WEB-02 title="Cryptographic Verification of Bundled Wasm and Viewer Assets" level=MUST status=active basis=SEC-SC-06 since=2026.12 component=web profile=all}
Browser Wasm loaders and externally fetched viewer bundles MUST enforce pinned SHA-384 SRI or SHA-256/signature verification in build and runtime pipelines, failing closed on any digest mismatch.
:::

:::requirement{id=CODE-WEB-03 title="Atomic Authorization Predicates in Edge Persistence" level=MUST status=active basis=SEC-SYS-09 since=2026.12 component=services profile=all}
Edge Workers mutating or reading owner-scoped state in D1, R2, or KV MUST derive principal identity strictly from verified server-side session or sender-constrained tokens and MUST enforce revocation/epoch and ownership predicates atomically inside persistence queries.
:::

:::requirement{id=CODE-WEB-04 title="Realpath Confinement, SSRF Blocking, and Secret Redaction" level=MUST status=active basis=SEC-CODE-06 since=2026.12 component=services profile=all}
Serverless handlers, local servers, and build scripts MUST enforce symlink-safe path confinement, block private/metadata outbound destinations including redirects, invoke subprocesses without shell interpolation, and redact authentication credentials from all logs and error outputs.
:::
