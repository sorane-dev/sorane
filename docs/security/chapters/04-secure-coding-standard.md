---
title: "Chapter 4. Secure Coding Standard"
description: "Defines prohibited coding patterns for memory-safe languages (such as Rust), Wasm/Browser runtimes, and TypeScript/serverless runtimes, along with bounded parsing, CDR sanitization, fuzzing, and formal verification."
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 4. Secure Coding Standard

To preserve design-time trust boundaries reliably at the implementation level, this chapter defines prohibited patterns by language and runtime, common vulnerability mechanisms, recommended implementations, a normative bounded-parsing algorithm, and automated verification gates.

## 4.1 Language- and Runtime-Specific Secure Coding Rules

:::tabs
:::tab[Memory-Safe Languages (Rust, etc.)] active
Core libraries that parse or verify untrusted data MUST be implemented in a memory-safe language (with Rust as the recommended profile, or an equivalent language providing comparable bounds checking and type safety), enforcing panic-free execution, strict [[term:sans-io]] discipline, and zero static-analysis warnings.

**Typical Failure Mode**: Parsing external input with `unwrap()` without validating input length, enabling crashes (DoS) on malformed input; or comparing secret tokens with standard `==`, exposing timing side channels that enable token guessing.

```rust{1-2,13-16} title="crates/core/src/lib.rs"
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NESTING_DEPTH: usize = 128;

/// Verifies a secret capability token in constant time and zeroizes memory on scope exit.
pub fn verify_capability_token(expected: &[u8], provided: &[u8]) -> bool {
    let expected_buf = Zeroizing::new(expected.to_vec());
    if expected_buf.len() != provided.len() {
        return false;
    }
    expected_buf.as_slice().ct_eq(provided).into()
}
```

- **Prohibited**: `unsafe` blocks; `unwrap()`, `expect()`, or `panic!()` in non-test code; implicit calls to `std::fs`, `std::net`, `SystemTime::now()`, or `thread_rng()` inside core libraries.
- **Required**: Type-level separation between signature integrity verification and PKI trust-path validation; fail-closed error handling; explicit `Err` returns when limits are exceeded.
- **ReDoS Prevention**: Regular expressions applied to user-controlled input MUST use a linear-time engine and MUST NOT use backtracking engines supporting backreferences or lookarounds.
:::
:::tab[Wasm & Browser UI]
In-browser Wasm modules and frontend code MUST eliminate DOM sink pollution and CSP violations entirely.

**Typical Failure Mode**: Inserting document metadata or diagnostic messages directly into `innerHTML`, enabling XSS through malicious `<img onerror=...>` payloads.

```ts{3-6,9-12} title="web/src/safe-render.ts"
export function renderSafeFragment(container: HTMLElement, text: string): void {
  // innerHTML, outerHTML, eval, and new Function are strictly prohibited
  const paragraph = document.createElement("p");
  paragraph.textContent = text;
  container.replaceChildren(paragraph);
}

export function isSameOriginHttps(rawUrl: string, baseOrigin: string): boolean {
  const parsed = new URL(rawUrl, baseOrigin);
  return parsed.protocol === "https:" && parsed.origin === baseOrigin;
}
```

- **Prohibited**: `innerHTML`, `outerHTML`, `document.write`, `eval`, `new Function`, inline event handlers (`onclick=`, etc.), and unvalidated `data:` or `javascript:` URLs.
- **Required**: Rendering untrusted HTML inside sandboxed `iframe` elements, loading external JS/Wasm assets with SRI (see Appendix B), and automatically masking secrets in diagnostic and preview output.
:::
:::tab[TypeScript & Serverless Runtimes]
Serverless and edge runtimes—including Cloud Run, Cloud Functions, Cloudflare Workers, and Node.js—MUST enforce path containment, SSRF defense, log redaction, and strict schema validation.

**Typical Failure Mode**: Opening files using only `path.join(baseDir, input)`, allowing traversal outside the workspace via `../` or symlinks; or passing a user-supplied URL directly to `fetch()`, allowing access to cloud metadata endpoints (`169.254.169.254` / `metadata.google.internal`).

```ts{1,3-13,15-21} title="service/src/security-guards.ts"
const BLOCKED_HOSTS = new Set(["localhost", "127.0.0.1", "0.0.0.0", "169.254.169.254", "metadata.google.internal"]);

export function assertSafeOutboundUrl(raw: string): URL {
  const url = new URL(raw);
  if (url.protocol !== "https:") {
    throw new Error("outbound request requires https");
  }
  const host = url.hostname.toLowerCase();
  if (BLOCKED_HOSTS.has(host) || host.endsWith(".internal") || host.endsWith(".local")) {
    throw new Error("blocked internal or metadata destination");
  }
  return url;
}

export function redactHeaderValue(name: string, value: string): string {
  const lower = name.toLowerCase();
  if (lower === "authorization" || lower === "cookie" || lower === "x-api-key") {
    return "[REDACTED]";
  }
  return value;
}
```

- **Prohibited**: Unvalidated path concatenation, arbitrary outbound `fetch()` without redirect validation, and logging raw Bearer tokens, cookies, or private keys in structured logs.
- **Required**: Base-directory prefix verification after `fs.realpath` (symlink containment), post-DNS IP range validation (blocking RFC 1918, Loopback, Link-Local, and ULA ranges), and Draft 2020-12 JSON Schema validation for JSON, TOML, and YAML inputs.
:::
:::

## 4.2 Normative Algorithm for Bounded Parsing and CDR Sanitization

The common pipeline and normative algorithm below prevent DoS, XXE, Shadow Attacks, and Zip Slip across XML, PDF, ZIP, Markdown, and regular-expression parsers.

```d2 alt="Bounded parser and CDR sanitization pipeline showing untrusted input passing through budget checks and CDR hazard stripping into a memory-safe Sans-IO core IR and safe downstream output, while limit violations or malformed structures fail closed with explicit errors and anomaly logging" caption="Figure 4.1 Bounded Parser and CDR Sanitization Pipeline"
direction: right

input: "Untrusted Input\nXML / PDF / ZIP / MD\nExternal API Payloads"
gate: "1. Budget Check & CDR Sanitization\nMax Size / Depth / Expansion Ratio\nStrip DTD / XXE / Zip Slip / Scripts"
ir: "2. Type-Safe Core IR\nMemory-Safe & Sans-IO\nNormalized Non-Executable Data"
out: "3. Safe Downstream Output\nRendering / Verification / Export\nPredictable Resource Usage"
fail: "Fail-Closed Rejection\nExplicit Typed Err\nZero Panics / Anomaly Logged"

input -> gate: "Boundary Inspection"
gate -> ir: "Within Budget & Sanitized"
ir -> out: "Emit IR"
gate -> fail: "Limit Exceeded / Malformed"
```

:::algorithm{id=ALGO-BOUNDED-PARSE}
**Inputs**: Untrusted byte sequence `raw` and budget profile `budget` (maximum bytes `max_bytes`, maximum nesting depth `max_depth`, maximum expansion ratio `max_ratio`, maximum evaluation steps `max_steps`).

1. If `len(raw) > budget.max_bytes`, immediately return `Err(InputTooLarge)` prior to parsing.
2. For archive formats (such as ZIP), validate entry count, per-entry uncompressed size, cumulative uncompressed size, and archive nesting depth; immediately reject upon detecting `expanded / compressed > budget.max_ratio`, `..`, absolute paths, or symlinks.
3. For XML inputs, disable DTD processing, XXE, XInclude, and external entity references, and abort upon exceeding `budget.max_depth` (default: 128) or C14N expansion limits (32 MiB per reference / 64 MiB cumulative).
4. For PDF inputs, bound stream decompression size, object count, Form XObject recursion depth, and image dimensions, and classify post-signature incremental updates strictly as `LtvOnly` versus `ContentModified` (Shadow Attack).
5. For regular expressions and DSL evaluation (FEEL / XPath / XSLT), abort execution immediately when step-count or working-memory ceilings are exceeded.
6. Strip active or hazardous constructs and pass only the sanitized internal IR to downstream renderers ([[term:cdr]]).
:::

### Baseline Resource Ceilings

| Target | Input Size Ceiling | Expansion & Structural Ceiling | Prohibited Constructs |
| --- | --- | --- | --- |
| XML parser | 16 MiB (signature verification) | Depth 128 / C14N 32 MiB (64 MiB cumulative) | DTD / XXE / XInclude / external entities |
| ZIP archive | Within declared ceiling | Bounded nesting depth; Zip Slip rejected | Absolute paths, `..`, decompression bombs |
| PDF parser | Bounded | Stream decompression, object count, and recursion limits | Unauthenticated scripts, Shadow Attacks |
| Markdown parser | 1 MiB (preview) | HTML 2 MiB / depth 32 / 1,000 table cells | Raw scripts, unapproved URL schemes |

## 4.3 Verification-Driven Development, Adversarial Fuzzing, and Formal Verification

Deterministic verification gates MUST be placed across every stage from local implementation through CI merge evaluation to stop vulnerabilities before they reach production.

```d2 alt="Shift-left multi-stage verification gate flowing from local implementation and static analysis through adversarial fuzzing and formal verification, SARIF 2.1.0 and CBOM gates, to human-reviewed PR merge and SLSA build handoff, with automatic merge blocking on violations" caption="Figure 4.2 Shift-Left Multi-Stage Verification Gate"
direction: right

dev: "1. Implementation & Static Analysis\nMemory Safety / Type Separation\nZero fmt / clippy / IaC Warnings"
fuzz: "2. Adversarial Fuzz & Formal Proof\nBoundary & Bomb Tests\nInvariants (Lean 4 / TLA+)"
sarif: "3. SARIF 2.1.0 & CBOM Gate\nZero High-Severity Errors\nAutomated Crypto Drift Check"
merge: "4. PR Merge Approval\nHuman Review + Passkey\nHandoff to SLSA Build"
block: "Automated Merge Block\nFix & Add Regression Test"

dev -> fuzz -> sarif -> merge
fuzz -> block: "Crash / Violation"
sarif -> block: "Error / Drift"
block -> dev: "Immediate Remediation"
```

1. **Deterministic Adversarial Fuzzing**: Continuously execute regression suites and fuzz harnesses in CI covering boundary overflows, decompression bombs, and malformed encodings to maintain zero panics, zero infinite loops, and zero memory exhaustion.
2. **Property-Based Testing**: Verify invariants around exact boundary values (`limit - 1`, `limit`, `limit + 1`), invalid UTF-8 byte sequences, control characters, surrogate pairs, and near-limit nesting structures.
3. **Formal Verification**: For critical cryptographic protocols and state-transition models, machine-checked proofs (e.g., Lean 4 or TLA+) SHOULD be used to verify secret non-leakage and absence of downgrade paths.

### 4.3.1 Test-First Design for HITL and External IdP Boundaries (Zero Production Bypass)

High-assurance controls mandated in Chapters 3 and 6—including WebAuthn/Passkey ceremonies, external OIDC/HAIP identity providers (IdPs), device posture checks, human approval or consent prompts, anti-bot challenges, and external identity wallets—introduce Human-in-the-Loop (HITL) boundaries that can easily degrade automated testing into slow manual QA if testability is treated as an afterthought. To preserve both security assurance and machine-speed deployment velocity, implementations MUST follow three rules:

1. **Test-First Substitute Before Feature Merge**: Before implementing or modifying any HITL or external-IdP boundary, authors MUST provide a deterministic, CI-executable test substitute (such as a WebDriver/CDP virtual authenticator, an ephemeral synthetic OIDC issuer with test keys, or a deterministic local policy/wallet emulator) so end-to-end verification executes unattended without human clicks or personal/production IdP accounts.
2. **Zero Production Bypass Invariant**: Substitutes MUST be injected at the protocol, virtual-device, or isolated test-environment layer so that the **exact production cryptographic verification, token validation, and authorization policy code paths** execute unchanged. Production-reachable bypass flags (e.g., `SKIP_AUTH=true`), magic bypass HTTP headers, disabled signature/MFA checks, or hardcoded test credentials are strictly prohibited.
3. **Explicit Qualification Boundary**: Automated E2E runs using virtual authenticators and synthetic IdPs verify protocol correctness, UI flows, authorization invariants, and regressions on every pull request and deployment. They MUST NOT be conflated with real-hardware or live-IdP qualification gates (such as physical AAL3 FIDO2 keys, target-OS WebAuthn PRF support, or live external federation revocation), which remain explicitly scheduled for initial launches and major authentication architecture changes.

```sh title="Standard Local Verification Commands (Rust Profile Example)"
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --test security_and_robustness --test v1_adversarial_fuzz
cargo check --locked --target wasm32-unknown-unknown --lib
```

## 4.4 Static Analysis Gate (SARIF 2.1.0)

All CI pipelines MUST aggregate findings from static analysis, custom security rules, and documentation linters in SARIF 2.1.0 format and automatically block merges whenever any high-severity (`error`) finding is reported.

```sarif preview
{
  "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
  "version": "2.1.0",
  "runs": [
    {
      "tool": {
        "driver": {
          "name": "secstd-security-gate",
          "version": "2026.12",
          "rules": [
            {
              "id": "SEC-GATE-001",
              "name": "ForbidUnsafeCode",
              "shortDescription": { "text": "Core Rust crates must declare #![forbid(unsafe_code)]." },
              "defaultConfiguration": { "level": "error" }
            },
            {
              "id": "SEC-GATE-002",
              "name": "PotentialSecretLeak",
              "shortDescription": { "text": "Hardcoded private keys or tokens must not appear in source or external docs." },
              "defaultConfiguration": { "level": "error" }
            }
          ]
        }
      },
      "results": [
        {
          "ruleId": "SEC-GATE-001",
          "level": "note",
          "message": { "text": "All core crates verified memory-safe invariants with 0 violations." },
          "locations": [
            { "physicalLocation": { "artifactLocation": { "uri": "crates/core/src/lib.rs" } } }
          ]
        }
      ]
    }
  ]
}
```

## 4.5 Chapter 4 Normative Requirements

:::requirement{id=SEC-CODE-01 title="Memory-Safe Languages and Zero Static-Analysis Warnings" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
Core libraries MUST be implemented in a memory-safe language. Where Rust is used, crates MUST declare `#![forbid(unsafe_code)]` and MUST pass `cargo clippy --locked --all-targets -- -D warnings` with zero errors in CI.
:::

:::requirement{id=SEC-CODE-02 title="Panic Avoidance in Non-Test Code" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=rust}
Unhandled panics in non-test code (including `clippy::unwrap_used` and `clippy::expect_used` in Rust) MUST be prohibited, and all boundary overflows, malformed inputs, and parse failures MUST be returned to callers as typed error values.
:::

:::requirement{id=SEC-CODE-03 title="Sans-IO External Injection Architecture" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
Core parsing and verification libraries MUST follow [[term:sans-io]] principles and provide explicit caller-injected interfaces for network I/O, filesystem I/O, current time acquisition, and cryptographic randomness.
:::

:::requirement{id=SEC-CODE-04 title="Parser Budget Ceilings and XXE Rejection" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=xml-pdf profile=all}
All parsers processing untrusted XML, PDF, ZIP, Markdown, or regular expressions MUST enforce explicit ceilings on input byte size, recursion depth, expansion ratio, and execution steps, and MUST reject DTD, XXE, XInclude, and external entity references.
:::

:::requirement{id=SEC-CODE-05 title="Automated Redaction in Logs, Diagnostics, and Previews" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=web profile=all}
Logs, diagnostic outputs, error responses, and preview outputs across frontend and serverless runtimes MUST automatically redact authentication tokens, private keys, API keys, and cookie values, and MUST NOT emit raw secret values.
:::

:::requirement{id=SEC-CODE-06 title="Path Containment and SSRF Guards" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=services profile=all}
All file-path operations MUST perform base-directory prefix verification after canonicalization along with symlink containment, and all outbound URL requests MUST enforce HTTPS while blocking private IP ranges and cloud metadata endpoints (such as `169.254.169.254` and `metadata.google.internal`).
:::

:::requirement{id=SEC-CODE-07 title="Maintenance of Adversarial Regression Tests and Fuzzing" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
Every security boundary covering memory safety, sanitization, signature verification, and [CDR]{.index} disarming MUST include adversarial regression tests or a fuzzing corpus executed on every CI run.
:::

:::requirement{id=SEC-CODE-08 title="Test-First HITL/IdP Substitutes with Zero Production Bypass" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=services profile=all}
Features introducing Human-in-the-Loop (HITL) or external Identity Provider (IdP) boundaries (such as WebAuthn/Passkey ceremonies, OIDC federation, device posture assertions, human approval/consent prompts, or anti-bot challenges) MUST be designed test-first with deterministic, CI-executable substitutes at the protocol or virtual-device layer so automated end-to-end tests execute unattended. Substitutes MUST exercise the exact production verification and authorization code paths and MUST NOT introduce production-reachable bypass flags, disabled signature checks, or hardcoded test credentials. Automated synthetic E2E verification MUST remain explicitly distinguished from real-hardware and live-IdP qualification gates.
:::

## 4.6 Implementation Examples (Sorane Stack)

:::informative[Implementation Example (Non-Normative): Secure Coding Practice in the Sorane Stack]
- **Subordinate Sorane Specifications**: Detailed Sorane-specific engineering practices, language-level rules, and system architecture specifications are maintained in the subordinate normative specifications `SORANE-CODE` (`docs/coding-practice/`) and `SORANE-ARCH` (`docs/architecture/`).
- `sorane-xml` / `sorane-pdf` / `sorane-trust` / `sorane-mark`: All core crates maintain `#![forbid(unsafe_code)]`, Sans-IO external injection, and `wasm32-unknown-unknown` build compatibility.
- `sorane-mark`: Continuously validates adversarial inputs in CI via `tests/v1_adversarial_fuzz.rs` and `tests/security_and_robustness.rs`.
- `mikaki`: Automates Passkey and OIDC browser E2E suites using Playwright with Chromium CDP `WebAuthn.addVirtualAuthenticator` and ephemeral synthetic OIDC IdP harnesses against disposable local `workerd` D1/R2 stores, while tracking real-device PRF and physical authenticator qualification separately.
- `soraneSend`: Supplements implementation testing with Lean 4 formal verification models for core cryptographic protocol state transitions and safety properties.
:::
