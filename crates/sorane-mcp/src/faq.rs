// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO, `wasm32`-compatible AI FAQ curation engine for ADR-0003.
//!
//! Provides the four deterministic tool boundaries over any [`WorkspaceBackend`]:
//! - [`faq_diff_sources`]: detect impacted, stale, uncovered, and broken FAQ sources.
//! - [`faq_lint`]: validate OKF v0.3 FAQ structure, length limits, links, AI disclosure,
//!   verification state, and PII/secret exclusion.
//! - [`faq_eval`]: score golden queries and out-of-scope prompts with deterministic search.
//! - [`faq_propose`]: gate AI-authored FAQ drafts (`verified` unset) behind lint + eval.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sorane_workspace::{WorkspaceBackend, normalize_prefix, normalize_rel_path};

/// Default workspace-relative directory containing OKF v0.3 FAQ master Markdown files.
pub const DEFAULT_FAQ_DIR: &str = "docs/faq";
/// Default workspace-relative golden evaluation dataset path.
pub const DEFAULT_FAQ_EVAL_PATH: &str = "docs/faq/eval.json";
/// Maximum allowed question length in Unicode scalar values.
pub const MAX_FAQ_QUESTION_CHARS: usize = 200;
/// Maximum allowed answer length in Unicode scalar values.
pub const MAX_FAQ_ANSWER_CHARS: usize = 1200;
/// Default minimum Top-1 hit rate required by [`faq_eval`].
pub const DEFAULT_MIN_TOP1: f64 = 0.75;
/// Default minimum Top-3 hit rate required by [`faq_eval`].
pub const DEFAULT_MIN_TOP3: f64 = 0.90;
/// Default minimum out-of-scope accuracy required by [`faq_eval`].
pub const DEFAULT_MIN_OOS: f64 = 0.90;

const SEARCH_HIT_THRESHOLD: f64 = 1.6;
const SAFE_EMAIL_DOMAINS: &[&str] = &["example.com", "example.org", "example.test", "sorane.dev"];

/// Reference to a primary source document cited by an OKF v0.3 FAQ page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqSourceRef {
    /// Workspace-relative path or `http(s)` URL.
    pub resource: String,
    /// Optional human-readable source title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Single Q/A item extracted from an OKF v0.3 `type: faq` Markdown document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqParsedEntry {
    /// Deterministic entry identifier (`id`, `{id}-{anchor}`, or `{id}-{n}`).
    pub id: String,
    /// Question heading text (without trailing `{#anchor}`).
    pub question: String,
    /// Plain/Markdown answer text beneath the `##` heading.
    pub answer: String,
    /// Optional heading anchor ID (without leading `#`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_id: Option<String>,
    /// 1-based line number of the `##` heading in the source file.
    pub line: usize,
}

/// Parsed OKF v0.3 FAQ document including frontmatter metadata and Q/A items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedFaqDocument {
    /// Workspace-relative path of the FAQ file.
    pub path: String,
    /// Whether YAML frontmatter delimited by `---` was present.
    pub has_frontmatter: bool,
    /// Value of `type` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc_type: Option<String>,
    /// Value of `profile` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Value of `title` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Value of `id` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Value of `category` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Value of `updated` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    /// Value of `stale_after` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale_after: Option<String>,
    /// Value of `status` frontmatter field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Whether `draft: true` was declared.
    pub draft: bool,
    /// Search keywords from frontmatter.
    pub keywords: Vec<String>,
    /// Related `soraneSend` procedure IDs from frontmatter.
    pub related_procedure_ids: Vec<String>,
    /// IPTC `digitalSourceType` value if declared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digital_source_type: Option<String>,
    /// Human-readable AI disclosure note (`aiDisclosureNote`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_disclosure_note: Option<String>,
    /// Actor string from `generated.by`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_by: Option<String>,
    /// Timestamp string from `generated.at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    /// Non-null verifier actor strings from `verified` (object or array).
    pub verified_by: Vec<String>,
    /// Cited primary sources from `sources`.
    pub sources: Vec<FaqSourceRef>,
    /// Extracted Q/A entries.
    pub entries: Vec<FaqParsedEntry>,
}

/// Flattened searchable FAQ record combining document metadata with one Q/A item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqSearchRecord {
    /// Source FAQ file path.
    pub path: String,
    /// Deterministic entry ID.
    pub id: String,
    /// Question text.
    pub question: String,
    /// Answer text.
    pub answer: String,
    /// Document keywords.
    pub keywords: Vec<String>,
    /// Optional document category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Related procedure IDs.
    pub related_procedure_ids: Vec<String>,
}

/// Search hit returned by [`search_faq_entries`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqSearchHit {
    /// Matched FAQ entry ID.
    pub id: String,
    /// Source file path.
    pub path: String,
    /// Question text.
    pub question: String,
    /// Deterministic relevance score.
    pub score: f64,
}

/// Input parameters for [`faq_diff_sources`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaqDiffRequest {
    /// Directory containing FAQ master Markdown files (defaults to `docs/faq`).
    pub faq_dir: Option<String>,
    /// Changed primary source file paths (e.g. from `git diff --name-only`).
    #[serde(default)]
    pub changed_paths: Vec<String>,
    /// Optional directories whose `.md` files should be checked for uncovered topics.
    #[serde(default)]
    pub source_dirs: Vec<String>,
    /// Reference ISO date (`YYYY-MM-DD`) used for `stale_after` evaluation.
    pub today: Option<String>,
}

/// FAQ entry impacted by one or more changed source paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImpactedFaq {
    /// FAQ file path.
    pub faq_path: String,
    /// FAQ page ID (if declared).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faq_id: Option<String>,
    /// Changed source paths cited by this FAQ.
    pub matched_sources: Vec<String>,
}

/// FAQ entry that is past `stale_after` or missing human verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaleFaq {
    /// FAQ file path.
    pub faq_path: String,
    /// FAQ page ID (if declared).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faq_id: Option<String>,
    /// Human-readable reason (`stale_after_exceeded` or `unverified`).
    pub reason: String,
    /// Declared `stale_after` value if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale_after: Option<String>,
}

/// Missing local source document cited by an FAQ file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokenFaqSource {
    /// FAQ file path citing the missing source.
    pub faq_path: String,
    /// Missing workspace-relative resource path.
    pub resource: String,
}

/// Structured output returned by [`faq_diff_sources`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqDiffReport {
    /// FAQ directory scanned.
    pub faq_dir: String,
    /// Total FAQ files inspected.
    pub checked_faqs: usize,
    /// Reference date used for staleness checks, if supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub today: Option<String>,
    /// FAQs citing at least one changed path.
    pub impacted_faqs: Vec<ImpactedFaq>,
    /// FAQs past `stale_after` or lacking `verified`.
    pub stale_faqs: Vec<StaleFaq>,
    /// Source paths not cited by any scanned FAQ file.
    pub uncovered_sources: Vec<String>,
    /// Local source paths that do not exist in the workspace.
    pub broken_sources: Vec<BrokenFaqSource>,
}

/// Severity of a diagnostic produced by [`faq_lint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FaqLintSeverity {
    /// Hard failure that blocks publishing and `faq_propose`.
    Error,
    /// Non-blocking warning requiring maintainer awareness.
    Warning,
}

/// Individual lint finding returned by [`faq_lint`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqLintIssue {
    /// Workspace-relative FAQ file path.
    pub path: String,
    /// Stable machine-readable rule code.
    pub code: String,
    /// Diagnostic severity.
    pub severity: FaqLintSeverity,
    /// Human-readable message suitable for AI self-correction loops.
    pub message: String,
    /// Optional 1-based line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// Optional FAQ entry ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
}

/// Input parameters for [`faq_lint`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaqLintRequest {
    /// Directory containing FAQ master Markdown files (defaults to `docs/faq`).
    pub faq_dir: Option<String>,
    /// Optional single workspace-relative FAQ file to lint.
    pub path: Option<String>,
    /// Optional inline Markdown content to lint (uses `path` or `<inline>` as label).
    pub markdown: Option<String>,
    /// Known valid `soraneSend` procedure IDs; when non-empty, unknown refs fail lint.
    #[serde(default)]
    pub known_procedure_ids: Vec<String>,
    /// Treat missing human `verified` metadata as an error instead of a warning.
    #[serde(default)]
    pub require_verified: bool,
    /// Reference ISO date (`YYYY-MM-DD`) used for `stale_after` checks.
    pub today: Option<String>,
}

/// Structured output returned by [`faq_lint`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqLintReport {
    /// `true` iff `error_count == 0`.
    pub ok: bool,
    /// Number of FAQ files linted.
    pub checked_files: usize,
    /// Total Q/A entries inspected.
    pub checked_entries: usize,
    /// Count of `Error` issues.
    pub error_count: usize,
    /// Count of `Warning` issues.
    pub warning_count: usize,
    /// Ordered list of lint issues.
    pub issues: Vec<FaqLintIssue>,
}

/// Single golden test case for [`faq_eval`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaqEvalCase {
    /// User query string to run against the deterministic FAQ scorer.
    pub query: String,
    /// Expected FAQ entry ID (or `None` when `out_of_scope` is `true`).
    #[serde(default)]
    pub expected_id: Option<String>,
    /// Whether this query must return no FAQ hits (closed-world fallback).
    #[serde(default)]
    pub out_of_scope: bool,
}

/// Evaluation dataset file schema (`docs/faq/eval.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqEvalDataset {
    /// Dataset schema tag (optional).
    #[serde(default)]
    pub schema: Option<String>,
    /// Golden evaluation cases.
    pub cases: Vec<FaqEvalCase>,
}

/// Input parameters for [`faq_eval`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaqEvalRequest {
    /// Directory containing FAQ master Markdown files (defaults to `docs/faq`).
    pub faq_dir: Option<String>,
    /// Workspace-relative evaluation dataset JSON path (defaults to `docs/faq/eval.json`).
    pub eval_path: Option<String>,
    /// Inline evaluation cases (overrides `eval_path` when non-empty).
    #[serde(default)]
    pub eval_cases: Vec<FaqEvalCase>,
    /// Minimum Top-1 hit rate threshold (defaults to `0.75`).
    pub min_top1: Option<f64>,
    /// Minimum Top-3 hit rate threshold (defaults to `0.90`).
    pub min_top3: Option<f64>,
    /// Minimum out-of-scope accuracy threshold (defaults to `0.90`).
    pub min_out_of_scope_accuracy: Option<f64>,
}

/// Per-case diagnostic output produced by [`faq_eval`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqEvalCaseResult {
    /// Evaluated query.
    pub query: String,
    /// Whether the case expected an out-of-scope fallback.
    pub out_of_scope: bool,
    /// Expected FAQ entry ID, if in scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_id: Option<String>,
    /// Returned Top-3 entry IDs in score order.
    pub top_ids: Vec<String>,
    /// Whether the expectation was satisfied (Top-3 hit for in-scope, 0 hits for out-of-scope).
    pub passed: bool,
    /// Whether an in-scope query matched at rank 1.
    pub top1_hit: bool,
}

/// Structured output returned by [`faq_eval`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqEvalReport {
    /// `true` iff all configured thresholds passed.
    pub passed: bool,
    /// Total number of evaluated cases.
    pub total_cases: usize,
    /// Number of in-scope cases.
    pub in_scope_cases: usize,
    /// Number of out-of-scope cases.
    pub out_of_scope_cases: usize,
    /// Top-1 accuracy across in-scope cases (`0.0..=1.0`).
    pub top1_rate: f64,
    /// Top-3 accuracy across in-scope cases (`0.0..=1.0`).
    pub top3_rate: f64,
    /// Accuracy across out-of-scope cases (`0.0..=1.0`).
    pub out_of_scope_rate: f64,
    /// Configured threshold summary.
    pub min_top1: f64,
    /// Configured Top-3 threshold.
    pub min_top3: f64,
    /// Configured out-of-scope accuracy threshold.
    pub min_out_of_scope_accuracy: f64,
    /// Per-case results.
    pub results: Vec<FaqEvalCaseResult>,
}

/// Input parameters for [`faq_propose`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaqProposeRequest {
    /// Target workspace-relative FAQ file path under `faq_dir`.
    pub target_path: String,
    /// Complete proposed OKF v0.3 FAQ Markdown text.
    pub proposed_markdown: String,
    /// Directory containing FAQ master Markdown files (defaults to `docs/faq`).
    pub faq_dir: Option<String>,
    /// Optional golden evaluation dataset path (defaults to `docs/faq/eval.json`).
    pub eval_path: Option<String>,
    /// Optional inline evaluation cases.
    #[serde(default)]
    pub eval_cases: Vec<FaqEvalCase>,
    /// Optional known valid procedure IDs forwarded to `faq_lint`.
    #[serde(default)]
    pub known_procedure_ids: Vec<String>,
    /// Optional reference date (`YYYY-MM-DD`) forwarded to `faq_lint`.
    pub today: Option<String>,
    /// Optional destination prefix for the isolated proposal artifact (defaults to `docs/faq-proposals`).
    pub proposal_dir: Option<String>,
    /// Optional minimum Top-1 hit rate.
    pub min_top1: Option<f64>,
    /// Optional minimum Top-3 hit rate.
    pub min_top3: Option<f64>,
    /// Optional minimum out-of-scope accuracy.
    pub min_out_of_scope_accuracy: Option<f64>,
}

/// Structured output returned by [`faq_propose`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqProposalResult {
    /// `true` iff gate checks, lint, and eval all passed.
    pub ok: bool,
    /// Normalized target FAQ path.
    pub target_path: String,
    /// Isolated proposal artifact path (never overwrites production FAQ master directly).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal_path: Option<String>,
    /// Deterministic suggested Git branch name for human review PR.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_name: Option<String>,
    /// Generated PR description summarizing lint, eval, and cited sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_body: Option<String>,
    /// Optional hard-gate failure reason when proposal was rejected before/outside lint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
    /// Lint report evaluated against the overlaid workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lint: Option<FaqLintReport>,
    /// Evaluation report evaluated against the overlaid workspace, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eval: Option<FaqEvalReport>,
}

/// Parse an OKF v0.3 FAQ Markdown document into structured metadata and Q/A items.
pub fn parse_okf_faq_document(path: &str, markdown: &str) -> ParsedFaqDocument {
    let mut doc = ParsedFaqDocument {
        path: path.to_owned(),
        has_frontmatter: false,
        doc_type: None,
        profile: None,
        title: None,
        id: None,
        category: None,
        updated: None,
        stale_after: None,
        status: None,
        draft: false,
        keywords: Vec::new(),
        related_procedure_ids: Vec::new(),
        digital_source_type: None,
        ai_disclosure_note: None,
        generated_by: None,
        generated_at: None,
        verified_by: Vec::new(),
        sources: Vec::new(),
        entries: Vec::new(),
    };

    let (fm_text, body, body_line_offset) = split_frontmatter(markdown);
    if let Some(yaml) = fm_text {
        doc.has_frontmatter = true;
        parse_frontmatter_into(yaml, &mut doc);
    }

    let raw_items = parse_h2_items(body, body_line_offset);
    let base_id = doc.id.clone().unwrap_or_else(|| file_stem_slug(path));
    let single = raw_items.len() == 1;
    for (idx, item) in raw_items.into_iter().enumerate() {
        let entry_id = if single {
            base_id.clone()
        } else if let Some(anchor) = &item.anchor_id {
            format!("{base_id}-{anchor}")
        } else {
            format!("{base_id}-{}", idx + 1)
        };
        doc.entries.push(FaqParsedEntry {
            id: entry_id,
            question: item.question,
            answer: item.answer,
            anchor_id: item.anchor_id,
            line: item.line,
        });
    }
    doc
}

/// Detect FAQs impacted by source changes, stale/unverified FAQs, uncovered sources, and broken links.
pub fn faq_diff_sources<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqDiffRequest,
) -> Result<FaqDiffReport, String> {
    let faq_dir = normalized_dir_or_default(req.faq_dir.as_deref(), DEFAULT_FAQ_DIR)?;
    let docs = load_faq_documents(workspace, &faq_dir, None)?;
    let mut changed_set: BTreeSet<String> = BTreeSet::new();
    for raw in &req.changed_paths {
        if let Ok(norm) = normalize_rel_path(raw) {
            changed_set.insert(norm);
        }
    }

    let mut cited_sources: BTreeSet<String> = BTreeSet::new();
    let mut impacted_faqs = Vec::new();
    let mut stale_faqs = Vec::new();
    let mut broken_sources = Vec::new();

    for doc in &docs {
        let mut matched = Vec::new();
        for src in &doc.sources {
            if is_external_http_url(&src.resource) {
                continue;
            }
            if let Ok(norm) = normalize_rel_path(&src.resource) {
                cited_sources.insert(norm.clone());
                if changed_set.contains(&norm) && !matched.contains(&norm) {
                    matched.push(norm.clone());
                }
                if workspace.read_file(&norm).is_err() {
                    broken_sources.push(BrokenFaqSource {
                        faq_path: doc.path.clone(),
                        resource: src.resource.clone(),
                    });
                }
            } else {
                broken_sources.push(BrokenFaqSource {
                    faq_path: doc.path.clone(),
                    resource: src.resource.clone(),
                });
            }
        }
        if !matched.is_empty() {
            matched.sort();
            impacted_faqs.push(ImpactedFaq {
                faq_path: doc.path.clone(),
                faq_id: doc.id.clone(),
                matched_sources: matched,
            });
        }
        if doc.verified_by.is_empty() {
            stale_faqs.push(StaleFaq {
                faq_path: doc.path.clone(),
                faq_id: doc.id.clone(),
                reason: "unverified".to_owned(),
                stale_after: doc.stale_after.clone(),
            });
        } else if let (Some(today), Some(stale_after)) =
            (req.today.as_deref(), doc.stale_after.as_deref())
            && is_stale_date(stale_after, today)
        {
            stale_faqs.push(StaleFaq {
                faq_path: doc.path.clone(),
                faq_id: doc.id.clone(),
                reason: "stale_after_exceeded".to_owned(),
                stale_after: doc.stale_after.clone(),
            });
        }
    }

    let mut uncovered_set: BTreeSet<String> = BTreeSet::new();
    for changed in &changed_set {
        if !is_under_dir(changed, &faq_dir) && !cited_sources.contains(changed) {
            uncovered_set.insert(changed.clone());
        }
    }
    for dir in &req.source_dirs {
        let prefix = normalize_prefix(Some(dir)).map_err(|e| e.to_string())?;
        let entries = workspace
            .list_entries(prefix.as_deref())
            .map_err(|e| e.to_string())?;
        for entry in entries {
            if entry.path.ends_with(".md")
                && !is_under_dir(&entry.path, &faq_dir)
                && !cited_sources.contains(&entry.path)
            {
                uncovered_set.insert(entry.path);
            }
        }
    }

    Ok(FaqDiffReport {
        faq_dir,
        checked_faqs: docs.len(),
        today: req.today.clone(),
        impacted_faqs,
        stale_faqs,
        uncovered_sources: uncovered_set.into_iter().collect(),
        broken_sources,
    })
}

/// Lint FAQ documents in the workspace (or a single file / inline Markdown string).
pub fn faq_lint<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqLintRequest,
) -> Result<FaqLintReport, String> {
    faq_lint_with_overlay(workspace, req, None)
}

fn faq_lint_with_overlay<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqLintRequest,
    overlay: Option<(&str, &str)>,
) -> Result<FaqLintReport, String> {
    let docs = if let Some(inline) = &req.markdown {
        let label = req.path.as_deref().unwrap_or("<inline>");
        vec![parse_okf_faq_document(label, inline)]
    } else if let Some(single_path) = &req.path {
        let norm = normalize_rel_path(single_path).map_err(|e| e.to_string())?;
        let text = if let Some((ov_path, ov_text)) = overlay
            && ov_path == norm
        {
            ov_text.to_owned()
        } else {
            workspace.read_utf8(&norm).map_err(|e| e.to_string())?
        };
        vec![parse_okf_faq_document(&norm, &text)]
    } else {
        let faq_dir = normalized_dir_or_default(req.faq_dir.as_deref(), DEFAULT_FAQ_DIR)?;
        load_faq_documents(workspace, &faq_dir, overlay)?
    };

    let known_procs: BTreeSet<&str> = req
        .known_procedure_ids
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();

    let mut issues = Vec::new();
    let mut seen_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_questions: BTreeMap<String, String> = BTreeMap::new();
    let mut checked_entries = 0usize;

    for doc in &docs {
        checked_entries += doc.entries.len();

        if !doc.has_frontmatter {
            push_issue(
                &mut issues,
                &doc.path,
                "missing_frontmatter",
                FaqLintSeverity::Error,
                "OKF v0.3 frontmatter delimited by `---` is required.",
                Some(1),
                None,
            );
        } else {
            if doc.doc_type.as_deref() != Some("faq") {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "invalid_type",
                    FaqLintSeverity::Error,
                    "Frontmatter `type` must be `faq`.",
                    Some(1),
                    None,
                );
            }
            if doc.profile.as_deref() != Some("sorane-okf/0.3") {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "missing_profile",
                    FaqLintSeverity::Warning,
                    "Frontmatter `profile: sorane-okf/0.3` is recommended.",
                    Some(1),
                    None,
                );
            }
        }

        if doc.sources.is_empty() {
            push_issue(
                &mut issues,
                &doc.path,
                "missing_sources",
                FaqLintSeverity::Error,
                "At least one primary source citation in `sources` is required.",
                Some(1),
                None,
            );
        }

        for src in &doc.sources {
            if has_unsafe_scheme(&src.resource) {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "unsafe_source_url",
                    FaqLintSeverity::Error,
                    format!("Unsafe source URL scheme: `{}`.", src.resource),
                    None,
                    None,
                );
            } else if !is_external_http_url(&src.resource) {
                let exists = normalize_rel_path(&src.resource)
                    .ok()
                    .is_some_and(|p| workspace.read_file(&p).is_ok());
                if !exists {
                    push_issue(
                        &mut issues,
                        &doc.path,
                        "broken_source_link",
                        FaqLintSeverity::Error,
                        format!("Cited local source does not exist: `{}`.", src.resource),
                        None,
                        None,
                    );
                }
            }
        }

        if !known_procs.is_empty() {
            for pid in &doc.related_procedure_ids {
                if !known_procs.contains(pid.as_str()) {
                    push_issue(
                        &mut issues,
                        &doc.path,
                        "unknown_procedure_id",
                        FaqLintSeverity::Error,
                        format!("Unknown `related_procedure_ids` reference: `{pid}`."),
                        None,
                        None,
                    );
                }
            }
        }

        if is_ai_generated_doc(doc)
            && doc
                .ai_disclosure_note
                .as_deref()
                .is_none_or(|n| n.trim().is_empty())
        {
            push_issue(
                &mut issues,
                &doc.path,
                "missing_ai_disclosure",
                FaqLintSeverity::Error,
                "AI-generated FAQ content must include a non-empty `aiDisclosureNote`.",
                Some(1),
                None,
            );
        }

        if doc.verified_by.is_empty() {
            let sev = if req.require_verified {
                FaqLintSeverity::Error
            } else {
                FaqLintSeverity::Warning
            };
            push_issue(
                &mut issues,
                &doc.path,
                "unverified_content",
                sev,
                "FAQ has no human `verified` attestation.",
                Some(1),
                None,
            );
        }

        if let (Some(today), Some(stale_after)) = (req.today.as_deref(), doc.stale_after.as_deref())
            && is_stale_date(stale_after, today)
        {
            push_issue(
                &mut issues,
                &doc.path,
                "stale_content",
                FaqLintSeverity::Warning,
                format!("FAQ `stale_after` ({stale_after}) is on or before {today}."),
                Some(1),
                None,
            );
        }

        if doc.entries.is_empty() {
            push_issue(
                &mut issues,
                &doc.path,
                "empty_questions",
                FaqLintSeverity::Error,
                "FAQ document must contain at least one `##` question heading.",
                None,
                None,
            );
        }

        for entry in &doc.entries {
            if let Some(prev) = seen_ids.insert(entry.id.clone(), doc.path.clone()) {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "duplicate_id",
                    FaqLintSeverity::Error,
                    format!(
                        "Duplicate FAQ entry id `{}` (already in `{prev}`).",
                        entry.id
                    ),
                    Some(entry.line),
                    Some(entry.id.clone()),
                );
            }
            let norm_q = normalize_ja(&entry.question);
            if !norm_q.is_empty()
                && let Some(prev) = seen_questions.insert(norm_q, doc.path.clone())
            {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "duplicate_question",
                    FaqLintSeverity::Error,
                    format!(
                        "Duplicate FAQ question `{}` (already in `{prev}`).",
                        entry.question
                    ),
                    Some(entry.line),
                    Some(entry.id.clone()),
                );
            }
            let q_len = entry.question.chars().count();
            if q_len > MAX_FAQ_QUESTION_CHARS {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "question_too_long",
                    FaqLintSeverity::Error,
                    format!(
                        "Question length {q_len} exceeds limit {MAX_FAQ_QUESTION_CHARS} chars."
                    ),
                    Some(entry.line),
                    Some(entry.id.clone()),
                );
            }
            let a_trimmed = entry.answer.trim();
            if a_trimmed.is_empty() {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "empty_answer",
                    FaqLintSeverity::Error,
                    format!("FAQ entry `{}` has an empty answer.", entry.id),
                    Some(entry.line),
                    Some(entry.id.clone()),
                );
            } else {
                let a_len = a_trimmed.chars().count();
                if a_len > MAX_FAQ_ANSWER_CHARS {
                    push_issue(
                        &mut issues,
                        &doc.path,
                        "answer_too_long",
                        FaqLintSeverity::Error,
                        format!(
                            "Answer length {a_len} exceeds limit {MAX_FAQ_ANSWER_CHARS} chars."
                        ),
                        Some(entry.line),
                        Some(entry.id.clone()),
                    );
                }
            }
            for reason in detect_pii_or_secrets(&format!("{}\n{}", entry.question, entry.answer)) {
                push_issue(
                    &mut issues,
                    &doc.path,
                    "pii_detected",
                    FaqLintSeverity::Error,
                    format!("Potential PII or secret detected ({reason})."),
                    Some(entry.line),
                    Some(entry.id.clone()),
                );
            }
        }
    }

    let error_count = issues
        .iter()
        .filter(|i| i.severity == FaqLintSeverity::Error)
        .count();
    let warning_count = issues
        .iter()
        .filter(|i| i.severity == FaqLintSeverity::Warning)
        .count();

    Ok(FaqLintReport {
        ok: error_count == 0,
        checked_files: docs.len(),
        checked_entries,
        error_count,
        warning_count,
        issues,
    })
}

/// Deterministic closed-world FAQ search mirroring `send/protocol/procedure-portal.ts`.
pub fn search_faq_entries(
    entries: &[FaqSearchRecord],
    query: &str,
    limit: usize,
) -> Vec<FaqSearchHit> {
    let q_norm = normalize_ja(query);
    if q_norm.is_empty() || limit == 0 {
        return Vec::new();
    }
    let q_bigrams = char_bigrams(&q_norm);
    let mut hits = Vec::new();
    for faq in entries {
        let mut score = 0.0;
        score += score_text_match(&q_norm, &q_bigrams, &faq.question, 3.0);
        score += score_text_match(&q_norm, &q_bigrams, &faq.answer, 1.4);
        if !faq.keywords.is_empty() {
            for kw in &faq.keywords {
                let kw_norm = normalize_ja(kw);
                if !kw_norm.is_empty() && (q_norm.contains(&kw_norm) || kw_norm.contains(&q_norm)) {
                    score += 4.0;
                }
            }
            score += score_text_match(&q_norm, &q_bigrams, &faq.keywords.join(" "), 2.2);
        }
        if let Some(cat) = &faq.category {
            score += score_text_match(&q_norm, &q_bigrams, cat, 1.2);
        }
        if score >= SEARCH_HIT_THRESHOLD {
            hits.push(FaqSearchHit {
                id: faq.id.clone(),
                path: faq.path.clone(),
                question: faq.question.clone(),
                score,
            });
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
    hits.truncate(limit);
    hits
}

/// Evaluate golden FAQ queries and out-of-scope prompts against the workspace FAQ corpus.
pub fn faq_eval<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqEvalRequest,
) -> Result<FaqEvalReport, String> {
    faq_eval_with_overlay(workspace, req, None)
}

fn faq_eval_with_overlay<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqEvalRequest,
    overlay: Option<(&str, &str)>,
) -> Result<FaqEvalReport, String> {
    let faq_dir = normalized_dir_or_default(req.faq_dir.as_deref(), DEFAULT_FAQ_DIR)?;
    let docs = load_faq_documents(workspace, &faq_dir, overlay)?;
    let records = flatten_docs(&docs);

    let cases: Vec<FaqEvalCase> = if !req.eval_cases.is_empty() {
        req.eval_cases.clone()
    } else {
        let eval_path =
            normalize_rel_path(req.eval_path.as_deref().unwrap_or(DEFAULT_FAQ_EVAL_PATH))
                .map_err(|e| e.to_string())?;
        let raw = workspace.read_utf8(&eval_path).map_err(|e| e.to_string())?;
        let ds: FaqEvalDataset = serde_json::from_str(&raw)
            .map_err(|e| format!("invalid eval JSON `{eval_path}`: {e}"))?;
        ds.cases
    };

    if cases.is_empty() {
        return Err("evaluation dataset contains no cases".to_owned());
    }

    let min_top1 = req.min_top1.unwrap_or(DEFAULT_MIN_TOP1);
    let min_top3 = req.min_top3.unwrap_or(DEFAULT_MIN_TOP3);
    let min_oos = req.min_out_of_scope_accuracy.unwrap_or(DEFAULT_MIN_OOS);

    let mut in_scope_cases = 0usize;
    let mut oos_cases = 0usize;
    let mut top1_hits = 0usize;
    let mut top3_hits = 0usize;
    let mut oos_hits = 0usize;
    let mut results = Vec::with_capacity(cases.len());

    for case in cases {
        let hits = search_faq_entries(&records, &case.query, 3);
        let top_ids: Vec<String> = hits.into_iter().map(|h| h.id).collect();
        if case.out_of_scope {
            oos_cases += 1;
            let passed = top_ids.is_empty();
            if passed {
                oos_hits += 1;
            }
            results.push(FaqEvalCaseResult {
                query: case.query,
                out_of_scope: true,
                expected_id: None,
                top_ids,
                passed,
                top1_hit: false,
            });
        } else {
            in_scope_cases += 1;
            let expected = case.expected_id.as_deref().unwrap_or("");
            let top1_hit = !expected.is_empty() && top_ids.first().is_some_and(|id| id == expected);
            let top3_hit = !expected.is_empty() && top_ids.iter().any(|id| id == expected);
            if top1_hit {
                top1_hits += 1;
            }
            if top3_hit {
                top3_hits += 1;
            }
            results.push(FaqEvalCaseResult {
                query: case.query,
                out_of_scope: false,
                expected_id: case.expected_id,
                top_ids,
                passed: top3_hit,
                top1_hit,
            });
        }
    }

    let top1_rate = if in_scope_cases == 0 {
        1.0
    } else {
        top1_hits as f64 / in_scope_cases as f64
    };
    let top3_rate = if in_scope_cases == 0 {
        1.0
    } else {
        top3_hits as f64 / in_scope_cases as f64
    };
    let out_of_scope_rate = if oos_cases == 0 {
        1.0
    } else {
        oos_hits as f64 / oos_cases as f64
    };
    let passed = top1_rate >= min_top1 && top3_rate >= min_top3 && out_of_scope_rate >= min_oos;

    Ok(FaqEvalReport {
        passed,
        total_cases: results.len(),
        in_scope_cases,
        out_of_scope_cases: oos_cases,
        top1_rate,
        top3_rate,
        out_of_scope_rate,
        min_top1,
        min_top3,
        min_out_of_scope_accuracy: min_oos,
        results,
    })
}

/// Gate an AI-authored FAQ proposal (`verified` unset) behind lint + eval and build PR metadata.
pub fn faq_propose<B: WorkspaceBackend>(
    workspace: &B,
    req: &FaqProposeRequest,
) -> Result<FaqProposalResult, String> {
    let faq_dir = normalized_dir_or_default(req.faq_dir.as_deref(), DEFAULT_FAQ_DIR)?;
    let target_path = normalize_rel_path(&req.target_path).map_err(|e| e.to_string())?;
    if !is_under_dir(&target_path, &faq_dir) || !target_path.ends_with(".md") {
        return Err(format!(
            "target_path `{target_path}` must be a `.md` file under `{faq_dir}`"
        ));
    }

    let parsed = parse_okf_faq_document(&target_path, &req.proposed_markdown);
    if !parsed.verified_by.is_empty() {
        return Ok(FaqProposalResult {
            ok: false,
            target_path,
            proposal_path: None,
            branch_name: None,
            pr_body: None,
            rejection_reason: Some(
                "AI proposals must leave verified unset or null for human review.".to_owned(),
            ),
            lint: None,
            eval: None,
        });
    }
    if parsed
        .generated_by
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
        || parsed
            .ai_disclosure_note
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
    {
        return Ok(FaqProposalResult {
            ok: false,
            target_path,
            proposal_path: None,
            branch_name: None,
            pr_body: None,
            rejection_reason: Some(
                "AI proposals must declare generated.by and aiDisclosureNote.".to_owned(),
            ),
            lint: None,
            eval: None,
        });
    }

    let overlay = Some((target_path.as_str(), req.proposed_markdown.as_str()));
    let lint_report = faq_lint_with_overlay(
        workspace,
        &FaqLintRequest {
            faq_dir: Some(faq_dir.clone()),
            path: None,
            markdown: None,
            known_procedure_ids: req.known_procedure_ids.clone(),
            require_verified: false,
            today: req.today.clone(),
        },
        overlay,
    )?;

    if !lint_report.ok {
        return Ok(FaqProposalResult {
            ok: false,
            target_path,
            proposal_path: None,
            branch_name: None,
            pr_body: None,
            rejection_reason: Some(format!(
                "faq_lint failed with {} error(s).",
                lint_report.error_count
            )),
            lint: Some(lint_report),
            eval: None,
        });
    }

    let eval_path_str = req.eval_path.as_deref().unwrap_or(DEFAULT_FAQ_EVAL_PATH);
    let eval_exists = !req.eval_cases.is_empty()
        || normalize_rel_path(eval_path_str)
            .ok()
            .is_some_and(|p| workspace.read_file(&p).is_ok());
    let eval_report = if eval_exists {
        Some(faq_eval_with_overlay(
            workspace,
            &FaqEvalRequest {
                faq_dir: Some(faq_dir),
                eval_path: Some(eval_path_str.to_owned()),
                eval_cases: req.eval_cases.clone(),
                min_top1: req.min_top1,
                min_top3: req.min_top3,
                min_out_of_scope_accuracy: req.min_out_of_scope_accuracy,
            },
            overlay,
        )?)
    } else {
        None
    };

    if let Some(eval) = &eval_report
        && !eval.passed
    {
        return Ok(FaqProposalResult {
            ok: false,
            target_path,
            proposal_path: None,
            branch_name: None,
            pr_body: None,
            rejection_reason: Some(format!(
                "faq_eval failed thresholds (top1={:.2}, top3={:.2}, oos={:.2}).",
                eval.top1_rate, eval.top3_rate, eval.out_of_scope_rate
            )),
            lint: Some(lint_report),
            eval: eval_report,
        });
    }

    let slug = file_stem_slug(&target_path);
    let hash_hex = fnv1a_64_hex(&format!("{target_path}\0{}", req.proposed_markdown));
    let short_hash = &hash_hex[..12];
    let proposal_dir =
        normalized_dir_or_default(req.proposal_dir.as_deref(), "docs/faq-proposals")?;
    let branch_name = format!("faq-proposal/{slug}-{short_hash}");
    let proposal_path = format!("{proposal_dir}/{slug}.md");

    let sources_list = parsed
        .sources
        .iter()
        .map(|s| format!("- `{}`", s.resource))
        .collect::<Vec<_>>()
        .join("\n");
    let eval_summary = match &eval_report {
        Some(e) => format!(
            "Top-1: `{:.1}%`, Top-3: `{:.1}%`, Out-of-scope: `{:.1}%`",
            e.top1_rate * 100.0,
            e.top3_rate * 100.0,
            e.out_of_scope_rate * 100.0
        ),
        None => "skipped (no eval dataset)".to_owned(),
    };
    let pr_body = format!(
        "## AI FAQ Proposal: `{target_path}`\n\n\
         - **Status**: Draft (`verified: null` — human approval required before publishing)\n\
         - **Generated by**: `{}`\n\
         - **AI disclosure**: {}\n\
         - **Lint**: `0` error(s), `{}` warning(s)\n\
         - **Eval**: {eval_summary}\n\n\
         ### Cited Sources\n{sources_list}\n\n\
         > Per ADR-0003, do not publish or pack into production `.okfc` until a maintainer verifies accuracy and populates `verified`.\n",
        parsed.generated_by.as_deref().unwrap_or("unknown"),
        parsed.ai_disclosure_note.as_deref().unwrap_or(""),
        lint_report.warning_count,
    );

    Ok(FaqProposalResult {
        ok: true,
        target_path,
        proposal_path: Some(proposal_path),
        branch_name: Some(branch_name),
        pr_body: Some(pr_body),
        rejection_reason: None,
        lint: Some(lint_report),
        eval: eval_report,
    })
}

fn push_issue(
    issues: &mut Vec<FaqLintIssue>,
    path: &str,
    code: &str,
    severity: FaqLintSeverity,
    message: impl Into<String>,
    line: Option<usize>,
    entry_id: Option<String>,
) {
    issues.push(FaqLintIssue {
        path: path.to_owned(),
        code: code.to_owned(),
        severity,
        message: message.into(),
        line,
        entry_id,
    });
}

fn normalized_dir_or_default(raw: Option<&str>, default_dir: &str) -> Result<String, String> {
    let dir = raw.unwrap_or(default_dir).trim();
    if dir.is_empty() {
        return Ok(default_dir.to_owned());
    }
    normalize_rel_path(dir).map_err(|e| e.to_string())
}

fn is_under_dir(path: &str, dir: &str) -> bool {
    path == dir || path.starts_with(&format!("{dir}/"))
}

fn is_external_http_url(resource: &str) -> bool {
    let lower = resource.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

fn has_unsafe_scheme(resource: &str) -> bool {
    let lower = resource.trim().to_ascii_lowercase();
    lower.starts_with("javascript:") || lower.starts_with("data:") || lower.starts_with("vbscript:")
}

fn is_stale_date(stale_after: &str, today: &str) -> bool {
    let (Some(s), Some(t)) = (stale_after.trim().get(..10), today.trim().get(..10)) else {
        return false;
    };
    s.is_ascii() && t.is_ascii() && s <= t
}

fn is_ai_generated_doc(doc: &ParsedFaqDocument) -> bool {
    if let Some(generated_by) = &doc.generated_by {
        let lower = generated_by.to_ascii_lowercase();
        for marker in ["ai", "llm", "agent", "model", "claude", "gemini", "gpt"] {
            if lower.contains(marker) {
                return true;
            }
        }
    }
    if let Some(dst) = &doc.digital_source_type {
        let lower = dst.to_ascii_lowercase();
        if lower.contains("algorithmic") || lower.contains("trainedalgorithmicmedia") {
            return true;
        }
    }
    false
}

fn load_faq_documents<B: WorkspaceBackend>(
    workspace: &B,
    faq_dir: &str,
    overlay: Option<(&str, &str)>,
) -> Result<Vec<ParsedFaqDocument>, String> {
    let entries = workspace
        .list_entries(Some(faq_dir))
        .map_err(|e| e.to_string())?;
    let mut paths: BTreeSet<String> = entries
        .into_iter()
        .filter(|e| e.path.ends_with(".md"))
        .map(|e| e.path)
        .collect();
    if let Some((ov_path, _)) = overlay
        && is_under_dir(ov_path, faq_dir)
        && ov_path.ends_with(".md")
    {
        paths.insert(ov_path.to_owned());
    }

    let mut docs = Vec::with_capacity(paths.len());
    for path in paths {
        let text = if let Some((ov_path, ov_text)) = overlay
            && ov_path == path
        {
            ov_text.to_owned()
        } else {
            workspace.read_utf8(&path).map_err(|e| e.to_string())?
        };
        docs.push(parse_okf_faq_document(&path, &text));
    }
    Ok(docs)
}

fn flatten_docs(docs: &[ParsedFaqDocument]) -> Vec<FaqSearchRecord> {
    let mut out = Vec::new();
    for doc in docs {
        for entry in &doc.entries {
            out.push(FaqSearchRecord {
                path: doc.path.clone(),
                id: entry.id.clone(),
                question: entry.question.clone(),
                answer: entry.answer.clone(),
                keywords: doc.keywords.clone(),
                category: doc.category.clone(),
                related_procedure_ids: doc.related_procedure_ids.clone(),
            });
        }
    }
    out
}

fn split_frontmatter(markdown: &str) -> (Option<&str>, &str, usize) {
    let trimmed = markdown.trim_start_matches('\u{feff}');
    let Some(rest) = trimmed
        .strip_prefix("---\r\n")
        .or_else(|| trimmed.strip_prefix("---\n"))
    else {
        return (None, trimmed, 1);
    };
    let mut offset = 0usize;
    for (line_no, segment) in (2usize..).zip(rest.split_inclusive('\n')) {
        let clean = segment.trim_end_matches(['\r', '\n']);
        if clean == "---" {
            let yaml = &rest[..offset];
            let body = &rest[offset + segment.len()..];
            return (Some(yaml), body, line_no + 1);
        }
        offset += segment.len();
    }
    (None, trimmed, 1)
}

fn unquote_yaml(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        return s[1..s.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
    }
    s.to_owned()
}

fn parse_inline_list(raw: &str) -> Vec<String> {
    let inner = raw
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(raw);
    inner
        .split(',')
        .map(unquote_yaml)
        .filter(|s| !s.is_empty() && s != "null" && s != "~")
        .collect()
}

fn parse_frontmatter_into(yaml: &str, doc: &mut ParsedFaqDocument) {
    let mut current_section: Option<&str> = None;
    let mut current_source: Option<FaqSourceRef> = None;

    let flush_source = |slot: &mut Option<FaqSourceRef>, out: &mut Vec<FaqSourceRef>| {
        if let Some(src) = slot.take()
            && !src.resource.is_empty()
        {
            out.push(src);
        }
    };

    for raw_line in yaml.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = raw_line.len() - raw_line.trim_start_matches(' ').len();
        if indent == 0 {
            flush_source(&mut current_source, &mut doc.sources);
            current_section = None;
            let Some((key_raw, val_raw)) = trimmed.split_once(':') else {
                continue;
            };
            let key = key_raw.trim();
            let val = val_raw.trim();
            match key {
                "type" => doc.doc_type = Some(unquote_yaml(val)),
                "profile" => doc.profile = Some(unquote_yaml(val)),
                "title" => doc.title = Some(unquote_yaml(val)),
                "id" => doc.id = Some(unquote_yaml(val)),
                "category" => doc.category = Some(unquote_yaml(val)),
                "updated" => doc.updated = Some(unquote_yaml(val)),
                "stale_after" => doc.stale_after = Some(unquote_yaml(val)),
                "status" => doc.status = Some(unquote_yaml(val)),
                "draft" => doc.draft = val.eq_ignore_ascii_case("true"),
                "digitalSourceType" => doc.digital_source_type = Some(unquote_yaml(val)),
                "aiDisclosureNote" => {
                    let v = unquote_yaml(val);
                    if !v.is_empty() && v != "null" && v != "~" {
                        doc.ai_disclosure_note = Some(v);
                    }
                }
                "keywords" => {
                    if val.starts_with('[') {
                        doc.keywords = parse_inline_list(val);
                    } else if val.is_empty() {
                        current_section = Some("keywords");
                    }
                }
                "related_procedure_ids" => {
                    if val.starts_with('[') {
                        doc.related_procedure_ids = parse_inline_list(val);
                    } else if val.is_empty() {
                        current_section = Some("related_procedure_ids");
                    }
                }
                "generated" if val.is_empty() => current_section = Some("generated"),
                "verified" if val.is_empty() => current_section = Some("verified"),
                "sources" if val.is_empty() => current_section = Some("sources"),
                _ => {}
            }
            continue;
        }

        match current_section {
            Some("keywords") => {
                if let Some(item) = trimmed.strip_prefix("- ") {
                    let v = unquote_yaml(item);
                    if !v.is_empty() {
                        doc.keywords.push(v);
                    }
                }
            }
            Some("related_procedure_ids") => {
                if let Some(item) = trimmed.strip_prefix("- ") {
                    let v = unquote_yaml(item);
                    if !v.is_empty() {
                        doc.related_procedure_ids.push(v);
                    }
                }
            }
            Some("generated") => {
                if let Some((k, v)) = trimmed.split_once(':') {
                    let val = unquote_yaml(v);
                    if !val.is_empty() && val != "null" && val != "~" {
                        match k.trim() {
                            "by" => doc.generated_by = Some(val),
                            "at" => doc.generated_at = Some(val),
                            _ => {}
                        }
                    }
                }
            }
            Some("verified") => {
                let kv = trimmed.strip_prefix("- ").unwrap_or(trimmed);
                if let Some((k, v)) = kv.split_once(':')
                    && k.trim() == "by"
                {
                    let val = unquote_yaml(v);
                    if !val.is_empty() && val != "null" && val != "~" {
                        doc.verified_by.push(val);
                    }
                }
            }
            Some("sources") => {
                if let Some(after_dash) = trimmed.strip_prefix("- ") {
                    flush_source(&mut current_source, &mut doc.sources);
                    if let Some((k, v)) = after_dash.split_once(':') {
                        let val = unquote_yaml(v);
                        match k.trim() {
                            "resource" => {
                                current_source = Some(FaqSourceRef {
                                    resource: val,
                                    title: None,
                                });
                            }
                            "title" => {
                                current_source = Some(FaqSourceRef {
                                    resource: String::new(),
                                    title: if val.is_empty() { None } else { Some(val) },
                                });
                            }
                            _ => {}
                        }
                    }
                } else if let Some((k, v)) = trimmed.split_once(':') {
                    let val = unquote_yaml(v);
                    if let Some(src) = current_source.as_mut() {
                        match k.trim() {
                            "resource" => src.resource = val,
                            "title" => {
                                src.title = if val.is_empty() { None } else { Some(val) };
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    flush_source(&mut current_source, &mut doc.sources);
}

struct RawH2Item {
    question: String,
    anchor_id: Option<String>,
    answer: String,
    line: usize,
}

fn parse_h2_items(body: &str, start_line: usize) -> Vec<RawH2Item> {
    let mut items = Vec::new();
    let mut current: Option<(String, Option<String>, usize, Vec<String>)> = None;
    let mut in_fence = false;

    for (line_no, raw_line) in (start_line..).zip(body.lines()) {
        let trimmed_start = raw_line.trim_start();
        if trimmed_start.starts_with("```") || trimmed_start.starts_with("~~~") {
            in_fence = !in_fence;
        }
        if !in_fence && let Some(heading_raw) = raw_line.strip_prefix("## ") {
            if let Some((q, a, ln, lines)) = current.take() {
                items.push(RawH2Item {
                    question: q,
                    anchor_id: a,
                    answer: lines.join("\n").trim().to_owned(),
                    line: ln,
                });
            }
            let (question, anchor_id) = split_heading_anchor(heading_raw.trim());
            current = Some((question, anchor_id, line_no, Vec::new()));
        } else if let Some((_, _, _, lines)) = current.as_mut() {
            lines.push(raw_line.to_owned());
        }
    }

    if let Some((q, a, ln, lines)) = current.take() {
        items.push(RawH2Item {
            question: q,
            anchor_id: a,
            answer: lines.join("\n").trim().to_owned(),
            line: ln,
        });
    }
    items
}

fn split_heading_anchor(heading: &str) -> (String, Option<String>) {
    if let Some(pos) = heading.rfind("{#")
        && let Some(end) = heading[pos..].strip_suffix('}')
    {
        let anchor = end.trim_start_matches("{#").trim();
        let clean = heading[..pos].trim();
        if !anchor.is_empty() && !clean.is_empty() {
            return (clean.to_owned(), Some(anchor.to_owned()));
        }
    }
    (heading.to_owned(), None)
}

fn file_stem_slug(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    let stem = base.strip_suffix(".md").unwrap_or(base);
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "faq".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn normalize_ja(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_space = true;
    for ch in text.chars() {
        let folded = match ch {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(ch as u32 - 0xfee0).unwrap_or(ch),
            '\u{3000}' => ' ',
            '\u{30a1}'..='\u{30f6}' => char::from_u32(ch as u32 - 0x60).unwrap_or(ch),
            other => other,
        };
        for lc in folded.to_lowercase() {
            if lc.is_whitespace()
                || matches!(
                    lc,
                    '、' | '。'
                        | '！'
                        | '？'
                        | '・'
                        | ','
                        | '.'
                        | ':'
                        | ';'
                        | '!'
                        | '?'
                        | '\''
                        | '"'
                        | '('
                        | ')'
                        | '（'
                        | '）'
                        | '「'
                        | '」'
                        | '『'
                        | '』'
                        | '['
                        | ']'
                        | '{'
                        | '}'
                )
            {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            } else {
                out.push(lc);
                prev_space = false;
            }
        }
    }
    out.trim_end().to_owned()
}

fn char_bigrams(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = BTreeSet::new();
    if chars.len() < 2 {
        if let Some(ch) = chars.first() {
            out.insert(ch.to_string());
        }
        return out;
    }
    for pair in chars.windows(2) {
        let mut s = String::with_capacity(8);
        s.push(pair[0]);
        s.push(pair[1]);
        out.insert(s);
    }
    out
}

fn score_text_match(
    query_norm: &str,
    query_bigrams: &BTreeSet<String>,
    field_text: &str,
    weight: f64,
) -> f64 {
    let field_norm = normalize_ja(field_text);
    if field_norm.is_empty() || query_norm.is_empty() {
        return 0.0;
    }
    let mut score = 0.0;
    if field_norm.contains(query_norm) {
        score += weight * 3.0;
    }
    for term in query_norm.split(' ').filter(|t| t.chars().count() >= 2) {
        if field_norm.contains(term) {
            score += weight * 1.5;
        }
    }
    if !query_bigrams.is_empty() {
        let field_bigrams = char_bigrams(&field_norm);
        let overlap = query_bigrams
            .iter()
            .filter(|bg| field_bigrams.contains(*bg))
            .count();
        if overlap > 0 {
            score += weight * (overlap as f64 / query_bigrams.len() as f64) * 2.2;
        }
    }
    score
}

fn detect_pii_or_secrets(text: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if text.contains("-----BEGIN") && text.contains("PRIVATE KEY-----") {
        found.push("private_key_block");
    }
    for prefix in ["ghp_", "gho_", "github_pat_", "sk-"] {
        if has_secret_token(text, prefix) {
            found.push("api_token_prefix");
            break;
        }
    }
    if has_hyphenated_my_number(text) {
        found.push("my_number_like_12_digits");
    }
    if has_non_example_email(text) {
        found.push("email_address");
    }
    found
}

fn has_secret_token(text: &str, prefix: &str) -> bool {
    let mut rest = text;
    while let Some(idx) = rest.find(prefix) {
        let after = &rest[idx + prefix.len()..];
        let token_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .count();
        if token_len >= 16 {
            return true;
        }
        rest = after;
    }
    false
}

fn has_hyphenated_my_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 14 {
        return false;
    }
    for i in 0..=bytes.len() - 14 {
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
        let next_ok = i + 14 == bytes.len() || !bytes[i + 14].is_ascii_digit();
        if !prev_ok || !next_ok {
            continue;
        }
        let s = &bytes[i..i + 14];
        if s[0..4].iter().all(u8::is_ascii_digit)
            && s[4] == b'-'
            && s[5..9].iter().all(u8::is_ascii_digit)
            && s[9] == b'-'
            && s[10..14].iter().all(u8::is_ascii_digit)
        {
            return true;
        }
    }
    false
}

fn has_non_example_email(text: &str) -> bool {
    for token in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '(' | ')' | '<' | '>' | '"' | '\'' | '`' | ',' | ';' | '、' | '。'
            )
    }) {
        let Some((local, domain)) = token.split_once('@') else {
            continue;
        };
        if local.is_empty() || !domain.contains('.') || domain.contains('@') {
            continue;
        }
        let local_ok = local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'));
        let domain_clean = domain.trim_end_matches('.');
        let domain_ok = domain_clean.len() >= 3
            && domain_clean
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'));
        if !local_ok || !domain_ok {
            continue;
        }
        let lower_domain = domain_clean.to_ascii_lowercase();
        if !SAFE_EMAIL_DOMAINS
            .iter()
            .any(|safe| lower_domain == *safe || lower_domain.ends_with(&format!(".{safe}")))
        {
            return true;
        }
    }
    false
}

fn fnv1a_64_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sorane_workspace::MemoryBackend;

    fn sample_ws() -> MemoryBackend {
        MemoryBackend::new("faq-test")
            .with_file("docs/architecture.md", b"# Architecture\n".to_vec())
            .unwrap()
            .with_file(
                "docs/faq/onboarding.md",
                r#"---
type: faq
profile: sorane-okf/0.3
title: Onboarding FAQ
id: faq-join
category: onboarding
keywords: ["join", "参加", "github"]
related_procedure_ids: ["sorane-contributor-onboarding-v1"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:maintainer
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/architecture.md
    title: Architecture
---

## How to join Sorane? {#start}

Apply with your GitHub handle and minimal identity attributes.
"#
                .as_bytes()
                .to_vec(),
            )
            .unwrap()
            .with_file(
                "docs/faq/eval.json",
                r#"{"cases":[{"query":"How to join Sorane?","expected_id":"faq-join"},{"query":"参加方法","expected_id":"faq-join"},{"query":"明日の東京の天気予報","out_of_scope":true}]}"#
                    .as_bytes()
                    .to_vec(),
            )
            .unwrap()
    }

    #[test]
    fn diff_lint_eval_happy_path() {
        let ws = sample_ws();
        let diff = faq_diff_sources(
            &ws,
            &FaqDiffRequest {
                changed_paths: vec!["docs/architecture.md".to_owned()],
                today: Some("2026-12-30".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(diff.impacted_faqs.len(), 1);
        assert!(diff.broken_sources.is_empty());
        assert!(diff.stale_faqs.is_empty());

        let lint = faq_lint(
            &ws,
            &FaqLintRequest {
                known_procedure_ids: vec!["sorane-contributor-onboarding-v1".to_owned()],
                require_verified: true,
                today: Some("2026-12-30".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(lint.ok, "unexpected lint issues: {:?}", lint.issues);

        let eval = faq_eval(&ws, &FaqEvalRequest::default()).unwrap();
        assert!(eval.passed, "unexpected eval report: {eval:?}");
        assert_eq!(eval.top1_rate, 1.0);
        assert_eq!(eval.out_of_scope_rate, 1.0);
    }

    #[test]
    fn lint_rejects_pii_broken_links_and_missing_ai_disclosure() {
        let ws = sample_ws();
        let bad_md = r#"---
type: faq
profile: sorane-okf/0.3
title: Bad FAQ
id: faq-bad
generated:
  by: ai:agent-v1
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/missing.md
---

## Leak?

Contact alice@personal-corp.co.jp or 1234-5678-9012.
"#;
        let report = faq_lint(
            &ws,
            &FaqLintRequest {
                path: Some("docs/faq/bad.md".to_owned()),
                markdown: Some(bad_md.to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!report.ok);
        let codes: BTreeSet<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains("broken_source_link"));
        assert!(codes.contains("missing_ai_disclosure"));
        assert!(codes.contains("pii_detected"));
    }

    #[test]
    fn propose_gates_self_verified_and_accepts_disclosed_draft() {
        let ws = sample_ws();
        let self_verified = r#"---
type: faq
profile: sorane-okf/0.3
title: Draft
id: faq-draft
generated:
  by: ai:gemini
  at: "2026-12-30T00:00:00Z"
verified:
  by: ai:gemini
  at: "2026-12-30T00:00:00Z"
aiDisclosureNote: Drafted by AI for maintainer review.
sources:
  - resource: docs/architecture.md
---

## Draft Q?

Draft A.
"#;
        let rej = faq_propose(
            &ws,
            &FaqProposeRequest {
                target_path: "docs/faq/draft.md".to_owned(),
                proposed_markdown: self_verified.to_owned(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!rej.ok);
        assert!(rej.rejection_reason.unwrap().contains("verified"));

        let good_draft = r#"---
type: faq
profile: sorane-okf/0.3
title: Draft
id: faq-license
category: governance
keywords: ["license", "mit", "apache"]
generated:
  by: ai:gemini
  at: "2026-12-30T00:00:00Z"
verified: null
aiDisclosureNote: Drafted by AI from docs/architecture.md pending human verification.
sources:
  - resource: docs/architecture.md
---

## What license does Sorane use?

Sorane is dual-licensed under MIT OR Apache-2.0.
"#;
        let ok = faq_propose(
            &ws,
            &FaqProposeRequest {
                target_path: "docs/faq/license.md".to_owned(),
                proposed_markdown: good_draft.to_owned(),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(ok.ok, "unexpected proposal rejection: {ok:?}");
        assert!(ok.branch_name.unwrap().starts_with("faq-proposal/license-"));
        assert_eq!(
            ok.proposal_path.as_deref(),
            Some("docs/faq-proposals/license.md")
        );
        assert!(ok.pr_body.unwrap().contains("verified: null"));
    }
}
