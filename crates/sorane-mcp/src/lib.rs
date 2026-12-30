// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO unified Model Context Protocol (MCP) server for the Sorane ecosystem.
//!
//! Exposes read/audit/render/lint tools over any [`WorkspaceBackend`], making the same
//! tool handler usable from `sorane mcp` (stdio), local HTTP, and Cloudflare Workers.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use serde_json::{Value, json};
use sorane_workspace::WorkspaceBackend;

pub mod faq;

/// MCP protocol version advertised by [`McpServer`].
pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";

/// Unified, transport-agnostic MCP server bound to a [`WorkspaceBackend`].
#[derive(Debug)]
pub struct McpServer<B> {
    workspace: B,
}

impl<B: WorkspaceBackend> McpServer<B> {
    /// Create a new MCP server backed by `workspace`.
    pub fn new(workspace: B) -> Self {
        Self { workspace }
    }

    /// Borrow the underlying workspace backend.
    pub fn workspace(&self) -> &B {
        &self.workspace
    }

    /// Process a single JSON-RPC 2.0 request line and return the serialized response.
    ///
    /// Returns `None` for notifications (requests without an `id` field), per JSON-RPC 2.0.
    pub fn handle_json(&self, raw_request: &str) -> Option<String> {
        let req: Value = match serde_json::from_str(raw_request) {
            Ok(v) => v,
            Err(err) => {
                return Some(error_response(
                    Value::Null,
                    -32700,
                    &format!("parse error: {err}"),
                ));
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let params = req.get("params").unwrap_or(&Value::Null);

        // JSON-RPC notifications omit `id` and expect no reply.
        let id = id?;

        let response = match method {
            "initialize" => ok_response(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "sorane-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            ),
            "ping" => ok_response(id, json!({})),
            "tools/list" => ok_response(id, json!({ "tools": tool_definitions() })),
            "tools/call" => self.handle_tool_call(id, params),
            _ => error_response(id, -32601, &format!("method not found: {method}")),
        };
        Some(response)
    }

    fn handle_tool_call(&self, id: Value, params: &Value) -> String {
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return error_response(id, -32602, "missing tool 'name'");
        };
        let args = params.get("arguments").unwrap_or(&Value::Null);

        let result = match name {
            "workspace_list" => self.tool_workspace_list(args),
            "workspace_read" => self.tool_workspace_read(args),
            "mark_render" => self.tool_mark_render(args),
            "mark_lint" => self.tool_mark_lint(args),
            "xml_audit" => self.tool_xml_audit(args),
            "pdf_audit" => self.tool_pdf_audit(args),
            "trust_inspect_x509" => self.tool_trust_inspect_x509(args),
            "faq_diff_sources" => self.tool_faq_diff_sources(args),
            "faq_lint" => self.tool_faq_lint(args),
            "faq_eval" => self.tool_faq_eval(args),
            "faq_propose" => self.tool_faq_propose(args),
            _ => return error_response(id, -32602, &format!("unknown tool: {name}")),
        };

        match result {
            Ok(text) => ok_response(
                id,
                json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": false
                }),
            ),
            Err(err) => ok_response(
                id,
                json!({
                    "content": [{ "type": "text", "text": err }],
                    "isError": true
                }),
            ),
        }
    }

    fn tool_workspace_list(&self, args: &Value) -> Result<String, String> {
        let prefix = args.get("prefix").and_then(Value::as_str);
        let entries = self
            .workspace
            .list_entries(prefix)
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "workspace": self.workspace.metadata(),
            "entries": entries,
        });
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
    }

    fn tool_workspace_read(&self, args: &Value) -> Result<String, String> {
        let path = require_str(args, "path")?;
        self.workspace.read_utf8(path).map_err(|e| e.to_string())
    }

    fn load_text_arg(&self, args: &Value, inline_key: &str) -> Result<String, String> {
        if let Some(inline) = args.get(inline_key).and_then(Value::as_str) {
            return Ok(inline.to_owned());
        }
        if let Some(path) = args.get("path").and_then(Value::as_str) {
            return self.workspace.read_utf8(path).map_err(|e| e.to_string());
        }
        Err(format!("provide either '{inline_key}' or 'path'"))
    }

    fn load_bytes_arg(&self, args: &Value, inline_key: &str) -> Result<Vec<u8>, String> {
        if let Some(inline) = args.get(inline_key).and_then(Value::as_str) {
            return Ok(inline.as_bytes().to_vec());
        }
        if let Some(path) = args.get("path").and_then(Value::as_str) {
            return self.workspace.read_file(path).map_err(|e| e.to_string());
        }
        Err(format!("provide either '{inline_key}' or 'path'"))
    }

    fn tool_mark_render(&self, args: &Value) -> Result<String, String> {
        let source = self.load_text_arg(args, "markdown")?;
        let doc = sorane_mark::render(&source, &sorane_mark::RenderOptions::default())
            .map_err(|e| format!("mark render error: {e}"))?;
        Ok(doc.html)
    }

    fn tool_mark_lint(&self, args: &Value) -> Result<String, String> {
        let source = self.load_text_arg(args, "markdown")?;
        let report = sorane_mark::lint(
            &source,
            &sorane_mark::RenderOptions::default(),
            &sorane_mark::LintOptions::default(),
        )
        .map_err(|e| format!("mark lint error: {e}"))?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_xml_audit(&self, args: &Value) -> Result<String, String> {
        let bytes = self.load_bytes_arg(args, "xml")?;
        let report = sorane_xml::audit_xml_security(&bytes);
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_pdf_audit(&self, args: &Value) -> Result<String, String> {
        let path = require_str(args, "path")?;
        let bytes = self.workspace.read_file(path).map_err(|e| e.to_string())?;
        let audit = sorane_pdf::audit_pdf_security(&bytes);
        let inspection = sorane_pdf::inspect_pdf(&bytes).ok();
        let payload = json!({
            "audit": audit,
            "inspection": inspection,
        });
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
    }

    fn tool_trust_inspect_x509(&self, args: &Value) -> Result<String, String> {
        let bytes = self.load_bytes_arg(args, "pem_or_base64")?;
        let summaries = inspect_x509_bytes(&bytes)?;
        serde_json::to_string_pretty(&summaries).map_err(|e| e.to_string())
    }

    fn tool_faq_diff_sources(&self, args: &Value) -> Result<String, String> {
        let req: faq::FaqDiffRequest = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid faq_diff_sources arguments: {e}"))?;
        let report = faq::faq_diff_sources(&self.workspace, &req)?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_faq_lint(&self, args: &Value) -> Result<String, String> {
        let req: faq::FaqLintRequest = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid faq_lint arguments: {e}"))?;
        let report = faq::faq_lint(&self.workspace, &req)?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_faq_eval(&self, args: &Value) -> Result<String, String> {
        let req: faq::FaqEvalRequest = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid faq_eval arguments: {e}"))?;
        let report = faq::faq_eval(&self.workspace, &req)?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_faq_propose(&self, args: &Value) -> Result<String, String> {
        let req: faq::FaqProposeRequest = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid faq_propose arguments: {e}"))?;
        let report = faq::faq_propose(&self.workspace, &req)?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }
}

/// Inspect PEM, Base64 DER, or raw DER X.509 certificate bytes using `sorane-trust`.
pub fn inspect_x509_bytes(bytes: &[u8]) -> Result<Vec<sorane_trust::X509CertSummary>, String> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        let trimmed = text.trim();
        if trimmed.contains("-----BEGIN CERTIFICATE-----") {
            let ders = sorane_trust::parse_pem_certificates(trimmed)
                .map_err(|e| format!("failed to parse PEM certificate(s): {e}"))?;
            let mut out = Vec::with_capacity(ders.len());
            for der in ders {
                let summary = sorane_trust::parse_x509_der(&der)
                    .ok_or_else(|| "failed to decode X.509 DER certificate".to_string())?;
                out.push(summary);
            }
            return Ok(out);
        }
        if let Some(summary) = sorane_trust::parse_x509_base64(trimmed) {
            return Ok(vec![summary]);
        }
    }
    if let Some(summary) = sorane_trust::parse_x509_der(bytes) {
        return Ok(vec![summary]);
    }
    Err("input is not a valid PEM, Base64, or DER X.509 certificate".to_string())
}

fn require_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument '{key}'"))
}

fn ok_response(id: Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn error_response(id: Value, code: i64, message: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
    .to_string()
}

/// Static MCP tool catalog exposed by [`McpServer`].
pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "workspace_list",
            "description": "List files in the Sorane workspace (deterministic sorted paths).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prefix": { "type": "string", "description": "Optional relative directory prefix." }
                }
            }
        },
        {
            "name": "workspace_read",
            "description": "Read a UTF-8 file from the Sorane workspace.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path." }
                }
            }
        },
        {
            "name": "mark_render",
            "description": "Render Markdown (with Sorane extensions) to sanitized HTML.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "markdown": { "type": "string", "description": "Inline Markdown source." },
                    "path": { "type": "string", "description": "Workspace-relative Markdown file path." }
                }
            }
        },
        {
            "name": "mark_lint",
            "description": "Lint Markdown source using sorane-mark rules.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "markdown": { "type": "string", "description": "Inline Markdown source." },
                    "path": { "type": "string", "description": "Workspace-relative Markdown file path." }
                }
            }
        },
        {
            "name": "xml_audit",
            "description": "Run static XML security audit (XXE, XInclude, XSLT, XSW) via sorane-xml.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "xml": { "type": "string", "description": "Inline XML content." },
                    "path": { "type": "string", "description": "Workspace-relative XML file path." }
                }
            }
        },
        {
            "name": "pdf_audit",
            "description": "Audit and inspect a PDF file from the workspace via sorane-pdf.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative PDF file path." }
                }
            }
        },
        {
            "name": "trust_inspect_x509",
            "description": "Inspect PEM, Base64, or DER X.509 certificate metadata via sorane-trust.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pem_or_base64": { "type": "string", "description": "Inline PEM or Base64 DER certificate." },
                    "path": { "type": "string", "description": "Workspace-relative certificate file path." }
                }
            }
        },
        {
            "name": "faq_diff_sources",
            "description": "Detect impacted, stale/unverified, uncovered, and broken OKF v0.3 FAQ source citations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "faq_dir": { "type": "string", "description": "Workspace-relative FAQ directory (default: docs/faq)." },
                    "changed_paths": { "type": "array", "items": { "type": "string" }, "description": "Changed source file paths." },
                    "source_dirs": { "type": "array", "items": { "type": "string" }, "description": "Directories to scan for uncovered docs." },
                    "today": { "type": "string", "description": "Reference ISO date YYYY-MM-DD." }
                }
            }
        },
        {
            "name": "faq_lint",
            "description": "Deterministically lint OKF v0.3 FAQ files for structure, sources, links, procedure IDs, AI disclosure, verification, and PII.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "faq_dir": { "type": "string", "description": "Workspace-relative FAQ directory (default: docs/faq)." },
                    "path": { "type": "string", "description": "Optional single workspace-relative FAQ file path." },
                    "markdown": { "type": "string", "description": "Optional inline FAQ Markdown to lint." },
                    "known_procedure_ids": { "type": "array", "items": { "type": "string" } },
                    "require_verified": { "type": "boolean" },
                    "today": { "type": "string", "description": "Reference ISO date YYYY-MM-DD." }
                }
            }
        },
        {
            "name": "faq_eval",
            "description": "Evaluate golden FAQ queries and out-of-scope prompts against deterministic closed-world search.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "faq_dir": { "type": "string", "description": "Workspace-relative FAQ directory (default: docs/faq)." },
                    "eval_path": { "type": "string", "description": "Workspace-relative eval dataset JSON (default: docs/faq/eval.json)." },
                    "eval_cases": { "type": "array", "items": { "type": "object" } },
                    "min_top1": { "type": "number" },
                    "min_top3": { "type": "number" },
                    "min_out_of_scope_accuracy": { "type": "number" }
                }
            }
        },
        {
            "name": "faq_propose",
            "description": "Validate an unverified AI FAQ draft via lint + eval and return isolated PR proposal metadata without publishing.",
            "inputSchema": {
                "type": "object",
                "required": ["target_path", "proposed_markdown"],
                "properties": {
                    "target_path": { "type": "string", "description": "Target FAQ path under faq_dir." },
                    "proposed_markdown": { "type": "string", "description": "Complete proposed OKF v0.3 FAQ Markdown." },
                    "faq_dir": { "type": "string" },
                    "eval_path": { "type": "string" },
                    "known_procedure_ids": { "type": "array", "items": { "type": "string" } },
                    "today": { "type": "string" },
                    "proposal_dir": { "type": "string" }
                }
            }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use sorane_workspace::MemoryBackend;

    fn server() -> McpServer<MemoryBackend> {
        let ws = MemoryBackend::new("test-ws")
            .with_file("docs/hello.md", b"# Hello Sorane\n\nBody text.\n".to_vec())
            .unwrap()
            .with_file("docs/safe.xml", b"<Doc><Item>OK</Item></Doc>".to_vec())
            .unwrap()
            .with_file(
                "docs/xxe.xml",
                br#"<!DOCTYPE doc [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><doc>&xxe;</doc>"#
                    .to_vec(),
            )
            .unwrap();
        McpServer::new(ws)
    }

    #[test]
    fn handles_initialize_notification_ping_and_tools_list() {
        let srv = server();
        let init_raw = srv
            .handle_json(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
            .unwrap();
        let init: Value = serde_json::from_str(&init_raw).unwrap();
        assert_eq!(init["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
        assert_eq!(init["result"]["serverInfo"]["name"], "sorane-mcp");

        assert!(
            srv.handle_json(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .is_none()
        );

        let ping_raw = srv
            .handle_json(r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#)
            .unwrap();
        let ping: Value = serde_json::from_str(&ping_raw).unwrap();
        assert_eq!(ping["id"], 2);

        let list_raw = srv
            .handle_json(r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)
            .unwrap();
        let list: Value = serde_json::from_str(&list_raw).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 11);
    }

    #[test]
    fn executes_workspace_mark_and_xml_tools() {
        let srv = server();

        let ws_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"workspace_list","arguments":{"prefix":"docs"}}}"#,
            )
            .unwrap();
        let ws: Value = serde_json::from_str(&ws_raw).unwrap();
        assert_eq!(ws["result"]["isError"], false);
        assert!(
            ws["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("docs/hello.md")
        );

        let read_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"workspace_read","arguments":{"path":"docs/hello.md"}}}"#,
            )
            .unwrap();
        let read: Value = serde_json::from_str(&read_raw).unwrap();
        assert!(
            read["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("Hello Sorane")
        );

        let render_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"mark_render","arguments":{"path":"docs/hello.md"}}}"#,
            )
            .unwrap();
        let render: Value = serde_json::from_str(&render_raw).unwrap();
        assert_eq!(render["result"]["isError"], false);
        assert!(
            render["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("Hello Sorane")
        );

        let lint_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"mark_lint","arguments":{"path":"docs/hello.md"}}}"#,
            )
            .unwrap();
        let lint: Value = serde_json::from_str(&lint_raw).unwrap();
        assert_eq!(lint["result"]["isError"], false);

        let safe_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"xml_audit","arguments":{"path":"docs/safe.xml"}}}"#,
            )
            .unwrap();
        let safe_resp: Value = serde_json::from_str(&safe_raw).unwrap();
        let safe_report: Value =
            serde_json::from_str(safe_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(safe_report["safe"], true);

        let xxe_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":15,"method":"tools/call","params":{"name":"xml_audit","arguments":{"path":"docs/xxe.xml"}}}"#,
            )
            .unwrap();
        let xxe_resp: Value = serde_json::from_str(&xxe_raw).unwrap();
        let xxe_report: Value =
            serde_json::from_str(xxe_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(xxe_report["safe"], false);

        let unknown_raw = srv
            .handle_json(
                r#"{"jsonrpc":"2.0","id":16,"method":"tools/call","params":{"name":"no_such_tool","arguments":{}}}"#,
            )
            .unwrap();
        let unknown: Value = serde_json::from_str(&unknown_raw).unwrap();
        assert_eq!(unknown["error"]["code"], -32602);
    }

    #[test]
    fn executes_faq_curation_tools_via_mcp() {
        let ws = MemoryBackend::new("faq-mcp")
            .with_file("docs/architecture.md", b"# Arch\n".to_vec())
            .unwrap()
            .with_file(
                "docs/faq/guide.md",
                br#"---
type: faq
profile: sorane-okf/0.3
title: Guide
id: faq-guide
keywords: ["sorane", "license"]
updated: "2026-12-30"
verified:
  by: human:maintainer
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/architecture.md
---

## What is Sorane's license?

Dual-licensed under MIT OR Apache-2.0.
"#
                .to_vec(),
            )
            .unwrap()
            .with_file(
                "docs/faq/eval.json",
                r#"{"cases":[{"query":"Sorane license","expected_id":"faq-guide"},{"query":"明日の東京の天気","out_of_scope":true}]}"#
                    .as_bytes()
                    .to_vec(),
            )
            .unwrap();
        let srv = McpServer::new(ws);

        for (id, name, args) in [
            (
                20,
                "faq_diff_sources",
                json!({ "changed_paths": ["docs/architecture.md"], "today": "2026-12-30" }),
            ),
            (
                21,
                "faq_lint",
                json!({ "require_verified": true, "today": "2026-12-30" }),
            ),
            (22, "faq_eval", json!({})),
        ] {
            let req = json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            })
            .to_string();
            let raw = srv.handle_json(&req).unwrap();
            let resp: Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(resp["result"]["isError"], false, "{name} failed: {resp}");
        }

        let prop_req = json!({
            "jsonrpc": "2.0",
            "id": 23,
            "method": "tools/call",
            "params": {
                "name": "faq_propose",
                "arguments": {
                    "target_path": "docs/faq/new-draft.md",
                    "proposed_markdown": "---\ntype: faq\nprofile: sorane-okf/0.3\ntitle: Draft\nid: faq-draft\ngenerated:\n  by: ai:agent\n  at: \"2026-12-30T00:00:00Z\"\nverified: null\naiDisclosureNote: Drafted by AI for human review.\nsources:\n  - resource: docs/architecture.md\n---\n\n## How are docs organized?\n\nInside docs/ directory.\n"
                }
            }
        })
        .to_string();
        let prop_raw = srv.handle_json(&prop_req).unwrap();
        let prop_resp: Value = serde_json::from_str(&prop_raw).unwrap();
        let prop_body: Value =
            serde_json::from_str(prop_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(prop_body["ok"], true);
    }
}
