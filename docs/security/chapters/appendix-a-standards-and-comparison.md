---
title: Appendix A. Domestic and International Standards Comparison and Conformance Matrix
description: Provides a comparison with related guidelines, a mapping table to leading domestic and international frameworks (Digital Agency DS series, NIST, CISA, UK NCSC, EU CRA, BSI, OWASP, SLSA, CRYPTREC), an OSCAL 1.1.2 control catalog, and an ICS/PICS conformance matrix.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Appendix A. Domestic and International Standards Comparison and Conformance Matrix

To keep the main body concise, this appendix consolidates comparisons with related domestic and international guidelines alongside detailed mappings to regulatory and technical frameworks.

## A.1 Comparison with Related Guidelines

Existing domestic and international guidelines each bring strengths in their respective domains. Rather than replacing existing standards, this guideline bridges and complements them across design, implementation, verification, supply chain security, post-quantum migration, and deliverables governance.

| Guideline / Standard | Primary Scope and Strengths | Relationship to This Guideline and Complementary Value |
| --- | --- | --- |
| **Digital Agency DS-200 / DS-210 / DS-511** | Lifecycle phase gates from planning through operations, Zero Trust application policy, and digital identity assurance (IAL/AAL/FAL) for government information systems | Inherits the phase-gate and identity assurance frameworks while specifying implementation-level token TTLs, DPoP, AI remediation loops, crypto-agility, and deliverable schemas |
| **IPA "How to Secure Your Web Site", etc.** | Implementation-time checklists for web application vulnerabilities (SQLi, XSS, CSRF, etc.) | Integrates client-side completion (Zero-Upload), CDR, memory safety, Strict-CSP, and AI-driven verification on top of individual vulnerability mitigations |
| **NIST SP 800-218 (SSDF) / 218A / CSF 2.0** | Secure development practices (PO/PS/PW/RV), generative AI development security, and six-function cyber resilience | Translates abstract framework outcomes into concrete CI gates, FEEL decision tables, Sigma rules, WORM audit logs, and restore drills |
| **CISA / UK NCSC Secure by Design** | Manufacturer responsibility, secure-by-default configurations, phishing-resistant MFA, and memory-safe language roadmaps | Operationalizes design principles into Rust `#![forbid(unsafe_code)]`, Sans-IO architecture, Confidential Computing, and multi-CSP control mappings |
| **OWASP ASVS / Agentic Top 10** | Detailed Web/API verification criteria and threat taxonomy specific to autonomous agents (`ASI01–ASI10`) | Integrates MCP least privilege, isolated workspaces, post-edition RAG, AI BOM (ML-BOM), and DS-920 Zero Data Retention (ZDR) |
| **EU CRA / BSI TR-02102-1** | Phased vulnerability reporting obligations (24h/72h/14d), SBOM/VEX, hybrid PQC mandates, and classical sunset deadlines | Connects statutory obligations directly to operational artifacts (CycloneDX 1.6, CSAF 2.0 VEX, SLSA v1.1, CBOM, and the Appendix B Parameter Sheet) |

## A.2 Mapping to Domestic and International Frameworks

| Region / Organization | Framework / Regulation | Core Requirements Adopted by This Guideline | Mapped Chapters / Appendices |
| --- | --- | --- | --- |
| United States (NIST) | SP 800-218 (SSDF v1.1) / CSF 2.0 | PO, PS, PW, RV practices and Govern / Identify / Protect / Detect / Respond / Recover | Chapters 3, 4, 5, 7 |
| United States (NIST) | SP 800-218A (AI SSDF) | Integrity of model weights, training/evaluation datasets, prompts, and inference boundaries | Chapter 6 |
| United States (CISA / Five Eyes) | Secure by Design / Memory Safety | Secure-by-default posture, phishing-resistant MFA, and transition to memory-safe languages | Chapters 3, 4 |
| United States (NIST / NSA) | FIPS 203/204/205, CNSA 2.0, SP 800-88 | Post-quantum cryptography migration and cryptographic erasure | Chapters 2, 8; Appendix B |
| United Kingdom (NCSC / DSIT) | Secure by Design / AI Code of Practice / PQC Roadmap | Design-time threat modeling; {{ncsc_discovery_year}} discovery, {{ncsc_high_priority_year}} high-priority migration, {{ncsc_full_pqc_year}} completion | Chapters 1, 6, 8; Appendix B |
| Europe (EU / ENISA) | Cyber Resilience Act (Reg. 2024/2847) | Annex I essential requirements, Art. 14 reporting ({{cra_early_warning_hours}}h / {{cra_vuln_report_hours}}h / {{cra_final_report_days}}d), [[term:sbom]] / [[term:vex]] | Chapters 5, 7 |
| Europe (EU / ISO) | GDPR Art. 5 / ISO/IEC 27701 | [[term:data-minimization]], purpose limitation, storage limitation, and right-to-erasure enforcement | Chapter 2 |
| Europe (BSI / ETSI) | BSI TR-02102-1 / eIDAS 2.0 | Classical KEM sunset by {{bsi_kem_sunset}}, classical signature sunset by {{bsi_sig_sunset}}, mandatory hybrid PQC | Chapter 8; Appendix B |
| International (OpenSSF / OWASP / FIRST) | [[term:slsa]] v1.1 / OWASP Agentic / TLP 2.0 | Build L3 independent provenance, `ASI01–ASI10`, information-sharing classification labels | Chapters 2, 6, 7 |
| Japan (CRYPTREC / Agencies) | CRYPTREC Ciphers List & PQC Guidelines / Autonomous Attack Guidance | Government-recommended ciphers, structural diversity, behavioral detection, public CA pinning | Chapters 5, 8; Appendix B |
| Japan (Digital Agency) | DS-511 / DS-512 (Digital Identity) | Separation of identity proofing, authentication, and federation; risk-based selection; anti-spoofing | Chapter 3 (`SEC-SYS-08`) |
| Japan (Digital Agency) | DS-200 / DS-201 / DS-202 | Phase gates, baseline × business impact risk analysis, and CI/CD and IaC controls | Chapters 1, 7, 9 |
| Japan (Digital Agency) | DS-210 / DS-211 / DS-220 / DS-221 / DS-222 | Device posture, [[term:crsa]] / [[term:asm-cspm]], restore drills, vulnerability assessment & retest, WORM logging | Chapters 3, 5 |
| Japan (Digital Agency) | DS-310 / DS-920 | Cloud shared responsibility, [[term:ismap]], exit strategy, generative AI high-risk screening, and ZDR | Chapters 3, 6 |
| United States (NIST) | SP 800-63-4 / SP 800-53 Rev. 5 / SP 800-207 | [[term:ial-aal-fal]], least privilege (AC-6), separation of duties (AC-5), account management (AC-2), Zero Trust | Chapters 3, 9 |
| International (IETF) | RFC 9700 (BCP 240) / RFC 9449 / 8705 / 8693 | Mandatory PKCE, ban on Implicit/ROPC flows, sender-constrained tokens ([[term:dpop]] / mTLS), Token Exchange | Chapter 3; Appendix B |

## A.3 EU Cyber Resilience Act (CRA) Enforcement Schedule and Reporting Procedures

```chart alt="Gantt chart showing the phased enforcement schedule of the EU Cyber Resilience Act from entry into force in December 2024, through mandatory actively exploited vulnerability and incident reporting starting September 2026, to full applicability and CE conformity in December 2027" caption="Figure A.1 EU Cyber Resilience Act (CRA) Phased Enforcement Schedule"
type: gantt
title: EU CRA Phased Enforcement Schedule (2024–2028)
tasks:
  - name: "CRA Entry into Force & Preparation"
    start: "2024-12-10"
    end: "2026-09-10"
    category: "Preparation"
    progress: 1.0
  - name: "Mandatory Reporting Live (24h/72h/14d)"
    start: "2026-09-11"
    end: "2027-12-10"
    category: "Reporting"
    progress: 0.35
  - name: "Full Application & Mandatory CE Conformity"
    start: "2027-12-11"
    end: "2028-12-31"
    category: "Full Scope"
    progress: 0.0
```

:::informative[EU Cyber Resilience Act (CRA) Reporting Procedures]
Mandatory reporting of actively exploited vulnerabilities and severe incidents via the ENISA Single Reporting Platform (SRP) took effect on **{{cra_srp_date}}**, and full application to all products with digital elements—including mandatory CE conformity assessment—takes effect on **{{cra_full_date}}**. Article 14 reporting is managed in three stages:
1. **Early Warning**: Submit within **{{cra_early_warning_hours}} hours** of becoming aware, indicating suspected unlawful/malicious exploitation and potential cross-border impact.
2. **Vulnerability Notification**: Submit within **{{cra_vuln_report_hours}} hours** of becoming aware, detailing affected versions, CVSS assessment, interim mitigations, and a draft VEX statement.
3. **Final Report**: Submit within **{{cra_final_report_days}} days** after a corrective patch becomes available, detailing root cause, remediation measures, and recurrence prevention.
:::

## A.4 Control Domain Maturity Radar Chart

```chart alt="Radar chart comparing current design coverage as of December 2026 against December 2027 target maturity across six international security domains: US SSDF/CISA, UK NCSC, EU CRA/GDPR, AI/Agentic, Supply Chain, and PQC/Agility" caption="Figure A.2 Design Coverage Across Six Leading International Security Domains"
type: radar
title: Coverage Across Six International Security Domains (%)
categories: ["US SSDF/CISA", "UK NCSC", "EU CRA/GDPR", "AI/Agentic", "Supply Chain", "PQC/Agility"]
series:
  - Current Design (2026.12): [90, 88, 89, 85, 92, 90]
  - Target Level (2027.12): [98, 95, 97, 95, 98, 97]
```

## A.5 NIST OSCAL 1.1.2 Control Catalog

```oscal preview
{
  "catalog": {
    "uuid": "5e7c9f2a-1b4d-4c8e-9a2b-3c4d5e6f7a8b",
    "metadata": {
      "title": "SORANE-SEC-GL Integrated Security Control Catalog",
      "last-modified": "2026-12-30T00:00:00Z",
      "version": "0.1.0-draft",
      "oscal-version": "1.1.2"
    },
    "controls": [
      {
        "id": "sec-data-01",
        "title": "Data Minimization, Information Asset Register, TLP Labeling, and Cryptographic Erasure",
        "params": [{ "id": "sec-data-01_p1", "label": "Inventory Cycle: Quarterly" }]
      },
      {
        "id": "sec-sbd-01",
        "title": "Memory-Safe Languages and Sans-IO Separation",
        "params": [{ "id": "sec-sbd-01_p1", "label": "Rust Example: #![forbid(unsafe_code)]" }]
      },
      {
        "id": "sec-cra-01",
        "title": "24-Hour Early Warning and 72-Hour Notification for Actively Exploited Vulnerabilities (EU CRA SRP)",
        "params": [{ "id": "sec-cra-01_p1", "label": "Target Reporting Windows: 24h / 72h / 14d" }]
      },
      {
        "id": "sec-ai-01",
        "title": "Isolated Workspace Execution, Verification Gates, and Passkey Human Approval for AI-Generated Patches",
        "params": [{ "id": "sec-ai-01_p1", "label": "Max Token TTL: See Appendix B" }]
      },
      {
        "id": "sec-slsa-01",
        "title": "SLSA v1.1 Build L3 Independent Observer Signing and CycloneDX 1.6 SBOM/CBOM",
        "params": [{ "id": "sec-slsa-01_p1", "label": "Signing Scheme: See Appendix B" }]
      },
      {
        "id": "sec-pqc-01",
        "title": "Hybrid Post-Quantum Crypto-Agility and CBOM Drift Detection",
        "params": [{ "id": "sec-pqc-01_p1", "label": "Migration Deadlines & Algorithms: See Appendix B" }]
      },
      {
        "id": "sec-iam-01",
        "title": "DS-511/800-63-4 Identity Assurance, RFC 9700/DPoP Token Governance, and ZSP/JIT Least Privilege",
        "params": [{ "id": "sec-iam-01_p1", "label": "TTLs & Assurance Levels: See Appendix B" }]
      },
      {
        "id": "sec-ops-01",
        "title": "DS-211/220/221/222 WORM Audit Logs, Vulnerability Assessment, CRSA, and Restore Drills",
        "params": [{ "id": "sec-ops-01_p1", "label": "Assessment & Restore Drill Cadence: At Least Annually" }]
      }
    ]
  }
}
```

## A.6 Domestic and International Standards Conformance Matrix (ICS/PICS)

```conformance
title: Domestic and International Standards Conformance Matrix (2026.12 Assessment)
items:
  - id: ICS-NIST-SSDF
    standard: NIST SP 800-218 (SSDF v1.1)
    status: supported
    evidence: "SEC-CODE-01..07, SEC-SC-01..07"
    note: "CI enforces static analysis, dependency auditing, SLSA provenance, and SARIF gates"
  - id: ICS-DATA-PRIVACY
    standard: GDPR Art. 5 / ISO/IEC 27701 / NIST SP 800-88
    status: supported
    evidence: "SEC-DATA-01..06"
    note: "Data minimization, TLP labeling, automated TTL deletion, and Crypto-Shredding"
  - id: ICS-NIST-AI-SSDF
    standard: NIST SP 800-218A (AI SSDF)
    status: partial
    evidence: "SEC-AI-01..06, AIBOM"
    note: "Expanding independent hash-signature verification for evaluation datasets"
  - id: ICS-CISA-SBD
    standard: CISA Secure by Design & Memory Safety
    status: supported
    evidence: "SEC-ARCH-01..04, SEC-CODE-01"
    note: "Elimination of default passwords, memory-safe languages, and phishing-resistant MFA"
  - id: ICS-EU-CRA
    standard: EU CRA Reg. 2024/2847 Annex I
    status: partial
    evidence: "SEC-REM-04, SEC-SC-03..06"
    note: "Reconciling gaps as EN 40000 series harmonized standards are finalized"
  - id: ICS-UK-NCSC
    standard: UK NCSC Secure by Design & AI Code of Practice
    status: supported
    evidence: "SEC-SYS-01..06, SEC-AI-01..05"
    note: "Adopts lifecycle controls aligned with ETSI EN 304 223"
  - id: ICS-BSI-PQC
    standard: BSI TR-02102-1 (PQC Hybrid & Sunsets)
    status: supported
    evidence: "SEC-PQC-01..08, CBOM"
    note: "Hybrid post-quantum cryptography and three-stage sunset operations"
  - id: ICS-SLSA-11
    standard: OpenSSF SLSA v1.1 Build Level 3
    status: partial
    evidence: "SEC-SC-01, SEC-SC-02"
    note: "Rolling out independent Observer signing across repositories"
  - id: ICS-ID-IAM
    standard: DS-511/DS-512, NIST SP 800-63-4, SP 800-53r5, RFC 9700
    status: supported
    evidence: "SEC-SYS-02, SEC-SYS-08..10"
    note: "IAL/AAL/FAL, DPoP/mTLS sender-constrained tokens, ZSP/JIT, SoD, and Break-Glass"
  - id: ICS-DIGITAL-DS200
    standard: DS-200–222, DS-310, DS-920, NIST CSF 2.0
    status: supported
    evidence: "SEC-SYS-11..14, SEC-REM-06, SEC-AI-06, SEC-SC-07, SEC-GOV-05"
    note: "Phase gates, shared responsibility, device posture, WORM logs, pentests, CRSA, restore drills, and AI ZDR"
```

## A.7 Normative Requirements for Standards Alignment

:::requirement{id=SEC-STD-01 title="Mapping Management Between Domestic/International Standards and Normative Requirements" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
Each system and repository MUST maintain explicit mappings linking this guideline's normative requirements to corresponding clauses of NIST SP 800-218, EU CRA Annex I, UK NCSC Secure by Design, BSI TR-02102-1, ISO/IEC 27701, and the Digital Agency DS series, and MUST update the conformance matrix whenever requirements are added or retired.
:::

:::requirement{id=SEC-STD-02 title="Phased Vulnerability Reporting Aligned with EU CRA" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
Upon becoming aware of an actively exploited vulnerability or severe incident, organizations MUST follow the EU CRA reporting workflow: issue an Early Warning within {{cra_early_warning_hours}} hours, a detailed Vulnerability Notification within {{cra_vuln_report_hours}} hours, and a Final Report within {{cra_final_report_days}} days after remediation is published.
:::

:::requirement{id=SEC-STD-03 title="Machine-Readable Output of Control Definitions and Conformance Evidence" level=SHOULD status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=governance profile=all}
Security control definitions, conformance status, and vulnerability assessments SHOULD be emitted from the same single source as human-readable documentation in machine-readable formats (OSCAL / CycloneDX / CSAF / SARIF / `spec-ir.json`) and validated against their schemas in CI.
:::
