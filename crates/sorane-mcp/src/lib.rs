// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO unified Model Context Protocol (MCP) server for the Sorane ecosystem.
//!
//! Exposes read/audit/render/lint tools over any [`WorkspaceBackend`], making the same
//! tool handler usable from `sorane mcp` (stdio), local HTTP, and Cloudflare Workers.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use serde::Deserialize;
use serde_json::{Value, json};
use sorane_workspace::WorkspaceBackend;

pub mod faq;

/// MCP protocol version advertised by [`McpServer`].
pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";

/// Default maximum raw UTF-8 byte length for a single JSON-RPC request (4 MiB).
pub const DEFAULT_MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
/// Default maximum byte length for inline document/payload tool arguments (2 MiB).
pub const DEFAULT_MAX_INLINE_INPUT_BYTES: usize = 2 * 1024 * 1024;
/// Default maximum number of `tools/call` invocations per [`McpServer`] instance.
pub const DEFAULT_MAX_TOOL_CALLS: u32 = 1_000;
/// Default consecutive tool error threshold before auto-tripping the kill switch.
pub const DEFAULT_MAX_CONSECUTIVE_ERRORS: u32 = 10;

/// Execution, payload, and anomaly-stop limits enforced by [`McpServer`] (`SEC-AI-04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpLimits {
    /// Maximum raw UTF-8 byte length of a single JSON-RPC request payload.
    pub max_request_bytes: usize,
    /// Maximum byte length of an inline text/payload argument (`markdown`, `xml`, etc.).
    pub max_inline_input_bytes: usize,
    /// Maximum number of `tools/call` invocations permitted per server instance.
    pub max_tool_calls: u32,
    /// Maximum consecutive failed `tools/call` invocations before auto-tripping the kill switch.
    pub max_consecutive_errors: u32,
    /// When `true`, `workspace_read` fails closed unless Markdown frontmatter declares `PUBLIC`/`TLP:CLEAR`/`公開`.
    pub strict_classification: bool,
}

impl McpLimits {
    /// Strict public/AI profile treating unclassified Markdown as `CONFIDENTIAL`.
    pub fn strict_public() -> Self {
        Self {
            strict_classification: true,
            ..Self::default()
        }
    }
}

impl Default for McpLimits {
    fn default() -> Self {
        Self {
            max_request_bytes: DEFAULT_MAX_REQUEST_BYTES,
            max_inline_input_bytes: DEFAULT_MAX_INLINE_INPUT_BYTES,
            max_tool_calls: DEFAULT_MAX_TOOL_CALLS,
            max_consecutive_errors: DEFAULT_MAX_CONSECUTIVE_ERRORS,
            strict_classification: false,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceListArgs {
    prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceReadArgs {
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkTextArgs {
    markdown: Option<String>,
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct XmlAuditArgs {
    xml: Option<String>,
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PdfAuditArgs {
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustInspectX509Args {
    pem_or_base64: Option<String>,
    path: Option<String>,
}

/// Unified, transport-agnostic MCP server bound to a [`WorkspaceBackend`].
#[derive(Debug)]
pub struct McpServer<B> {
    workspace: B,
    limits: McpLimits,
    tool_calls: AtomicU32,
    consecutive_errors: AtomicU32,
    killed: AtomicBool,
}

impl<B: WorkspaceBackend> McpServer<B> {
    /// Create a new MCP server backed by `workspace` using [`McpLimits::default`].
    pub fn new(workspace: B) -> Self {
        Self::with_limits(workspace, McpLimits::default())
    }

    /// Create a new MCP server backed by `workspace` with explicit [`McpLimits`].
    pub fn with_limits(workspace: B, limits: McpLimits) -> Self {
        Self {
            workspace,
            limits,
            tool_calls: AtomicU32::new(0),
            consecutive_errors: AtomicU32::new(0),
            killed: AtomicBool::new(false),
        }
    }

    /// Borrow the underlying workspace backend.
    pub fn workspace(&self) -> &B {
        &self.workspace
    }

    /// Return the active [`McpLimits`] enforced by this server.
    pub fn limits(&self) -> McpLimits {
        self.limits
    }

    /// Return the number of `tools/call` requests accepted so far.
    pub fn tool_call_count(&self) -> u32 {
        self.tool_calls.load(Ordering::Acquire)
    }

    /// Return `true` if the kill switch has been tripped (manually or on anomaly).
    pub fn is_killed(&self) -> bool {
        self.killed.load(Ordering::Acquire)
    }

    /// Trip the kill switch so all subsequent `tools/call` requests are rejected.
    pub fn kill(&self) {
        self.killed.store(true, Ordering::Release);
    }

    fn record_error(&self) {
        let count = self.consecutive_errors.fetch_add(1, Ordering::AcqRel) + 1;
        if self.limits.max_consecutive_errors > 0 && count >= self.limits.max_consecutive_errors {
            self.killed.store(true, Ordering::Release);
        }
    }

    fn check_inline_limit(&self, label: &str, len: usize) -> Result<(), String> {
        if len > self.limits.max_inline_input_bytes {
            return Err(format!(
                "inline '{label}' argument exceeds {} byte limit",
                self.limits.max_inline_input_bytes
            ));
        }
        Ok(())
    }

    /// Process a single JSON-RPC 2.0 request line and return the serialized response.
    ///
    /// Returns `None` for notifications (requests without an `id` field), per JSON-RPC 2.0.
    pub fn handle_json(&self, raw_request: &str) -> Option<String> {
        if raw_request.len() > self.limits.max_request_bytes {
            return Some(error_response(
                Value::Null,
                -32600,
                "request exceeds maximum byte limit",
            ));
        }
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
        if self.is_killed() {
            return error_response(id, -32000, "MCP server halted by kill switch");
        }
        let budget_res =
            self.tool_calls
                .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
                    (count < self.limits.max_tool_calls).then_some(count + 1)
                });
        if budget_res.is_err() {
            self.killed.store(true, Ordering::Release);
            return error_response(id, -32000, "MCP server tool call budget exceeded");
        }

        if !params.is_object() {
            self.record_error();
            return error_response(id, -32602, "tool call 'params' must be a JSON object");
        }
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            self.record_error();
            return error_response(id, -32602, "missing tool 'name'");
        };
        let empty_args = Value::Object(serde_json::Map::new());
        let args = match params.get("arguments") {
            None | Some(Value::Null) => &empty_args,
            Some(v) if v.is_object() => v,
            Some(_) => {
                self.record_error();
                return error_response(id, -32602, "tool 'arguments' must be a JSON object");
            }
        };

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
            _ => {
                self.record_error();
                return error_response(id, -32602, &format!("unknown tool: {name}"));
            }
        };

        match result {
            Ok(text) => {
                self.consecutive_errors.store(0, Ordering::Release);
                let untrusted_document = matches!(name, "workspace_read" | "mark_render");
                ok_response(
                    id,
                    json!({
                        "content": [{ "type": "text", "text": text }],
                        "isError": false,
                        "_meta": {
                            "sorane/contentTrust": if untrusted_document {
                                "untrusted_document_data"
                            } else {
                                "structured_tool_output"
                            },
                            "sorane/treatAsDataOnly": true,
                            "sorane/untrustedData": untrusted_document,
                            "sorane/sourceTool": name
                        }
                    }),
                )
            }
            Err(err) => {
                self.record_error();
                ok_response(
                    id,
                    json!({
                        "content": [{ "type": "text", "text": err }],
                        "isError": true,
                        "_meta": {
                            "sorane/contentTrust": "tool_error",
                            "sorane/treatAsDataOnly": true,
                            "sorane/sourceTool": name
                        }
                    }),
                )
            }
        }
    }

    fn tool_workspace_list(&self, args: &Value) -> Result<String, String> {
        let req: WorkspaceListArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid workspace_list arguments: {e}"))?;
        let entries = self
            .workspace
            .list_entries(req.prefix.as_deref())
            .map_err(|e| e.to_string())?;
        let payload = json!({
            "workspace": self.workspace.metadata(),
            "entries": entries,
        });
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
    }

    fn tool_workspace_read(&self, args: &Value) -> Result<String, String> {
        let req: WorkspaceReadArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid workspace_read arguments: {e}"))?;
        let text = self
            .workspace
            .read_utf8(&req.path)
            .map_err(|e| e.to_string())?;
        let lower_path = req.path.to_ascii_lowercase();
        if lower_path.ends_with(".md") || lower_path.ends_with(".markdown") {
            if self.limits.strict_classification {
                let cls = extract_frontmatter_classification(&text);
                let allowed = cls
                    .as_deref()
                    .map(|s| s.trim().to_ascii_uppercase())
                    .is_some_and(|s| matches!(s.as_str(), "PUBLIC" | "TLP:CLEAR" | "公開"));
                if !allowed {
                    return Err(format!(
                        "classification gate rejected {} (label={:?}; unclassified defaults to CONFIDENTIAL)",
                        req.path, cls
                    ));
                }
            }
            return Ok(strip_internal_and_redacted(&text));
        }
        Ok(text)
    }

    fn load_text_arg(
        &self,
        inline: Option<String>,
        path: Option<String>,
        inline_key: &str,
    ) -> Result<String, String> {
        if let Some(text) = inline {
            self.check_inline_limit(inline_key, text.len())?;
            return Ok(text);
        }
        if let Some(p) = path {
            return self.workspace.read_utf8(&p).map_err(|e| e.to_string());
        }
        Err(format!("provide either '{inline_key}' or 'path'"))
    }

    fn load_bytes_arg(
        &self,
        inline: Option<String>,
        path: Option<String>,
        inline_key: &str,
    ) -> Result<Vec<u8>, String> {
        if let Some(text) = inline {
            self.check_inline_limit(inline_key, text.len())?;
            return Ok(text.into_bytes());
        }
        if let Some(p) = path {
            return self.workspace.read_file(&p).map_err(|e| e.to_string());
        }
        Err(format!("provide either '{inline_key}' or 'path'"))
    }

    fn tool_mark_render(&self, args: &Value) -> Result<String, String> {
        let req: MarkTextArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid mark_render arguments: {e}"))?;
        let source = self.load_text_arg(req.markdown, req.path, "markdown")?;
        let doc = sorane_mark::render(&source, &sorane_mark::RenderOptions::default())
            .map_err(|e| format!("mark render error: {e}"))?;
        Ok(doc.html)
    }

    fn tool_mark_lint(&self, args: &Value) -> Result<String, String> {
        let req: MarkTextArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid mark_lint arguments: {e}"))?;
        let source = self.load_text_arg(req.markdown, req.path, "markdown")?;
        let report = sorane_mark::lint(
            &source,
            &sorane_mark::RenderOptions::default(),
            &sorane_mark::LintOptions::default(),
        )
        .map_err(|e| format!("mark lint error: {e}"))?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_xml_audit(&self, args: &Value) -> Result<String, String> {
        let req: XmlAuditArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid xml_audit arguments: {e}"))?;
        let bytes = self.load_bytes_arg(req.xml, req.path, "xml")?;
        let report = sorane_xml::audit_xml_security(&bytes);
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    fn tool_pdf_audit(&self, args: &Value) -> Result<String, String> {
        let req: PdfAuditArgs = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid pdf_audit arguments: {e}"))?;
        let bytes = self
            .workspace
            .read_file(&req.path)
            .map_err(|e| e.to_string())?;
        let audit = sorane_pdf::audit_pdf_security(&bytes);
        let inspection = sorane_pdf::inspect_pdf(&bytes).ok();
        let payload = json!({
            "audit": audit,
            "inspection": inspection,
        });
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())
    }

    fn tool_trust_inspect_x509(&self, args: &Value) -> Result<String, String> {
        let req: TrustInspectX509Args = serde_json::from_value(args.clone())
            .map_err(|e| format!("invalid trust_inspect_x509 arguments: {e}"))?;
        let bytes = self.load_bytes_arg(req.pem_or_base64, req.path, "pem_or_base64")?;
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
        if let Some(md) = req.markdown.as_deref() {
            self.check_inline_limit("markdown", md.len())?;
        }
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
        self.check_inline_limit("proposed_markdown", req.proposed_markdown.len())?;
        let report = faq::faq_propose(&self.workspace, &req)?;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }
}

/// Inspect PEM, Base64 DER, or raw DER X.509 certificate bytes using `sorane-trust`.
/// Extract `classification` / `tlp` / `sensitivity` from YAML frontmatter.
fn extract_frontmatter_classification(markdown: &str) -> Option<String> {
    let trimmed = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let rest = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))?;
    for line in rest.lines() {
        let t = line.trim();
        if t == "---" {
            break;
        }
        let Some((k, v)) = t.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        if matches!(
            key.as_str(),
            "classification" | "tlp" | "sensitivity" | "security_classification" | "機密区分"
        ) {
            let val = v.trim().trim_matches(|c| c == '"' || c == '\'').trim();
            if !val.is_empty() {
                return Some(val.to_owned());
            }
        }
    }
    None
}

/// Remove `:::internal-only ... :::` blocks and scrub `[redacted: ...]` spans.
fn strip_internal_and_redacted(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut internal_len: Option<usize> = None;
    let mut code_fence: Option<(u8, usize)> = None;

    for line in markdown.split_inclusive('\n') {
        let stripped = line.trim_end_matches(['\r', '\n']);
        let trimmed = stripped.trim_start_matches([' ', '\t']);

        if let Some((fch, flen)) = code_fence {
            out.push_str(line);
            let run = trimmed.bytes().take_while(|&b| b == fch).count();
            if run >= flen && trimmed[run..].trim().is_empty() {
                code_fence = None;
            }
            continue;
        }
        if let Some(ilen) = internal_len {
            let colons = trimmed.bytes().take_while(|&b| b == b':').count();
            if colons >= ilen && trimmed[colons..].trim().is_empty() {
                internal_len = None;
            }
            continue;
        }
        let first = trimmed.as_bytes().first().copied();
        if matches!(first, Some(b'`' | b'~')) {
            let fch = first.unwrap_or(b'`');
            let run = trimmed.bytes().take_while(|&b| b == fch).count();
            if run >= 3 {
                code_fence = Some((fch, run));
                out.push_str(line);
                continue;
            }
        }
        let colons = trimmed.bytes().take_while(|&b| b == b':').count();
        if colons >= 3 {
            let info = trimmed[colons..].trim().to_ascii_lowercase();
            if info == "internal-only"
                || info.starts_with("internal-only ")
                || info == "{internal-only}"
            {
                internal_len = Some(colons);
                continue;
            }
        }

        let mut rest = line;
        while let Some(open) = rest.find('[') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let is_red = after
                .as_bytes()
                .get(..8)
                .is_some_and(|p| p.eq_ignore_ascii_case(b"redacted"));
            if is_red {
                let tail = &after[8..];
                if matches!(tail.chars().next(), Some(']' | ':'))
                    && let Some(close) = tail.find(']')
                {
                    out.push_str("[REDACTED]");
                    rest = &tail[close + 1..];
                    continue;
                }
            }
            out.push('[');
            rest = after;
        }
        out.push_str(rest);
    }
    out
}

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
    let eval_case_schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["query"],
        "properties": {
            "query": { "type": "string" },
            "expected_id": { "type": ["string", "null"] },
            "out_of_scope": { "type": "boolean" }
        }
    });
    json!([
        {
            "name": "workspace_list",
            "description": "List files in the Sorane workspace (deterministic sorted paths).",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "prefix": { "type": "string", "description": "Optional relative directory prefix." }
                }
            }
        },
        {
            "name": "workspace_read",
            "description": "Read a UTF-8 file from the Sorane workspace (untrusted document data).",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false,
                "untrustedContentHint": true
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path." }
                }
            }
        },
        {
            "name": "mark_render",
            "description": "Render Markdown (with Sorane extensions) to sanitized HTML (untrusted document data).",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false,
                "untrustedContentHint": true
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "markdown": { "type": "string", "description": "Inline Markdown source." },
                    "path": { "type": "string", "description": "Workspace-relative Markdown file path." }
                }
            }
        },
        {
            "name": "mark_lint",
            "description": "Lint Markdown source using sorane-mark rules.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "markdown": { "type": "string", "description": "Inline Markdown source." },
                    "path": { "type": "string", "description": "Workspace-relative Markdown file path." }
                }
            }
        },
        {
            "name": "xml_audit",
            "description": "Run static XML security audit (XXE, XInclude, XSLT, XSW) via sorane-xml.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "xml": { "type": "string", "description": "Inline XML content." },
                    "path": { "type": "string", "description": "Workspace-relative XML file path." }
                }
            }
        },
        {
            "name": "pdf_audit",
            "description": "Audit and inspect a PDF file from the workspace via sorane-pdf.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative PDF file path." }
                }
            }
        },
        {
            "name": "trust_inspect_x509",
            "description": "Inspect PEM, Base64, or DER X.509 certificate metadata via sorane-trust.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "pem_or_base64": { "type": "string", "description": "Inline PEM or Base64 DER certificate." },
                    "path": { "type": "string", "description": "Workspace-relative certificate file path." }
                }
            }
        },
        {
            "name": "faq_diff_sources",
            "description": "Detect impacted, stale/unverified, uncovered, and broken OKF v0.3 FAQ source citations.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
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
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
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
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "faq_dir": { "type": "string", "description": "Workspace-relative FAQ directory (default: docs/faq)." },
                    "eval_path": { "type": "string", "description": "Workspace-relative eval dataset JSON (default: docs/faq/eval.json)." },
                    "eval_cases": { "type": "array", "items": eval_case_schema.clone() },
                    "min_top1": { "type": "number" },
                    "min_top3": { "type": "number" },
                    "min_out_of_scope_accuracy": { "type": "number" }
                }
            }
        },
        {
            "name": "faq_propose",
            "description": "Validate an unverified AI FAQ draft via lint + eval and return isolated PR proposal metadata without publishing.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            },
            "inputSchema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["target_path", "proposed_markdown"],
                "properties": {
                    "target_path": { "type": "string", "description": "Target FAQ path under faq_dir." },
                    "proposed_markdown": { "type": "string", "description": "Complete proposed OKF v0.3 FAQ Markdown." },
                    "faq_dir": { "type": "string" },
                    "eval_path": { "type": "string" },
                    "eval_cases": { "type": "array", "items": eval_case_schema },
                    "known_procedure_ids": { "type": "array", "items": { "type": "string" } },
                    "today": { "type": "string" },
                    "proposal_dir": { "type": "string" },
                    "min_top1": { "type": "number" },
                    "min_top3": { "type": "number" },
                    "min_out_of_scope_accuracy": { "type": "number" }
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

    #[test]
    fn enforces_annotations_strict_schemas_and_untrusted_meta() {
        let srv = server();
        let list_raw = srv
            .handle_json(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .unwrap();
        let list: Value = serde_json::from_str(&list_raw).unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 11);

        for tool in tools {
            let name = tool["name"].as_str().unwrap();
            assert_eq!(
                tool["annotations"]["readOnlyHint"], true,
                "{name} missing readOnlyHint"
            );
            assert_eq!(
                tool["annotations"]["destructiveHint"], false,
                "{name} missing destructiveHint"
            );
            assert_eq!(
                tool["inputSchema"]["additionalProperties"], false,
                "{name} missing additionalProperties: false"
            );
            if matches!(name, "workspace_read" | "mark_render") {
                assert_eq!(
                    tool["annotations"]["untrustedContentHint"], true,
                    "{name} missing untrustedContentHint"
                );
            }
        }

        // Untrusted-data framing metadata on workspace_read and mark_render.
        for (id, name, args) in [
            (2, "workspace_read", json!({ "path": "docs/hello.md" })),
            (3, "mark_render", json!({ "path": "docs/hello.md" })),
        ] {
            let req = json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            })
            .to_string();
            let resp: Value = serde_json::from_str(&srv.handle_json(&req).unwrap()).unwrap();
            assert_eq!(
                resp["result"]["_meta"]["sorane/contentTrust"],
                "untrusted_document_data"
            );
            assert_eq!(resp["result"]["_meta"]["sorane/treatAsDataOnly"], true);
            assert_eq!(resp["result"]["_meta"]["sorane/untrustedData"], true);
            assert_eq!(resp["result"]["_meta"]["sorane/sourceTool"], name);
        }

        // Unknown fields rejected on both non-FAQ and FAQ tools.
        for (id, name, args) in [
            (
                10,
                "workspace_read",
                json!({ "path": "docs/hello.md", "extra": 1 }),
            ),
            (
                11,
                "mark_render",
                json!({ "markdown": "# hi", "evil": true }),
            ),
            (12, "xml_audit", json!({ "xml": "<a/>", "extra": "x" })),
            (13, "faq_lint", json!({ "bogus": true })),
            (
                14,
                "faq_propose",
                json!({
                    "target_path": "docs/faq/a.md",
                    "proposed_markdown": "# a",
                    "unknown_field": 1
                }),
            ),
        ] {
            let req = json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": args }
            })
            .to_string();
            let resp: Value = serde_json::from_str(&srv.handle_json(&req).unwrap()).unwrap();
            assert_eq!(
                resp["result"]["isError"], true,
                "{name} should reject unknown fields"
            );
        }
    }

    #[test]
    fn enforces_byte_limits_step_budget_and_kill_switch() {
        let ws = MemoryBackend::new("limit-ws")
            .with_file("docs/hello.md", b"# Hello\n".to_vec())
            .unwrap();
        let limits = McpLimits {
            max_request_bytes: 512,
            max_inline_input_bytes: 32,
            max_tool_calls: 2,
            max_consecutive_errors: 2,
            ..McpLimits::default()
        };
        let srv = McpServer::with_limits(ws, limits);

        // Oversized JSON-RPC request rejected before parsing.
        let huge = format!("{{\"padding\":\"{}\"}}", "a".repeat(600));
        let resp: Value = serde_json::from_str(&srv.handle_json(&huge).unwrap()).unwrap();
        assert_eq!(resp["error"]["code"], -32600);

        // Oversized inline markdown rejected.
        let req_inline = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "mark_render", "arguments": { "markdown": "x".repeat(64) } }
        })
        .to_string();
        let resp_inline: Value =
            serde_json::from_str(&srv.handle_json(&req_inline).unwrap()).unwrap();
        assert_eq!(resp_inline["result"]["isError"], true);
        assert_eq!(srv.tool_call_count(), 1);

        // Second successful call consumes remaining budget.
        let req_ok = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "workspace_read", "arguments": { "path": "docs/hello.md" } }
        })
        .to_string();
        let resp_ok: Value = serde_json::from_str(&srv.handle_json(&req_ok).unwrap()).unwrap();
        assert_eq!(resp_ok["result"]["isError"], false);

        // Third call exceeds budget and trips kill switch.
        let resp_budget: Value = serde_json::from_str(&srv.handle_json(&req_ok).unwrap()).unwrap();
        assert_eq!(resp_budget["error"]["code"], -32000);
        assert!(srv.is_killed());

        // Consecutive errors auto-trip kill switch.
        let ws2 = MemoryBackend::new("err-ws");
        let srv_err = McpServer::with_limits(
            ws2,
            McpLimits {
                max_consecutive_errors: 2,
                ..McpLimits::default()
            },
        );
        let bad_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "workspace_read", "arguments": { "path": "missing.md" } }
        })
        .to_string();
        let _ = srv_err.handle_json(&bad_req).unwrap();
        assert!(!srv_err.is_killed());
        let _ = srv_err.handle_json(&bad_req).unwrap();
        assert!(srv_err.is_killed());
        let halted: Value = serde_json::from_str(&srv_err.handle_json(&bad_req).unwrap()).unwrap();
        assert_eq!(halted["error"]["code"], -32000);

        // Manual kill switch halts further calls.
        let srv_kill = server();
        srv_kill.kill();
        assert!(srv_kill.is_killed());
        let halted2: Value = serde_json::from_str(&srv_kill.handle_json(&req_ok).unwrap()).unwrap();
        assert_eq!(halted2["error"]["code"], -32000);
    }

    #[test]
    fn strict_classification_fails_closed_and_scrubs_internal_and_redacted() {
        let ws = MemoryBackend::new("cls-ws")
            .with_file("docs/unclassified.md", b"# Unclassified\nHello\n".to_vec())
            .unwrap()
            .with_file(
                "docs/conf.md",
                b"---\nclassification: CONFIDENTIAL\n---\nSecret\n".to_vec(),
            )
            .unwrap()
            .with_file(
                "docs/pub.md",
                b"---\ntlp: TLP:CLEAR\n---\n# Public\n:::internal-only\nLEAK_BLOCK\n:::\nNote [redacted: LEAK_INLINE]\n".to_vec(),
            )
            .unwrap();
        let srv = McpServer::with_limits(ws, McpLimits::strict_public());

        for path in ["docs/unclassified.md", "docs/conf.md"] {
            let req = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "workspace_read", "arguments": { "path": path } }
            })
            .to_string();
            let resp: Value = serde_json::from_str(&srv.handle_json(&req).unwrap()).unwrap();
            assert_eq!(
                resp["result"]["isError"], true,
                "expected reject for {path}"
            );
        }

        let ok_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "workspace_read", "arguments": { "path": "docs/pub.md" } }
        })
        .to_string();
        let resp: Value = serde_json::from_str(&srv.handle_json(&ok_req).unwrap()).unwrap();
        assert_eq!(resp["result"]["isError"], false);
        let text = resp["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("# Public"));
        assert!(text.contains("[REDACTED]"));
        assert!(!text.contains("LEAK_BLOCK"));
        assert!(!text.contains("LEAK_INLINE"));
    }
}
