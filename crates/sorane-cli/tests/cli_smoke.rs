// SPDX-License-Identifier: MIT OR Apache-2.0

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

fn sorane_bin() -> &'static str {
    env!("CARGO_BIN_EXE_sorane")
}

#[test]
fn info_outputs_json_stack_versions() {
    let out = Command::new(sorane_bin())
        .args(["info", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["name"], "sorane");
    assert_eq!(json["stack"]["sorane-xml"], "1.3.0");
}

#[test]
fn audit_xml_returns_0_for_safe_and_2_for_xxe() {
    let dir = std::env::temp_dir().join(format!("sorane-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let safe_xml = dir.join("safe.xml");
    let xxe_xml = dir.join("xxe.xml");
    let md = dir.join("sample.md");

    std::fs::write(&safe_xml, "<Root><Ok>1</Ok></Root>").unwrap();
    std::fs::write(
        &xxe_xml,
        r#"<!DOCTYPE d [<!ENTITY e SYSTEM "file:///etc/passwd">]><d>&e;</d>"#,
    )
    .unwrap();
    std::fs::write(&md, "# Title\n\nParagraph.\n").unwrap();

    let ok = Command::new(sorane_bin())
        .args(["audit", safe_xml.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));

    let bad = Command::new(sorane_bin())
        .args(["audit", xxe_xml.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));

    let rendered = Command::new(sorane_bin())
        .args(["render", md.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(rendered.status.success());
    assert!(String::from_utf8_lossy(&rendered.stdout).contains("Title"));

    let mut child = Command::new(sorane_bin())
        .args(["mcp", "--workspace", dir.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
        )
        .unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
        )
        .unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#).unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"workspace_read","arguments":{{"path":"safe.xml"}}}}}}"#
        )
        .unwrap();
    }
    let mcp_out = child.wait_with_output().unwrap();
    assert!(mcp_out.status.success());
    let lines: Vec<&str> = std::str::from_utf8(&mcp_out.stdout)
        .unwrap()
        .lines()
        .collect();
    assert_eq!(lines.len(), 3);
    let list: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 11);
    let read: Value = serde_json::from_str(lines[2]).unwrap();
    assert!(
        read["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("<Ok>1</Ok>")
    );

    let _ = std::fs::remove_dir_all(&dir);
}
