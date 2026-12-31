---
title: Cover & Document Control
lang: en
toc: false
---

:::page cover

`{{doc_id}}` | **`{{doc_status}}`** | **`{{doc_classification}}`**

# AI-Driven Secure-by-Design Architecture & Engineering Guidelines

**Normative Security Design & Engineering Baseline**

:::lead
A comprehensive architecture and engineering guideline for cloud, edge, and client-side systems, systematizing data minimization, zero trust, secure development, AI-assisted agile vulnerability remediation, supply-chain integrity, and cryptographic agility.
:::

## Document Control

| Field | Value |
| --- | --- |
| Document Identifier | `{{doc_id}}` |
| Version | **{{doc_version}}** |
| Status | **{{doc_status}}** (displays a `DRAFT` watermark on every page prior to formal approval) |
| Normative Standing | Within the Sorane Project: **Normative** / External Publication & Reference Use: **Informative** |
| Classification & Sharing Label | **{{doc_classification}}** (compliant with FIRST TLP 2.0) |
| Build Timestamp (JST) | `{{build_timestamp_jst}}` |
| Build Timestamp (UTC) | `{{build_timestamp_utc}}` |
| Source Revision | `{{build_commit}}` |
| Owner / Authoring Body | {{doc_owner}} |
| Scope | Planning, procurement, design, implementation, operation, and decommissioning of Web, cloud, edge, and client-side software platforms |

## Revision History

| Revision | Date | Status | Summary of Changes |
| --- | --- | --- | --- |
| `{{doc_revision}}` | {{build_date_jst}} | {{doc_status}} | Initial draft (pre-publication review edition) |

:::informative[Versioning Policy & Handling Classification ({{doc_classification}})]
- **Versioning Policy**: The initial public release is versioned `0.1.0`, with subsequent releases managed under Semantic Versioning (`MAJOR.MINOR.PATCH`). Each build automatically stamps the build timestamp (JST/UTC) and shortened Git commit SHA onto the cover and footer; `DRAFT` builds carry a watermark on every page as provisional review and comment editions.
- **Handling Classification**: This public draft may be shared and redistributed without restriction (FIRST `TLP:CLEAR`). Organizations adopting this guideline should map it to their own information asset inventories, data classification labels, and retention policies before operational use.
:::

:::
