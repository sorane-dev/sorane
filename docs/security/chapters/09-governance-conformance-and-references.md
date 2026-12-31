---
title: Chapter 9. Governance, Deliverables, Master Requirements, and References
description: Defines version control and distribution labeling, conformance evaluation principles, operational RACI, lifecycle phase gates, deliverables catalog, master normative requirements summary, traceability, and references.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 9. Governance, Deliverables, Master Requirements, and References

This chapter establishes roles and responsibilities (RACI), periodic audit and drill cycles, lifecycle phase gates, the required deliverables catalog, the **master summary of normative requirements**, waiver procedures, requirements traceability, and references.

## 9.1 Version Control, Revision Policy, and Distribution Labeling

- **Versioning Scheme**: The initial public release is designated `0.1.0`, and pre-publication drafts are designated `0.1.0-draft`. Subsequent revisions are managed under Semantic Versioning (`MAJOR.MINOR.PATCH`).
- **Automated Stamping**: Every build automatically embeds the build timestamp (JST / UTC) and abbreviated Git commit SHA into the cover page and running footers.
- **Watermarks and TLP Labels**: While in `DRAFT` status, a visible `DRAFT` watermark is overlaid on every page. For public release and distribution, a [[term:tlp]] label (currently `TLP:CLEAR` for the public draft) is applied to header/footer banners and document metadata.

## 9.2 Conformance Evaluation Principles

This document is established as an **internal normative standard (Normative)** for the Sorane project (the repositories under `sorane-dev`), structuring its requirements with reference to Japan's Digital Agency DS series and leading US, UK, and EU international standards. External organizations MAY use this document as an **Informative** reference guideline. Conformance evaluation is determined **solely by whether the normative requirements (`:::requirement`) and policy register applicable to the conformance tier defined in Section 1.1 (Tier 1 / Tier 2 / Tier 3) have been satisfied**, without over-applying non-applicable requirements (for example, cryptographic or [[term:pqc]] runtime requirements to non-cryptographic utilities, or upstream-owned domains to downstream products). Adoption of any specific cloud service provider or software stack is NOT a condition of conformance; organizations may assert conformance using the same machine-readable evidence (OSCAL / CycloneDX SBOM, CBOM, and AI BOM / CSAF VEX / SARIF / Information Asset Register).

## 9.3 Security Operations RACI and Periodic Cycles

```raci
title: Security Operations, Data Management, and Vulnerability Response RACI
tasks:
  - task: Author and annually revise normative requirements, threat models, and crypto-agility policies
    responsible: Security Lead
    accountable: Maintainer
    consulted: Downstream Consumer
    informed: AI Remediation Agent
  - task: Audit information asset inventory, TLP label checks, and retention-expiry erasure
    responsible: Security Lead
    accountable: Maintainer
    consulted: Service Owner
    informed: Downstream Consumer
  - task: Monitor behavioral alerts (Sigma) and make interim containment decisions
    responsible: Security Lead
    accountable: Security Lead
    consulted: Maintainer
    informed: Downstream Consumer
  - task: Generate minimal-diff patches and regression tests in an isolated fork
    responsible: AI Remediation Agent
    accountable: Maintainer
    consulted: Security Lead
    informed: Release Approver
  - task: Merge to mainline, perform Passkey approval, and execute SLSA L3 release
    responsible: Release Approver
    accountable: Maintainer
    consulted: Security Lead
    informed: Downstream Consumer
  - task: Update trust anchors, rotate keys, and execute emergency failover drills
    responsible: Security Lead
    accountable: Maintainer
    consulted: Release Approver
    informed: Downstream Consumer
  - task: Submit EU CRA 24h / 72h / 14d notifications and publish CSAF 2.0 VEX
    responsible: Security Lead
    accountable: Maintainer
    consulted: Release Approver
    informed: Downstream Consumer
```

### Periodic Audits, Drills, and Waiver Rules

To sustain continuous security assurance, inspections, drills, and standards updates operate across four recurring cycles: per-PR/release, quarterly, semi-annual, and annual.

```d2 alt="Continuous governance cycle diagram showing automated verification on every PR and release, quarterly asset inventory and access recertification, semi-annual 42-minute AI remediation and crypto failover drills, annual clean restore drills and standards revisions, and time-bounded MFA-signed waiver oversight" caption="Figure 9.1 Continuous Governance, Audit, and Drill Cycle"
direction: right

c1: "1. Every PR / Release\nZero SARIF / IaC / Fuzz\nSBOM / CBOM / SLSA L3"
c2: "2. Quarterly Audit\nAsset Inventory & Recertification\nDead API & CA/LOTL Check"
c3: "3. Semi-Annual Drills\n42-Min AI Remediation Drill\nCrypto-Shred & Failover Drill"
c4: "4. Annual Audit & Update\nClean Restore (RTO) Drill\nPentest & Appendix A/B Sync"
waiver: "Exception Waiver\nCompensating Control, Max 90d\nMFA-Signed Expiry Tracking"

c1 -> c2 -> c3 -> c4
c4 -> c1: "Standards Feedback"
c2 -> waiver: "Expiry Monitoring"
```

- **Quarterly Audit**: Update the full Information Asset Register (including shadow data reconciliation), perform full access recertification, verify suspension of accounts inactive for {{inactive_account_days}} days, inspect [[term:break-glass]] accounts, inventory public endpoints for Dead APIs, refresh CI SHA pins, and verify fingerprints of bundled Japanese public CAs and the EU LOTL.
- **Semi-Annual Drills**: Execute the 42-minute end-to-end incident response simulation from Chapter 5 (behavioral detection → isolated-fork AI remediation → four-stage verification gate → Passkey approval → SLSA L3 / VEX publication), cryptographic erasure (Crypto-Shredding) verification, and emergency cryptographic profile failover drills using synthetic data, recording measured timings.
- **Annual Revision**: Incorporate updates from domestic and international standards (NIST, UK NCSC, EU CRA harmonized standards, BSI, CRYPTREC, ISO/IEC 27701, and Digital Agency DS series) into the OSCAL catalog and conformance matrix in Appendix A and the technical parameter sheet in Appendix B.
- **Exception Waivers**: Where a normative requirement cannot be temporarily satisfied, document (1) the technical rationale, (2) compensating mitigating controls, and (3) a maximum expiration period of {{exception_max_days}} calendar days, signed by the accountable owner using phishing-resistant MFA.

### 9.3.1 Security-by-Design Phase Gates (Aligned with DS-200 / DS-201)

Phase gates are established across every stage of the system lifecycle—from planning and procurement through design, implementation, verification, release, operations, and decommissioning—requiring verification of mandatory deliverables (`DLV-01` through `DLV-23`) before advancing to the next phase.

```d2 alt="End-to-end system lifecycle diagram mapping the seven DS-200 phase gates across four macro phases (Planning and Design, Implementation and Delivery, Operations and Improvement, Decommissioning and Migration) to deliverables DLV-01 through DLV-23" caption="Figure 9.2 Full System Lifecycle (DS-200 7-Phase Gates) and Deliverables Map"
direction: right

s1: "I. Planning & Design\n1. Planning & Procurement\nRisk Analysis, ISMAP, ZDR\n2. Design, Register, IAM\n[DLV-01..09]"
s2: "II. Build & Delivery\n3. Implementation & Test\nMemory Safety, CDR, Retest\n4. Release, SLSA, SBOM\n[DLV-10..19]"
s3: "III. Ops & Improvement\n5. WORM Logs & CRSA\n42-Min AI Fix & VEX\n6. Recert & Restore Drill\n[DLV-20..22]"
s4: "IV. Decommission\n7. Data Return & TTL End\nCrypto-Shredding\nNon-PII Erasure Proof\n[DLV-23]"

s1 -> s2: "Design Gate Approval"
s2 -> s3: "Prod Release & Monitoring"
s3 -> s4: "End-of-Life Disposal"
s3 -> s1: "Threat & Design Feedback"
```

The mandatory gate deliverables and primary aligned standards for each lifecycle phase are summarized below.

| Lifecycle Phase | Mandatory Gate Deliverables and Verification Criteria | Primary Aligned Standards |
| --- | --- | --- |
| Planning & Requirements | Hybrid risk analysis (baseline × business impact), data minimization and classification policy | DS-200 / DS-201 |
| Procurement & Cloud Selection | Shared responsibility model, third-party assessment verification ([[term:ismap]], etc.), residency constraints, and exit strategy | DS-310 / DS-920 |
| Design | STRIDE threat model, DPIA, IAL/AAL/FAL and token design, trust boundary review | DS-210 / DS-511 |
| Development & CI/CD | Memory safety, zero static analysis warnings, IaC inspection, SBOM/CBOM and SLSA provenance | DS-202 / SLSA v1.1 |
| Testing & Pre-Release | Adversarial fuzzing, Web/API/infrastructure vulnerability assessment, and passing retest | DS-221 |
| Operations & Maintenance | WORM audit logs, continuous [[term:asm-cspm]] assessment, quarterly inventory, annual restore drill | DS-211 / DS-220 / DS-222 |
| Decommissioning & Migration | Data return verification, key destruction ([[term:crypto-shredding]]), non-PII erasure proof record | NIST SP 800-88 / DS-310 |

## 9.4 Required Deliverables and Evidence Catalog across Design, Development, and Operations

The following catalog defines the design documents, infrastructure diagrams, registers, SBOM/CBOM records, and operational evidence that MUST be produced, maintained, and preserved from planning through decommissioning. Prior to external disclosure or procurement delivery, each artifact MUST be labeled with its confidentiality classification (Chapter 2) and TLP 2.0 marking.

| ID | Phase | Deliverable / Evidence | Recommended Format | Update / Submission Trigger | Accountable Role / Retention |
| --- | --- | --- | --- | --- | --- |
| `DLV-01` | Planning & Procurement | Hybrid Risk Analysis Report (DS-201) | Markdown / PDF | Initial planning / major change | Security Lead / 3 years |
| `DLV-02` | Planning & Procurement | Shared Responsibility Matrix & Cloud Assessment Record (ISMAP, etc., Exit Strategy) | Markdown / PDF | Selection / annual review | Service Owner / 3 years |
| `DLV-03` | Planning & Procurement | High-Risk AI Assessment & Zero Data Retention (ZDR) Contract Verification | Markdown / PDF | AI adoption / contract renewal | AI Governance Lead / 3 years |
| `DLV-04` | Design | **System Architecture & Trust Boundary Diagram** (including egress boundaries) | D2 / Mermaid / SVG | Design / architecture change | Architect / Latest + 3 years |
| `DLV-05` | Design | **Data Flow Diagram (DFD)** & STRIDE Threat Model | Mermaid / Structured YAML | Design / functional modification | Architect / Latest + 3 years |
| `DLV-06` | Design | Data Protection Impact Assessment (DPIA) | Structured YAML / PDF | Design / annual review | Security Lead / 3 years |
| `DLV-07` | Design | **Information Asset Register** (classification, TLP, PII, TTL, erasure method) | JSON / CSV / YAML | Quarterly | Service Owner / 3 years |
| `DLV-08` | Design | IAM, IAL/AAL/FAL, and Token TTL Design Specification + Authorization Policies | Rego / Cedar / PDF | Design / privilege change | IAM Owner / 3 years |
| `DLV-09` | Design | Audit Logging Design Specification (mandatory events, UTC sync, WORM sink) | Markdown / IaC | Design / configuration change | SecOps / 3 years |
| `DLV-10` | Build & Verification | Static Analysis and Security Lint Report | SARIF 2.1.0 | Every PR / release | CI/CD / 1 year |
| `DLV-11` | Build & Verification | IaC Static Security Inspection Results | SARIF / JSON | Every IaC change | SRE / 1 year |
| `DLV-12` | Build & Verification | Adversarial Fuzzing, Automated E2E, Regression Test, and FEEL Decision Table Verification Results | JSON / Logs | Every PR / release | Developer / 1 year |
| `DLV-13` | Build & Verification | Third-Party Vulnerability Assessment Report & **Passing Retest Certificate** | PDF / SARIF | Pre-launch / annually | Security Lead / 3 years |
| `DLV-14` | Release | **SBOM** (Software Bill of Materials) | CycloneDX 1.6 JSON | Every release | Release Eng / 3 years |
| `DLV-15` | Release | **CBOM** (Cryptography Bill of Materials, with PQC migration deadlines) | CycloneDX 1.6 JSON | Every release / crypto change | Crypto Owner / 3 years |
| `DLV-16` | Release | **AI BOM / ML-BOM** (model and evaluation dataset provenance) | CycloneDX 1.6 JSON | AI change / release | AI Governance Lead / 3 years |
| `DLV-17` | Release | **SLSA v1.1 Build L3 Provenance** | in-toto JSON | Every stable release | CI/CD / 3 years |
| `DLV-18` | Release | Checksums & Post-Quantum Release Signatures (per Appendix B) | Checksum + PQC Signature | Every stable release | Release Approver / 3 years |
| `DLV-19` | Release | CSAF 2.0 / OpenVEX Advisories & Trust Anchor Verification Record | JSON / Markdown | Vulnerability disclosure / quarterly | Security Lead / 3 years |
| `DLV-20` | Operations & Disposal | RPO/RTO Targets, Recovery Runbook, and Annual Restore Drill Report | Markdown / PDF | At least annually | SRE / 3 years |
| `DLV-21` | Operations & Disposal | Quarterly Access Recertification & Break-Glass Inspection Record | JSON / PDF | Quarterly | IAM Owner / 3 years |
| `DLV-22` | Operations & Disposal | Incident Response Records & 42-Minute Drill Report | Markdown / PDF | Per incident / semi-annual drill | CSIRT / 3 years |
| `DLV-23` | Operations & Disposal | Cryptographic Erasure (Crypto-Shredding) Proof & Data Return Certificate | Non-PII JSON / PDF | Upon TTL expiry / decommissioning | Service Owner / 3 years |

## 9.5 Master Summary of Normative Requirements (By Domain)

The table below summarizes all normative requirements across this guideline by domain (see Section 9.10 for the auto-generated full listing).

| Chapter / Domain | Requirement IDs | Core Compliance Obligations | Primary Verification & Evidence |
| --- | --- | --- | --- |
| Chapter 1: Foundations | `SEC-ARCH-01..04` | Zero-Upload, non-execution of content, zero server-side E2EE plaintext, 7-day Dead API removal | CSP audit, DPIA, API inventory |
| Chapter 2: Data Management | `SEC-DATA-01..06` | Data minimization, asset register inventory, 4-tier classification + TLP labels, automated TTL expiry, Crypto-Shredding, shadow data reconciliation | `DLV-07`, `DLV-23` |
| Chapter 3: System Building & IAM | `SEC-SYS-01..14` | Strict-CSP/SRI, phishing-resistant MFA/keyless auth, isolated forks, CDR, hardened containers, Confidential Computing, IAL/AAL/FAL, RFC 9700/DPoP/TTL, ZSP/JIT/SoD/Break-Glass, device posture, DS-310, WORM audit logs, CRSA & restore drills | `DLV-02,04,08,09,20,21` |
| Chapter 4: Secure Coding | `SEC-CODE-01..08` | Memory safety & zero static analysis warnings, panic avoidance, Sans-IO, parser limits & XXE rejection, automatic log redaction, path confinement/SSRF defense, adversarial fuzzing, test-first HITL/IdP substitutes (zero prod bypass) | `DLV-10,12` |
| Chapter 5: Assessment & AI Remediation | `SEC-REM-01..07` | Sigma behavioral detection, 4-stage AI patch verification gate, production isolation & immediate revocation, MTTR/CRA deadlines, FEEL decision table verification, periodic pentesting & retesting, fully automated E2E & post-deploy smoke | `DLV-12,13,22` |
| Chapter 6: Agentic AI Governance | `SEC-AI-01..06` | Untrusted data isolation, MCP least privilege, post-edition RAG, execution budgets & kill switches, AI BOM, high-risk review/ZDR/input restrictions | `DLV-03,16` |
| Chapter 7: Supply Chain Security | `SEC-SC-01..07` | SLSA L3 independent provenance, post-quantum release signing, CI SHA pinning, locked builds & license isolation, SBOM/CBOM/VEX, Viewer SRI verification, IaC checks / CI egress / no production PII | `DLV-11,14,15,17,18,19` |
| Chapter 8: Crypto-Agility | `SEC-PQC-01..08` | Hybrid KEM & no co-resident classical wrapping, fixed algorithm identifiers, multi-math backups, CBOM drift gating, integrity/PKI separation, 3-stage sunset, crypto abstraction / no hardcoding, key usage separation & failover drills | `DLV-15,19`, Appendix B |
| Chapter 9: Governance | `SEC-GOV-01..06` | Automated version/timestamp/watermark stamping, vendor-neutral conformance, waiver expiry governance, semi-annual drills, DS-200 phase gates, deliverables preservation | `DLV-01..23` |
| Appendix A: Standards Alignment | `SEC-STD-01..03` | Domestic/international standards mapping updates, phased EU CRA reporting, machine-readable compliance output | OSCAL / ICS / `spec-ir.json` |

## 9.6 Requirements Traceability Matrix

```traceability
title: Core Normative Requirements Traceability Matrix
requirements:
  - id: SEC-ARCH-01
    title: Enforce Zero-Upload and connect-src 'none'
    status: verified
    owner: core
    decisions: ["01-philosophy-and-threat-model.md#sec-arch-01"]
    tests: ["strict-csp offline viewer audit"]
  - id: SEC-DATA-02
    title: Full information asset register, TLP labeling, and cryptographic erasure
    status: verified
    owner: governance
    decisions: ["02-data-management-and-minimization.md#sec-data-02"]
    tests: ["information-asset-register schema validation"]
  - id: SEC-SYS-01
    title: Enforce Strict-CSP and SRI integrity verification
    status: verified
    owner: viewer
    decisions: ["03-secure-system-building.md#sec-sys-01"]
    tests: ["csp preview audit"]
  - id: SEC-SYS-08..10
    title: Identity assurance (IAL/AAL/FAL), token governance (RFC 9700/DPoP), and ZSP/JIT least privilege
    status: verified
    owner: iam
    decisions: ["03-secure-system-building.md#sec-sys-08"]
    tests: ["iam policy & token ttl verification"]
  - id: SEC-SYS-13..14
    title: WORM audit logs, continuous CRSA assessment, and immutable backup restore drills
    status: verified
    owner: operations
    decisions: ["03-secure-system-building.md#sec-sys-13"]
    tests: ["log retention & restore drill verification"]
  - id: SEC-CODE-01
    title: Memory-safe languages and zero static analysis warnings
    status: verified
    owner: core
    decisions: ["04-secure-coding-standard.md#sec-code-01"]
    tests: [".github/workflows/ci.yml"]
  - id: SEC-CODE-08
    title: Test-first HITL/IdP substitutes with zero production bypass
    status: verified
    owner: services
    decisions: ["04-secure-coding-standard.md#sec-code-08"]
    tests: ["virtual authenticator & synthetic IdP E2E suites"]
  - id: SEC-REM-05
    title: Automated verification of FEEL triage decision tables
    status: verified
    owner: governance
    decisions: ["05-ai-agile-remediation.md#dt-vuln-triage"]
    tests: ["verify-decisions-json gate"]
  - id: SEC-REM-07
    title: Fully automated pre-deploy E2E and post-deploy synthetic smoke verification
    status: verified
    owner: operations
    decisions: ["05-ai-agile-remediation.md#sec-rem-07"]
    tests: ["unattended pre-deploy E2E & post-deploy smoke rollback gate"]
  - id: SEC-SC-01
    title: SLSA v1.1 Build L3 independent Observer signing
    status: in-progress
    owner: ci-cd
    decisions: ["07-supply-chain-security.md#sec-sc-01"]
    tests: ["isolated observer release workflow"]
  - id: SEC-PQC-04
    title: CycloneDX 1.6 CBOM drift detection gate
    status: in-progress
    owner: ci-cd
    decisions: ["08-pqc-and-crypto-agility.md#sec-pqc-04"]
    tests: ["cbom drift check"]
  - id: SEC-GOV-05
    title: Security-by-Design phase gates and hybrid risk analysis
    status: verified
    owner: governance
    decisions: ["09-governance-conformance-and-references.md#sec-gov-05"]
    tests: ["sbd phase-gate review checklist"]
```

## 9.7 Open Standardization Tracking Issues

:::issue{id=ISS-STD-01 title="Track Final Specifications for FIPS 206 (FN-DSA) and HQC" status=open owner=security-lead}
Within 45 calendar days of NIST publishing the finalized standards, evaluate whether updates to the CBOM schema and the Appendix B recommended profile are required.
:::

:::issue{id=ISS-STD-02 title="Reconcile Gaps Against EU CRA Harmonized Standards (EN 40000 Series)" status=open owner=security-lead}
Once the European Standardization Organizations publish the finalized harmonized standards, update the OSCAL catalog and ICS/PICS conformance matrix in Appendix A accordingly.
:::

:::issue{id=ISS-STD-03 title="Roll Out SLSA Build L3, Post-Quantum Release Signing, and Multi-CSP KMS Verification" status=open owner=maintainer}
Progressively deploy independent Observer signing, CBOM drift gating, and operational verification profiles for Google Cloud KMS, Cloudflare, and other target CSPs across repositories.
:::

## 9.8 Chapter 9 Normative Requirements

:::requirement{id=SEC-GOV-01 title="Automated Version, Timestamp, and Status Stamping" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
Every distributed build artifact of this guideline MUST automatically stamp its version number, status (`DRAFT` / `STABLE`), build timestamp, and source revision. Pre-approval draft editions MUST display a visible `DRAFT` watermark.
:::

:::requirement{id=SEC-GOV-02 title="Implementation-Neutral Conformance Evaluation" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=governance profile=all}
Conformance evaluation MUST be based solely on whether applicable normative requirements are satisfied and MUST NOT mandate the adoption of any specific cloud service provider, commercial product, or software stack.
:::

:::requirement{id=SEC-GOV-03 title="Time-Bounded Exception Waiver Governance" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
Any temporary exception (waiver) to a normative requirement MUST be recorded with its technical rationale, compensating mitigating controls, and a maximum expiration period of {{exception_max_days}} calendar days, authenticated by the accountable owner's phishing-resistant MFA signature.
:::

:::requirement{id=SEC-GOV-04 title="Semi-Annual Incident Response, Erasure, and Crypto Failover Drills" level=SHOULD status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=operations profile=all}
Organizations SHOULD conduct semi-annual drills covering the 42-minute AI-assisted vulnerability remediation workflow, cryptographic erasure (Crypto-Shredding) verification, and emergency cryptographic profile failover, recording measured results in the revision or audit log.
:::

:::requirement{id=SEC-GOV-05 title="Security-by-Design Phase Gates and Hybrid Risk Analysis" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
All system development and modification initiatives MUST apply lifecycle phase gates aligned with DS-200 and DS-201 (planning, procurement, design, development, assessment, operations, and decommissioning) and MUST record the results of hybrid risk analysis combining baseline controls and business impact assessment prior to each phase transition.
:::

:::requirement{id=SEC-GOV-06 title="Preservation and Delivery of Required Deliverables, Design Docs, and BOM Evidence" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
System development and operations projects MUST create, update, and preserve the deliverables cataloged in Section 9.4 (`DLV-01` through `DLV-23`, including architecture diagrams, DFDs, Information Asset Registers, SARIF reports, vulnerability assessment and passing retest reports, SBOM/CBOM/AI BOMs, SLSA provenance, release signatures, restore drill reports, and erasure proofs) in the specified formats for the required retention periods.
:::

## 9.9 Revision History

```rev-history
title: SORANE-SEC-GL Revision History
entries:
  - version: "0.1.0-draft"
    date: "2026-12-30"
    author: "Security Architecture Working Group"
    summary: "Initial draft created (pre-publication review edition)."
```

## 9.10 Auto-Generated Catalogs and Index

### List of Normative Requirements

:::list-of-requirements

### List of Issues

:::list-of-issues

### Index

:::index Index

## 9.11 References

```references
- id: NIST-SSDF
  title: "NIST SP 800-218: Secure Software Development Framework (SSDF) v1.1"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-218/final"
- id: NIST-AI-SSDF
  title: "NIST SP 800-218A: Secure Software Development Practices for Generative AI and Dual-Use Foundation Models"
  org: "NIST"
  url: "https://csrc.nist.gov/pubs/sp/800/218/a/final"
- id: NIST-SP-800-88
  title: "NIST SP 800-88 Rev.1: Guidelines for Media Sanitization (Cryptographic Erase)"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-88/rev-1/final"
- id: NIST-FIPS-203-205
  title: "NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA)"
  org: "NIST"
  url: "https://csrc.nist.gov/projects/post-quantum-cryptography"
- id: NIST-IR-8547
  title: "NIST IR 8547: Transition to Post-Quantum Cryptography Standards"
  org: "NIST"
  url: "https://csrc.nist.gov/pubs/ir/8547/ipd"
- id: ISO-27701
  title: "ISO/IEC 27001 & ISO/IEC 27701: Information Security and Privacy Information Management"
  org: "ISO / IEC"
  url: "https://www.iso.org/standard/71670.html"
- id: GDPR-ART5
  title: "Regulation (EU) 2016/679 (GDPR) Article 5: Principles relating to processing of personal data (Data Minimisation)"
  org: "European Union"
  url: "https://gdpr-info.eu/art-5-gdpr/"
- id: FIRST-TLP-2
  title: "FIRST Traffic Light Protocol (TLP) 2.0 Standards Definition"
  org: "FIRST"
  url: "https://www.first.org/tlp/"
- id: NSA-CNSA-2
  title: "Commercial National Security Algorithm Suite 2.0 (CNSA 2.0)"
  org: "NSA"
  url: "https://media.defense.gov/"
- id: CISA-SBD
  title: "Secure by Design Principles & The Case for Memory Safe Roadmaps"
  org: "CISA / UK NCSC / Five Eyes"
  url: "https://www.cisa.gov/securebydesign"
- id: UK-NCSC-PQC
  title: "Next Steps in Preparing for Post-Quantum Cryptography & AI Cyber Security Code of Practice"
  org: "UK NCSC / DSIT"
  url: "https://www.ncsc.gov.uk/"
- id: EU-CRA
  title: "Regulation (EU) 2024/2847 (Cyber Resilience Act) & ENISA Secure by Design Playbook"
  org: "European Union / ENISA"
  url: "https://digital-strategy.ec.europa.eu/en/policies/cyber-resilience-act"
- id: BSI-TR-02102
  title: "BSI TR-02102-1: Cryptographic Mechanisms — Recommendations and Key Lengths"
  org: "BSI Germany"
  url: "https://www.bsi.bund.de/"
- id: OWASP-AGENTIC
  title: "OWASP Top 10 for Agentic Applications (ASI01-ASI10)"
  org: "OWASP"
  url: "https://genai.owasp.org/"
- id: SLSA-V11
  title: "Supply-chain Levels for Software Artifacts (SLSA) v1.1"
  org: "OpenSSF"
  url: "https://slsa.dev/"
- id: RFC-8446
  title: "RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8446"
- id: RFC-9116
  title: "RFC 9116: A File Format to Aid in Security Vulnerability Disclosure (security.txt)"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9116"
- id: CRYPTREC
  title: "CRYPTREC Ciphers List and Post-Quantum Cryptography (PQC) Migration Guidelines"
  org: "CRYPTREC"
  url: "https://www.cryptrec.go.jp/"
- id: AGENTIC-THREAT-ADV
  title: "Joint Security Advisories on Autonomous LLM-Driven Penetration Testing and Intrusion Threats"
  org: "CISA / FBI / NCSC / JPCERT"
  url: "https://www.ic3.gov/"
- id: CCC-TEE
  title: "Confidential Computing: Hardware-Based Trusted Execution for Applications and Data"
  org: "Confidential Computing Consortium"
  url: "https://confidentialcomputing.io/"
- id: DS-511
  title: "DS-511 Guidelines for Handling Digital Identity in Administrative Procedures (Normative)"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-512
  title: "DS-512 Explanatory Guide to Digital Identity Guidelines in Administrative Procedures (Informative)"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: NIST-SP-800-63-4
  title: "NIST SP 800-63-4 (63A-4 / 63B-4 / 63C-4): Digital Identity Guidelines"
  org: "NIST"
  url: "https://pages.nist.gov/800-63-4/"
- id: NIST-SP-800-53-R5
  title: "NIST SP 800-53 Rev. 5: Security and Privacy Controls for Information Systems and Organizations (AC-2 / AC-5 / AC-6 / IA-2 / IA-12)"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-53/rev-5/final"
- id: NIST-SP-800-207
  title: "NIST SP 800-207: Zero Trust Architecture"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-207/final"
- id: RFC-9700
  title: "RFC 9700 (BCP 240): Best Current Practice for OAuth 2.0 Security"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9700"
- id: RFC-9449
  title: "RFC 9449: OAuth 2.0 Demonstrating Proof of Possession (DPoP)"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9449"
- id: RFC-8705
  title: "RFC 8705: OAuth 2.0 Mutual-TLS Client Authentication and Certificate-Bound Access Tokens"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8705"
- id: RFC-8693
  title: "RFC 8693: OAuth 2.0 Token Exchange"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8693"
- id: DS-200
  title: "DS-200 Security-by-Design Guidelines for Government Information Systems"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-201
  title: "DS-201 Security Risk Analysis Guidelines for Government Information Systems (Baseline and Business Impact Hybrid Approach)"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-202
  title: "DS-202 Technical Report on Security Considerations in CI/CD Pipelines"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-210
  title: "DS-210 Policy on Applying Zero Trust Architecture"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-211
  title: "DS-211 Enterprise Architecture (EA) for Continuous Risk Assessment and Remediation (CRSA)"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-220
  title: "DS-220 Technical Report on Adopting the Cybersecurity Framework in Government Information Systems"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-221
  title: "DS-221 Guidelines for Implementing Vulnerability Assessments in Government Information Systems"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-222
  title: "DS-222 Guidebook for Log Collection and Analysis to Detect and Respond to Threats in Government Information Systems"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-310
  title: "DS-310 Basic Policy on Appropriate Use of Cloud Services in Government Information Systems"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-920
  title: "DS-920 Guidelines for Procurement and Utilization of Generative AI for Administrative Evolution and Innovation"
  org: "Digital Agency (Japan)"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: NIST-CSF-2
  title: "NIST Cybersecurity Framework (CSF) 2.0"
  org: "NIST"
  url: "https://www.nist.gov/cyberframework"
- id: ISMAP
  title: "Information system Security Management and Assessment Program (ISMAP)"
  org: "Digital Agency / NISC / MIC / METI (Japan)"
  url: "https://www.ismap.go.jp/"
```

## 9.12 Internal Operations Appendix (Dual-Edition Separation)

In the external public edition (`audience: external`), the following internal-only block and redacted tokens are automatically excluded or masked during publication.

:::internal-only
### Emergency Incident Contacts and Escalation Procedure (Internal Only)

- Primary Contact: Security Lead (private channel: `[Internal Contact Placeholder]`)
- Emergency Token Revocation Procedure: Immediately revoke short-lived tokens for the affected isolated workspace and capture an immutable audit log preservation snapshot.
- EU CRA Reporting Coordinator: Draft the ENISA SRP submission under Maintainer approval.
:::

For external distribution, the internal identifier [redacted: INTERNAL-ESCALATION-RUNBOOK-ID] is automatically masked as `[REDACTED]`.
