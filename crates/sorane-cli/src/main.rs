// SPDX-License-Identifier: MIT OR Apache-2.0

//! Unified `sorane` CLI entrypoint for auditing, verifying, rendering, linting,
//! and serving the integrated MCP toolset.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

use serde_json::json;
use sorane_mcp::faq::{
    FaqDiffRequest, FaqEvalRequest, FaqLintRequest, FaqProposeRequest, faq_diff_sources, faq_eval,
    faq_lint, faq_propose,
};
use sorane_mcp::{McpLimits, McpServer, inspect_x509_bytes};
use sorane_workspace::{
    LocalFsBackend, MAX_WORKSPACE_FILE_BYTES, WorkspaceBackend, normalize_rel_path,
};

const USAGE: &str = "\
sorane — Unified CLI for the Sorane AI-native document ecosystem

USAGE:
  sorane info [--json]
  sorane audit <file> [--json]
  sorane verify x509 <file> [--json]
  sorane render <input.md> [-o <output.html>]
  sorane lint <input.md> [--json]
  sorane faq diff [--workspace <dir>] [--faq-dir <dir>] [--changed <p1,p2>] [--since <git-ref>] [--source-dirs <d1,d2>] [--today <YYYY-MM-DD>] [--json]
  sorane faq lint [--workspace <dir>] [--faq-dir <dir>] [--procedures <id1,id2>] [--require-verified] [--today <YYYY-MM-DD>] [--json]
  sorane faq eval [--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--min-top1 <f>] [--min-top3 <f>] [--min-oos <f>] [--json]
  sorane faq propose --target <relpath> --input <file.md> [--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--procedures <id1,id2>] [--proposal-dir <dir>] [--write-proposal <dir>] [--json]
  sorane mcp [--workspace <dir>] [--max-calls <n>] [--max-seconds <n>]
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
        "faq" => cmd_faq(rest),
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
        "capabilities": ["workspace", "mcp", "audit", "verify", "render", "lint", "faq"]
    });
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?
        );
    } else {
        println!("sorane {}", env!("CARGO_PKG_VERSION"));
        println!("Capabilities: workspace, mcp, audit, verify, render, lint, faq");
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

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn next_flag_value<'a>(args: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, String> {
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value after {flag}"))
}

fn validate_git_ref(raw: &str) -> Result<&str, String> {
    if raw.is_empty() || raw.len() > 128 {
        return Err("invalid --since ref: must be 1..=128 ASCII characters".into());
    }
    if raw.starts_with('-')
        || raw.starts_with('/')
        || raw.ends_with('/')
        || raw.contains("..")
        || raw.contains("@{")
        || raw.contains("//")
        || raw.ends_with(".lock")
    {
        return Err(format!(
            "invalid --since ref '{raw}': disallowed ref syntax"
        ));
    }
    if !raw
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-' | b'~' | b'^'))
    {
        return Err(format!(
            "invalid --since ref '{raw}': contains disallowed characters"
        ));
    }
    Ok(raw)
}

fn git_changed_paths(workspace_dir: &str, since_ref: &str) -> Result<Vec<String>, String> {
    let safe_ref = validate_git_ref(since_ref)?;
    let range = format!("{safe_ref}..HEAD");
    let output = Command::new("git")
        .args(["-C", workspace_dir, "diff", "--name-only", &range, "--"])
        .output()
        .map_err(|e| format!("failed to run git diff: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git diff {range} failed: {}", stderr.trim()));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect())
}

fn cmd_faq(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("usage: sorane faq <diff|lint|eval|propose> [options]".into());
    };
    let rest = &args[1..];
    match sub {
        "diff" => cmd_faq_diff(rest),
        "lint" => cmd_faq_lint(rest),
        "eval" => cmd_faq_eval(rest),
        "propose" => cmd_faq_propose(rest),
        other => Err(format!(
            "unknown faq subcommand '{other}' (expected diff, lint, eval, or propose)"
        )),
    }
}

fn cmd_faq_diff(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut faq_dir: Option<String> = None;
    let mut changed_paths = Vec::new();
    let mut source_dirs = Vec::new();
    let mut since_ref: Option<String> = None;
    let mut today: Option<String> = None;
    let mut as_json = false;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => workspace_dir = next_flag_value(args, &mut idx, "--workspace")?.into(),
            "--faq-dir" => faq_dir = Some(next_flag_value(args, &mut idx, "--faq-dir")?.into()),
            "--changed" => {
                changed_paths.extend(split_csv(next_flag_value(args, &mut idx, "--changed")?));
            }
            "--since" => since_ref = Some(next_flag_value(args, &mut idx, "--since")?.into()),
            "--source-dirs" => {
                source_dirs.extend(split_csv(next_flag_value(args, &mut idx, "--source-dirs")?));
            }
            "--today" => today = Some(next_flag_value(args, &mut idx, "--today")?.into()),
            "--json" => as_json = true,
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    if let Some(git_ref) = &since_ref {
        changed_paths.extend(git_changed_paths(&workspace_dir, git_ref)?);
    }
    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let report = faq_diff_sources(
        &backend,
        &FaqDiffRequest {
            faq_dir,
            changed_paths,
            source_dirs,
            today,
        },
    )?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "FAQ diff: checked={}, impacted={}, stale={}, uncovered={}, broken={}",
            report.checked_faqs,
            report.impacted_faqs.len(),
            report.stale_faqs.len(),
            report.uncovered_sources.len(),
            report.broken_sources.len()
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_faq_lint(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut faq_dir: Option<String> = None;
    let mut known_procedure_ids = Vec::new();
    let mut require_verified = false;
    let mut today: Option<String> = None;
    let mut as_json = false;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => workspace_dir = next_flag_value(args, &mut idx, "--workspace")?.into(),
            "--faq-dir" => faq_dir = Some(next_flag_value(args, &mut idx, "--faq-dir")?.into()),
            "--procedures" => {
                known_procedure_ids.extend(split_csv(next_flag_value(
                    args,
                    &mut idx,
                    "--procedures",
                )?));
            }
            "--require-verified" => require_verified = true,
            "--today" => today = Some(next_flag_value(args, &mut idx, "--today")?.into()),
            "--json" => as_json = true,
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let report = faq_lint(
        &backend,
        &FaqLintRequest {
            faq_dir,
            known_procedure_ids,
            require_verified,
            today,
            ..Default::default()
        },
    )?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "FAQ lint: ok={}, files={}, entries={}, errors={}, warnings={}",
            report.ok,
            report.checked_files,
            report.checked_entries,
            report.error_count,
            report.warning_count
        );
    }
    Ok(if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn cmd_faq_eval(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut faq_dir: Option<String> = None;
    let mut eval_path: Option<String> = None;
    let mut min_top1: Option<f64> = None;
    let mut min_top3: Option<f64> = None;
    let mut min_oos: Option<f64> = None;
    let mut as_json = false;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => workspace_dir = next_flag_value(args, &mut idx, "--workspace")?.into(),
            "--faq-dir" => faq_dir = Some(next_flag_value(args, &mut idx, "--faq-dir")?.into()),
            "--eval" => eval_path = Some(next_flag_value(args, &mut idx, "--eval")?.into()),
            "--min-top1" => {
                let raw = next_flag_value(args, &mut idx, "--min-top1")?;
                min_top1 = Some(
                    raw.parse::<f64>()
                        .map_err(|e| format!("invalid --min-top1: {e}"))?,
                );
            }
            "--min-top3" => {
                let raw = next_flag_value(args, &mut idx, "--min-top3")?;
                min_top3 = Some(
                    raw.parse::<f64>()
                        .map_err(|e| format!("invalid --min-top3: {e}"))?,
                );
            }
            "--min-oos" => {
                let raw = next_flag_value(args, &mut idx, "--min-oos")?;
                min_oos = Some(
                    raw.parse::<f64>()
                        .map_err(|e| format!("invalid --min-oos: {e}"))?,
                );
            }
            "--json" => as_json = true,
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let report = faq_eval(
        &backend,
        &FaqEvalRequest {
            faq_dir,
            eval_path,
            min_top1,
            min_top3,
            min_out_of_scope_accuracy: min_oos,
            ..Default::default()
        },
    )?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "FAQ eval: passed={}, top1={:.1}%, top3={:.1}%, oos={:.1}%",
            report.passed,
            report.top1_rate * 100.0,
            report.top3_rate * 100.0,
            report.out_of_scope_rate * 100.0
        );
    }
    Ok(if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn cmd_faq_propose(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut target_path: Option<String> = None;
    let mut input_path: Option<String> = None;
    let mut faq_dir: Option<String> = None;
    let mut eval_path: Option<String> = None;
    let mut proposal_dir: Option<String> = None;
    let mut write_proposal_dir: Option<String> = None;
    let mut known_procedure_ids = Vec::new();
    let mut as_json = false;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => workspace_dir = next_flag_value(args, &mut idx, "--workspace")?.into(),
            "--target" => target_path = Some(next_flag_value(args, &mut idx, "--target")?.into()),
            "--input" => input_path = Some(next_flag_value(args, &mut idx, "--input")?.into()),
            "--faq-dir" => faq_dir = Some(next_flag_value(args, &mut idx, "--faq-dir")?.into()),
            "--eval" => eval_path = Some(next_flag_value(args, &mut idx, "--eval")?.into()),
            "--procedures" => {
                known_procedure_ids.extend(split_csv(next_flag_value(
                    args,
                    &mut idx,
                    "--procedures",
                )?));
            }
            "--proposal-dir" => {
                proposal_dir = Some(next_flag_value(args, &mut idx, "--proposal-dir")?.into());
            }
            "--write-proposal" => {
                write_proposal_dir =
                    Some(next_flag_value(args, &mut idx, "--write-proposal")?.into());
            }
            "--json" => as_json = true,
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let target = target_path.ok_or("missing required --target <relpath>")?;
    let input = input_path.ok_or("missing required --input <file.md>")?;
    let bytes = read_bounded(&input)?;
    let proposed_markdown =
        String::from_utf8(bytes).map_err(|_| format!("'{input}' is not valid UTF-8"))?;

    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let result = faq_propose(
        &backend,
        &FaqProposeRequest {
            target_path: target.clone(),
            proposed_markdown: proposed_markdown.clone(),
            faq_dir,
            eval_path,
            known_procedure_ids,
            proposal_dir,
            ..Default::default()
        },
    )?;

    if result.ok
        && let Some(out_dir) = &write_proposal_dir
    {
        write_proposal_files(out_dir, &target, &proposed_markdown, &result)?;
    }

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
        );
    } else if result.ok {
        println!(
            "FAQ proposal ready: branch={} artifact={}",
            result.branch_name.as_deref().unwrap_or("-"),
            result.proposal_path.as_deref().unwrap_or("-")
        );
    } else {
        println!(
            "FAQ proposal rejected: {}",
            result.rejection_reason.as_deref().unwrap_or("gate failed")
        );
    }
    Ok(if result.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn write_proposal_files(
    out_dir: &str,
    target: &str,
    proposed_markdown: &str,
    result: &sorane_mcp::faq::FaqProposalResult,
) -> Result<(), String> {
    let out_path = Path::new(out_dir);
    if let Ok(meta) = fs::symlink_metadata(out_path)
        && meta.file_type().is_symlink()
    {
        return Err(format!(
            "proposal output directory must not be a symlink: '{out_dir}'"
        ));
    }
    fs::create_dir_all(out_path)
        .map_err(|e| format!("failed to create proposal dir '{out_dir}': {e}"))?;
    let raw_name = Path::new(target)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("proposal.md");
    let file_name = normalize_rel_path(raw_name).map_err(|e| e.to_string())?;
    if file_name.contains('/') {
        return Err(format!("invalid proposal filename '{file_name}'"));
    }
    let stem = file_name.strip_suffix(".md").unwrap_or(&file_name);
    let meta_name =
        normalize_rel_path(&format!("{stem}.proposal.json")).map_err(|e| e.to_string())?;

    let mut proposal_ws = LocalFsBackend::open(out_path).map_err(|e| e.to_string())?;
    proposal_ws
        .write_file(&file_name, proposed_markdown.as_bytes())
        .map_err(|e| e.to_string())?;
    let meta_json = serde_json::to_string_pretty(result).map_err(|e| e.to_string())?;
    proposal_ws
        .write_file(&meta_name, meta_json.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

enum LineRead {
    Eof,
    Line(String),
    TooLarge,
}

fn read_bounded_line<R: BufRead>(reader: &mut R, max_bytes: usize) -> io::Result<LineRead> {
    let cap = max_bytes.saturating_add(1);
    let mut buf = Vec::new();
    let n = reader
        .by_ref()
        .take(cap as u64)
        .read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(LineRead::Eof);
    }
    if buf.ends_with(b"\n") {
        buf.pop();
        if buf.ends_with(b"\r") {
            buf.pop();
        }
        if buf.len() > max_bytes {
            return Ok(LineRead::TooLarge);
        }
    } else if buf.len() > max_bytes {
        // Drain the rest of the oversized line so the next request stays aligned.
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            if let Some(pos) = chunk.iter().position(|&b| b == b'\n') {
                reader.consume(pos + 1);
                break;
            }
            let len = chunk.len();
            reader.consume(len);
        }
        return Ok(LineRead::TooLarge);
    } else if buf.ends_with(b"\r") {
        buf.pop();
    }
    let line = String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(LineRead::Line(line))
}

fn cmd_mcp(args: &[String]) -> Result<ExitCode, String> {
    let mut workspace_dir = ".".to_owned();
    let mut limits = McpLimits::default();
    let mut max_seconds: Option<u64> = None;
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => {
                workspace_dir = next_flag_value(args, &mut idx, "--workspace")?.to_owned();
            }
            "--max-calls" => {
                let raw = next_flag_value(args, &mut idx, "--max-calls")?;
                limits.max_tool_calls = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --max-calls: {e}"))?;
            }
            "--max-seconds" => {
                let raw = next_flag_value(args, &mut idx, "--max-seconds")?;
                max_seconds = Some(
                    raw.parse::<u64>()
                        .map_err(|e| format!("invalid --max-seconds: {e}"))?,
                );
            }
            other => return Err(format!("unexpected argument '{other}'")),
        }
        idx += 1;
    }
    let backend = LocalFsBackend::open(&workspace_dir).map_err(|e| e.to_string())?;
    let server = McpServer::with_limits(backend, limits);
    let started = Instant::now();
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut out = stdout.lock();

    loop {
        match read_bounded_line(&mut reader, limits.max_request_bytes)
            .map_err(|e| format!("stdin read error: {e}"))?
        {
            LineRead::Eof => break,
            LineRead::TooLarge => {
                if let Some(secs) = max_seconds
                    && started.elapsed().as_secs() >= secs
                {
                    server.kill();
                    let err = json!({
                        "jsonrpc": "2.0",
                        "id": null,
                        "error": { "code": -32000, "message": "MCP session time limit exceeded" }
                    });
                    writeln!(out, "{err}").map_err(|e| format!("stdout write error: {e}"))?;
                    out.flush()
                        .map_err(|e| format!("stdout flush error: {e}"))?;
                    break;
                }
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32600, "message": "request exceeds maximum byte limit" }
                });
                writeln!(out, "{err}").map_err(|e| format!("stdout write error: {e}"))?;
                out.flush()
                    .map_err(|e| format!("stdout flush error: {e}"))?;
            }
            LineRead::Line(line) => {
                if let Some(secs) = max_seconds
                    && started.elapsed().as_secs() >= secs
                {
                    server.kill();
                    let err = json!({
                        "jsonrpc": "2.0",
                        "id": null,
                        "error": { "code": -32000, "message": "MCP session time limit exceeded" }
                    });
                    writeln!(out, "{err}").map_err(|e| format!("stdout write error: {e}"))?;
                    out.flush()
                        .map_err(|e| format!("stdout flush error: {e}"))?;
                    break;
                }
                if line.trim().is_empty() {
                    continue;
                }
                if let Some(reply) = server.handle_json(&line) {
                    writeln!(out, "{reply}").map_err(|e| format!("stdout write error: {e}"))?;
                    out.flush()
                        .map_err(|e| format!("stdout flush error: {e}"))?;
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_git_ref_accepts_safe_refs_and_rejects_option_injection() {
        for ok in ["HEAD~1", "HEAD^", "origin/main", "v0.1.0", "951009f"] {
            assert_eq!(validate_git_ref(ok).unwrap(), ok);
        }
        for bad in [
            "--output=/tmp/pwn",
            "-p",
            "HEAD..main",
            "foo bar",
            "",
            "a@{0}",
            "branch.lock",
        ] {
            assert!(
                validate_git_ref(bad).is_err(),
                "expected rejection for git ref {bad:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn write_proposal_files_rejects_symlink_dir_and_dangling_target() {
        use std::os::unix::fs::symlink;

        let unique = format!(
            "sorane-cli-proposal-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let base = std::env::temp_dir().join(unique);
        let outside = base.join("outside");
        let prop_dir = base.join("proposals");
        let link_dir = base.join("link-proposals");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&prop_dir).unwrap();
        symlink(&outside, &link_dir).unwrap();

        let dummy = sorane_mcp::faq::FaqProposalResult {
            ok: true,
            target_path: "docs/faq/item.md".into(),
            proposal_path: Some("proposals/item.md".into()),
            branch_name: Some("faq/item".into()),
            pr_body: None,
            rejection_reason: None,
            lint: None,
            eval: None,
        };

        // Symlinked output directory must be rejected.
        assert!(
            write_proposal_files(
                link_dir.to_str().unwrap(),
                "docs/faq/item.md",
                "# x",
                &dummy
            )
            .is_err()
        );
        assert!(!outside.join("item.md").exists());

        // Dangling symlink target inside output directory must be rejected.
        symlink(outside.join("escaped.md"), prop_dir.join("item.md")).unwrap();
        assert!(
            write_proposal_files(
                prop_dir.to_str().unwrap(),
                "docs/faq/item.md",
                "# x",
                &dummy
            )
            .is_err()
        );
        assert!(!outside.join("escaped.md").exists());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn read_bounded_line_handles_exact_oversized_and_eof() {
        let input = b"12345\n0123456789abcdef\nok\r\n";
        let mut cursor = io::Cursor::new(&input[..]);

        match read_bounded_line(&mut cursor, 5).unwrap() {
            LineRead::Line(s) => assert_eq!(s, "12345"),
            _ => panic!("expected exact-length line"),
        }
        assert!(matches!(
            read_bounded_line(&mut cursor, 5).unwrap(),
            LineRead::TooLarge
        ));
        match read_bounded_line(&mut cursor, 5).unwrap() {
            LineRead::Line(s) => assert_eq!(s, "ok"),
            _ => panic!("expected aligned subsequent line"),
        }
        assert!(matches!(
            read_bounded_line(&mut cursor, 5).unwrap(),
            LineRead::Eof
        ));
    }
}
