---
title: Chapter 2. Rust Core Implementation Practice
description: Concrete Rust coding standards for Layer 0-2 crates covering memory safety, panic elimination, Sans-IO design, wasm32 compatibility, bounded parsers, cryptographic hygiene, and SemVer-safe public APIs.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 2. Rust Core Implementation Practice

All Layer 0–2 core libraries (`sorane-trust`, `sorane-pdf`, `sorane-xml`, `sorane-gov`, `sorane-mark`, `sorane-typeset`, `sorane-font`, `sorane-okfc`, `sorane-workspace`, `sorane-mcp`, `mikaki` portable crates, `send` crypto crates) follow a unified pure-Rust, [[term:sans-io]], WebAssembly-first engineering baseline.

## 2.1 Crate Root Attributes and Lint Baseline

Every library crate (`src/lib.rs`) MUST declare memory-safety and non-test panic prohibitions at the crate root:

```rust title="crates/example-core/src/lib.rs"
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![deny(rustdoc::broken_intra_doc_links)]
```

- **No `unsafe` in core crates**: If an FFI or platform-bridge crate genuinely requires `unsafe` (for example, mobile C-ABI bindings such as `send-crypto-ffi` or OS keychain adapters), it MUST live in a dedicated thin adapter crate outside the portable core and document every `// SAFETY:` invariant explicitly.
- **No non-test panics**: In addition to `unwrap()` and `expect()`, avoid unchecked slice indexing (`buf[i]`), unchecked arithmetic on untrusted lengths (`len + offset`), and `panic!()`/`unreachable!()` on external input paths. Prefer `.get()`, `checked_add`/`saturating_add`, `try_into()`, and typed `Result<T, E>` returns.
- **Narrow `#[allow(...)]` only**: Never suppress `clippy::all` or `dead_code` crate-wide. Any localized `#[allow(...)]` MUST carry an inline justification comment explaining why the lint does not apply.

## 2.2 Sans-IO and `wasm32-unknown-unknown` Portability

Portable core crates MUST compile cleanly for `--target wasm32-unknown-unknown --lib` and MUST NOT perform implicit ambient I/O.

```d2 alt="Caller adapters for CLI, Browser Wasm, and Cloudflare Worker injecting clock, randomness, storage, and HTTP responses into a pure Sans-IO Rust core crate" caption="Figure 2.1 Sans-IO Dependency Inversion Pattern"
direction: right

cli: "CLI Adapter\nstd::fs / reqwest / SystemTime\nOS Keychain / PC-SC"
wasm: "Browser Wasm Adapter\nOPFS / WebCrypto / SubtleCrypto\nStrict-CSP DOM Bridge"
worker: "Cloudflare Worker Adapter\nD1 / R2 / env.ARTIFACTS\nEdge Fetch & OIDC"
core: "Portable Sans-IO Core Crate\n#![forbid(unsafe_code)]\nPure Byte & State Transitions\nInjected Clock / RNG / Store"

cli -> core: "inject inputs & traits"
wasm -> core: "inject inputs & traits"
worker -> core: "inject inputs & traits"
```

1. **Inject Time**: Accept explicit `now_unix_secs: i64` or a `Clock` trait parameter instead of calling `SystemTime::now()` or `Utc::now()` inside core verification logic. This guarantees deterministic unit tests and reproducible historical certificate/signature validation.
2. **Inject Randomness**: Accept `&mut impl CryptoRngCore` (or caller-provided nonce/entropy) rather than reading OS entropy directly inside portable state machines.
3. **Inject Network & Storage**: Return explicit outbound request descriptors (for example, `LtvUpgradeRequest` or `WorkspaceBackend` trait operations) so callers—native CLI, browser Wasm, or Cloudflare Worker—enforce SSRF, proxy, and offline (`connect-src 'none'`) policies at the edge.
4. **Feature Gate Native Dependencies**: Keep `tokio`, `reqwest`, `std::fs`, or native CLI parsing (`clap`) behind optional features (e.g., `cli`, `native-io`) or separate binary crates (`*-cli`, `*-worker`).

## 2.3 Bounded Parsing, CDR, and Arithmetic Safety

Every public function accepting untrusted bytes (`&[u8]`, `&str`) MUST enforce an explicit `Budget` or `Options` structure before allocating memory or recursing:

```rust title="Standard bounded parser options pattern"
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ParseBudget {
    pub max_input_bytes: usize,
    pub max_nesting_depth: usize,
    pub max_expanded_bytes: usize,
    pub max_expansion_ratio: usize,
    pub max_steps: usize,
}

impl Default for ParseBudget {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_nesting_depth: 128,
            max_expanded_bytes: 64 * 1024 * 1024,
            max_expansion_ratio: 100,
            max_steps: 1_000_000,
        }
    }
}
```

- **Pre-allocation checks**: Reject `raw.len() > budget.max_input_bytes` before parsing or decompression. Never trust archive or header-declared uncompressed lengths without streaming bounds checks (`take(limit)`).
- **ZIP and Archive Safety**: Reject absolute paths, drive prefixes, `..` traversal segments, NUL bytes, symlinks, excessive entry counts, and compression bombs (`expanded / compressed > max_ratio`).
- **XML Safety**: Disable DTD processing, external entities (XXE), and XInclude unconditionally. Cap canonicalization (C14N) expansion and XPath/XSLT execution steps.
- **PDF Safety**: Cap stream inflation, object counts, Form XObject recursion depth, and decoded image dimensions. Classify post-signature incremental updates strictly into `LtvOnly` versus `ContentModified` (Shadow Attack defense).
- **Linear-Time Regular Expressions**: Use linear-time engines (`regex` crate) on untrusted strings; never introduce backtracking regex engines with lookaround or backreferences on untrusted input.

## 2.4 Cryptographic & Secret Handling Hygiene

1. **No Custom Primitives**: Use audited, maintained RustCrypto / PQClean / standard crates. Never invent custom ciphers, modes, MAC constructions, or hand-rolled padding checks.
2. **Constant-Time Comparisons & Zeroization**: Compare secrets, MACs, capability tokens, and digests with `subtle::ConstantTimeEq`. Wrap secret key material in `zeroize::Zeroizing<T>` and omit secret fields from `Debug`, `Display`, and `Serialize` implementations.
3. **Separate Cryptographic Integrity from Trust Validation**: Mirror `sorane-trust` and `sorane-xml` by modeling cryptographic signature verification (`SignatureCheck`) separately from PKI certificate path and revocation trust (`SignerTrust`, `CertificatePathStatus`, `RevocationStatus`). A mathematically valid signature from an untrusted or revoked key MUST NOT be collapsed into a single boolean `valid: true`.
4. **Crypto-Agility Abstraction**: Reference algorithms through profile identifiers or enums rather than scattering hardcoded OIDs or cipher names across application logic (`SEC-PQC-07`).

## 2.5 Error Design, `#[non_exhaustive]`, and SemVer Discipline

Drawing directly from `sorane-xml` and `sorane-mark` v1 stability policies:

- **Typed Errors**: Use structured `thiserror` error enums in libraries (`XmlError`, `PdfError`, `TrustError`). Reserve `anyhow` strictly for top-level binary entrypoints (`sorane-cli`).
- **`#[non_exhaustive]` on Public Extensible Types**: Mark public error enums, finding/status enums, options structs, and report structs `#[non_exhaustive]` so adding new variants or optional fields in minor `1.x` releases never breaks downstream callers.
- **Stable Serialization Names**: Enum `as_str()` methods MUST match `serde` JSON wire values and Draft 2020-12 JSON Schemas.
- **Deterministic Outputs**: Avoid iterating `HashMap` or `HashSet` directly when generating HTML, SVG, PDF, EPUB, JSON reports, or manifests. Use `BTreeMap` / `BTreeSet` or explicit sorting so builds are byte-for-byte reproducible.

## 2.6 Chapter 2 Normative Requirements

:::requirement{id=CODE-RUST-01 title="Crate-Root Memory Safety and Non-Test Panic Prohibition" level=MUST status=active basis=SEC-CODE-01 since=2026.12 component=core profile=rust}
Every Layer 0–2 portable Rust library crate MUST declare `#![forbid(unsafe_code)]` and `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]` at the crate root, and pass `cargo clippy --locked --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps`.
:::

:::requirement{id=CODE-RUST-02 title="Sans-IO External Injection and Wasm32 Compilation" level=MUST status=active basis=SEC-CODE-03 since=2026.12 component=core profile=rust}
Portable core library crates MUST NOT call ambient network, filesystem, wall-clock, or OS RNG APIs directly, and MUST compile cleanly with `cargo check --locked --target wasm32-unknown-unknown --lib`.
:::

:::requirement{id=CODE-RUST-03 title="Explicit Resource Budgets on Untrusted Byte Entrypoints" level=MUST status=active basis=SEC-CODE-04 since=2026.12 component=core profile=rust}
Every public parser, decompressor, verifier, or renderer accepting untrusted bytes MUST enforce explicit input byte, recursion depth, expansion, and step limits and return a typed `Err` on violation without panicking.
:::

:::requirement{id=CODE-RUST-04 title="Constant-Time Secret Comparison, Zeroization, and Integrity/Trust Type Separation" level=MUST status=active basis=SEC-PQC-05 since=2026.12 component=core profile=rust}
Code handling secret tokens or key material MUST use constant-time comparison (`subtle`) and memory zeroization (`zeroize`), MUST exclude secrets from `Debug` and log output, and MUST represent cryptographic signature integrity separately from PKI trust evaluation at the type level.
:::

:::requirement{id=CODE-RUST-05 title="Deterministic Serialization and Non-Exhaustive Public Contracts" level=MUST status=active basis=SEC-CODE-02 since=2026.12 component=core profile=rust}
Public extensible enums, options, and report types in `1.x` crates MUST be marked `#[non_exhaustive]`, and all artifact generators (HTML, PDF, EPUB, JSON IR, manifests) MUST use deterministic ordering (`BTreeMap` or explicit sort).
:::
