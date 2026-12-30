// SPDX-License-Identifier: MIT OR Apache-2.0

//! Unified `sorane` CLI entrypoint for auditing, verifying, rendering, linting,
//! and serving the integrated MCP toolset.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

use serde_json::json;
use sorane_mcp::{McpServer, inspect_x509_bytes};
use sorane_workspace::{LocalFsBackend, MAX_WORKSPACE_FILE_BYTES};

const USAGE: &str = "\
sorane — Unified CLI for the Sorane AI-native document ecosystem

USAGE:
  sorane info [--json]
  sorane audit <file> [--json]
  sorane verify x509 <file> [--json]
  sorane render <input.md> [-o <output.html>]
  sorane lint <input.md> [--json]
  sorane mcp [--workspace <dir>]
  sorane --help | --version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(err) => {
            let _ = writeln!(io::stderr(), "error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    };
    let rest = &args[1..];
    match cmd {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" | "version" => {
            println!("sorane {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "info" => cmd_info(rest),
        "audit" => cmd_audit(rest),
        "verify" => cmd_verify(rest),
        "render" => cmd_render(rest),
        "lint" => cmd_lint(rest),
        "mcp" => cmd_mcp(rest),
        other => Err(format!("unknown subcommand '{other}'\n\n{USAGE}")),
    }
}

fn cmd_info(args: &[String]) -> Result<ExitCode, String> {
    let as_json = args.iter().any(|a| a == "--json");
    let info = json!({
        "name": "sorane",
        "version": env!("CARGO_PKG_VERSION"),
        "stack": {
            "sorane-workspace": env!("CARGO_PKG_VERSION"),
            "sorane-mcp": env!("CARGO_PKG_VERSION"),
            "sorane-mark": "1.1.0",
            "sorane-pdf": "0.2.0",
            "sorane-trust": "0.2.1",
            "sorane-xml": "1.3.0"
        },
        "capabilities": ["workspace", "mcp", "audit", "verify", "render", "lint"]
    });
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?
        );
    } else {
        println!("sorane {}", env!("CARGO_PKG_VERSION"));
        println!("Capabilities: workspace, mcp, audit, verify, render, lint");
        println!(
            "Linked core crates: sorane-mark 1.1.0, sorane-pdf 0.2.0, sorane-trust 0.2.1, sorane-xml 1.3.0"
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn read_bounded(path: &str) -> Result<Vec<u8>, String> {
    let meta = fs::metadata(path).map_err(|e| format!("failed to stat '{path}': {e}"))?;
    if meta.len() > MAX_WORKSPACE_FILE_BYTES as u64 {
        return Err(format!("'{path}' exceeds 32 MiB limit"));
    }
    fs::read(path).map_err(|e| format!("failed to read '{path}': {e}"))
}

fn cmd_audit(args: &[String]) -> Result<ExitCode, String> {
    let mut file: Option<&str> = None;
    let mut as_json = false;
    for arg in args {
        if arg == "--json" {
            as_json = true;
        } else if file.is_none() {
            file = Some(arg.as_str());
        } else {
            return Err(format!("unexpected argument '{arg}'"));
        }
    }
    let path = file.ok_or("usage: sorane audit <file> [--json]")?;
    let bytes = read_bounded(path)?;
    let is_pdf = Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
        || bytes.starts_with(b"%PDF-");

    let (safe, output) = if is_pdf {
        let report = sorane_pdf::audit_pdf_security(&bytes);
        let safe = report.safe;
        let out = if as_json {
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        } else {
            format!(
                "PDF audit: {} (safe={}, findings={})",
                path,
                report.safe,
                report.findings.len()
            )
        };
        (safe, out)
    } else {
        let report = sorane_xml::audit_xml_security(&bytes);
        let safe = report.safe;
        let out = if as_json {
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        } else {
            format!(
                "XML audit: {} (safe={}, findings={})",
                path,
                report.safe,
                report.findings.len()
            )
        };
        (safe, out)
    };
    println!("{output}");
    Ok(if safe {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn cmd_verify(args: &[String]) -> Result<ExitCode, String> {
    let Some(kind) = args.first().map(String::as_str) else {
        return Err("usage: sorane verify x509 <file> [--json]".into());
    };
    if kind != "x509" {
        return Err(format!(
            "unsupported verify target '{kind}' (expected 'x509')"
        ));
    }
    let mut file: Option<&str> = None;
    let mut as_json = false;
    for arg in &args[1..] {
        if arg == "--json" {
            as_json = true;
        } else if file.is_none() {
            file = Some(arg.as_str());
        } else {
            return Err(format!("unexpected argument '{arg}'"));
        }
    }
    let path = file.ok_or("usage: sorane verify x509 <file> [--json]")?;
    let bytes = read_bounded(path)?;
    let summaries = inspect_x509_bytes(&bytes)?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&summaries).map_err(|e| e.to_string())?
        );
    } else {
        for (idx, cert) in summaries.iter().enumerate() {
            println!(
                "[#{}] subject={} issuer={} not_after={}",
                idx + 1,
                cert.subject.as_deref().unwrap_or("-"),
                cert.issuer.as_deref().unwrap_or("-"),
                cert.not_after.as_deref().unwrap_or("-")
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_render(args: &[String]) -> Result<ExitCode, String> {
    let mut input: Option<&str> = None;
    let mut output: Option<&str> = None;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "-o" | "--output" => {
                idx += 1;
                let out = args.get(idx).ok_or("missing path after -o")?;
                output = Some(out.as_str());
            }
            arg if input.is_none() => input = Some(arg),
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let path = input.ok_or("usage: sorane render <input.md> [-o <output.html>]")?;
    let bytes = read_bounded(path)?;
    let source = String::from_utf8(bytes).map_err(|_| format!("'{path}' is not valid UTF-8"))?;
    let doc = sorane_mark::render(&source, &sorane_mark::RenderOptions::default())
        .map_err(|e| format!("render failed: {e}"))?;
    if let Some(out_path) = output {
        fs::write(out_path, doc.html.as_bytes())
            .map_err(|e| format!("failed to write '{out_path}': {e}"))?;
    } else {
        print!("{}", doc.html);
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_lint(args: &[String]) -> Result<ExitCode, String> {
    let mut input: Option<&str> = None;
    let mut as_json = false;
    for arg in args {
        if arg == "--json" {
            as_json = true;
        } else if input.is_none() {
            input = Some(arg.as_str());
        } else {
            return Err(format!("unexpected argument '{arg}'"));
        }
    }
    let path = input.ok_or("usage: sorane lint <input.md> [--json]")?;
    let bytes = read_bounded(path)?;
    let source = String::from_utf8(bytes).map_err(|_| format!("'{path}' is not valid UTF-8"))?;
    let report = sorane_mark::lint(
        &source,
        &sorane_mark::RenderOptions::default(),
        &sorane_mark::LintOptions::default(),
    )
    .map_err(|e| format!("lint failed: {e}"))?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        println!("{}: {} issue(s)", path, report.issues.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_mcp(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => {
                idx += 1;
                workspace_dir = args
                    .get(idx)
                    .ok_or("missing directory after --workspace")?
                    .clone();
            }
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let server = McpServer::new(backend);
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("stdin read error: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.handle_json(&line) {
            writeln!(out, "{reply}").map_err(|e| format!("stdout write error: {e}"))?;
            out.flush()
                .map_err(|e| format!("stdout flush error: {e}"))?;
        }
    }
    Ok(ExitCode::SUCCESS)
}
