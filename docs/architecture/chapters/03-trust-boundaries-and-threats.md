---
title: Chapter 3. Cross-Repository Trust Boundaries, Data Flow, and STRIDE Threat Model
description: Ecosystem-level trust boundary map, data flow diagram, and STRIDE threat model fulfilling SORANE-SEC-GL deliverables DLV-04 and DLV-05.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 3. Cross-Repository Trust Boundaries, Data Flow, and STRIDE Threat Model

This chapter serves as the ecosystem-wide reference for `SORANE-SEC-GL` deliverables **`DLV-04` (System Architecture & Trust Boundary Diagram)** and **`DLV-05` (Data Flow Diagram & STRIDE Threat Model)**.

## 3.1 Ecosystem Trust Zones (`DLV-04`)

Sorane partitions execution into five explicit trust zones so that compromise of any single cloud relay, edge worker, or AI agent never yields plaintext documents or unauthorized merges.

```d2 alt="Five ecosystem trust zones showing Untrusted Inputs entering Zone 1 Browser Wasm Local Sandbox and Zone 2 Local CLI/Studio, interacting via encrypted or short-lived channels with Zone 3 Edge Workers (mikaki, send relay, Studio Artifacts), Zone 4 Isolated AI Workspace, and Zone 5 Static Public Edge (sorane.dev, sites)" caption="Figure 3.1 Sorane Ecosystem Trust Boundary Diagram (DLV-04)"
direction: right

untrusted: "Zone 0: Untrusted Inputs\nExternal XML / PDF / ZIP / MD\nAI Prompts & External Feeds"
browser: "Zone 1: Client Local Sandbox\nBrowser Wasm (Strict-CSP)\nviewer.html (connect-src 'none')\nOwner Vault Client Crypto"
local: "Zone 2: Local Workstation\nUnified `sorane` CLI / Studio\nLocal Git & PC-SC / Keychain"
edge: "Zone 3: Edge Control Plane\nmikaki (Passkey/OIDC/D1)\nsend Relay (Ciphertext Only)\nStudio Worker (env.ARTIFACTS)"
ai: "Zone 4: Isolated AI Sandbox\nEphemeral Artifacts Fork\nShort-Lived Token (1800s)\nScoped MCP Tools"
pub: "Zone 5: Static Public Edge\nsorane.dev / faq / pp2026\nSigned OKFC & SRI Viewers"

untrusted -> browser: "bounded parse & CDR"
untrusted -> local: "bounded parse & CDR"
browser -> edge: "TLS 1.3 / E2EE / DPoP"
local -> edge: "TLS 1.3 / Smart-HTTP / OIDC"
edge -> ai: "fork + short-lived token"
ai -> edge: "git push -> auto audit"
edge -> pub: "SLSA L3 + verified deploy"
```

| Trust Zone | Plaintext Document Access | Key Material Held | Primary Enforcement Mechanism |
| --- | --- | --- | --- |
| **Zone 0 (Untrusted Input)** | Source only | None | Bounded parsers + [[term:cdr]] (`ALGO-BOUNDED-PARSE`), zero execution (`POL-NO-EXEC-CONTENT`) |
| **Zone 1 (Browser Wasm Sandbox)** | Local memory / OPFS only | Ephemeral session or WebAuthn PRF-derived vault keys | [[term:strict-csp]], `connect-src 'none'` on offline viewers, SHA-384 SRI, sandboxed iframes |
| **Zone 2 (Local Workstation)** | Local workspace | OS Keychain / PC-SC smart cards | Realpath confinement, explicit user consent, `--locked` binaries |
| **Zone 3 (Edge Control Plane)** | **None for `send` relay & `mikaki` Vault**; Git objects only for opt-in Mode 3 Studio | OIDC signing keys, Worker bindings (no plaintext user vault keys) | DPoP / Passkey AAL3, atomic D1 authorization guards, WORM audit logs |
| **Zone 4 (Isolated AI Sandbox)** | Scoped fork contents only (non-RESTRICTED) | Short-lived fork write token (`TTL={{fork_token_ttl_seconds}}s`) | No direct `main` push, MCP schema/AuthZEN gate, Kill-on-Anomaly |
| **Zone 5 (Static Public Edge)** | Public (`TLP:CLEAR`) only | None | Immutable static delivery, HSTS `preload`, SHA-256/384 viewer verification |

## 3.2 End-to-End Data Flow (`DLV-05`)

1. **Inspection & Verification Flow (Zero-Upload Default)**: Untrusted XML/PDF/ZIP enters Zone 1 (`viewer.html`) or Zone 2 (`sorane audit`/`verify`). Layer 0 crates run bounded parse → CDR → signature integrity + trust-list verification completely offline. Optional revocation/TSA/font lookups occur only through explicit allowlisted proxies when configured.
2. **Encrypted Delivery Flow (`send`)**: Senders encrypt payloads client-side using hybrid PQC KEM (`X-Wing` / `ML-KEM-1024`) + AEAD (`AES-256-GCM`) and wrap capabilities. Zone 3 relay stores opaque ciphertext only with bounded retention (`{{retention_relay_days}}` days) and enforces AuthZEN policies.
3. **AI-Assisted Authoring Flow (`sorane studio`)**: Human operator authorizes a task via `mikaki` Passkey → Studio Worker creates an isolated [[term:artifacts]] fork and short-lived write token → AI pushes Markdown/OKF/Lawtext → `cf.artifacts.repo.pushed` triggers automated lint/CDR/diff → human reviews Wasm preview and approves merge with Passkey → token revoked immediately.
4. **Public Publishing Flow (`sites` / `sorane.dev`)**: Verified Git sources compile deterministically via `sorane-mark`, `sorane-typeset`, and `sorane-sites`, verify viewer SHA-256 digests (`postbuild.mjs`), and deploy static outputs with Strict-CSP and `_headers`.

## 3.3 Ecosystem STRIDE Threat Matrix (`DLV-05`)

| STRIDE Category | Concrete Ecosystem Threat | Primary Mitigation & Owning Layer | Linked `SORANE-SEC-GL` ID |
| --- | --- | --- | --- |
| **Spoofing** | Stolen session cookie, forged OIDC token, or spoofed owner header on `mikaki`/`send` | Passkey/FIDO2 AAL2–AAL3, RFC 9700 + DPoP sender-constrained tokens, server-derived principal, negative authorization matrix | `SEC-SYS-08`, `SEC-SYS-09` |
| **Tampering** | PDF Shadow Attack, XML signature wrapping, compromised Wasm viewer or GitHub Action | `LtvOnly` vs `ContentModified` PDF checks, C14N bounds, SHA-384 SRI & `sorane verify-viewer`, 40-char SHA-pinned CI, SLSA L3 + ML-DSA signatures | `SEC-CODE-04`, `SEC-SC-01`, `SEC-SC-06` |
| **Repudiation** | Disputed AI merge, unattributed admin action, or altered deletion history | WORM/immutable audit logs, Passkey-signed human merge approvals, non-PII Crypto-Shredding deletion receipts | `SEC-SYS-13`, `SEC-DATA-05` |
| **Information Disclosure** | Server-side plaintext leakage, prompt injection exfiltrating secrets, HNDL decryption | Zero-Upload Wasm (`connect-src 'none'`), E2EE relay & Owner Vault, hybrid PQC KEM (`X-Wing`), edition-filtered RAG, secret redaction | `SEC-ARCH-01`, `SEC-ARCH-03`, `SEC-AI-03`, `SEC-PQC-01` |
| **Denial of Service** | Zip bombs, billion-laughs XXE, deeply nested PDF/Markdown, backtracking ReDoS | Explicit `ParseBudget` limits, linear-time regex, zero non-test panics, adversarial fuzzing CI gates | `SEC-CODE-02`, `SEC-CODE-04`, `SEC-CODE-07` |
| **Elevation of Privilege** | Prompt injection invoking destructive MCP tools, AI self-merging to `main`, stale D1 auth race | Non-executable IR isolation, MCP `destructiveHint` + AuthZEN, isolated fork + human Passkey gate, atomic D1 `WHERE` revocation guards | `SEC-AI-01`, `SEC-AI-02`, `SEC-AI-04`, `SEC-SYS-10` |

## 3.4 Chapter 3 Normative Requirements

:::requirement{id=ARCH-TRUST-01 title="Zero-Upload Default for Confidential Document Inspection" level=MUST status=active basis=SEC-ARCH-01 since=2026.12 component=core profile=all}
Document inspection, rendering, CDR disarming, and signature verification workflows across Sorane MUST support local client-side execution (Zone 1 Wasm or Zone 2 CLI) without transmitting plaintext document bytes to Zone 3 servers.
:::

:::requirement{id=ARCH-TRUST-02 title="Ciphertext-Only Edge Relays and Vault Storage" level=MUST status=active basis=SEC-ARCH-03 since=2026.12 component=services profile=all}
Zone 3 multi-tenant delivery relays (`send`) and personal vault stores (`mikaki` Owner Vault) MUST store and transit user payloads solely as client-encrypted ciphertext and MUST NOT possess plaintext decryption keys.
:::

:::requirement{id=ARCH-TRUST-03 title="Strict Isolation Between Untrusted Content and Control Channels" level=MUST status=active basis=SEC-AI-01 since=2026.12 component=ai profile=all}
Zone 0 untrusted document bytes MUST be normalized into non-executable IR before reaching renderers, viewers, or Zone 4 AI agents, and Zone 4 AI agents MUST NEVER receive standing push access to production branches or Zone 3 secrets.
:::
