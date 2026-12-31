---
title: "Chapter 5. AI-Driven Agile Vulnerability Remediation and Machine-Speed Incident Response"
description: "Defines behavioral detection against automated machine-speed attacks, a verifiable FEEL triage decision table, AI patch generation inside isolated workspaces, SLSA rapid release, and periodic vulnerability assessment with mandatory retesting."
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 5. AI-Driven Agile Vulnerability Remediation and Machine-Speed Incident Response

Because an [[term:agentic-attack]] can complete the full kill chain from reconnaissance to privilege compromise in **under {{agentic_killchain_hours}} hours**, manual patching workflows spanning days or weeks are no longer sufficient. This chapter specifies a minute-scale defensive loop—**behavioral detection -> automated triage -> AI patch and regression-test generation inside an isolated workspace -> four-stage deterministic verification gates -> phishing-resistant MFA (Passkey) human approval -> immediate SLSA Build L3 release and [[term:vex]] publication**—together with periodic vulnerability assessments.

## 5.1 AI Agile Vulnerability Remediation Runbook (6 Steps)

:::steps Standard Workflow from Vulnerability Detection to Patched Release and Post-Release Verification
1. **Behavioral Detection and Advisory Ingestion**: Receive Sigma alerts, OSV / GitHub Security Advisories, and fuzzing crashes as structured events (`CloudEvents` / `SARIF`), and automatically identify affected components and exposed versions.
2. **Automated Triage and Provisional Containment**: Evaluate the FEEL decision table (`DT-VULN-TRIAGE`) below; whenever active exploitation or potential data exposure is suspected, immediately isolate affected routes (edge WAF rate limiting or feature-flag disablement) and revoke impacted tokens.
3. **Isolated Fork Provisioning and AI Patch Generation**: Provision an ephemeral isolated fork in the [[term:isolated-git-workspace]] and grant the remediation agent only a fork-scoped write token with a TTL of {{fork_token_ttl_seconds}} seconds to produce a minimal-diff patch and a regression test that deterministically fails before the fix and passes after it. Production configurations, signing keys, and outbound network access MUST NOT be granted.
4. **Deterministic Verification Gates (Four-Stage Automated Checks)**: Enforce all four unattended gates: (1) full passage of regression tests—including the reproduction PoC—adversarial fuzzing, and **fully automated end-to-end (E2E) suites** exercising test-first HITL/IdP substitutes (`SEC-CODE-08`) with zero manual QA clicks; (2) static analysis, memory-safety checks, and target build verification; (3) dependency vulnerability auditing plus SBOM / CBOM drift verification; and (4) static security auditing for structured documents and XML. Any single failure triggers automatic rejection; three consecutive failures escalate to human maintainers.
5. **Human Phishing-Resistant MFA Approval**: Concentrate Human-in-the-Loop (HITL) interaction strictly on the authorization boundary: after reviewing the diff summary, automated E2E and test results, compatibility impact, and draft CSAF VEX document, a human maintainer authorizes mainline merge and release using phishing-resistant MFA (Passkey / WebAuthn). Immediately upon approval, destroy the ephemeral fork write token.
6. **SLSA Build L3 Release, Post-Deploy Smoke Verification, Disclosure, and Rollback Readiness**: Publish the build via an independent Observer workflow with provenance and post-quantum release signatures (see Appendix B), emit CSAF 2.0 VEX / OpenVEX advisories, and—when applicable—file EU CRA notifications ({{cra_early_warning_hours}}h / {{cra_vuln_report_hours}}h / {{cra_final_report_days}}d). Execute **automated post-deploy synthetic E2E smoke checks** immediately upon publication, monitor error rates and latency for 30 minutes post-release, and immediately roll back to the previous digest-pinned tag if smoke checks or SLOs regress.
:::

## 5.2 Vulnerability Triage FEEL Decision Table (Machine-Verifiable Rules)

The decision table below is automatically verified in CI using a machine verification tool (e.g., `sorane-render --verify-decisions-json`) to confirm **zero rule overlaps, zero coverage gaps, and 100% test-case agreement**.

```decision-table id=DT-VULN-TRIAGE
title: Automated Vulnerability Triage and AI Remediation Dispatch Decision Table
hit_policy: UNIQUE
inputs: [severity, exploited, data_exposure]
outputs: [response_track]
rules:
  - id: R-EMERG-EXPLOIT
    when: ["\"critical\", \"high\"", "true", "-"]
    then: [p0_contain_ai_patch_24h_cra]
    note: Active exploitation -> immediate containment + AI patch + EU CRA 24h early warning
  - id: R-EMERG-EXPOSURE
    when: ["\"critical\", \"high\"", "false", "true"]
    then: [p0_contain_ai_patch_60m]
    note: Suspected data exposure -> immediate containment + 60-minute remediation target
  - id: R-CRIT-STD
    when: ["\"critical\"", "false", "false"]
    then: [p1_ai_patch_passkey_60m]
    note: Critical -> AI patch generation + Passkey approval within 60 minutes
  - id: R-HIGH-STD
    when: ["\"high\"", "false", "false"]
    then: [p1_ai_patch_passkey_24h]
    note: High -> AI patch generation + Passkey approval within 24 hours
  - id: R-MED-EXPLOIT
    when: ["\"medium\", \"low\"", "true", "-"]
    then: [p1_ai_patch_24h_cra]
    note: Active exploitation even at Medium/Low -> fix within 24 hours + CRA reporting assessment
  - id: R-MED-EXPOSURE
    when: ["\"medium\", \"low\"", "false", "true"]
    then: [p2_ai_patch_72h]
    note: Suspected data exposure -> AI patch PR within 72 hours
  - id: R-LOW-MED-STD
    when: ["\"medium\", \"low\"", "false", "false"]
    then: [p3_scheduled_pr]
    note: Batch remediation on regular release schedule
test_cases:
  - id: TC-CRIT-ACTIVE
    inputs: ["critical", true, false]
    expected: [p0_contain_ai_patch_24h_cra]
  - id: TC-HIGH-EXPOSURE
    inputs: ["high", false, true]
    expected: [p0_contain_ai_patch_60m]
  - id: TC-CRIT-CLEAN
    inputs: ["critical", false, false]
    expected: [p1_ai_patch_passkey_60m]
  - id: TC-HIGH-CLEAN
    inputs: ["high", false, false]
    expected: [p1_ai_patch_passkey_24h]
  - id: TC-LOW-ACTIVE
    inputs: ["low", true, true]
    expected: [p1_ai_patch_24h_cra]
  - id: TC-MED-EXPOSURE
    inputs: ["medium", false, true]
    expected: [p2_ai_patch_72h]
  - id: TC-LOW-STD
    inputs: ["low", false, false]
    expected: [p3_scheduled_pr]
```

## 5.3 AI Automated Remediation Workflow (Arazzo 1.0)

```arazzo preview layout=diagram alt="Automated remediation workflow diagram progressing from alert ingestion and triage through isolated fork creation, AI patch and test generation, deterministic verification gates, human Passkey approval, and SLSA L3 release with VEX publication" caption="Figure 5.1 AI Agile Vulnerability Remediation Arazzo Workflow"
arazzo: "1.0.1"
info:
  title: AI Agile Vulnerability Remediation Workflow
  version: "2026.12"
sourceDescriptions:
  - name: secops
    url: https://example.org/openapi/secops.yaml
workflows:
  - workflowId: agile-vuln-remediation
    summary: Standard end-to-end flow from detection to verified patch delivery
    steps:
      - stepId: ingestAndTriage
        operationId: secops.classifyAlert
      - stepId: createIsolatedFork
        operationId: secops.forkIsolatedWorkspace
      - stepId: generatePatchAndTest
        operationId: secops.runRemediationAgent
      - stepId: deterministicVerify
        operationId: secops.runStaticFuzzCbomGates
      - stepId: passkeyApproval
        operationId: secops.verifyHumanPasskey
      - stepId: releaseAndVex
        operationId: secops.publishSlsaAndVex
```

## 5.4 Behavioral Detection Rule for Autonomous Probing (Sigma)

Because signature-based detection is ineffective against adversaries using legitimate HTTP clients or CLIs, detection systems MUST monitor behavioral indicators including **high-frequency request bursts, repeated access to deprecated APIs, rapid spikes in authentication failures, and anomalous repository fork creation**. This rule is CSP-agnostic and applies to normalized edge and WAF telemetry from platforms such as Google Cloud Armor / Cloud Logging, Cloudflare Logs, and AWS WAF Logs.

```sigma preview
title: Automated High-Frequency API Probing and Dead Endpoint Enumeration
id: 7a8b9c0d-1e2f-4a3b-8c4d-5e6f7a8b9c0d
status: stable
level: high
author: Security Architecture Working Group
date: 2026-12-30
tags:
  - attack.discovery
  - attack.credential_access
  - attack.t1595
  - attack.t1110
logsource:
  category: webserver
  product: edge_waf_telemetry
detection:
  selection_burst:
    http_status:
      - 401
      - 403
      - 404
    client_request_rate_1m: ">= 120"
  selection_dead_api:
    endpoint_lifecycle: "deprecated_or_unregistered"
  condition: selection_burst or selection_dead_api
falsepositives:
  - Misconfigured automated monitoring probe or authorized red-team exercise
```

## 5.5 42-Minute End-to-End Incident Response Simulation

Figure 5.2 models a semi-annual drill scenario completing the entire loop—from high-frequency probing detection through provisional containment, AI patch verification, human Passkey approval, and [SLSA]{.index} L3 release—in **42 minutes**.

```incident format=csv layout=diagram table=true lang=en title="Autonomous Probing Response Drill" caption="Figure 5.2 42-Minute Timeline from Detection to AI-Assisted Patch Release" alt="Four-lane incident timeline across Detection Platform, Isolated Fork, AI Remediation, and Human from anomaly detection at 10:00 to VEX publication at 10:42. See the accompanying table below for full event details."
time,system,phase,summary,certainty,precision,id,evidence
2026-12-28T10:00:00+09:00,Detection Platform,Detection,Sigma rule detected high-frequency 404/401 burst,Confirmed,Second,SIM-01,LOG-01
2026-12-28T10:03:00+09:00,Detection Platform,Containment,Revoked target tokens and applied edge block,Confirmed,Minute,SIM-02,EDGE-01
2026-12-28T10:06:00+09:00,Isolated Fork,Analysis,Provisioned ephemeral fork in isolated Git workspace,Confirmed,Minute,SIM-03,WS-42
2026-12-28T10:18:00+09:00,AI Remediation,Patch Generation,Pushed boundary-check patch and regression test,Confirmed,Minute,SIM-04,GIT-42
2026-12-28T10:29:00+09:00,Isolated Fork,Verification,Passed static analysis fuzzing and CBOM automated gates,Confirmed,Minute,SIM-05,CI-991
2026-12-28T10:34:00+09:00,Human,Approval,Completed phishing-resistant MFA approval and revoked token,Confirmed,Minute,SIM-06,PASS-07
2026-12-28T10:42:00+09:00,Detection Platform,Recovery,Published SLSA L3 patch release and CSAF VEX,Confirmed,Minute,SIM-07,REL-12
```

### EU CRA Notification Content Checklist (Active Exploitation)

- **24-Hour Early Warning**: Incident ID, discovery timestamp (UTC), affected product and versions, evidence of active exploitation (log summary), and assessment of cross-organizational impact.
- **72-Hour Vulnerability Notification**: CVE/GHSA ID, CVSS vector and score, affected scope (PURL-based), mitigation guidance, patch availability, and CSAF 2.0 VEX link.
- **14-Day Final Report**: Root-cause analysis (CWE classification), permanent fix commit and SLSA provenance references, and recurrence-prevention gates (new lint, fuzz, or Sigma rules).

## 5.6 Remediation and Recovery Time Objectives (OpenSLO v1)

```openslo preview
apiVersion: openslo/v1
kind: Service
metadata:
  name: vuln-remediation-orchestrator
  displayName: Vulnerability Remediation Pipeline
spec:
  description: AI-assisted verified vulnerability remediation, release, and VEX publication pipeline
---
apiVersion: openslo/v1
kind: SLI
metadata:
  name: critical-patch-mttr
spec:
  ratioMetric:
    counter: true
    good:
      metricSource:
        type: Prometheus
    total:
      metricSource:
        type: Prometheus
---
apiVersion: openslo/v1
kind: SLO
metadata:
  name: critical-mttr-60m
spec:
  service: vuln-remediation-orchestrator
  indicatorRef: critical-patch-mttr
  budgetingMethod: Occurrences
  timeWindow:
    - duration: 90d
      isRolling: true
  objectives:
    - displayName: 99% of Critical vulnerabilities ready for approval within 60 minutes
      target: 0.99
```

## 5.7 Periodic and Pre-Release Vulnerability Assessment with Retesting (DS-221 Alignment)

To complement static analysis, fuzzing, and the AI remediation loop—and to uncover environment-specific misconfigurations and authorization flaws—organizations MUST conduct vulnerability assessments aligned with Japan Digital Agency **DS-221**.

- **Triggers and Scope**: Conduct web application, API, and cloud platform vulnerability assessments (including penetration testing for critical systems) prior to initial production release, upon major changes affecting authentication, authorization, or data architecture, and periodically at least once per year.
- **Prioritization and Mandatory Retesting**: Assign remediation deadlines to discovered vulnerabilities based on CVSS v3.1/v4.0, EPSS, and active exploitation status, and confirm closure via **retesting** after fixes are applied prior to sign-off and production release.

```mermaid alt="Closed-loop sequence diagram linking third-party vulnerability assessment to FEEL triage, AI patch generation and isolated verification, mandatory retesting sign-off, SLSA L3 release with VEX publication, and EU CRA 24-hour, 72-hour, and 14-day reporting for active exploitation" caption="Figure 5.3 Vulnerability Assessment, AI Remediation, Retesting (DS-221), and EU CRA Reporting Closed Loop"
sequenceDiagram
  participant Diag as Vulnerability Assessment / CRSA (DS-221)
  participant AI as AI Remediation & Isolated Verification
  participant Human as Security Lead (Passkey)
  participant CRA as ENISA SRP / Users (VEX)

  Diag->>AI: 1. Finding Report (CVSS / EPSS / Repro Steps)
  Note over AI: Determine priority & SLA via FEEL Decision Table
  AI->>Human: 2. Minimal-Diff Patch + Repro PoC + 4-Gate Results
  Human->>Diag: 3. Passkey Approval -> Staging Deploy -> Request Retest
  Diag-->>Human: 4. Issue Retest Pass Evidence
  Human->>CRA: 5. SLSA L3 Release + Publish CSAF VEX
  Note over Human,CRA: On active exploitation: 24h Early Warning / 72h Notice / 14d Final Report
```

## 5.8 Chapter 5 Normative Requirements

:::requirement{id=SEC-REM-01 title="Behavioral Detection of Anomalous Probing" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
Detection platforms MUST monitor for autonomous probing activities not only via static signatures, but also through behavioral indicators (Sigma rules) covering high-frequency 401/403/404 bursts, access to deprecated APIs, and anomalous repository fork creation.
:::

:::requirement{id=SEC-REM-02 title="Four-Stage Verification Gates for AI-Generated Patches" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=studio profile=all}
Every patch generated by an AI remediation agent MUST pass all four gates prior to mainline integration: (1) addition of a regression test including a reproduction PoC; (2) full passage of adversarial fuzzing and existing test suites; (3) passage of static analysis, memory-safety checks, and CBOM drift checks; and (4) human approval via phishing-resistant MFA (such as Passkey).
:::

:::requirement{id=SEC-REM-03 title="Production Isolation and Immediate Revocation for Remediation Agents" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=studio profile=cloud}
Execution environments for AI remediation agents MUST NOT be granted production secrets, release signing keys, or write permissions to default branches. Write tokens for ephemeral isolated forks MUST be immediately revoked upon approval or timeout.
:::

:::requirement{id=SEC-REM-04 title="Compliance with MTTR and EU CRA Reporting Deadlines" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
Remediation patches MUST be prepared within {{critical_mttr_minutes}} minutes of detection for Critical vulnerabilities and within {{high_mttr_hours}} hours for High vulnerabilities. Where active exploitation is confirmed, an early warning MUST be issued within {{cra_early_warning_hours}} hours and a detailed vulnerability notification within {{cra_vuln_report_hours}} hours.
:::

:::requirement{id=SEC-REM-05 title="Automated Verification of Triage Decision Tables" level=SHOULD status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
Triage and remediation priority rules SHOULD be maintained as executable specifications such as FEEL decision tables (`DT-VULN-TRIAGE`) and automatically verified in CI for rule overlaps, coverage gaps, and test-case mismatches.
:::

:::requirement{id=SEC-REM-06 title="Mandatory Periodic and Pre-Release Vulnerability Assessment with Retesting" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
Public-facing systems MUST undergo web application, API, and platform vulnerability assessments prior to initial release, upon major changes, and periodically at least once per year; findings MUST be remediated based on CVSS and EPSS priority and confirmed resolved through retesting.
:::

:::requirement{id=SEC-REM-07 title="Fully Automated Pre-Deploy E2E and Post-Deploy Synthetic Smoke Verification" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
To sustain machine-speed deployment and vulnerability remediation velocity, routine promotion and emergency patch pipelines MUST fully automate end-to-end (E2E) pre-deploy verification and post-deploy synthetic smoke checks without manual QA clicking or interactive human login steps (using test-first HITL/IdP substitutes per `SEC-CODE-08`). Human-in-the-Loop interaction in the release path MUST be confined to intentional phishing-resistant MFA approval gates, and failing smoke checks or post-release SLO regressions MUST trigger immediate rollback to the previous digest-pinned artifact.
:::

## 5.9 Implementation Examples (Sorane Stack)

:::informative[Implementation Example (Non-Normative): AI Agile Remediation Loop in the Sorane Stack]
The Sorane Stack implements this chapter's remediation loop through automated FEEL decision-table verification via `sorane-render --verify-decisions-json`, Passkey approval via `mikaki`, and a pluggable isolated workspace design supporting providers such as Cloudflare Artifacts and Google Cloud Secure Source Manager.
:::
