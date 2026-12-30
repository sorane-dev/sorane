// SPDX-License-Identifier: MIT OR Apache-2.0

//! Unified `sorane` CLI entrypoint for auditing, verifying, rendering, linting,
//! and serving the integrated MCP toolset.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, ExitCode};

use serde_json::json;
use sorane_mcp::faq::{
    FaqDiffRequest, FaqEvalRequest, FaqLintRequest, FaqProposeRequest, faq_diff_sources, faq_eval,
    faq_lint, faq_propose,
};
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
  sorane faq diff [--workspace <dir>] [--faq-dir <dir>] [--changed <p1,p2>] [--since <git-ref>] [--source-dirs <d1,d2>] [--today <YYYY-MM-DD>] [--json]
  sorane faq lint [--workspace <dir>] [--faq-dir <dir>] [--procedures <id1,id2>] [--require-verified] [--today <YYYY-MM-DD>] [--json]
  sorane faq eval [--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--min-top1 <f>] [--min-top3 <f>] [--min-oos <f>] [--json]
  sorane faq propose --target <relpath> --input <file.md> [--workspace <dir>] [--faq-dir <dir>] [--eval <path>] [--procedures <id1,id2>] [--proposal-dir <dir>] [--write-proposal <dir>] [--json]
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

fn git_changed_paths(workspace_dir: &str, since_ref: &str) -> Result<Vec<String>, String> {
    let range = format!("{since_ref}..HEAD");
    let output = Command::new("git")
        .args(["-C", workspace_dir, "diff", "--name-only", &range])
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
        fs::create_dir_all(out_dir)
            .map_err(|e| format!("failed to create proposal dir '{out_dir}': {e}"))?;
        let file_name = Path::new(&target)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("proposal.md");
        let stem = file_name.strip_suffix(".md").unwrap_or(file_name);
        let md_out = Path::new(out_dir).join(file_name);
        let meta_out = Path::new(out_dir).join(format!("{stem}.proposal.json"));
        fs::write(&md_out, proposed_markdown.as_bytes())
            .map_err(|e| format!("failed to write '{}': {e}", md_out.display()))?;
        let meta_json = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
        fs::write(&meta_out, meta_json.as_bytes())
            .map_err(|e| format!("failed to write '{}': {e}", meta_out.display()))?;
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
