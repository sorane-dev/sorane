---
title: Chapter 1. Core Philosophy, Principles, and Threat Model
description: Defines the dual-tier normative structure, the Security Charter, the seven core policies, the modern threat landscape, and the defense-in-depth model.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 1. Core Philosophy, Principles, and Threat Model

:::lead
This chapter defines the dual-tier normative structure of this guideline (`SORANE-SEC-GL` v{{doc_version}}), the Security Charter, the seven core policies, and the defense-in-depth model against the modern threat landscape. Comparisons and conformance mappings against domestic and international standards are consolidated in **Appendix A**, and current recommended cryptographic algorithms, protocol baselines, and retention limits are maintained in **Appendix B**.
:::

## 1.1 Dual-Tier Normative Structure and Applicability Principles

As stated in the Preface, this guideline distinguishes two normative tiers depending on the adoption context:

- **Sorane Project Internal Standard (Normative)**: Across repositories under `sorane-dev`, each chapter's `:::requirement` statements and the policy registry serve as binding conformance criteria. The key words `MUST`, `MUST NOT`, `SHALL`, `SHALL NOT`, `SHOULD`, `SHOULD NOT`, and `MAY` in this document are to be interpreted as described in BCP 14 (RFC 2119 and RFC 8174) when, and only when, they appear in all capitals.
- **External Publication & Reference Use (Informative)**: External organizations MAY use this document as an informative reference and select any cloud platform, product, or library that provides equivalent or stronger assurance.

### Conformance Tiers

To prevent over-engineering from applying heavy cryptographic or server-side controls uniformly to non-cryptographic utilities or static websites, applicability is structured into three Conformance Tiers based on system role, data sensitivity, and external exposure:

| Tier | Target System Category | Applicability Policy & Special Notes |
| --- | --- | --- |
| **Tier 1 (High-Assurance Services, Auth, Crypto & AI Platforms)** | Authentication and identity platforms, E2EE delivery relays, AI agent / MCP platforms, administrative APIs, confidential data backends | Apply all `MUST` requirements in full (identity proofing, DPoP, [[term:cbom]] drift gating, [[term:slsa]] Build L3, WORM audit log archival, periodic vulnerability assessments, and AI/MCP governance). |
| **Tier 2 (Core Libraries, Local CLIs & Wasm Modules)** | Parsers, verification and signing libraries, typesetting and conversion CLIs, Wasm viewer modules, local knowledge container readers | Strictly apply memory safety, panic avoidance, bounded parsers, [[term:cdr]], and fuzzing (Chapter 4), as well as supply-chain controls (locked builds, dependency and license auditing, commit-SHA pinning, [[term:slsa]] Build L3, and organization-wide post-quantum release signatures). [[term:cbom]] and [[term:pqc]] requirements apply only to modules that implement or invoke cryptographic functions; non-cryptographic utilities are excluded. Adapters wrapping native-only external parsers or database engines are governed under a bounded scope enforcing explicit input limits, read-only defensive settings, and classification filters. |
| **Tier 3 (Static Public Sites & Downstream Integrated Products)** | Static publishing sites, documentation portals, and downstream integrated products derived from upstream projects | Apply [[term:strict-csp]], HSTS `preload`, SHA-384 SRI, RFC 9116 `security.txt`, CI commit-SHA pinning, elimination of external tracking JavaScript, and deployment provenance verification. For downstream products forked from external upstreams, strictly apply controls at the boundaries maintained by the organization (Web, Worker, AI egress gates, CI/BOM, and organization-owned extension modules) while minimizing divergence from the upstream core (any deviations MUST be explicitly tracked via approved exceptions or documented out-of-scope declarations). |

## 1.2 Security Charter (Bilingual Japanese/English)

Normative keywords (`MUST`, `SHALL`, `SHOULD`, `MAY`) in this standard follow RFC 2119 and RFC 8174. The foundational principles are established below as a parallel Japanese/English Security Charter.

```bilingual
title: セキュリティ憲章 / Security Charter
languages:
  - code: ja
    label: 日本語
  - code: en
    label: English
segments:
  - id: charter-zero-upload
    heading: 原則 1：データ最小化・ローカル完結 / Data Minimization & Local-First
    ja: 業務上不可欠な最小限のデータのみを扱い、機密文書および公文書の検査・描画・署名検証は端末およびブラウザ内の隔離環境で完結させ、不要なサーバ送信・平文保存を行ってはならない。
    en: Systems MUST collect and retain only strictly necessary data. Inspection, rendering, and signature verification of confidential or official documents SHOULD execute locally inside isolated client environments without uploading plaintext to servers.
    status: verified
  - id: charter-no-exec
    heading: 原則 2：コンテンツは実行しない / Content Does Not Execute
    ja: 著者または AI が編集する文書・フロントマター・図表定義は常に純粋なデータとして扱い、オペレータの明示的許可なく実行可能コードへ昇格させてはならない。
    en: Documents, front matter, and diagram definitions authored by humans or AI MUST be treated strictly as data and MUST NOT execute as code without explicit operator opt-in.
    status: verified
  - id: charter-agile-defense
    heading: 原則 3：マシン速度の防御と暗号アジリティー / Machine-Speed Defense & Crypto Agility
    ja: 攻撃速度の高速化に対し、振る舞い検知・隔離ワークスペースでの検証済み AI パッチ生成・フィッシング耐性のある人間承認ゲート・PQC ハイブリッド暗号への即時切替能力を維持しなければならない。
    en: Against machine-speed attacks, systems MUST maintain behavioral detection, isolated verified AI patching, phishing-resistant human approval gates, and agile switching to PQC hybrid cryptography.
    status: verified
```

## 1.3 Core Security Principles and Single-Source Policy Registry

Rather than assuming perimeter breaches can be prevented completely, this standard aims to **structurally lower the probability of successful intrusion while ensuring that even if a boundary is partially compromised, no plaintext data exists to be exfiltrated**.

:::cards 2
:::card[1. Zero-Upload & Minimization]
Prioritize local client-side execution (such as Wasm) and [[term:data-minimization]] so plaintext data and unnecessary fields never reside on untrusted servers or relays in the first place.
:::
:::card[2. Content Does Not Execute]
Route all Markdown, XML, PDF, and diagram sources through schema validation and [[term:cdr]] to block XSS, XXE, macro execution, and prompt-injection-driven command execution.
:::
:::card[3. Minimal Blast Radius]
Confine compromise impact via [[term:isolated-git-workspace]] environments, short-lived tokens (TTL {{fork_token_ttl_seconds}} seconds), and phishing-resistant MFA (such as Passkeys) for privileged approvals.
:::
:::card[4. Memory Safety & Sans-IO]
Implement core parsers and verification libraries in memory-safe languages (`#![forbid(unsafe_code)]` in Rust) using [[term:sans-io]] design to eliminate memory corruption and implicit external I/O.
:::
:::card[5. Agile AI Vulnerability Remediation]
Complete the full loop—from behavioral detection to regression-tested patch generation in isolated environments, four-layer automated verification gates, and SLSA Build L3 release—within minutes.
:::
:::card[6. Cryptographic Agility]
Proactively counter [[term:hndl]] and [[term:tnfl]] threats through [[term:cbom]] drift checks and cryptographic abstraction profiles (see Appendix B).
:::
:::

The single-source policy registry below serves as the canonical authority for all `basis=` attributes and `@policy:*` references throughout this guideline.

```policy
- id: POL-ZERO-UPLOAD
  title: Zero-Upload / Local-First Processing
  status: adopted
  overview:
    - Execute inspection, rendering, and signature verification of confidential and official documents locally via client-side Wasm or local CLIs.
    - Restrict relays and storage layers to encrypted data only, eliminating server-side plaintext storage by design.
  goals:
    - "Maintain connect-src 'none' across all offline viewer releases."
    - Keep plaintext exposure incidents structurally at zero during cloud outages or breaches.
- id: POL-DATA-MINIMIZATION
  title: Data Minimization, Asset Inventory, Labeling, and Retention Control
  status: adopted
  overview:
    - Collect and retain only the minimum data necessary for stated operational purposes, and catalog all information assets in a machine-readable inventory.
    - Assign four-tier sensitivity classifications and TLP 2.0 labels, and dispose of expired data reliably via cryptographic erasure.
  goals:
    - Maintain 100% completion of quarterly information asset inventory reviews.
    - Keep production deployment of unclassified data stores and indefinite retention at zero.
- id: POL-NO-EXEC-CONTENT
  title: Content Does Not Execute
  status: adopted
  overview:
    - Parse and sanitize Markdown, XML, PDF, front matter, and diagrams strictly as pure data.
    - Prevent human-authored or AI-edited content from triggering script or shell execution.
  goals:
    - Enforce Strict-CSP (prohibiting unsafe-inline and unsafe-eval) and sandboxed iframes across all public deliveries.
    - Pass external inputs to downstream renderers only after static auditing and CDR sanitization.
- id: POL-LEAST-BLAST
  title: Ephemeral Capabilities and Isolated Blast Radius
  status: adopted
  overview:
    - Eliminate long-lived static API keys and broad standing privileges in favor of short-lived tokens and isolated forks.
    - Require phishing-resistant MFA (Passkey / WebAuthn) for sensitive operations.
  goals:
    - Restrict AI agent write-token TTL to 1800 seconds or less.
    - Disable or remove unreferenced retired APIs within 7 calendar days of detection.
- id: POL-MEMORY-SAFE
  title: Memory Safety and Sans-IO Core Invariants
  status: adopted
  overview:
    - Enforce memory safety in core libraries alongside bounded parsers and typed error handling.
    - Restrict I/O, clock, and randomness to explicit external injection to enable deterministic testing and fuzzing.
  goals:
    - "Enforce #![forbid(unsafe_code)] and clippy -D warnings in CI for Rust core crates."
    - Maintain zero recurrences of known parser DoS vulnerabilities via adversarial fuzzing and regression tests.
- id: POL-AGILE-DEFENSE
  title: Machine-Speed Detection and Verified AI Remediation
  status: adopted
  overview:
    - Detect high-frequency probing and anomalous fork operations immediately via behavioral indicators (Sigma rules).
    - Accelerate minimal-diff AI patch and regression-test generation under automated verification gates and human approval.
  goals:
    - Prepare approval-ready patches for Critical vulnerabilities within 60 minutes.
    - Issue early warnings within 24 hours and detailed reports within 72 hours during active exploitation.
- id: POL-CRYPTO-AGILITY
  title: Hybrid-First PQC and Automated CBOM Governance
  status: adopted
  overview:
    - Enable rapid algorithm transitions with minimal business-logic changes via cryptographic abstraction layers and profile switching.
    - Migrate incrementally to hybrid post-quantum cryptography per Appendix B profiles to mitigate HNDL and TNFL risks.
  goals:
    - Enforce CycloneDX 1.6 CBOM drift-detection gates in CI across all applicable repositories.
    - Attach SLSA Build L3 provenance and post-quantum release signatures to all stable release artifacts.
```

## 1.4 Modern Threat Landscape and Defense-in-Depth Model

Defenses for modern software platforms MUST simultaneously address four threat families:

1. **Cloud Misconfigurations, Credential Theft, and Supply-Chain Compromise**: Overprivileged IAM roles, permanent static API keys, exposed storage, and hijacked dependency packages or CI workflows remain the most frequent initial access vectors.
2. **Mass Exfiltration from Centralized Data Repositories**: Architectures that aggregate unnecessary data or plaintext secrets in servers, relays, or logs turn a single-point compromise into a large-scale data breach.
3. **Automated, High-Velocity Attacks (Including Autonomous AI Attacks)**: Emerging [Autonomous AI Attack Platforms]{.index sub="Threat Model"} combining **Planner / Worker LLM multi-agent architectures** with **shared discovery graphs** chain legitimate administrative tools (Living-off-the-Land) and parallel exploration to execute **end-to-end kill chains—from Dead API discovery through privilege escalation to data exfiltration—in under {{agentic_killchain_hours}} hours**.[Traditional weekly-to-monthly patch cycles and daily batch audits cannot, in principle, keep pace with automated, machine-speed intrusion chains.]{.sidenote}
4. **Future Cryptographic Compromise (HNDL / TNFL)**: Future quantum decryption of archived ciphertext ([[term:hndl]]) and long-term erosion of signature and certificate trustworthiness ([[term:tnfl]]) make post-quantum migration planning mandatory from initial design.

```mermaid alt="Mapping between modern automated and AI-assisted attack chains and structural defense-in-depth interdiction points" caption="Figure 1.1 Modern Attack Chain and Structural Interdiction Points"
flowchart LR
  subgraph Attack["Attack Chain (Automated & Machine-Speed)"]
    A1["1. Automated Recon &<br/>Dead API Discovery"] --> A2["2. Credential<br/>Spraying"]
    A2 --> A3["3. Exploit Chaining &<br/>Initial Access"]
    A3 --> A4["4. Privilege Escalation &<br/>Lateral Movement"]
    A4 --> A5["5. Data Exfiltration &<br/>Persistence"]
  end

  subgraph Defense["Defense-in-Depth & Exposure Minimization"]
    D1["Attack Surface Minimization &<br/>Dead API Removal"]
    D2["Passkey / AAL3 &<br/>Short-Lived Tokens"]
    D3["Memory Safety, CDR &<br/>Strict-CSP"]
    D4["Isolated Forks &<br/>Rego / Cedar AuthZ"]
    D5["Zero-Upload, E2EE &<br/>Key Destruction"]
  end

  A1 -.->|"Block"| D1
  A2 -.->|"Block"| D2
  A3 -.->|"Block"| D3
  A4 -.->|"Block"| D4
  A5 -.->|"Neutralize"| D5
```

### Data Exposure Minimization Impact by Functional Domain

The table below illustrates how avoiding server-side plaintext aggregation structurally limits real-world damage during a compromise:

| Functional Domain | Breach Impact Under Conventional Server-Centric Design | Exposure-Minimized Design Required by This Standard |
| --- | --- | --- |
| Official & Confidential Document Inspection | Complete exfiltration of uploaded applications, certificates, and tax XML files | [Zero-Upload]{.index} execution (client-side Wasm + `connect-src 'none'`) ensures no document ever exists on servers |
| Confidential Document Delivery Relay | Plaintext exposure of attachments and recipient metadata upon relay database compromise | Zero-knowledge E2EE envelope using hybrid post-quantum key exchange; relay holds only ciphertext and short-lived TTL metadata |
| Authentication & Secret Vaults | Password hash leakage and decryption of stored confidential notes | Phishing-resistant MFA (Passkey) combined with client-side encrypted vaults using device-derived keys |
| AI Document & Remediation Workbench | Repository tampering or exfiltration via stolen long-lived PATs or broad org permissions | Local-first execution prioritized; cloud workflows strictly limited to [[term:isolated-git-workspace]] with TTL {{fork_token_ttl_seconds}}s tokens |
| Public Sites & Document Publishing | Visitor compromise via CMS database breach or dynamic script injection | Static delivery + Strict-CSP + build-time automated exclusion of `classification` / `:::internal-only` content |

## 1.5 Threat Model (STRIDE) and Data Protection Impact Assessment (DPIA)

**Hybrid Baseline + Business-Impact Risk Analysis (Aligned with DS-201)**: After verifying full coverage of baseline controls, systems determine priority safeguards and residual risk acceptance criteria according to business impact severity (service disruption, confidential disclosure, and regulatory noncompliance).

The six highest-priority system-wide threats are classified below in STRIDE format. For exposure minimization controls, refer to [[ctrl:CTRL-ZERO-UPLOAD]]; for the primary exfiltration risk, refer to [[threat:THREAT-EXFIL]].

```stride
title: Integrated STRIDE Threat Model
threats:
  - id: T-SPOOF-01
    category: Spoofing
    asset: Workbench / Remote MCP / Relay Authentication Boundary
    scenario: Compromise of operator credentials via automated spraying or phishing
    mitigation: Mandate phishing-resistant MFA (WebAuthn Passkey) / HAIP and eliminate static passwords
    policy: POL-LEAST-BLAST
  - id: T-TAMPER-01
    category: Tampering
    asset: Published Builds / Viewer WASM / Release Artifacts
    scenario: Distribution of tampered WASM or binaries via CI compromise or dependency hijacking
    mitigation: SLSA v1.1 Build L3 independent provenance, SRI verification, post-quantum release signatures, and Actions SHA pinning
    policy: POL-CRYPTO-AGILITY
  - id: T-REPUD-01
    category: Repudiation
    asset: AI Agent Remediation Patches / Production Publishing Operations
    scenario: Loss of auditability for rationale or approval history behind autonomous patches or emergency changes
    mitigation: Git commit history, Passkey approval audit trails, and transparency log recording
    policy: POL-AGILE-DEFENSE
  - id: T-INFO-01
    category: Information Disclosure
    asset: Official Documents / Confidential Documents / Personal Data / Encrypted Traffic
    scenario: Plaintext exposure via server compromise or future quantum decryption under HNDL
    mitigation: Zero-Upload execution, E2EE relays, hybrid post-quantum cryptography, and cryptographic erasure
    policy: POL-ZERO-UPLOAD
  - id: T-DOS-01
    category: Denial of Service
    asset: XML / PDF / Markdown / Regex Parsers
    scenario: Exhaustion of browsers or serverless functions via expansion bombs, deep recursion, or ReDoS inputs
    mitigation: Explicit bounds on input byte size, recursion depth, and expansion ratios with linear-time evaluation
    policy: POL-MEMORY-SAFE
  - id: T-ELEV-01
    category: Elevation of Privilege
    asset: AI Agent Execution Environment / Content Rendering Surface
    scenario: Hijacking of tool privileges or XSS code execution via prompt injection or malicious HTML in documents
    mitigation: Content Does Not Execute, Strict-CSP, sandboxed iframes, and least-privilege MCP permissions
    policy: POL-NO-EXEC-CONTENT
```

Next, the DPIA control registry below records exposure minimization measures in an auditable format:

```dpia
title: Data Exposure Minimization and Retention Control DPIA
legal_basis: ["POL-ZERO-UPLOAD", "POL-DATA-MINIMIZATION", "POL-CRYPTO-AGILITY"]
dpo: security-office@example.org
review_date: "2027-06-30"
risks:
  - id: THREAT-EXFIL
    title: Mass Exfiltration of Confidential Documents and Personal Data During Cloud Compromise
    impact: high
    mitigation: Collect-nothing-first priority, prohibition of server-side plaintext retention, E2EE delivery, and cryptographic erasure at TTL expiration
    refs: ["req:SEC-ARCH-01", "req:SEC-ARCH-03", "req:SEC-DATA-01"]
  - id: THREAT-HNDL-DOC
    title: Future Quantum Decryption of Intercepted Encrypted Delivery Data
    impact: high
    mitigation: Migrate key exchange to hybrid post-quantum KEM (Appendix B) and prohibit classical-only fallback wrapping
    refs: ["req:SEC-PQC-01"]
controls:
  - id: CTRL-ZERO-UPLOAD
    title: Zero-Upload / connect-src 'none' Enforcement
    status: active
  - id: CTRL-E2EE-VAULT
    title: Zero-Knowledge E2EE Relay and Client-Side Encrypted Vault
    status: active
  - id: CTRL-EPHEMERAL-FORK
    title: Isolated Git Workspace Infrastructure and Short-Lived Tokens (TTL 1800s)
    status: active
```

## 1.6 Synthetic Threat Intelligence (STIX 2.1 Model)

Behavioral indicators for high-frequency reconnaissance and API enumeration by autonomous multi-agent platforms are standardized below in STIX 2.1 format. All identifiers and domains below are synthetic fixtures for training and validation.

```stix preview layout=tree
{
  "type": "bundle",
  "id": "bundle--1f0a2b3c-4d5e-4f6a-8b9c-0d1e2f3a4b5c",
  "objects": [
    {
      "type": "indicator",
      "spec_version": "2.1",
      "id": "indicator--2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d",
      "created": "2026-12-20T01:00:00Z",
      "modified": "2026-12-20T01:00:00Z",
      "name": "High-Frequency Dead API Enumeration and Authentication Error Burst Indicator",
      "pattern_type": "stix",
      "pattern": "[network-traffic:dst_ref.value = 'api-probe.example.org' AND network-traffic:protocols[*] = 'https']",
      "valid_from": "2026-12-20T01:00:00Z"
    },
    {
      "type": "domain-name",
      "spec_version": "2.1",
      "id": "domain-name--3b4c5d6e-7f8a-4b9c-8d0e-2f3a4b5c6d7e",
      "value": "api-probe.example.org"
    },
    {
      "type": "observed-data",
      "spec_version": "2.1",
      "id": "observed-data--4c5d6e7f-8a9b-4c0d-9e1f-3a4b5c6d7e8f",
      "created": "2026-12-20T01:01:00Z",
      "modified": "2026-12-20T01:01:00Z",
      "first_observed": "2026-12-20T00:58:00Z",
      "last_observed": "2026-12-20T00:59:30Z",
      "number_observed": 120,
      "object_refs": ["domain-name--3b4c5d6e-7f8a-4b9c-8d0e-2f3a4b5c6d7e"]
    },
    {
      "type": "sighting",
      "spec_version": "2.1",
      "id": "sighting--5d6e7f8a-9b0c-4d1e-8f2a-4b5c6d7e8f9a",
      "created": "2026-12-20T01:02:00Z",
      "modified": "2026-12-20T01:02:00Z",
      "sighting_of_ref": "indicator--2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d",
      "observed_data_refs": ["observed-data--4c5d6e7f-8a9b-4c0d-9e1f-3a4b5c6d7e8f"],
      "count": 120
    }
  ]
}
```

## 1.7 Chapter 1 Normative Requirements

:::requirement{id=SEC-ARCH-01 title="Enforcement of the Zero-Upload Principle" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=core profile=all}
Offline viewers and core verification modules that inspect, render, or verify signatures on confidential or official documents MUST complete processing locally without transmitting data over external networks. Server-side document upload capabilities MUST NOT be enabled without explicit user opt-in.
:::

:::requirement{id=SEC-ARCH-02 title="Content Does Not Execute Principle" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=core profile=all}
Strings contained in document bodies, front matter, diagrams, or attachments authored by humans, external contributors, or AI agents MUST NOT be executed as scripts or shell commands without explicit operator configuration approval.
:::

:::requirement{id=SEC-ARCH-03 title="Client-Side Encryption and Zero Plaintext Retention" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=cloud}
Components that relay or store confidential data or personally identifiable information in the cloud MUST apply client-side encryption (hybrid PQC-capable E2EE envelopes or device-derived encrypted vaults) and MUST guarantee by design that relay and storage operators cannot decrypt plaintext.
:::

:::requirement{id=SEC-ARCH-04 title="Public API Asset Inventory and Dead API Removal" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=operations profile=cloud}
All API endpoints exposed to the public Internet MUST be registered in the asset inventory, and unreferenced retired endpoints (Dead APIs) MUST be disabled or removed within {{dead_api_days}} calendar days of detection.
:::

## 1.8 Reference Implementation (Sorane Stack)

:::informative[Reference Implementation (Non-Normative): Structural Defense Mapping in the Sorane Stack]
This section is informative and does not mandate adoption of the Sorane Stack. Within the Sorane Stack, these principles are realized as follows:
- `SEC-ARCH-01` (Zero-Upload): `sorane-xml`, `sorane-pdf`, and `sorane studio` Mode 1 run in Wasm with `connect-src 'none'`.
- `SEC-ARCH-03` (Client-Side Encryption): `soraneSend` provides an `X-Wing` + `AES-256-GCM` E2EE relay, and `mikaki` provides an [[term:owner-vault]] keyed via WebAuthn PRF derivation.
- `SEC-ARCH-02` (Non-Execution): `sorane-mark` and `sorane-sites` enforce static output, Strict-CSP, and build-time exclusion of `:::internal-only` blocks.
- Conformance Tier mapping (Section 1.1): **Tier 1** = `mikaki`, `send`, `sorane` (`sorane-mcp` / `studio`), `sites` (`admin-worker`), `moji` (authentication and review), `faq` (AI search backend); **Tier 2** = `trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc` (bounded native read-only SQLite adapter; `font`, `typeset`, and `okfc` are outside cryptographic/PQC execution scope); **Tier 3** = `sorane.dev`, `pp2026`, `pqc`, `sites` static output, and downstream `docs` (strict conformance applies to `www/`, `worker/`, the Gemini egress gate, CI/BOM, and `crates/sorane-*`, while the upstream `ibis-*` core from `upstream/main` remains unmodified per ADR-0001).
:::
