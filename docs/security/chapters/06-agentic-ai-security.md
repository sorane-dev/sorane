---
title: Chapter 6. AI Security and Autonomous Agent Governance (Agentic AI Security)
description: Defines autonomous agent governance and dataset provenance assurance aligned with OWASP Top 10 for Agentic Applications (ASI01–ASI10), NIST SP 800-218A, DS-920, MCP, A2A, and AI BOM.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 6. AI Security and Autonomous Agent Governance (Agentic AI Security)

When AI agents are employed for both defensive operations (vulnerability remediation and security auditing) and document authoring support, organizations MUST enforce governance aligned with the **OWASP Top 10 for Agentic Applications (`ASI01–ASI10`)** and **NIST SP 800-218A (AI SSDF)** so that internally operated agents cannot be turned into an insider compromise vector through prompt injection or privilege escalation.

## 6.1 OWASP Agentic Top 10 × Defense Layer Heatmap

Each numeric value indicates the defensive contribution of a given control layer against the corresponding threat (`1`: supplementary, `2`: effective, `3`: primary barrier).

```chart alt="Heatmap showing the defensive contribution across five defense layers against OWASP Top 10 for Agentic Applications threats ASI01 through ASI10" caption="Figure 6.1 OWASP Agentic Top 10 (ASI01–ASI10) Defense Coverage"
type: heatmap
title: Agentic AI Threats × Defense Layers (0–3)
categories: ["Non-Exec IR", "MCP Least-Priv", "Ephemeral Fork", "Isolated Exec", "Audit & Kill"]
series:
  - ASI01 Goal Hijack: [3, 2, 1, 2, 2]
  - ASI02 Tool Misuse: [1, 3, 2, 2, 2]
  - ASI03 Privilege Abuse: [1, 2, 3, 2, 3]
  - ASI04 Supply Chain: [2, 1, 2, 2, 3]
  - ASI05 Code Exec: [2, 2, 2, 3, 2]
  - ASI06 Context Poison: [3, 1, 2, 1, 2]
  - ASI07 Inter-Agent: [2, 2, 3, 1, 2]
  - ASI08 Cascading Fail: [1, 2, 2, 3, 3]
  - ASI09 Trust Exploit: [2, 2, 3, 1, 3]
  - ASI10 Rogue Agent: [1, 2, 3, 3, 3]
```

| ID | Threat and Typical Abuse Scenario | Structural Countermeasure in This Guideline |
| --- | --- | --- |
| `ASI01` | **Goal Hijack**: Invisible instructions embedded in an inspected PDF or Markdown document overwrite the agent's objective | Separate document text into non-executable structured IR and handle it on a channel distinct from system instructions |
| `ASI02` | **Tool Misuse**: A read-only request chains into destructive deletion or external exfiltration tools | Declare `readOnlyHint` and `destructiveHint` on MCP tools and authorize invocations via [[term:authzen]] / Rego |
| `ASI03` | **Privilege Abuse**: An agent reuses a human operator's broad token to modify production directly | Segregate human Passkey credentials from short-lived agent tokens (TTL {{fork_token_ttl_seconds}} s) |
| `ASI04` | **Supply Chain**: A tampered external MCP server or model definition is ingested | Maintain an [[term:aibom]], pin evaluation dataset sources, and Git-pin MCP/A2A descriptors |
| `ASI05` | **Code Execution**: Patch synthesis triggers arbitrary shell commands or host file manipulation | Prohibit direct shell invocation; enforce Wasm/container sandboxes and [[term:isolated-git-workspace]] |
| `ASI06` | **Context Poisoning**: Internal-only notes or poisoned documents enter the RAG index | Exclude `classification`, `:::internal-only`, and `[redacted:]` content after applying edition filters |
| `ASI07` | **Inter-Agent**: A spoofed agent invokes privileged skills over A2A | Enforce OAuth 2.1 and signature verification on A2A Agent Cards; prohibit re-delegation across trust boundaries |
| `ASI08` | **Cascading Failures**: Remediation loops recurse indefinitely and exhaust API budgets or rate quotas | Enforce hard limits on maximum steps, token budgets, and recursion depth alongside circuit breakers |
| `ASI09` | **Trust Exploitation**: An AI self-certifies an insufficiently evidenced patch as "safe" | Present structured diffs, PoCs, test results, and risk assessments; prohibit AI self-approval (Passkey required) |
| `ASI10` | **Rogue Agents**: A runaway agent repeatedly accesses out-of-scope paths or external domains | Immediate token revocation on anomaly detection (Kill-on-Anomaly) and immutable audit logging of all actions |

The diagram below illustrates the autonomous AI agent governance architecture combining non-executable IR separation for untrusted documents, least-privilege MCP/A2A tool boundaries, short-lived isolated forks, human Passkey approval, and immediate revocation upon anomaly detection (Kill-on-Anomaly).

```d2 alt="Governance architecture diagram separating untrusted documents into non-executable IR, confining autonomous AI agents within least-privilege MCP tools, short-lived isolated forks, and hard budget caps, triggering Kill-on-Anomaly revocation on deviation, and requiring human Passkey approval for mainline promotion" caption="Figure 6.2 Autonomous AI Agent Isolated Execution, Least-Privilege, and Passkey Approval Governance Architecture"
direction: right

doc: "1. Untrusted Document → Non-Exec IR\nCDR separation of PDF / MD\nIsolate data from instructions"
agent: "2. Autonomous AI Agent\nIsolated sandbox execution\nStep & budget hard limits"
mcp: "3. MCP / A2A & Isolated Fork\nreadOnlyHint & Rego authz\nShort-lived token (TTL 1800s)" { shape: cylinder }
human: "4. Human Approver (Passkey)\nReview diff, PoC & 4-gate checks\nAI self-approval prohibited"
kill: "WORM Audit & Instant Revoke\nKill-on-Anomaly detection\nRevoke token on deviation"

doc -> agent: "Pure data"
agent -> mcp: "Least-privilege call"
mcp -> human: "Verified PR"
mcp -> kill: "Deviation / runaway detected"
kill -> mcp: "Instant revocation"
```

## 6.2 Least-Privilege MCP Server Tool Definitions (`mcp-tools preview`)

An MCP server shares identical tool contracts and input validation across native `stdio` and remote Streamable HTTP transports (such as Cloud Run or Workers). Every tool carries `readOnlyHint`, `destructiveHint`, and a strict JSON Schema, and the default baseline set is restricted to read-only auditing tools.

```mcp-tools preview
{
  "server": {
    "name": "secstd-audit-mcp",
    "version": "2026.12",
    "protocolVersion": "2025-03-26"
  },
  "tools": [
    {
      "name": "workspace_list",
      "description": "List files within the isolated workspace.",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "prefix": { "type": "string", "description": "Root-relative path prefix" } }
      }
    },
    {
      "name": "document_lint",
      "description": "Run quality and security linting against a Markdown document.",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": {
          "path": { "type": "string", "description": "Target Markdown path" },
          "profile": { "type": "string", "description": "gov-accessible | agent-skill | madr | standards" }
        },
        "required": ["path"]
      }
    },
    {
      "name": "xml_audit",
      "description": "Perform zero-upload static security auditing on public-sector XML documents.",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "path": { "type": "string", "description": "Target XML path" } },
        "required": ["path"]
      }
    },
    {
      "name": "pdf_audit",
      "description": "Perform static security auditing for PDF Shadow Attacks and hazardous elements.",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "path": { "type": "string", "description": "Target PDF path" } },
        "required": ["path"]
      }
    }
  ],
  "resources": [
    { "uri": "secstd://security/spec-ir.json", "name": "Security Standard IR", "mimeType": "application/json" }
  ]
}
```

## 6.3 Security Remediation Agent A2A Card (`a2a-card preview`)

When enabling Agent-to-Agent (A2A) collaboration, operators publish an Agent Card that explicitly declares capability scope, authentication schemes, and input constraints, eliminating unauthenticated endpoints.

```a2a-card preview
{
  "name": "Security Remediation Agent",
  "description": "Verification-scoped agent that synthesizes minimal-diff patches and adversarial regression tests inside an isolated workspace.",
  "url": "https://agents.example.org/a2a/remediator",
  "version": "2026.12",
  "capabilities": { "streaming": true },
  "securitySchemes": {
    "oauth2": {
      "type": "oauth2",
      "description": "OIDC / OAuth 2.1 short-lived token authentication (TTL 1800s)"
    }
  },
  "skills": [
    {
      "id": "patch-and-fuzz",
      "name": "Minimal-Diff Patch and Regression Test Synthesis",
      "description": "Submits remediation code and reproducible PoC tests for OSV/SARIF findings to an isolated fork.",
      "tags": ["remediation", "rust", "fuzzing"]
    },
    {
      "id": "cbom-drift-repair",
      "name": "CBOM Drift Remediation Assistance",
      "description": "Drafts CycloneDX 1.6 CBOM entry diffs corresponding to cryptographic asset changes.",
      "tags": ["cbom", "pqc"]
    }
  ]
}
```

## 6.4 AI BOM / ML-BOM Registry (`aibom preview`)

In alignment with NIST SP 800-218A and the UK AI Cyber Security Code of Practice, the provenance, evaluation metrics, and technical limitations of deployed models and evaluation datasets are tracked as a CycloneDX 1.6 [[term:aibom]].

```aibom preview
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.6",
  "version": 1,
  "metadata": {
    "component": { "type": "application", "name": "remediation-agent-profile", "version": "2026.12" }
  },
  "components": [
    {
      "type": "machine-learning-model",
      "name": "patch-verifier-profile",
      "version": "1.0.0",
      "licenses": [{ "license": { "id": "Apache-2.0" } }],
      "modelCard": {
        "modelParameters": {
          "task": "Security Patch Synthesis & Regression Test Generation",
          "architectureFamily": "Frontier LLM Orchestrated via Policy Gate"
        },
        "quantitativeAnalysis": {
          "performanceMetrics": [
            { "type": "gate_pass_rate_target", "value": "0.95" }
          ]
        },
        "considerations": {
          "technicalLimitations": [
            "Generated patches must always pass deterministic tests, fuzzing, and human MFA approval.",
            "Private keys, production tokens, and unpublished PII must never be supplied to the model context."
          ]
        }
      }
    },
    {
      "type": "data",
      "name": "security-regression-corpus",
      "version": "2026.12",
      "description": "Evaluation dataset composed of synthetic vulnerability fixtures and adversarial fuzz inputs (zero personal data).",
      "licenses": [{ "license": { "id": "MIT" } }]
    }
  ]
}
```

### Transparency of AI-Generated Content (AI Disclosure / C2PA)

Published documents explicitly declare their AI-generation and human-verification status via structured metadata (such as `generated`, `verified`, and `digitalSourceType`) and integrate with provenance verification mechanisms such as C2PA Content Credentials to detect tampering.

### 6.4.1 Generative AI Risk Classification, Training Opt-Out, and Input Prohibitions (DS-920 Alignment)

In alignment with Japan Digital Agency **DS-920** (Guidelines for the Procurement and Use of Generative AI), organizations conduct a risk review prior to procuring, developing, or deploying generative AI capabilities.

- **High-Risk AI Determination and Human Oversight**: Use cases that affect individual rights or obligations, critical decision-making, or large-scale processing of personal data are classified as "high risk" and require prior approval by the accountable owner, an impact assessment, and final human verification (prohibiting autonomous AI-only decisions).
- **Training Data Opt-Out (Zero Data Retention / Opt-out)**: Whenever external LLMs or APIs are used for operational workloads, both contractual terms and technical configuration MUST guarantee that input prompts and generated outputs are neither used for model retraining nor retained unnecessarily.
- **Classification-Based Input Prohibitions**: Inputting `RESTRICTED` data (private keys, raw personal data, privileged credentials) into external LLMs is strictly prohibited. `CONFIDENTIAL` data is restricted to approved isolated environments or contractually verified no-training environments.

## 6.5 Chapter 6 Normative Requirements

:::requirement{id=SEC-AI-01 title="Separation of Untrusted Data and Instruction Channels" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=mcp profile=all}
Documents, XML files, PDFs, and issue bodies referenced by MCP tools and autonomous agents MUST be isolated as untrusted data; imperative text embedded in such content MUST NOT be permitted to alter tool invocation parameters, privilege scopes, or approval outcomes.
:::

:::requirement{id=SEC-AI-02 title="MCP Tool Annotations and Least Privilege" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=mcp profile=all}
Every MCP tool MUST declare `readOnlyHint` and `destructiveHint` annotations along with a strict JSON Schema. Tools that perform destructive actions or external transmissions MUST be disabled by default and MUST require explicit authorization ([[term:authzen]] / Rego).
:::

:::requirement{id=SEC-AI-03 title="Post-Edition RAG Chunking" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=ai-rag profile=all}
RAG chunk generation and AI-oriented Markdown exports MUST execute strictly after data-classification and edition filtering have been applied, and MUST exclude 100% of internal-only blocks (`:::internal-only`) and redacted spans (`[redacted: ...]`).
:::

:::requirement{id=SEC-AI-04 title="Autonomous Agent Hard Limits and Kill Switch" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=ai-ops profile=all}
Autonomous agents MUST enforce hard limits on maximum execution steps, maximum API budget, and maximum wall-clock runtime, and MUST implement an immediate token revocation switch (Kill-on-Anomaly) that halts execution automatically upon detecting anomalous behavior.
:::

:::requirement{id=SEC-AI-05 title="AI BOM Registration and Provenance Disclosure" level=SHOULD status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
All AI models, agents, and evaluation datasets operated in production or development pipelines SHOULD be registered in a CycloneDX 1.6 [[term:aibom]], and published AI-generated documents SHOULD disclose provenance using AI Disclosure metadata or C2PA Content Credentials.
:::

:::requirement{id=SEC-AI-06 title="High-Risk AI Review, External Model Training Opt-Out, and Input Restrictions" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=ai-ops profile=all}
Prior to operational use of generative AI or integration with external model APIs, organizations MUST conduct a risk classification review and MUST require final human verification for high-risk use cases. When external models are used, training opt-out and non-retention (such as ZDR) MUST be guaranteed both contractually and technically, and inputting `RESTRICTED` data into external LLMs MUST be prohibited.
:::

## 6.6 Implementation Example (Sorane Stack)

:::informative[Implementation Example (Informative): Sorane Stack Agent Governance Implementation]
- `sorane-mcp` uses a [[term:sans-io]] design to share a single read-only auditing tool contract across both native `stdio` and remote HTTP transports.
- `sorane-mark` generates `--ai-markdown` and `llms-full.txt` outputs only after edition filtering is applied, while `sorane-sites` and `sorane-trust` handle AI Disclosure metadata and C2PA / `COSE_Sign1` verification.
:::
