---
title: Chapter 9. Unified CLI, MCP Server, and Workspace Abstraction (sorane, sorane-mcp & sorane-workspace)
description: Complete developer reference for the unified sorane CLI subcommands and exit codes, all 11 real sorane-mcp JSON-RPC 2.0 tools, and the Sans-IO sorane-workspace WorkspaceBackend and Cloudflare Artifacts descriptors.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 9. Unified CLI, MCP Server, and Workspace Abstraction (`sorane`, `sorane-mcp` & `sorane-workspace`)

:::lead
The `sorane-dev/sorane` Rust workspace (`v{{sorane_cli_version}}`) unifies Layer 0 crates (`sorane-trust`, `sorane-pdf`, `sorane-xml`, `sorane-mark`) behind three `#![forbid(unsafe_code)]` crates: `sorane-workspace` (Sans-IO storage abstraction), `sorane-mcp` (11-tool JSON-RPC 2.0 [[term:mcp]] server), and `sorane-cli` (the `sorane` operator binary). Both `sorane-workspace` and `sorane-mcp` compile cleanly to `wasm32-unknown-unknown`.
:::

- **Repository**: [sorane-dev/sorane]({{org_url}}/sorane)
- **License**: `MIT OR Apache-2.0`

## 9.1 Unified `sorane` CLI Subcommand Reference

All file reads in `sorane` enforce the `MAX_WORKSPACE_FILE_BYTES` (32 MiB) cap before parsing. Exit codes follow a strict automation contract:

- **`0`**: Command succeeded and all security audit, lint, eval, or proposal gates passed.
- **`1`**: Operational, I/O, usage, or parse error (message printed to `stderr`).
- **`2`**: Deterministic policy or gate rejection (`sorane audit` found unsafe constructs, `sorane faq lint` reported errors, `sorane faq eval` fell below thresholds, or `sorane faq propose` failed validation).

### Complete Subcommand Matrix

| Command | Arguments & Flags | Output & Exit Code Behavior |
| --- | --- | --- |
| `sorane info` | `[--json]` | Prints CLI version, linked core crate versions, and capabilities (`workspace`, `mcp`, `audit`, `verify`, `render`, `lint`, `faq`). |
| `sorane audit` | `<file> [--json]` | Auto-detects PDF (`.pdf` extension or `%PDF-` header) vs. XML and runs `sorane_pdf::audit_pdf_security` or `sorane_xml::audit_xml_security`. Exits `2` when `report.safe == false`. |
| `sorane verify x509` | `<file> [--json]` | Parses PEM bundle, Base64 DER, or raw DER X.509 certificate(s) via `sorane_mcp::inspect_x509_bytes` and prints `X509CertSummary` list. |
| `sorane render` | `<input.md> [-o <output.html>]` | Renders UTF-8 Markdown through `sorane_mark::render` to stdout or `-o` / `--output`. |
| `sorane lint` | `<input.md> [--json]` | Runs `sorane_mark::lint` and prints summary issue count or full JSON report. |
| `sorane faq diff` | `[--workspace <dir>] [--faq-dir <dir>] [--changed <p1,p2>] [--since <git-ref>] [--source-dirs <d1,d2>] [--today <YYYY-MM-DD>] [--json]` | Detects impacted, stale/unverified, uncovered, and broken OKF v0.3 FAQ source citations (`--since` runs `git diff --name-only <ref>..HEAD`). |
| `sorane faq lint` | `[--workspace <dir>] [--faq-dir <dir>] [--procedures <id1,id2>] [--require-verified] [--today <YYYY-MM-DD>] [--json]` | Lints OKF v0.3 FAQ files for structure, sources, links, procedure IDs, AI disclosure, verification, and PII. Exits `2` when `report.ok == false`. |
| `sorane faq eval` | `[--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--min-top1 <f>] [--min-top3 <f>] [--min-oos <f>] [--json]` | Evaluates golden queries and out-of-scope prompts against deterministic closed-world search. Exits `2` when `report.passed == false`. |
| `sorane faq propose` | `--target <relpath> --input <file.md> [--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--procedures <id1,id2>] [--proposal-dir <dir>] [--write-proposal <dir>] [--json]` | Validates an unverified AI FAQ draft through lint + eval gates and optionally stages `<stem>.md` + `<stem>.proposal.json` under `--write-proposal` without publishing. Exits `2` when rejected. |
| `sorane mcp` | `[--workspace <dir>]` | Serves newline-delimited JSON-RPC 2.0 [[term:mcp]] requests on `stdin`/`stdout` backed by `LocalFsBackend::open(&workspace_dir)`. |

### CLI Usage Examples

```sh
# Audit an incoming XML or PDF document in CI (exit code 2 fails the pipeline on findings)
sorane audit incoming-notice.pdf --json

# Inspect a PEM certificate chain
sorane verify x509 signer-chain.pem --json

# Run FAQ citation diff against the previous release tag and verify all FAQs
sorane faq diff --workspace . --since v0.1.0 --source-dirs docs/manual/chapters --json
sorane faq lint --workspace . --require-verified --today 2026-12-30 --json
sorane faq eval --workspace . --min-top1 0.85 --min-top3 0.95 --min-oos 0.90 --json

# Validate and stage an AI-authored FAQ proposal for human review
sorane faq propose \
  --target docs/faq/new-entry.md \
  --input draft.md \
  --write-proposal .sorane/proposals \
  --json

# Launch the stdio MCP server scoped to a repository directory
sorane mcp --workspace /path/to/repo
```

## 9.2 `sorane-mcp` Server and All 11 Tools

`McpServer<B: WorkspaceBackend>` implements [[term:mcp]] protocol version `2025-03-26` (`MCP_PROTOCOL_VERSION`) purely as a synchronous Sans-IO function `handle_json(&self, raw_request: &str) -> Option<String>`. Notifications (messages omitting `"id"`) return `None`; requests support `initialize`, `ping`, `tools/list`, and `tools/call`.

### Complete 11-Tool Catalog

| # | Tool Name | Parameters (`*` = required) | Behavior & Implementation Hint |
| --- | --- | --- | --- |
| 1 | `workspace_list` | `prefix?: string` | Lists deterministically sorted entries from `WorkspaceBackend::list_entries` plus workspace metadata. |
| 2 | `workspace_read` | `path*: string` | Reads and validates a UTF-8 file at a normalized workspace-relative path (`<= 32 MiB`). |
| 3 | `mark_render` | `markdown?: string`, `path?: string` | Renders inline Markdown or a workspace file to sanitized HTML via `sorane_mark::render`. Provide either `markdown` or `path`. |
| 4 | `mark_lint` | `markdown?: string`, `path?: string` | Lints inline Markdown or a workspace file via `sorane_mark::lint` and returns pretty-printed JSON. |
| 5 | `xml_audit` | `xml?: string`, `path?: string` | Runs static XML security audit (XXE, XInclude, XSLT, XSW) via `sorane_xml::audit_xml_security`. |
| 6 | `pdf_audit` | `path*: string` | Reads binary PDF bytes from the workspace and returns combined `{ "audit": ..., "inspection": ... }` JSON from `sorane-pdf`. |
| 7 | `trust_inspect_x509` | `pem_or_base64?: string`, `path?: string` | Inspects PEM, Base64 DER, or raw DER X.509 certificate(s) via `sorane-trust` and returns `Vec<X509CertSummary>`. |
| 8 | `faq_diff_sources` | `faq_dir?: string`, `changed_paths?: string[]`, `source_dirs?: string[]`, `today?: string` | Detects impacted, stale/unverified, uncovered, and broken OKF v0.3 FAQ citations (`faq_dir` defaults to `docs/faq`). |
| 9 | `faq_lint` | `faq_dir?: string`, `path?: string`, `markdown?: string`, `known_procedure_ids?: string[]`, `require_verified?: boolean`, `today?: string` | Deterministically lints OKF v0.3 FAQ files for structure, citations, procedure IDs, AI disclosure, verification, and PII. |
| 10 | `faq_eval` | `faq_dir?: string`, `eval_path?: string`, `eval_cases?: object[]`, `min_top1?: number`, `min_top3?: number`, `min_out_of_scope_accuracy?: number` | Evaluates golden queries and out-of-scope prompts against deterministic closed-world search (`eval_path` defaults to `docs/faq/eval.json`). |
| 11 | `faq_propose` | `target_path*: string`, `proposed_markdown*: string`, `faq_dir?: string`, `eval_path?: string`, `known_procedure_ids?: string[]`, `today?: string`, `proposal_dir?: string` | Validates an unverified AI FAQ draft via lint + eval and returns isolated PR proposal metadata without mutating or publishing workspace files. |

### JSON-RPC 2.0 Session Example

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"xml_audit","arguments":{"path":"docs/sample.xml"}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"faq_propose","arguments":{"target_path":"docs/faq/new-draft.md","proposed_markdown":"---\ntype: faq\nprofile: sorane-okf/0.3\ntitle: Draft\nid: faq-draft\ngenerated:\n  by: ai:agent\n  at: \"2026-12-30T00:00:00Z\"\nverified: null\naiDisclosureNote: Drafted by AI for human review.\nsources:\n  - resource: docs/architecture.md\n---\n\n## How are docs organized?\n\nInside the docs directory.\n"}}}
```

Tool-level validation failures return a JSON-RPC `result` object with `"isError": true` and diagnostic text inside `content[0].text`; unknown methods return JSON-RPC error `-32601`, invalid parameters or unknown tool names return `-32602`, and malformed JSON returns `-32700`.

## 9.3 `sorane-workspace`: `WorkspaceBackend` and Cloudflare Artifacts

`sorane-workspace` defines the path-hardened storage boundary shared across `sorane-cli`, `sorane-mcp`, and `sorane studio`.

### Core Trait and Implementations

```rust
pub trait WorkspaceBackend {
    fn metadata(&self) -> WorkspaceMetadata;
    fn list_entries(&self, prefix: Option<&str>) -> Result<Vec<WorkspaceEntry>, WorkspaceError>;
    fn read_file(&self, rel_path: &str) -> Result<Vec<u8>, WorkspaceError>;
    fn write_file(&mut self, rel_path: &str, bytes: &[u8]) -> Result<(), WorkspaceError>;
    fn delete_file(&mut self, rel_path: &str) -> Result<(), WorkspaceError>;
    fn read_utf8(&self, rel_path: &str) -> Result<String, WorkspaceError>;
}
```

- **Path Security (`normalize_rel_path`, `normalize_prefix`)**: Rejects empty paths, `.`, absolute paths (`/etc/passwd`, Windows drive prefixes), parent traversal (`..`), backslashes, NUL bytes, and any `.git` path segment (`.git/config`, `sub/.git/HEAD`).
- **`MemoryBackend`**: Deterministic `BTreeMap`-backed workspace available on both native and `wasm32-unknown-unknown` targets (`MemoryBackend::new("name").with_file(path, bytes)`), ideal for tests, Wasm sandboxes, and Workers.
- **`LocalFsBackend`** (`#[cfg(not(target_arch = "wasm32"))]`): Root-confined local filesystem backend enforcing `MAX_WORKSPACE_FILE_BYTES` (32 MiB) and traversal rejection.
- **`WorkspaceKind`**: Distinguishes `Memory`, `LocalFs`, `BrowserOpfs`, and `CloudflareArtifacts` in `WorkspaceMetadata`.

### Cloudflare Artifacts Sans-IO Descriptors

`sorane_workspace::artifacts` provides pure, `wasm32`-compatible descriptors for [[term:cloudflare-artifacts]] (`env.ARTIFACTS`) Git Smart-HTTP operations without bundling an HTTP client:

```rust
use sorane_workspace::{CloudflareArtifactsTarget, ScopedToken, TokenScope};

let target = CloudflareArtifactsTarget::new("acct123", "sorane", "doc-agent-run-42");
let endpoints = target.smart_http_endpoints();
// https://acct123.artifacts.cloudflare.net/git/sorane/doc-agent-run-42.git/info/refs?service=git-receive-pack
let discovery_url = endpoints.info_refs_url("git-receive-pack");
let push_url = endpoints.receive_pack_url();

// ScopedToken redacts its bearer secret in Debug formatting ([REDACTED])
let token = ScopedToken::new("short-lived-bearer-value", TokenScope::Write, 1800);
assert_eq!(token.scope(), TokenScope::Write);
let _auth_header = format!("Bearer {}", token.expose_secret());
```
