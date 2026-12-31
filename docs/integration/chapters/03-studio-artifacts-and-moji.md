---
title: Chapter 3. AI Document Workbench Integration (sorane studio, Cloudflare Artifacts, sorane mcp, and moji)
description: Layer 1 and Layer 2 integration guide for three-mode sorane studio, Cloudflare env.ARTIFACTS isolated forks, Git Smart-HTTP browser edits, Sans-IO sorane mcp, and moji Bunsen fonts with IVS audit handoff.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 3. AI Document Workbench Integration (`sorane studio`, Cloudflare Artifacts, `sorane mcp`, and `moji`)

This chapter specifies how the unified AI document workbench (`sorane studio`) integrates with `sorane-workspace`, Cloudflare [[term:artifacts]] (`env.ARTIFACTS`), Git Smart-HTTP, the [[term:sans-io]] `sorane mcp` server, and `sorane-dev/moji` without violating Zero-Upload guarantees or duplicating external gaiji authoring platforms.

## 3.1 One Strict-CSP Frontend Over Three Swappable Execution Modes

`sorane studio` compiles a single [[term:strict-csp]] SPA + WebAssembly bundle (`sorane-mark`, `sorane-typeset`, `sorane-pdf`, `sorane-xml`, `sorane-trust`, and `moji-search-core`) targeting one Rust `WorkspaceBackend` trait (`crates/sorane-workspace`, `#![forbid(unsafe_code)]`, `wasm32-unknown-unknown`-clean):

| Execution Mode | `WorkspaceBackend` Implementation | Network & Auth Posture | Primary Workflow |
| --- | --- | --- | --- |
| **Mode 1: Zero-Backend PWA** | Browser OPFS / File System Access API (`MemoryBackend` + local handle) | Static Pages delivery; `connect-src 'none'`; 0-second server retention | Air-gapped inspection, confidential document authoring, local PDF/A-3b + UA-1 preview |
| **Mode 2: Local Web Server** | `LocalFsBackend` (`sorane studio` CLI over local `.git`) | Loopback-only (`127.0.0.1`) + capability token + CSRF check; zero remote upload | Local AI agents (`stdio` / loopback MCP), fast native typesetting, PC/SC IC card & OS keychain signing |
| **Mode 3: Cloudflare Deploy** | Pages + Studio Worker + **`env.ARTIFACTS`** + Remote MCP | `mikaki` Passkey/OIDC + DPoP (`Chapter 1`); isolated AI forks (TTL {{fork_token_ttl_seconds}}s) | Collaborative team review, URL-shared diffs, cloud AI drafting, Passkey AAL3 merge approval |

Figure 3.1 illustrates the integration topology across all three Studio modes, Cloudflare Artifacts, `sorane mcp`, and `moji`.

```d2 alt="Integration topology showing one Strict-CSP sorane studio SPA and Wasm frontend operating across Mode 1 local OPFS with connect-src none, Mode 2 loopback local Git server with stdio MCP, and Mode 3 Cloudflare Worker using env.ARTIFACTS for isolated AI forks, push-triggered automatic lint/CDR, browser Git Smart-HTTP packfile commits, and mikaki Passkey AAL3 merge approval; Studio embeds Bunsen typefaces for rendering and runs a thin IVS/missing-glyph audit panel via moji-search-core Wasm that hands off full gaiji authoring and citation-ledger workflows to moji.sorane.dev" caption="Figure 3.1 Three-Mode sorane studio Integration with Cloudflare Artifacts, sorane mcp, and moji IVS Audit Handoff"
direction: right

spa: "sorane studio SPA + Wasm\nStrict-CSP + Bunsen Fonts\nmark / typeset / pdf / xml / trust"
m12: "Mode 1 (OPFS) & Mode 2 (Local)\nZero-Upload / 127.0.0.1 Loopback\nNative CLI + stdio MCP"
m3: "Mode 3 Studio Worker\nmikaki DPoP & AAL3 Gate\nAuto Lint / CDR on repo.pushed"
art: "Cloudflare env.ARTIFACTS\nfork() + createToken(1800s)\nGit Smart-HTTP Receive-Pack" { shape: cylinder }
mcp: "sorane mcp (Sans-IO)\nstdio / Streamable HTTP\nRead-Only Default + Non-Exec IR"
moji: "sorane-dev/moji Handoff\nmoji.sorane.dev / kage-editor\nGaiji Intake & Citation Ledger"

spa -> m12: "Local WorkspaceBackend"
spa -> m3: "Mode 3 API + Passkey"
spa -> art: "Browser Smart-HTTP Edit"
m3 -> art: "fork / readTree / revokeToken"
mcp -> art: "Scoped Fork Push (<= 1800s)"
spa -> moji: "Thin IVS Panel -> External Handoff"
```

## 3.2 Mode 3 `env.ARTIFACTS` Isolated Forks and Git Smart-HTTP

Mode 3 leverages standard Git protocol isomorphism so repositories move cleanly between Mode 2 (`git pull` / `git push`) and Mode 3 without proprietary vendor lock-in:

1. **Worker-Side Read & Governance API (`env.ARTIFACTS`)**:
   - Studio Worker manages repositories directly through the binding (`create`, `get`, `list`, `import`, `fork`, `createToken('read' | 'write', ttl)`, `revokeToken`, `readFile`, `readTree`, `readBlob`, `readCommit`, `log`, `listRefs`) without spawning containerized Git binaries inside the Worker.
   - When an operator launches an AI authoring or remediation task, the Worker calls `fork()` and mints a fork-scoped write token capped at **{{fork_token_ttl_seconds}} seconds**. Default-branch writes are blocked at both policy and token layers.
2. **Push-Triggered Automated Lint & [[term:cdr]]**:
   - Every AI push to the isolated fork emits a `repo.pushed` event invoking Studio Worker's Wasm verification pipeline: `sorane-mark` linting (`gov-accessible --deny-warnings`), XML/PDF static security audit and CDR disarmament, and secret/PII redaction checks.
   - Results attach as structured SARIF diagnostics visible in the Studio review pane; any failure blocks promotion to main.
3. **Browser Lightweight Edits via Git Smart-HTTP**:
   - Human reviewers editing Markdown, OKF, Lawtext, YAML, or structured forms inside Mode 3 Studio construct a minimal Git packfile in client-side Rust/Wasm and submit it to `POST .../git-receive-pack` authenticated with a short-lived scoped Bearer/DPoP credential—eliminating server-side plaintext editing buffers.
4. **Passkey AAL3 Promotion & Disposal**:
   - Upon human `mikaki` AAL3 Passkey approval, Studio Worker merges the verified commit to the target branch, immediately executes `revokeToken()` on the AI fork token, and schedules ephemeral fork deletion within **{{retention_fork_hours}} hours**.

## 3.3 Integrated Sans-IO `sorane mcp` Contract

`crates/sorane-mcp` implements a single [[term:sans-io]] `McpServer` compiled identically into the native `sorane mcp` binary (`stdio` / loopback HTTP in Mode 2) and Cloudflare Workers Wasm (Streamable HTTP in Mode 3):

- **Uniform Tool Inventory**: Exposes `workspace_list`, `workspace_read`, `mark_render`, `mark_lint`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`, and the ADR-0003 FAQ curation suite (`faq_diff_sources`, `faq_lint`, `faq_eval`, `faq_propose`).
- **Path Confinement & Non-Executable IR**: Every tool enforces canonical workspace root confinement (blocking `..` traversal and symlink escapes) and passes document bodies as structured, non-executable IR so embedded prompt-injection text cannot alter tool invocations, scopes, or approval decisions (`SEC-AI-01`).
- **Explicit Tool Annotations**: Every tool declares `readOnlyHint`, `destructiveHint`, and a strict JSON Schema; remote Streamable HTTP deployments pair tool execution with Chapter 1 AuthZEN policy checks.

## 3.4 `moji` Bunsen Typefaces and Thin IVS / Missing-Glyph Audit Handoff

Japanese official documents and administrative procedures rely on precise kanji glyph shapes ([[term:ivs]] and variant characters). `sorane studio` integrates `sorane-dev/moji` strictly along a clean presentation-vs-authoring boundary:

1. **Built-In [[term:bunsen-font]]**: **Bunsen Mincho** and **Bunsen Gothic** ship as default embedded typefaces across `sorane-typeset`, Studio's browser PDF/HTML preview, and `sorane-font` (supporting Japanese ruby annotations and IVS-preserving WOFF2 subsetting) so administrative standard characters render accurately offline in Mode 1 through Mode 3.
2. **Thin Studio IVS & Missing-Glyph Audit Panel**: Studio pairs `sorane-mark`'s `glyph-table` and `ivs-map` directives with a lightweight audit sidebar powered by `moji-search-core` Wasm (offline-capable in Mode 1/2) or the `moji.sorane.dev` API (Mode 3) to highlight unmapped IVS sequences, variant discrepancies, and missing glyphs in real time.
3. **Explicit External Handoff (No Duplicated Gaiji CMS)**: When an audit surfaces an unencoded character or contested glyph shape, Studio generates a structured handoff link/payload to **`moji.sorane.dev`**, **`moji-kage-editor`**, and **`review-mcp`**. Gaiji intake, KAGE stroke authoring, citation-ledger review, and GlyphWiki/standards submission remain exclusively owned by `sorane-dev/moji`.

## 3.5 Integration Traceability Summary

| Integration ID | Scope | Parent `SORANE-SEC-GL` Basis | Participating Repositories |
| --- | --- | --- | --- |
| `INT-IAM-01` | Unified `mikaki` Passkey/OIDC (AAL2+ / AAL3) | `SEC-SYS-08` | `mikaki`, `send`, `sorane` |
| `INT-IAM-02` | RFC 9700 + DPoP + single-audience TTL `<= 15m` | `SEC-SYS-09` | `mikaki`, `send`, `sorane` |
| `INT-IAM-03` | AuthZEN policy & human consent for Remote MCP | `SEC-AI-02` | `mikaki`, `sorane` |
| `INT-PORTAL-01` | No signing keys in `sites`; human `verified` gate | `SEC-SYS-03` | `sites`, `sorane` |
| `INT-PORTAL-02` | Fail-closed `COSE_Sign1`, `seq`, and SHA-256 pinning | `SEC-PQC-02` | `sites`, `send`, `okfc` |
| `INT-PORTAL-03` | Client-side hybrid PQC E2EE submission to relay | `SEC-ARCH-03` | `send` |
| `INT-PORTAL-04` | Zero applicant PII in `.okfc` and `sites` outputs | `SEC-DATA-01` | `okfc`, `sites`, `send` |
| `INT-WB-01` | Single Strict-CSP SPA + Wasm across Mode 1/2/3 | `SEC-ARCH-01` | `sorane`, `mark`, `typeset`, `moji` |
| `INT-WB-02` | Mode 3 `env.ARTIFACTS` fork + auto lint/CDR + AAL3 merge | `SEC-SYS-03` | `sorane`, `mikaki` |
| `INT-WB-03` | Sans-IO `sorane mcp` non-executable IR & path confinement | `SEC-AI-01` | `sorane` |
| `INT-WB-04` | Mode 2 loopback-only preview & thin `moji` handoff boundary | `SEC-SYS-06` | `sorane`, `moji` |

## 3.6 Chapter 3 Normative Requirements

:::requirement{id=INT-WB-01 title="Single Strict-CSP Frontend Across Mode 1, Mode 2, and Mode 3 Workbenches" level=MUST status=active basis=SEC-ARCH-01 since=2026.12 component=workbench profile=all}
`sorane studio` MUST deliver one Strict-CSP SPA + Wasm bundle over `WorkspaceBackend` supporting offline Mode 1 execution (`connect-src 'none'`, zero server upload) alongside Mode 2 local `.git` and Mode 3 Cloudflare Artifacts with built-in Bunsen typefaces.
:::

:::requirement{id=INT-WB-02 title="Mode 3 Isolated Artifacts Forks, Push-Triggered Audit, and Passkey AAL3 Merge" level=MUST status=active basis=SEC-SYS-03 since=2026.12 component=workbench profile=cloud}
Mode 3 `sorane studio` MUST confine all AI agent writes to ephemeral `env.ARTIFACTS` forks with tokens capped at {{fork_token_ttl_seconds}} seconds, execute automated lint and CDR checks on every `repo.pushed` event, and require `mikaki` Passkey AAL3 approval plus immediate `revokeToken()` before merging to main.
:::

:::requirement{id=INT-WB-03 title="Sans-IO sorane mcp Path Confinement and Non-Executable IR Separation" level=MUST status=active basis=SEC-AI-01 since=2026.12 component=mcp profile=all}
`sorane mcp` MUST run the same Sans-IO `McpServer` across native `stdio`/HTTP and Cloudflare Streamable HTTP, enforce strict workspace path confinement, default to read-only auditing tools, and isolate all inspected document contents as non-executable structured IR.
:::

:::requirement{id=INT-WB-04 title="Mode 2 Loopback Security and Explicit moji Gaiji Authoring Handoff" level=MUST status=active basis=SEC-SYS-06 since=2026.12 component=workbench profile=local}
Mode 2 `sorane studio` MUST bind exclusively to `127.0.0.1` with capability-token and CSRF protection, and Studio's `moji` integration MUST remain limited to embedded Bunsen fonts plus a thin IVS/missing-glyph audit panel that hands off gaiji authoring and citation-ledger workflows to `moji.sorane.dev`.
:::
