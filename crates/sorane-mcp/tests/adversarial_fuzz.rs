// SPDX-License-Identifier: MIT OR Apache-2.0
//! Deterministic adversarial fuzz-regression tests for `sorane-mcp`.

use sorane_mcp::{McpLimits, McpServer};
use sorane_workspace::MemoryBackend;

fn make_server() -> McpServer<MemoryBackend> {
    let ws = MemoryBackend::new("fuzz-ws")
        .with_file("docs/hello.md", b"# Hello\n".to_vec())
        .expect("seed file");
    McpServer::with_limits(
        ws,
        McpLimits {
            max_request_bytes: 4096,
            max_inline_input_bytes: 2048,
            max_tool_calls: 50,
            max_consecutive_errors: 100,
            strict_classification: false,
        },
    )
}

#[test]
fn mcp_survives_malformed_nested_control_and_traversal_inputs() {
    let srv = make_server();

    let mut deep_json = String::new();
    for _ in 0..80 {
        deep_json.push_str("{\"a\":");
    }
    deep_json.push('1');
    for _ in 0..80 {
        deep_json.push('}');
    }

    let oversized = "x".repeat(5000);
    let inputs = [
        "",
        "   ",
        "not json at all",
        "[]",
        "null",
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"workspace_read\",\"arguments\":{\"path\":\"../../etc/passwd\"}}}",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"workspace_read\",\"arguments\":{\"path\":\"/etc/passwd\"}}}",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"workspace_read\",\"arguments\":{\"path\":\"docs/hello.md\",\"unexpected\":true}}}",
        "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"nonexistent_tool\",\"arguments\":{}}}",
        "{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"unknown\u{0}method\",\"params\":{}}",
        &deep_json,
        &oversized,
    ];

    for raw in inputs {
        let _ = srv.handle_json(raw);
    }

    // Traversal must not leak content; oversized request must return an error response.
    let trav = srv
        .handle_json(r#"{"jsonrpc":"2.0","id":99,"method":"tools/call","params":{"name":"workspace_read","arguments":{"path":"../../etc/passwd"}}}"#)
        .expect("response");
    assert!(
        trav.contains("error") || trav.contains("isError\":true"),
        "expected traversal failure, got: {trav}"
    );
    let big = srv.handle_json(&oversized).expect("oversized response");
    assert!(
        big.contains("error"),
        "expected oversized error, got: {big}"
    );
}
