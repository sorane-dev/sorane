---
title: Chapter 2. Four-Layer Architecture and Boundary Summary
description: Concise architectural summary of the four Sorane Stack layers, dependency invariants, and three-mode sorane studio workbench pointing to canonical SORANE-ARCH and SORANE-SEC-GL specifications.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 2. Four-Layer Architecture and Boundary Summary

:::lead
The normative system architecture, repository conformance tiers, trust boundary diagrams (`DLV-04`), DFD/STRIDE threat model (`DLV-05`), and IAM/cryptography placement (`DLV-08`) live in the canonical English specifications [SORANE-ARCH System Architecture]({{site_url}}/architecture/toc.html) and [SORANE-SEC-GL Security Guidelines]({{site_url}}/security/toc.html). This chapter provides a concise reference summary for API consumers without duplicating normative requirements.
:::

## 2.1 Four-Layer Ecosystem Topology

Sorane organizes repositories into four strictly separated layers to preserve clean-room licensing (`MIT OR Apache-2.0` vs. downstream `AGPL-3.0-only`) and acyclic crate dependencies:

```mermaid alt="Four-layer Sorane ecosystem topology showing Layer 0 pure-Rust Sans-IO Wasm core crates feeding Layer 1 services, Layer 2 unified CLI and MCP workbench, and one-way consumption by downstream AGPL soraneDocs" caption="Figure 2.1 Sorane Ecosystem Four-Layer Topology"
flowchart TB
  subgraph L0["Layer 0: Pure-Rust / Sans-IO / Wasm Core (MIT OR Apache-2.0)"]
    trust["sorane-trust v0.2.1 + sorane-trust-artifacts v0.1.0"]
    pdf["sorane-pdf v0.2.0"]
    xml["sorane-xml v1.3.0"]
    gov["sorane-gov v0.1.0"]
    mark["sorane-mark v1.2.0"]
    typeset["sorane-typeset v1.3.0"]
    font["sorane-font v0.1.0"]
    okfc["sorane-okfc v0.1.0"]
  end

  subgraph L1["Layer 1: Domain Platforms & Public Services"]
    send["sorane-send (E2EE Delivery)"]
    mikaki["mikaki (Passkey / OIDC / Vault)"]
    sites["sorane-sites (OKF SSG)"]
    moji["moji (Bunsen Fonts / KAGE)"]
  end

  subgraph L2["Layer 2: Unified Workbench (sorane-dev/sorane)"]
    studio["Unified sorane CLI / sorane-mcp / sorane-workspace / sorane studio"]
  end

  subgraph Down["Downstream Consumer (AGPL-3.0-only)"]
    docs["soraneDocs (ibisOffice Fork)"]
  end

  pdf --> trust
  xml --> trust
  xml --> pdf
  gov --> xml
  xml -.-> mark
  typeset -.-> mark
  L0 --> L1
  L0 --> L2
  L1 --> L2
  L0 -.->|"one-way crates.io consumption"| Down
```

| Layer | License | Representative Components | Architectural Role |
| --- | --- | --- | --- |
| **Layer 0** | `MIT OR Apache-2.0` | `sorane-trust`, `sorane-pdf`, `sorane-xml`, `sorane-gov`, `sorane-mark`, `sorane-typeset`, `sorane-font`, `sorane-okfc` | Pure-Rust, [[term:sans-io]], `wasm32-unknown-unknown`-compatible libraries with zero network or ambient I/O |
| **Layer 1** | `MIT OR Apache-2.0` | `sorane-sites`, `mikaki`, `sorane-send`, `moji` | Domain platforms, identity/consent services, capability-based delivery, and font/glyph infrastructure |
| **Layer 2** | `MIT OR Apache-2.0` | `sorane-cli`, `sorane-mcp`, `sorane-workspace`, `sorane studio` | Unified operator CLI, transport-agnostic [[term:mcp]] server, and multi-mode workbench |
| **Downstream** | `AGPL-3.0-only` | `sorane-dev/docs` (`soraneDocs`) | Full OOXML (`DOCX`/`XLSX`/`PPTX`) desktop/web office application consuming Layer 0 crates one-way |

## 2.2 Dependency and Licensing Invariants

All workspace changes across `sorane-dev` adhere to four strict dependency boundaries (defined normatively in [SORANE-ARCH Licensing and Boundaries]({{site_url}}/architecture/toc.html)):

1. **`sorane-trust` has zero dependency on XML or PDF parsers.** Cryptographic and PKI primitives remain format-agnostic and reusable across PDF, XML, C2PA, and JSON LoTE callers.
2. **`sorane-pdf` does not depend on `sorane-xml`.** When a PDF embeds XML or XFA payloads, `sorane-pdf` extracts raw bytes and higher layers (`sorane-xml`) perform recursive XML auditing and [[term:cdr]].
3. **`sorane-gov` depends only on `sorane-xml` (and optionally `sorane-trust`), never in reverse.** General XML verification stays independent of Japanese e-Gov or e-Tax filing workflows.
4. **Layers 0–2 never depend on `sorane-dev/docs`.** Clean-room `MIT OR Apache-2.0` crates must never import code from `AGPL-3.0-only` or CLA-restricted repositories.

## 2.3 Three Execution Modes of `sorane studio`

The unified workbench architecture shares a single [[term:strict-csp]] SPA + WebAssembly frontend and the `WorkspaceBackend` trait (documented in Chapter 9) across three operational modes:

- **Mode 1 — Zero-Backend PWA**: Static assets served from Cloudflare Pages using browser OPFS / File System Access API for fully local, zero-upload inspection and authoring.
- **Mode 2 — Local Web Server (`sorane studio`)**: Direct local Git working tree access via `LocalFsBackend`, file watching, local stdio/HTTP [[term:mcp]], native `sorane-typeset` execution, and optional local smart-card (PC/SC) signing bridges.
- **Mode 3 — Cloudflare Deploy**: Cloudflare Workers paired with [[term:cloudflare-artifacts]] (`env.ARTIFACTS`), short-lived scoped tokens, push-triggered audit hooks (`cf.artifacts.repo.pushed`), `mikaki` Passkey/OIDC human approval gates, and Remote MCP.

```mermaid alt="Sequence diagram showing human approval, Cloudflare Artifacts isolated fork creation with short-lived token, AI agent git push, automated lint and CDR checks in Worker, and Passkey-gated mainline merge" caption="Figure 2.2 Isolated AI Authoring and Human Approval Flow via Cloudflare Artifacts"
sequenceDiagram
  participant Agent as AI Agent
  participant Worker as Studio Worker (env.ARTIFACTS)
  participant Art as Cloudflare Artifacts (Git)
  participant Human as Human Reviewer (Studio UI + mikaki)

  Human->>Worker: Approve isolated AI authoring session
  Worker->>Art: repo.fork() and issue ScopedToken(Write, TTL)
  Worker-->>Agent: Fork Smart-HTTP URL and short-lived bearer token
  Agent->>Art: git push (Markdown, OKF, or filing XML)
  Art-->>Worker: cf.artifacts.repo.pushed webhook event
  Worker->>Worker: Run deterministic lint, CDR, and semantic diff
  Human->>Art: Inspect preview in Wasm Studio UI
  Human->>Worker: Passkey approval, mainline merge, and token revocation
```

For full STRIDE threat enumerations, security conformance tier obligations, and CBOM governance, refer directly to [SORANE-ARCH]({{site_url}}/architecture/toc.html) and [SORANE-SEC-GL]({{site_url}}/security/toc.html).
