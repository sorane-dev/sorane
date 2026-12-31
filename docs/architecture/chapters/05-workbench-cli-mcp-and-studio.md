---
title: Chapter 5. Unified CLI, Integrated MCP, and Sorane Studio Workbench
description: Architecture of the unified sorane Rust CLI, Sans-IO sorane-mcp server, WorkspaceBackend abstraction, and three-mode sorane studio with Cloudflare Artifacts integration.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 5. Unified CLI, Integrated MCP, and Sorane Studio Workbench

`sorane-dev/sorane` is the Layer 2 umbrella entry point that unifies Sorane's Layer 0/1 libraries into a single CLI (`sorane`), a single Sans-IO MCP server (`sorane mcp`), and a single three-mode AI-native document workbench (`sorane studio`).

## 5.1 Unified Rust CLI (`sorane`) and Integrated MCP (`sorane-mcp`)

The Rust binary `sorane` is the canonical ecosystem front door (unconstrained by the legacy npm `@sorane/cli` package in `sites`):

```text
sorane                        # Unified Rust CLI (sorane-dev/sorane)
  ├── sorane studio           # Local web workbench (edit + Wasm preview + audit + approve)
  ├── sorane mcp              # Integrated Sans-IO MCP server (stdio/HTTP; Streamable HTTP on Cloudflare)
  ├── sorane render / lint    # sorane-mark rendering, spec-suite, and SARIF linting
  ├── sorane build / typeset  # Markdown / OKF / Lawtext -> HTML / PDF/A-3b+UA-1 / EPUB 3.3 / WOFF2 / OKFC
  ├── sorane audit / disarm   # XML / PDF / ZIP security audit & CDR disarming
  ├── sorane verify / sign    # XAdES / PAdES / CAdES / ASiC / C2PA / X.509 verification & signing
  ├── sorane faq              # OKF FAQ curation pipeline (diff / lint / eval / propose)
  ├── sorane gov              # e-Gov filing / e-Tax / Law API v2 (sorane-gov)
  ├── sorane send             # E2EE document delivery (sorane-send)
  ├── sorane moji             # Bunsen font integration & IVS / variant glyph check
  └── sorane sites            # Public static site generation bridge (sorane-dev/sites)
```

- **`crates/sorane-workspace`**: Provides the `WorkspaceBackend` trait (`MemoryBackend`, `LocalFsBackend`, and [[term:artifacts]] descriptors), compiling cleanly to `wasm32-unknown-unknown` with `#![forbid(unsafe_code)]` and strict path confinement.
- **`crates/sorane-mcp`**: Implements a Sans-IO `McpServer` (`workspace_list`/`read`, `mark_render`/`lint`, `xml_audit`, `pdf_audit`, `trust_inspect_x509`, `faq_diff_sources`/`lint`/`eval`/`propose`) compiling to both native CLI and Cloudflare Workers Wasm.

## 5.2 `sorane studio`: One Strict-CSP Frontend × Three Execution Modes

`sorane studio` uses **one static Strict-CSP SPA + WebAssembly bundle** (`mark`, `typeset`, `pdf`, `xml`, `trust`, `moji-search-core`) paired with a swappable `WorkspaceBackend`:

| Mode | Delivery & Backend | Primary Use Case & Trust Strength |
| --- | --- | --- |
| **Mode 1: Zero-Backend (PWA)** | Cloudflare Pages static delivery + OPFS / File System Access API | Complete offline local execution; zero server upload (`connect-src 'none'`), inheriting Sorane's public-document viewer philosophy |
| **Mode 2: Local Web Server** | `sorane studio` CLI reading local `.git` with file watching | Local AI agents (stdio/HTTP MCP), fast native typesetting, PC/SC IC card & OS keychain bridge |
| **Mode 3: Cloudflare Deploy** | Pages + Worker + **`env.ARTIFACTS`** + Remote MCP + `mikaki` OIDC | Team & cloud AI collaboration, URL-shared review, light edits, Passkey approval, push-triggered automated audit |

- **Human Editing Scope**: Scoped strictly to Markdown, OKF, Lawtext, YAML, structured forms, and AI diff review (no OOXML WYSIWYG editing). Pairs a lightweight editor (e.g., CodeMirror 6) with `sorane-mark` Wasm diagnostics, outlines, and real-time Japanese IME + PDF/official-document preview.

## 5.3 Cloudflare Artifacts Integration Workflow (Mode 3)

```d2 alt="Sequence of Mode 3 sorane studio workflow where a human starts an AI task via Studio Worker, which forks a Cloudflare Artifacts repo and issues an 1800-second write token to the AI agent; the agent pushes changes triggering automatic lint and CDR, after which the human previews in browser Wasm, edits via Smart-HTTP if needed, approves with mikaki Passkey, and revokes the token" caption="Figure 5.1 Mode 3 Cloudflare Artifacts Isolated AI Authoring Flow"
direction: right

human: "Human Operator\nBrowser Studio Wasm\nmikaki Passkey (AAL3)"
worker: "Studio Worker\nenv.ARTIFACTS Binding\nAuto Lint / CDR / Diff"
art: "Cloudflare Artifacts\nIsolated Git Fork\nShort-Lived Token"
agent: "AI Agent\nLocal / Cloud MCP\nScoped Fork Push Only"

human -> worker: "1. start AI task"
worker -> art: "2. fork() + createToken(1800s)"
worker -> agent: "3. fork URL + token + MCP"
agent -> art: "4. git push (MD/OKF/XML)"
art -> worker: "5. repo.pushed -> lint & CDR"
human -> art: "6. Wasm preview / Smart-HTTP edit"
human -> worker: "7. Passkey approve & revokeToken()"
```

- **Read/Write Split Design**:
  - **Reads & Governance (`env.ARTIFACTS`)**: Use `create`, `get`, `list`, `import`, `fork`, `createToken('read' | 'write', ttl)`, `revokeToken`, `readFile`, `readTree`, `readBlob`, `readCommit`, `log`, and `listRefs` directly from the Worker without cloning repositories.
  - **Browser Edits (Smart-HTTP)**: Persist lightweight human edits from Studio via a Rust/Wasm helper posting a compact Git packfile to `POST .../git-receive-pack` with Bearer authentication—avoiding containerized Git CLIs inside Workers.
  - **Local ↔ Cloud Isomorphism**: Because both local `.git` and Cloudflare Artifacts speak standard Git, repositories move seamlessly between Mode 2 and Mode 3 via standard `git pull` / `git push`.

## 5.4 Chapter 5 Normative Requirements

:::requirement{id=ARCH-WB-01 title="Three-Mode Studio Portability Over a Single WorkspaceBackend" level=MUST status=active basis=SEC-ARCH-01 since=2026.12 component=workbench profile=all}
`sorane studio` MUST share one Strict-CSP SPA + Wasm frontend across Mode 1 (Zero-Backend PWA), Mode 2 (Local Server), and Mode 3 (Cloudflare Artifacts), ensuring Mode 1 functions offline without outbound document transmission.
:::

:::requirement{id=ARCH-WB-02 title="Ephemeral Artifacts Fork and Passkey Approval for Mode 3 AI Writes" level=MUST status=active basis=SEC-SYS-03 since=2026.12 component=workbench profile=all}
In Mode 3 deployments, AI agents MUST write exclusively to isolated `env.ARTIFACTS` forks using tokens capped at {{fork_token_ttl_seconds}} seconds; automated lint/CDR MUST run on push; and promotion to the main branch MUST require `mikaki` Passkey human approval followed by immediate token revocation.
:::
