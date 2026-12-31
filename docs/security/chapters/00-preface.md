---
title: Preface
lang: en
description: Background, purpose, dual-tier normative structure, target audience, and reading guide for this guideline.
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Preface

## Background

Modern software engineering and operations face four structural shifts. Legacy approaches built around perimeter trust, manual monthly or annual patching, and single-cloud or single-vendor assumptions are no longer sufficient to maintain an adequate security posture.

1. **Increasing Complexity of Cloud-Native, Multi-Cloud, and Software Supply Chains**
   Systems no longer reside on isolated servers or private corporate networks; instead, they form tightly coupled chains across multiple cloud service providers (CSPs), edge runtimes, external SaaS platforms, open-source software (OSS), and CI/CD pipelines. Compromising a single dependency or build environment can propagate immediately to every downstream user.
2. **Proliferation of AI-Driven Engineering and Machine-Speed Attacks**
   While generative AI dramatically accelerates software design, implementation, and testing, adversaries likewise automate reconnaissance, external attack surface discovery, detection of misconfigurations and retired APIs, and multi-stage exploit chaining (including [[term:agentic-attack]] platforms). Manual weekly or monthly vulnerability remediation cannot keep pace with automated intrusion velocity.
3. **Centralized Data Accumulation Risks and Heightened Privacy Governance**
   Uncontrolled server-side accumulation of confidential data and personal information causes breach impact to scale exponentially. Alongside international data minimization and erasure mandates such as the GDPR, comprehensive asset inventorying, classification labeling, retention scheduling, and verified erasure must be embedded from initial design.
4. **Future Cryptographic Compromise by Quantum Computers and Long-Term Migration**
   Threats such as intercepting and storing ciphertext today for decryption by future quantum computers ([[term:hndl]]) and eroding long-term trust in digital signatures and certificates ([[term:tnfl]]) are not distant concerns; they directly govern present-day architectural decisions. Systems require cryptographic asset inventories and cryptographic agility to transition algorithms rapidly.

## Purpose

This document (**AI-Driven Secure-by-Design Architecture & Engineering Guidelines**) addresses these four structural shifts by establishing practical, end-to-end guidance across the full lifecycle—from planning and procurement through design, implementation, verification, release, operation, and decommissioning—to **embed security by design and continuously sustain defensive assurance through AI and machine-readable specifications**.

This guideline is established as a **normative internal standard for the Sorane Project**. Its requirements are structured with reference to Japan's Digital Agency *Digital Society Promotion Standard Guidelines* (DS series, including the DS-200 series, DS-310, DS-511/512, and DS-920) as well as contemporary US, UK, and European security standards (NIST, CISA, NCSC, ENISA, EU CRA, OWASP, and related frameworks).

## Normative Status (Dual-Tier Structure)

This guideline defines its normative standing across two tiers according to the adoption context:

| Context | Standing | Scope and Application |
| --- | --- | --- |
| **Sorane Project (`sorane-dev` repositories)** | **Normative (Internal Standard)** | Throughout internal planning, design, implementation, CI/CD, release, and operations, all `:::requirement` statements (`MUST` / `SHOULD`) and the policy registry serve as binding conformance criteria. |
| **External Publication & Reference Use** | **Informative (Reference Guideline)** | External organizations may adopt this document as an informative reference and tailor its controls to their own risk assessments and technical requirements. |

## Target Audience, Structure, and Reading Guide

Starting from the four structural shifts, the main body spans nine chapters defining lifecycle-wide principles and normative requirements, while **Appendix A** (comparison and mapping against domestic and international standards) and **Appendix B** (technical parameter sheet) are maintained separately.

```d2 alt="Overview diagram mapping the four structural shifts to the nine core chapters, Appendix A (standards comparison), and Appendix B (technical parameter sheet)" caption="Figure 0.1 Overall Structure and Cross-Reference Map of This Guideline"
direction: right

drivers: "Background (4 Structural Shifts)\n- Multi-Cloud & Supply-Chain Complexity\n- AI Engineering & Machine-Speed Attacks\n- Centralized Data Accumulation Risk\n- Quantum Computing & Crypto Sunset"
core1: "Principles & Data Management\nCh. 1: Philosophy & Threat Model\nCh. 2: Data Minimization, Labeling & Erasure"
core2: "Infrastructure, Coding & AI Defense\nCh. 3: Trust Boundaries, Auth, TEE & Recovery\nCh. 4: Memory Safety, CDR & Verification Gates\nCh. 5-6: Agile AI Remediation & Agentic Governance"
core3: "Supply Chain, Crypto & Governance\nCh. 7: SLSA L3, SBOM & VEX\nCh. 8: Crypto-Agility & PQC Principles\nCh. 9: DS-200 Lifecycle, Deliverables & Master Matrix"
appa: "Appendix A\nStandards & Framework Comparison\nOSCAL / ICS Conformance Matrix"
appb: "Appendix B (Current 2026.12)\nTechnical Parameter Sheet\nCrypto, TLS, TTL & Hard Limits"

drivers -> core1: "Principles & Policy"
drivers -> core2: "Engineering & Defense"
drivers -> core3: "Assurance & Migration"
core1 -> appb: "TTL & Classification"
core2 -> appb: "Current Baselines"
core3 -> appa: "Standards Mapping"
appa -> appb: "Profile References"
```

The table below maps reader roles to the chapters most relevant to their responsibilities:

| Target Audience | Primary Focus Areas | Recommended Chapters |
| --- | --- | --- |
| **Planning, Procurement & Governance Leads** | Background, domestic/international standards alignment, cloud and AI procurement, phase gates, deliverables, master requirements matrix | Preface, Chapters 1–2, Chapter 6 (Section 6.4.1), Chapter 9, Appendix A |
| **Architects, SRE & Infrastructure Engineers** | Trust boundaries, cloud architecture, Confidential Computing, identity proofing, IAM and token controls, audit logging, CRSA and recovery | Chapters 1–3, Chapter 8, Appendix B |
| **Application Developers & AI Engineers** | Memory safety and bounded parsers, CDR, Strict-CSP, AI remediation loops, MCP / A2A / RAG governance | Chapters 4–7, Appendix B |
| **Security, CSIRT & Audit Personnel** | Threat models, behavioral detection, FEEL decision tables, vulnerability assessment and retesting, SBOM/CBOM/SLSA/VEX, traceability | Chapters 1, 5, 7–9, Appendices A and B |
