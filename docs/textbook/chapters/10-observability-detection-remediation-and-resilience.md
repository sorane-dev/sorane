---
title: Chapter 10. Observability, Detection, Machine-Speed Remediation, and Resilience
description: Allowlisted WORM structured audit logs, Sigma detection-as-code and overcoming alert fatigue, negative-probe post-deploy smoke tests with automatic rollback, risk-based vulnerability management (CISA BOD 26-04, KEV, EPSS, SSVC, forensic triage), a six-step machine-speed remediation runbook with formally verified FEEL decision tables, Kill Switches, 3-2-1-1-0 immutable backups, and PSIRT/CRA reporting.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 10. Observability, Detection, Machine-Speed Remediation, and Resilience

:::lead
Chapter 0 asked how to carry prototypes into sustainable 24/7 operations. This chapter supplies the final piece. Even flawless design, code, and tests cannot prevent every zero-day or operator error. Here you learn how to **spot compromise in minutes, preserve tamper-proof evidence, contain damage instantly, and patch at machine speed.**
:::

## 10.1 Incident Scenario: Alerts Fired—and Nobody Stopped the Breach

A SaaS team routed alerts to Slack and ran daily cloud backups. Over a year, noisy `401`/`404` scans flooded `#alerts` until engineers muted the channel. Logs lacked correlation IDs and spilled auth-header fragments. There was no tenant kill switch, and backups lived inside the same cloud account under the same admin role.

One Saturday night, automated refresh-token reuse and bulk downloads struck. Detection fired in three minutes—and sat buried in a muted channel until morning. Tracing inconsistent logs burned half a day; lacking a **[[term:kill-switch]]**, ops faced restarting the entire platform or leaving attackers live; and compromised admin credentials had already wiped the snapshots, forcing a four-day outage. **Incident response must be engineered in beforehand, never improvised at 2 a.m.**

## 10.2 Allowlisted Audit Logging and WORM Storage

Good audit logs reconstruct *who did what, when, and why* without becoming a secondary leak source. Never dump `JSON.stringify(req)` and scrub later—**emit strictly an allowlist of structured fields** excluding document bodies, PII, passwords, keys, and tokens:

```ts title="good/audit-logger.ts"
export interface AuditEvent {
  readonly timestamp_utc: string;      // ISO-8601 UTC
  readonly correlation_id: string;     // Opaque UUID across all services
  readonly tenant_id: string;
  readonly actor_id: string;           // Opaque ID (no name or email)
  readonly action: string;             // e.g., "doc.update", "token.revoke", "jit.grant"
  readonly resource_id: string;        // Target ID only (no body/title/query)
  readonly outcome: "allow" | "deny" | "error";
  readonly reason_code: string;        // e.g., "ok", "aud_mismatch", "rls_denied"
}

/** Emits strictly 8 allowlisted fields, blocking accidental PII/secret leaks */
export function writeAuditEvent(sink: (line: string) => void, event: AuditEvent): void {
  const safeRecord = {
    timestamp_utc: event.timestamp_utc,
    correlation_id: event.correlation_id,
    tenant_id: event.tenant_id,
    actor_id: event.actor_id,
    action: event.action,
    resource_id: event.resource_id,
    outcome: event.outcome,
    reason_code: event.reason_code,
  };
  sink(JSON.stringify(safeRecord));
}
```

Stream Tier 1 audit logs write-only into a **separate security/audit account** locked with **[[term:worm]] (Object Lock compliance mode)** so even top admins cannot delete evidence. Separate short-lived debug logs from long-retention WORM audit streams to control costs. Smaller single-account teams can start with write-only role separation (stripping `Delete*`) plus Object Lock buckets and graduate to a dedicated audit account later.

## 10.3 Detection Engineering and Defeating Alert Fatigue

:::{note} Background Note: WORM, Sigma, FEEL, and VEX
**WORM** prevents overwriting or deleting audit evidence during retention. **Sigma** expresses SIEM-neutral behavioral detections in Git-tracked YAML. **FEEL** formalizes triage decision tables so overlaps and gaps are caught mathematically. **VEX** communicates machine-readable exploitability verdicts alongside [SBOM]{.index term="SBOM" sort="sbom"} inventories.
:::

Version-control behavioral rules with **[[term:sigma]]** and test them in CI against synthetic malicious and benign events:

```yaml title="detections/token_reuse_burst.yml"
title: DPoP or Refresh Token Reuse Anomaly
id: 7c2f9c10-4b7d-4e58-9e2a-2a1d3f4c8b11
status: stable
level: critical
logsource:
  category: application_audit
detection:
  selection:
    outcome: deny
    reason_code:
      - refresh_token_reuse
      - dpop_jti_replay
      - break_glass_login
  condition: selection
falsepositives:
  - Authorized security drills (linked to ticket)
tags:
  - attack.credential_access
```

Beat alert fatigue with three rules: **(1) Separate Pages from Tickets** (wake humans only for high-confidence events: break-glass login, refresh-token reuse, repeated egress violations, Kill-on-Anomaly, WORM tamper attempts); **(2) attach a first-5-minute runbook** to every page; and **(3) tune or drop the top five false-positive alerts monthly.**

## 10.4 Safe Deployment: Negative-Probe Smoke Tests & Automatic Rollback

```d2 alt="Canary deploy of pinned digest followed by unattended E2E smoke tests including negative auth probes and CSP/HSTS headers, promoting with 30-minute monitoring on pass or automatically rolling back to the previous digest on any failure" caption="Figure 10.1 Closed-loop post-deploy smoke testing and automatic rollback"
direction: down

ci: "1. All CI Gates Green\nUnit, negative, contract, fuzz & static"
deploy: "2. Canary Deploy (Pinned Digest)\nShift traffic gradually\nRetain previous digest"
smoke: "3. Unattended E2E & Smoke Tests\nPositive (200) + negative (401/404)\nStrict-CSP / HSTS header checks" { shape: cylinder }
ok: "4a. Healthy: Promote & Watch 30m\nErrors, latency & 401 spikes"
rb: "4b. Anomaly: Auto-Rollback\nRestore previous digest\nPage & preserve correlation IDs"

ci -> deploy
deploy -> smoke
smoke -> ok: "All probes pass"
smoke -> rb: "Any failure / SLO breach"
```

Include **negative security probes** in every post-deploy **[[term:smoke-test]]**: confirm unauthenticated calls return `401`, cross-tenant lookups return `404`, and `Strict-CSP`/`HSTS` headers are present.

:::{warning} Operational Trap: Destructive DB Migrations Break Automatic Rollback
Rolling back an app container after a destructive `DROP COLUMN` crashes the old binary. Enforce **Expand-and-Contract (backward-compatible migrations)**—separating additive schema changes from destructive drops—and define explicit roll-forward or [[term:kill-switch]] triggers when irreversible transforms have already executed.
:::

## 10.5 Risk-Based Triage (BOD 26-04), Patch Ordering, and Machine-Speed Remediation

### Beyond Raw CVSS: KEV, EPSS, SSVC, and CISA BOD 26-04

Patching strictly by **[[term:cvss]] ≥ 7.0** collapses under tens of thousands of annual CVEs: teams burn weeks on unreachable internal CVSS 9.8 bugs while internet-facing, actively exploited flaws get popped in hours. Switch to risk-based vulnerability management (RBVM):

| Signal / Axis | What It Measures | Limitation Alone |
| --- | --- | --- |
| **[[term:cvss]]** | Intrinsic technical severity (0.0–10.0) | Ignores real exploitation, exposure, and mitigations |
| **[[term:kev]]** | Confirmed active exploitation in the wild (CISA catalog) | Misses brand-new zero-days before cataloging |
| **[[term:epss]]** | Probability of exploitation within 30 days (FIRST) | Needs asset exposure & impact context |
| **Reachability / [[term:vex]]** | Whether vulnerable code executes in your build | Needs documented proof & periodic re-check |
| **Exposure / Tier** | Internet-exposed vs. internal; Ch. 1 Tier 1/2/3 | Cannot rank vulnerabilities alone |

In June 2026, **[CISA BOD 26-04]{.index term="CISA BOD 26-04" sort="bod 26-04"}** (*Prioritizing Security Updates Based on Risk*, superseding BOD 19-02/22-01) replaced flat 14-day [KEV]{.index term="KEV (CISA Known Exploited Vulnerabilities)" sort="kev"} rules with four **[SSVC]{.index term="SSVC" sort="ssvc"}**-inspired axes: **(1) Asset Exposure**, **(2) KEV Status**, **(3) Exploit Automation** (with high [[term:epss]] as a strong auxiliary signal), and **(4) Technical Impact** (Total vs. Partial control). Even outside U.S. federal agencies (FCEB), it offers a crisp international SLA benchmark.

### Four-Tier Patch Ordering & Forensic Triage

| Priority Tier (Target SLA) | Typical Condition | Mandatory Action |
| --- | --- | --- |
| **P0: Immediate + ≤ 3 days + [[term:forensic-triage]]** | Exposed × [[term:kev]] × Total Control (incl. automated) | Patch **in parallel with** forensic triage (4 steps below) |
| **P1: Days to ≤ 14 days** | Exposed × automated/high [[term:epss]], or internal KEV × Total Control / Tier 1 auth-key | Accelerated staging & rollout (or cut exposure first) |
| **P2: Scheduled (30–60 days)** | Internal × Partial, or exposed non-automated high severity | Standard maintenance window + regression suite |
| **P3: Defer / [[term:waiver]]** | [[term:vex]] `not_affected`, or internal low impact | Record rationale & review date; fix at next upgrade |

For P0 flaws, **never just patch and move on**—assume potential intrusion and run **[forensic triage]{.index term="forensic triage" sort="forensic triage"}** immediately: **(1) Scoping** via [[term:sbom]]/[[term:cbom]]/asset inventory; **(2) Preserve volatile evidence & logs** before restarts; **(3) Contain & patch** via [[term:kill-switch]]/workaround/fix; **(4) Hunt for compromise** across processes, egress, and token logs.

:::{tip} Operational Reality: No Vendor Patch Yet?
If an official patch isn't out or immediate reboot is impossible, **cut internet exposure** (flipping Exposure from public to private) or deploy a **WAF/IPS virtual patch** to drop urgency temporarily—*without* skipping forensic triage for actively exploited flaws or eventual permanent patching.
:::

### Six-Step Machine-Speed Remediation Runbook

:::steps Six steps from detection to verified release
1. **Ingest signals & advisories**: auth bursts, legacy API probes, OSV/GitHub advisories, [[term:kev]]/[EPSS]{.index term="EPSS" sort="epss"} feeds, nightly [fuzzing]{.index term="fuzzing" sort="fuzzing"} crashes—scoped immediately via [[term:sbom]]/[[term:cbom]]/[[term:aibom]].
2. **Risk-based triage & containment**: apply the [[term:feel]] decision table below; for P0 tracks, preserve volatile evidence and trigger [[term:kill-switch]]/token revocation *before* waiting on a patch.
3. **Isolated AI patch drafting**: fork inside an [[term:isolated-git-workspace]] with a short-lived token; generate a minimal patch plus a **Red–Green [[term:regression-test]]** (fails pre-fix, passes post-fix).
4. **Four deterministic gates**: (1) regression & fuzz tests, (2) static/memory-safety/build checks, (3) dependency & SBOM/CBOM drift checks, (4) structured doc/policy lint. Escalate to humans after retry cap.
5. **Passkey [[term:hitl]] sign-off**: reviewer inspects diff, Red–Green output, compatibility impact, and [[term:vex]] draft; approves with Passkey; revokes temporary fork token immediately.
6. **[[term:slsa]] L3 release & 30-min watch**: independent observer signs provenance/PQC signature; run negative-probe smoke tests and monitor for 30 minutes (auto-rollback on anomaly).
:::

### Formally Verified Triage Rules: FEEL Decision Table

Turn policy into deterministic, version-controlled code (OPA/Rego, typed functions + exhaustive tests, or OMG DMN/FEEL). Below is the exact four-axis **[[term:feel]]** table inspired by [[term:bod-26-04]] / [[term:ssvc]]—mathematically checked on every build by `sorane-render --verify-decisions-json` for zero overlaps, zero gaps, and 11/11 test matches (regulated federal entities must apply CISA's official 16-row matrix verbatim):

```decision-table id=DT-TEXTBOOK-TRIAGE
title: Risk-Based Vulnerability Triage Decision Table (BOD 26-04 / SSVC 4-Axis Model)
hit_policy: UNIQUE
inputs: [exposed, kev_exploited, automated, total_impact]
outputs: [response_track]
rules:
  - id: R-BOD-3D-FORENSIC
    when: ["true", "true", "-", "true"]
    then: [p0_3d_forensic_triage]
    note: Exposed x KEV x Total Control -> Immediate containment + 3-day patch + forensic triage
  - id: R-BOD-3D-URGENT
    when: ["true", "true", "true", "false"]
    then: [p0_3d_urgent_patch]
    note: Exposed x KEV x Automated x Partial -> 3-day urgent patch or cut exposure
  - id: R-BOD-14D-EXP-KEV
    when: ["true", "true", "false", "false"]
    then: [p1_14d_accelerated]
    note: Exposed x KEV x Manual x Partial -> 14-day accelerated patch
  - id: R-BOD-14D-EXP-AUTO
    when: ["true", "false", "true", "-"]
    then: [p1_14d_accelerated]
    note: Exposed x Non-KEV x Automated/High EPSS -> 14-day accelerated patch
  - id: R-BOD-60D-EXP-TOT
    when: ["true", "false", "false", "true"]
    then: [p2_60d_scheduled]
    note: Exposed x Non-KEV x Manual x Total Control -> 60-day scheduled patch
  - id: R-BOD-DEFER-EXP-LOW
    when: ["true", "false", "false", "false"]
    then: [p3_next_upgrade]
    note: Exposed x Non-KEV x Manual x Partial -> Normal maintenance or next upgrade
  - id: R-BOD-14D-INT-KEV-TOT
    when: ["false", "true", "-", "true"]
    then: [p1_14d_accelerated]
    note: Internal x KEV x Total Control -> 14-day accelerated patch (check compromise for Tier 1)
  - id: R-BOD-60D-INT-KEV-PART
    when: ["false", "true", "-", "false"]
    then: [p2_60d_scheduled]
    note: Internal x KEV x Partial -> 60-day scheduled patch
  - id: R-BOD-60D-INT-AUTO-TOT
    when: ["false", "false", "true", "true"]
    then: [p2_60d_scheduled]
    note: Internal x Non-KEV x Automated x Total Control -> 60-day scheduled patch
  - id: R-BOD-DEFER-INT-AUTO-PART
    when: ["false", "false", "true", "false"]
    then: [p3_next_upgrade]
    note: Internal x Non-KEV x Automated x Partial -> Normal maintenance or next upgrade
  - id: R-BOD-DEFER-INT-NOAUTO
    when: ["false", "false", "false", "-"]
    then: [p3_next_upgrade]
    note: Internal x Non-KEV x Manual -> Next refresh or scheduled maintenance
test_cases:
  - id: TC-EXP-KEV-AUTO-TOT
    inputs: [true, true, true, true]
    expected: [p0_3d_forensic_triage]
  - id: TC-EXP-KEV-MANUAL-TOT
    inputs: [true, true, false, true]
    expected: [p0_3d_forensic_triage]
  - id: TC-EXP-KEV-AUTO-PART
    inputs: [true, true, true, false]
    expected: [p0_3d_urgent_patch]
  - id: TC-EXP-KEV-MANUAL-PART
    inputs: [true, true, false, false]
    expected: [p1_14d_accelerated]
  - id: TC-EXP-NOKEV-AUTO-TOT
    inputs: [true, false, true, true]
    expected: [p1_14d_accelerated]
  - id: TC-EXP-NOKEV-MANUAL-TOT
    inputs: [true, false, false, true]
    expected: [p2_60d_scheduled]
  - id: TC-EXP-NOKEV-MANUAL-PART
    inputs: [true, false, false, false]
    expected: [p3_next_upgrade]
  - id: TC-INT-KEV-AUTO-TOT
    inputs: [false, true, true, true]
    expected: [p1_14d_accelerated]
  - id: TC-INT-KEV-MANUAL-PART
    inputs: [false, true, false, false]
    expected: [p2_60d_scheduled]
  - id: TC-INT-NOKEV-AUTO-TOT
    inputs: [false, false, true, true]
    expected: [p2_60d_scheduled]
  - id: TC-INT-NOKEV-MANUAL-TOT
    inputs: [false, false, false, true]
    expected: [p3_next_upgrade]
```

This book's own build pipeline (`scripts/build-textbook.sh`) runs `--verify-decisions-json` on every build—keeping even operational decision rules inside the verifier loop.

## 10.6 Designing for Incident Response and Resilience

### 1. Pre-Built Kill Switches
Build four **[[term:kill-switch]]** levers before launch: (1) **tenant isolation switch**, (2) **per-route circuit breaker (`503`)**, (3) **instant token-family & agent revocation** ([[term:kill-on-anomaly]]), and (4) **evidence-first containment** (isolate egress + snapshot *before* killing a suspicious container).

### 2. Ransomware-Resilient Immutable Backups (3-2-1-1-0)
Modern ransomware deletes same-account backups *before* encrypting production. Apply **3-2-1-1-0**: **3** copies, **2** media/platforms, **1** offsite region, **1** isolated **[[term:immutable-backup]]** (separate account + separate KMS key + WORM delete lock; single-account teams start by stripping delete rights + enabling Object/Vault Lock), and **0** errors on **regular full restore drills** timed against agreed **[[term:rpo-rto]]** targets.

### 3. PSIRT, Coordinated Disclosure & Statutory Reporting (EU CRA / VEX)
Operate a **[[term:psirt]]** with `/.well-known/security.txt`, encrypted intake, and a Safe Harbor policy. Regulations such as the **EU Cyber Resilience Act (CRA)** mandate **24-hour early warnings, 72-hour formal assessments, and prompt patches plus [[term:vex]] disclosures** for actively exploited flaws—matching the same discipline required for GDPR/CCPA/sectoral breach notifications, national CERT/CVD coordination, and customer-contract initial notices. Continuous Chapter 8 SBOM/CBOM/VEX generation plus this chapter's [FEEL]{.index term="FEEL decision table" sort="feel"} triage and audit logs keep teams ahead of those clocks.

:::{note} Background Note: Core Operational Metrics Beyond Uptime
Track quarterly: **(1) MTTD** (Mean Time to Detect), **(2) MTTC** (Mean Time to Contain / Kill Switch), **(3) MTTR** (Mean Time to Remediate), and **(4) measured restore RTO** from live drills.
:::

## 10.7 Design Review & Vendor Acceptance Checklist

- [ ] Are audit logs allowlisted structured JSON (`correlation_id` required, zero PII/tokens) sent to **[[term:worm]]** storage in a separate account (or write-only role + Object Lock initially)?
- [ ] Are **[[term:sigma]]** detections version-controlled and CI-tested, separating Pages from Tickets with attached runbooks?
- [ ] Do post-deploy **[[term:smoke-test]]** suites include **negative auth probes and security headers**, rolling back safely under Expand-and-Contract DB migrations?
- [ ] Are the 6-step remediation runbook, RBVM priority tiers ([[term:kev]]/[[term:epss]]/exposure/impact, [[term:bod-26-04]]/[[term:ssvc]]), **[[term:forensic-triage]]**, deterministic triage rules (verified **[[term:feel]]**/OPA), Red–Green tests, and Passkey [[term:hitl]] in place?
- [ ] Are **[[term:kill-switch]]** levers, **[[term:immutable-backup]]** (3-2-1-1-0), **[[term:rpo-rto]]** restore drills, and **[[term:psirt]]** (`security.txt`, VEX, CRA/statutory/contract reporting) active?

:::{tip} Operations Exercise 10.1: 2 a.m. Anomaly to Recovery
At 2 a.m. inside a [multi-tenant]{.index term="multi-tenant isolation" sort="multi-tenant isolation"} SaaS, one tenant's admin account triggers abnormal bulk downloads plus refresh-token reuse denials. **(1)** Which structured audit fields scope the blast radius in minutes? **(2)** Order your **[[term:kill-switch]]** and evidence-preservation actions without disrupting healthy tenants. **(3)** Name three properties required of **[[term:immutable-backup]]** if attackers wiped same-account snapshots.
:::

## 10.8 References & Primary Standards

- NIST SP 800-92 (Log Management) & SP 800-34 Rev.1 (Contingency Planning)
- [Sigma]{.index term="Sigma detection rules" sort="sigma"} Detection Rule Format Specification
- OMG DMN / FEEL Specification
- FIRST [PSIRT]{.index term="PSIRT" sort="psirt"} Services Framework v1.1 & RFC 9116 (`security.txt`)
- EU Cyber Resilience Act (CRA: 24h / 72h vulnerability reporting)
- CISA BOD 26-04, CISA KEV Catalog, SSVC & FIRST EPSS
