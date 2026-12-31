---
title: Chapter 1. 42-Minute Machine-Speed Incident Response and AI Remediation Runbook
description: Operational runbook fulfilling SORANE-SEC-GL DLV-22 and DLV-19 across Sigma behavioral triage, FEEL decision evaluation, isolated-fork AI patching, 4-stage deterministic gates, Passkey merge, Kill-on-Anomaly, and EU CRA / CSAF 2.0 VEX reporting.
lang: en
author: Sorane Security Operations Working Group
date: "2026-12-30"
status: draft
---

# Chapter 1. 42-Minute Machine-Speed Incident Response and AI Remediation Runbook

This runbook operationalizes `{{parent_guideline_id}}` Chapter 5 and Chapter 6 to fulfill deliverable **`DLV-22` (Incident Response Records & 42-Minute Drill Report)** and the disclosure obligations of **`DLV-19` (CSAF 2.0 / OpenVEX Advisories)**. Because autonomous offensive agents can execute an end-to-end intrusion kill chain in under {{agentic_killchain_hours}} hours, Sorane operations compress detection, containment, verified patching, human approval, and release publication into a repeatable **{{drill_target_minutes}}-minute defensive loop**.

## 1.1 Incident Intake, Behavioral Triage, and FEEL Evaluation

Incident intake ingests structured `CloudEvents` and `SARIF 2.1.0` alerts from three primary sources:

1. **Behavioral Telemetry ([[term:sigma]])**: Normalized edge, WAF, API gateway, and Git audit logs triggering on `401`/`403`/`404` bursts (`>= 120 req/min`), requests against deprecated or unregistered endpoints (Dead APIs), rapid authentication failures, or anomalous repository fork creation.
2. **Supply-Chain Advisories**: OSV 1.6.0, RustSec, npm advisories, and GitHub Security Advisories mapped against each repository's CycloneDX 1.6 [[term:sbom]].
3. **Continuous Fuzzing & External Reports**: Adversarial fuzzing crash artifacts and coordinated vulnerability disclosures received through `/.well-known/security.txt` (RFC 9116).

Every alert is immediately evaluated against the CI-verified [[term:feel]] (`DT-VULN-TRIAGE`, `hit_policy: UNIQUE`) using `(severity, exploited, data_exposure)` to select the binding operational track without ad-hoc human guesswork:

| `DT-VULN-TRIAGE` Track | Trigger Condition | Containment Action | Remediation & Reporting SLA |
| --- | --- | --- | --- |
| `p0_contain_ai_patch_24h_cra` | `critical`/`high` + active exploitation | Immediate edge WAF block, route disablement, token revocation | Patch ready `<= {{critical_mttr_minutes}}`m; EU CRA {{cra_early_warning_hours}}h / {{cra_vuln_report_hours}}h / {{cra_final_report_days}}d |
| `p0_contain_ai_patch_60m` | `critical`/`high` + suspected data exposure | Immediate isolation, session & fork token revocation | Patch ready `<= {{critical_mttr_minutes}}`m; DPIA & breach triage |
| `p1_ai_patch_passkey_60m` | `critical` without active exploit/exposure | Watchlist WAF tightening | Patch ready `<= {{critical_mttr_minutes}}`m; Passkey approval & VEX |
| `p1_ai_patch_passkey_24h` | `high` without active exploit/exposure | Standard monitoring | Patch ready `<= {{high_mttr_hours}}`h; Passkey approval & VEX |
| `p1_ai_patch_24h_cra` | `medium`/`low` + active exploitation | Edge block on abused pattern | Patch ready `<= {{high_mttr_hours}}`h; EU CRA {{cra_early_warning_hours}}h assessment |
| `p2_ai_patch_72h` | `medium`/`low` + suspected data exposure | Scoped mitigation rule | Patch PR `<= {{cra_vuln_report_hours}}`h |
| `p3_scheduled_pr` | `medium`/`low` without exploit/exposure | None | Batch remediation on scheduled release train |

## 1.2 The 42-Minute Machine-Speed Remediation Procedure

Figure 1.1 defines the time-budgeted operational sequence from initial behavioral detection (`T+00m`) through verified SLSA L3 release and VEX publication (`T+42m`).

```d2 alt="End-to-end 42-minute machine-speed incident response flow moving from T+00m Sigma detection and FEEL triage through T+03m edge containment, T+06m ephemeral isolated fork creation with 1800-second token, T+18m AI minimal-diff patch and PoC generation, T+29m four-stage deterministic verification gates, T+34m Passkey AAL3 human approval with immediate token revocation, and T+42m SLSA L3 release and CSAF 2.0 VEX publication, with a Kill-on-Anomaly circuit breaker branch revoking runaway agent tokens" caption="Figure 1.1 42-Minute Machine-Speed Incident Response and AI Remediation Timeline"
direction: right

t0: "T+00m Detect & Triage\nSigma Behavioral Alert\nFEEL DT-VULN-TRIAGE"
t3: "T+03m Contain\nEdge WAF Block\nRevoke Impacted Tokens"
t6: "T+06m Isolate Fork\nEphemeral Artifacts Fork\nScoped Token (1800s)"
t18: "T+18m AI Patch\nMinimal-Diff Fix +\nRepro PoC Regression Test"
t29: "T+29m 4-Stage Gate\nTests/Fuzz, Static, BOM,\nXML/PDF CDR Checks"
t34: "T+34m Human Gate\nPasskey AAL3 Approval\nRevoke Fork Token"
t42: "T+42m Release & VEX\nSLSA L3 + PQC Sign\nCSAF 2.0 / EU CRA"
kill: "Kill-on-Anomaly\nInstant Token Revoke\nWORM Snapshot + Escalate"

t0 -> t3 -> t6 -> t18 -> t29 -> t34 -> t42
t18 -> kill: "Budget / Scope Breach"
t29 -> kill: "3 Consecutive Failures"
```

### Step-by-Step Operator Checklist

1. **`T+00m` to `T+03m` — Detection, Correlation, and Provisional Containment**:
   - Confirm the [[term:sigma]] alert in the SIEM and correlate affected PURLs and deployed versions against the Information Asset Register (`DLV-07`).
   - Run `DT-VULN-TRIAGE`; for any `p0_*` or actively exploited track, apply edge WAF rate-limiting or route blocks, disable affected feature flags, and revoke impacted user or workload sessions immediately.
   - Preserve the initial telemetry window in the separate-account WORM audit store with UTC timestamps.
2. **`T+03m` to `T+06m` — Isolated Fork Provisioning**:
   - Provision an ephemeral fork inside the [[term:isolated-git-workspace]] (e.g., [[term:artifacts]] `fork()` or isolated CI worktree).
   - Issue a single-fork write token capped at **{{fork_token_ttl_seconds}} seconds** (`createToken('write', 1800)`), strictly prohibiting default-branch push, production secrets, signing keys, and arbitrary outbound egress.
3. **`T+06m` to `T+18m` — AI Minimal-Diff Patch and Reproduction PoC Synthesis**:
   - Supply the remediation agent with strictly sanitized, non-PII vulnerability context (SARIF finding, minimal reproducer, and affected file tree) via read-only MCP tools.
   - Require the agent to push (a) a regression test reproducing the exact failure prior to the patch and passing after it, and (b) the smallest possible code diff preserving `#![forbid(unsafe_code)]` and Sans-IO boundaries.
4. **`T+18m` to `T+29m` — Four-Stage Deterministic Verification Gates**:
   - **Gate 1 (Functional, Automated E2E & Adversarial Verification)**: Confirm the new PoC test fails on the base commit and passes on the patch, then execute full regression suites, bounded adversarial fuzzing, and **unattended end-to-end (E2E) suites** using test-first HITL/IdP substitutes (`SEC-CODE-08` / `CODE-TEST-05`, zero manual QA clicks or human IdP login steps).
   - **Gate 2 (Static Analysis & Target Builds)**: Enforce zero warnings across `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `wasm32-unknown-unknown` library checks, and language-specific linters.
   - **Gate 3 (Supply Chain & BOM Drift)**: Run checksum-pinned Gitleaks, zizmor, OSV-Scanner, `cargo deny check`, and CycloneDX 1.6 [[term:sbom]] / [[term:cbom]] drift checks.
   - **Gate 4 (Structured Document & CDR Audit)**: Execute XML/PDF/Markdown static security audits (`xml_audit`, `pdf_audit`, `sorane-render --lint-profile gov-accessible --deny-warnings`) where applicable.
   - Any single gate failure rejects the patch automatically. **Three consecutive gate failures** halt autonomous retries and escalate immediately to the on-call Maintainer.
5. **`T+29m` to `T+34m` — Passkey AAL3 Human Review and Mainline Merge**:
   - Concentrate Human-in-the-Loop (HITL) effort strictly on the authorization gate: an independent Release Approver inspects the minimal diff, PoC evidence, 4-stage gate and automated E2E summary, compatibility impact, and draft [[term:vex]] advisory.
   - Authorize mainline merge with a device-bound FIDO2 Passkey (**AAL3**). Immediately invoke `revokeToken()` on the ephemeral fork token and schedule fork disposal (within {{retention_fork_hours}} hours maximum).
6. **`T+34m` to `T+42m` — SLSA L3 Release, Post-Deploy Smoke Check, VEX Publication, and Post-Release Watch**:
   - Trigger the independent Observer SLSA v1.1 Build L3 pipeline and post-quantum release signing (Chapter 3).
   - Publish the CSAF 2.0 / OpenVEX advisory and—if actively exploited—initiate the EU CRA notification workflow.
   - Execute **automated post-deploy synthetic E2E smoke checks** immediately after rollout, monitor error rates, latency, and security telemetry for **{{post_release_monitor_minutes}} minutes** post-release, and immediately roll back to the previous digest-pinned release tag if smoke checks or SLOs regress.

## 1.3 Autonomous Agent Guardrails and Kill-on-Anomaly Procedure

To neutralize OWASP Agentic risks (`ASI08` Cascading Failures, `ASI09` Trust Exploitation, and `ASI10` Rogue Agents), every remediation agent operates inside hard execution ceilings:

- **Hard Budgets**: Maximum step count, token budget, wall-clock duration (`<= {{fork_token_ttl_seconds}}` seconds), and recursion/retry ceiling (`<= 3` automated repair loops).
- **[[term:kill-on-anomaly]] Triggers**:
  1. Any attempt to read or write outside the confined workspace path or touch `.github/workflows/`, release scripts, or signing configurations without explicit policy scope.
  2. Any outbound network request to a host outside the CI allowlist or attempted credential/environment variable harvesting.
  3. Any budget exhaustion, tool-invocation rate spike, or three consecutive 4-stage gate failures.
- **Automated Kill Sequence**:
  1. Revoke the agent's short-lived token (`revokeToken()`) and terminate its sandbox process atomically.
  2. Freeze and snapshot the isolated fork commit log, MCP tool call ledger, and egress block events into the WORM audit store.
  3. Page the Security Lead with the frozen forensic bundle so human engineers complete remediation manually.

## 1.4 EU CRA Phased Reporting and CSAF 2.0 VEX Publication

For public-facing products and open-source components within EU Cyber Resilience Act (EU CRA) scope (reporting obligations starting {{cra_srp_date}}; full enforcement {{cra_full_date}}), CSIRT executes the phased reporting timeline below alongside machine-readable [[term:vex]] disclosure (`DLV-19`):

| Milestone | Mandatory Deadline | Required Payload & Verification Gate | Target Channel |
| --- | --- | --- | --- |
| **Early Warning** | Within **{{cra_early_warning_hours}} hours** of becoming aware of active exploitation | Incident ID, UTC discovery timestamp, affected product/versions, summary of exploitation evidence, cross-border/cross-org impact indicator | ENISA Single Reporting Platform (SRP) / National CSIRT |
| **Vulnerability Notification & VEX** | Within **{{cra_vuln_report_hours}} hours** | CVE/GHSA ID, CVSS vector & EPSS context, affected scope (PURL), mitigation steps, patch status, signed CSAF 2.0 VEX / OpenVEX URL | ENISA SRP + public advisory repository (`/.well-known/csaf/` or GitHub Releases) |
| **Final Report** | Within **{{cra_final_report_days}} days** after fix availability | Root-cause analysis (CWE), permanent fix commit SHA, SLSA v1.1 provenance link, new regression/fuzz/Sigma prevention gates added | ENISA SRP + archived in WORM audit store (3 years) |

When an upstream dependency vulnerability is non-exploitable in a Sorane product (e.g., `vulnerable_code_not_in_execute_path` or `inline_mitigations_already_exist`), CSIRT still publishes a CSAF 2.0 VEX / OpenVEX statement within **{{cra_vuln_report_hours}} hours** so downstream consumers avoid unnecessary emergency churn.

## 1.5 Semi-Annual 42-Minute Drill Execution (`DLV-22`)

At least twice per year, CSIRT and SRE execute an end-to-end timed simulation using **synthetic vulnerability fixtures only** (never production personal data):

1. Inject a synthetic Sigma probing alert and synthetic OSV/fuzzing crash against a staging repository.
2. Execute the full `T+00m` to `T+42m` sequence, including one deliberate Kill-on-Anomaly test case verifying instant token revocation.
3. Record measured timestamps for every phase (`SIM-01`..`SIM-07`), total elapsed time against the {{drill_target_minutes}}-minute target, gate pass/fail counts, and remediation actions for any step exceeding its time budget.
4. Archive the signed Markdown/PDF report as **`DLV-22`** in WORM storage for **{{retention_audit_log_years}} years**.

## 1.6 Chapter 1 Normative Requirements

:::requirement{id=OPS-IR-01 title="Behavioral Sigma Alerting and Deterministic FEEL Triage" level=MUST status=active basis=SEC-REM-01 since=2026.12 component=operations profile=cloud}
Security operations MUST ingest behavioral Sigma alerts (covering 401/403/404 probing bursts, Dead API hits, authentication spikes, and anomalous fork creation) and evaluate every security alert through the CI-verified `DT-VULN-TRIAGE` FEEL decision table to assign binding containment and remediation tracks.
:::

:::requirement{id=OPS-IR-02 title="Isolated-Fork AI Patching and Four-Stage Deterministic Gate" level=MUST status=active basis=SEC-REM-02 since=2026.12 component=operations profile=all}
AI-assisted vulnerability remediation MUST execute exclusively inside an isolated fork scoped to a write token capped at {{fork_token_ttl_seconds}} seconds and MUST pass all four deterministic gates (reproduction PoC + fuzzing + unattended automated E2E, zero-warning static/target builds, scanner + SBOM/CBOM drift checks, and structured-document CDR audit) before Passkey AAL3 human review; three consecutive gate failures MUST halt autonomous retries and escalate to human maintainers.
:::

:::requirement{id=OPS-IR-03 title="Kill-on-Anomaly Circuit Breaker and Immediate Token Revocation" level=MUST status=active basis=SEC-AI-04 since=2026.12 component=ai-ops profile=all}
Every autonomous remediation run MUST enforce hard step, token, and duration ceilings alongside an automated Kill-on-Anomaly circuit breaker that revokes the agent token immediately upon scope violation, disallowed egress, or runaway retries and preserves forensic logs in WORM storage.
:::

:::requirement{id=OPS-IR-04 title="42-Minute Remediation Target, EU CRA Phased Reporting, and CSAF 2.0 VEX Publication" level=MUST status=active basis=SEC-REM-04 since=2026.12 component=operations profile=public}
Operations MUST target end-to-end remediation within {{drill_target_minutes}} minutes (hard ceiling {{critical_mttr_minutes}} minutes for Critical and {{high_mttr_hours}} hours for High), publish CSAF 2.0 / OpenVEX advisories within {{cra_vuln_report_hours}} hours, and submit EU CRA notifications within {{cra_early_warning_hours}} hours (Early Warning), {{cra_vuln_report_hours}} hours (Vulnerability Notification), and {{cra_final_report_days}} days (Final Report) for actively exploited vulnerabilities.
:::

:::requirement{id=OPS-IR-05 title="Semi-Annual 42-Minute Incident Drill and Synthetic Evidence Retention" level=SHOULD status=active basis=SEC-GOV-04 since=2026.12 component=operations profile=all}
CSIRT SHOULD execute the full 42-minute incident response and Kill-on-Anomaly drill semi-annually using synthetic-only fixtures and archive the measured timeline and corrective actions (`DLV-22`) for {{retention_audit_log_years}} years.
:::

:::requirement{id=OPS-IR-06 title="Zero-Manual-QA Automated E2E and Post-Deploy Synthetic Smoke Rollback Gate" level=MUST status=active basis=SEC-REM-07 since=2026.12 component=operations profile=cloud}
To preserve the {{drill_target_minutes}}-minute remediation and routine deployment velocity targets, promotion pipelines MUST execute fully automated, unattended E2E verification (using test-first HITL/IdP substitutes without production bypasses) prior to Passkey approval and MUST run automated post-deploy synthetic E2E smoke checks after rollout, automatically rolling back to the previous digest-pinned release on smoke failure or SLO regression.
:::
