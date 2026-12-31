---
id: sec-ch02-data-management
title: Chapter 2. Data Management, Minimization, Classification, and Retention
description: Establishes the five principles of data minimization, information asset inventory, four-tier data classification with TLP 2.0 labeling, retention schedules, and cryptographic erasure (crypto-shredding).
lang: en
author: Security Architecture Working Group
---

# Chapter 2. Data Management, Minimization, Classification, and Retention

:::lead
The data most reliably protected against disclosure is **data never collected in the first place, data encrypted without retaining the key, and data reliably erased upon expiration**. This chapter establishes lifecycle governance through [[term:data-minimization]], comprehensive information asset inventorying, data classification and labeling, retention schedules (Retention TTL), and [[term:crypto-shredding]].
:::

## 2.1 Five Principles of Data Minimization

In alignment with GDPR Article 5(1)(c), ISO/IEC 27701, and the NIST Privacy Framework, all new system designs and modifications apply the following five principles:

| Principle | Design Rule | Decision Criteria & Anti-Patterns |
| --- | --- | --- |
| **1. Collect Nothing First** | Do not collect fields that are not strictly required for the stated operational purpose. Complete processing locally on the client device (e.g., Wasm) whenever feasible. | Anti-pattern: Transmitting full names, addresses, or raw files to servers "in case they are needed later." |
| **2. Purpose Limitation & Strict Schemas** | Accept API, form, and batch inputs exclusively through allowlist-based strict schemas, rejecting or stripping extraneous fields. | Anti-pattern: Persisting arbitrary, unvalidated JSON payloads verbatim into databases or logs. |
| **3. Ephemeral & Short-Lived by Default** | Assign an explicit time-to-live (TTL) at creation time to all transient processing data, temporary tokens, and working forks. | Anti-pattern: Non-expiring session cookies, indefinite relay attachments, or abandoned staging snapshots. |
| **4. Identifier Separation & Pseudonymization** | Where personal identifiers (PII) are unnecessary for analytics, auditing, or troubleshooting, use irreversible hashes or segregated pseudonymous IDs. | Anti-pattern: Emitting email addresses or national identification numbers directly into application logs, metric labels, or trace attributes. |
| **5. Zero Plaintext on Untrusted Infrastructure** | Never place plaintext confidential data on layers where compromise cannot be ruled out, including relays, object storage, backups, and CI runners. | Anti-pattern: Storing decryption keys alongside ciphertext under the same privilege domain in a relay database. |

## 2.2 Data Classification and Labeling

Every document, database table, object storage bucket, API response, AI input dataset, and log stream MUST carry both a **four-tier sensitivity classification** and a **sharing scope label ([[term:tlp]])**. The diagram below maps the four tiers to their corresponding protection, processing, and erasure controls.

```d2 alt="Mapping of the four data classification tiers (PUBLIC, INTERNAL, CONFIDENTIAL, RESTRICTED) to TLP 2.0 labels, encryption methods, processing environments, and erasure controls" caption="Figure 2.1 Four-Tier Data Classification Mapped to TLP, Encryption, Processing, and Erasure Controls"
direction: right

pub: "1. PUBLIC / TLP:CLEAR\nPublic specs & open code\nIntegrity verification & open sharing"
int: "2. INTERNAL / TLP:GREEN\nDesign notes & internal runbooks\nEncryption at rest & no external LLMs"
conf: "3. CONFIDENTIAL / TLP:AMBER\nCustomer data, audit logs & vulns\nCMEK / E2EE, TEE & ZDR only"
rest: "4. RESTRICTED / TLP:RED\nPrivate keys & raw PII records\nHSM / client-only & no external AI"

store: "Storage & Processing Controls\nClient-only (Zero-Upload) first\nServer plaintext isolated in TEE"
retire: "Retention & Erasure Controls\nAll assets inventoried with TTL\nCONFIDENTIAL+ requires crypto-shredding"

pub -> store: "Integrity Check"
int -> store: "Encryption & AuthZ"
conf -> store: "CMEK / TEE"
conf -> retire: "TTL + Key Destruction"
rest -> retire: "HSM & Immediate Key Destruction"
```

| Classification | TLP 2.0 Mapping | Representative Examples | Storage & Encryption Requirements | External Transmission & AI/RAG Ingestion | Logging & Disposal |
| --- | --- | --- | --- | --- | --- |
| **`PUBLIC`** | `TLP:CLEAR` | Public specifications, open-source code, approved technical documentation | Integrity protection (hash/signature), TLS 1.3 | Permitted (unrestricted) | Permitted; retain revision history |
| **`INTERNAL`** | `TLP:GREEN` | Design notes, internal procedures, aggregated metrics | Encryption at rest (AES-256), authorization controls | Organization and authorized contractors only (unapproved external LLM ingestion prohibited) | Permitted without personal identifiers; delete when unneeded |
| **`CONFIDENTIAL`** | `TLP:AMBER` / `AMBER+STRICT` | Customer data, undisclosed vulnerabilities, contracts, auth configurations, audit logs | Customer-Managed Encryption Keys (CMEK) or E2EE, least-privilege RBAC/ABAC (when server-side plaintext processing is unavoidable, execute inside [[term:confidential-computing]]) | Approved closed-network or zero-data-retention (ZDR) contracted environments only (masked by default) | Plaintext logging prohibited; cryptographic erasure |
| **`RESTRICTED`** | `TLP:RED` | Private keys, root certificates, raw personal data originals, privileged credentials | [[term:cloud-kms]] / HSM, [[term:confidential-computing]] (TEE), or on-device secure elements only | **Prohibited by default** (if required, user-initiated and client-local only) | Logging strictly prohibited; immediate revocation & key destruction |

### Standard Machine-Readable Labeling Conventions

To enforce controls automatically via CI and policy engines rather than manual visual review, machine-readable labels are standardized per layer:

| Medium / Layer | Standard Label Representation | Multi-CSP & Operational Examples |
| --- | --- | --- |
| Specifications & Technical Docs | YAML front matter `classification` / `tlp`; inline `:::internal-only` / `[redacted:]` | Automatically excludes `INTERNAL` and above during public builds and renders TLP banners on PDF/HTML headers and footers |
| Cloud Storage / Databases | Key-value tags: `data-class`, `tlp`, `pii`, `retention-days`, `owner` | Google Cloud Labels, AWS Tags, Azure Tags, S3/GCS Object Metadata |
| HTTP / API Responses | `X-Data-Classification` header / response schema annotations | WAF, DLP, and proxies block caching and payload logging for `CONFIDENTIAL` and above |
| Git Repositories / CI | `CODEOWNERS`, repository topics, artifact annotations | Secret scanning for accidental `RESTRICTED` commits and exclusion from public mirrors |

:::informative[Important: Prohibition of "Unclassified = Safe" (Strict Profile)]
Across production data stores, business document management systems, public publishing pipelines, and AI training/RAG ingestion gates, fail-closed defaults apply: any new resource lacking a classification label is treated as **`CONFIDENTIAL` (`TLP:AMBER`) equivalent**, blocking public release, external sharing, and AI/RAG ingestion until labeling is completed. Routine local CLI conversion or inspection of public documents or personal notes on a developer workstation is outside the scope of this fail-closed restriction.
:::

## 2.3 Information Asset Inventory

Neither data minimization nor retention enforcement can function without visibility into every asset. System owners MUST catalog all information assets across the following **five domains** in a single machine-readable inventory and update and reconcile it **at least quarterly, as well as upon new service onboarding or major architectural changes**:

1. **Business & User Data**: Application forms, user profiles, attachments, search indices, caches.
2. **Keys, Credentials & Certificates**: Root/intermediate CAs, TLS certificates, signing keys, API tokens, OAuth client secrets, KMS keys.
3. **Source Code, Build Artifacts & Registries**: Git repositories, container images, distributed binaries, SBOM / CBOM / AI BOM, SLSA provenance.
4. **Logs, Audit Trails & Telemetry**: Access logs, WAF/edge logs, authentication/authorization audit logs, vulnerability detection and triage records.
5. **AI-Related Assets**: System prompts, evaluation datasets, RAG indices, model weights/adapters, agent execution histories.

### Information Asset Inventory Schema (Machine-Readable Definition)

The minimal machine-readable schema for automated CI and audit verification is defined below:

| Field Name | Type | Required | Allowed Values / Description |
| --- | --- | --- | --- |
| `asset_id` | `string` | Required | Unique asset identifier (primary key, e.g., `AST-2026-001`) |
| `name` | `string` | Required | Asset name (operational designation) |
| `domain` | `enum` | Required | `business_data` / `credential_key` / `source_artifact` / `telemetry_log` / `ai_asset` |
| `data_class` | `enum` | Required | `PUBLIC` / `INTERNAL` / `CONFIDENTIAL` / `RESTRICTED` |
| `tlp` | `enum` | Required | `TLP:CLEAR` / `TLP:GREEN` / `TLP:AMBER` / `TLP:AMBER+STRICT` / `TLP:RED` |
| `contains_pii` | `boolean` | Required | Whether the asset contains personal data or special-category PII |
| `owner` | `string` | Required | Accountable owner role or team |
| `storage_location` | `string` | Required | Logical storage location and region (e.g., `client-only` / `region:asia-northeast1`) |
| `encryption_method` | `string` | Required | Encryption scheme (e.g., `E2EE-X-Wing` / `CMEK-AES-256-GCM`) |
| `retention_policy` | `string` | Required | Retention period and trigger point (e.g., `7d-from-upload` / `3y-from-event`) |
| `erasure_method` | `enum` | Required | `no_storage` / `auto_ttl_delete` / `crypto_shredding` / `verified_purge` |
| `last_reviewed_at` | `date` | Required | Date of last inventory review (ISO 8601) |

#### Sample Information Asset Inventory Entries

| Asset ID | Name | Classification / TLP | PII | Storage Location | Encryption Method | Retention / Erasure |
| --- | --- | --- | --- | --- | --- | --- |
| `AST-001` | Official / Application XML Input | `CONFIDENTIAL` / `AMBER+STRICT` | Yes | Client Wasm | Memory only | 0 s / `no_storage` |
| `AST-002` | Encrypted Delivery Transient Payload | `CONFIDENTIAL` / `AMBER` | Yes | Multi-CSP Store | `X-Wing` + AES-256-GCM | 7 days / `crypto_shredding` |
| `AST-003` | AuthN / AuthZ Audit Logs | `CONFIDENTIAL` / `AMBER` | No | Immutable Audit Store | CMEK AES-256-GCM | 3 years / `auto_ttl_delete` |
| `AST-004` | Signing Keys & KMS Keys | `RESTRICTED` / `RED` | No | Cloud KMS / HSM | HSM-protected | Rotation policy / Audited destruction |

### Shadow Data Detection and Reconciliation

To prevent inventory drift, the following automated checks run on a recurring schedule:

- **Cloud Resource Inventory Reconciliation**: Automatically cross-check all buckets, databases, and secrets enumerated via CSP asset APIs (such as Google Cloud Asset Inventory, AWS Config, or Cloudflare resource exports) against the inventory to flag unregistered resources and missing mandatory labels (`data-class`, `retention-days`, `owner`).
- **Orphaned Data Store Freezing**: Trigger alerts for any data asset with an unknown owner or unreviewed for more than 90 days, suspending new writes and queuing the asset for decommissioning review.

## 2.4 Retention Schedules and Cryptographic Erasure

Data without a defined retention schedule remains an indefinite attack target. All information assets MUST automate their lifecycle from creation through disposal.

```d2 alt="Information asset lifecycle diagram connecting the data path (collection assessment, classified encrypted storage, TTL monitoring and logical deletion, cryptographic erasure) with the governance track (asset inventory registration, shadow data reconciliation, KMS key destruction, non-PII erasure evidence)" caption="Figure 2.2 Information Asset Lifecycle, Cryptographic Erasure, and Inventory Reconciliation Loop"
direction: right

s1: "1. Collection & Minimization\nCollect-nothing-first\nApply Zero-Upload"
s2: "2. Classification & Encryption\nAssign 4-tier + TLP 2.0\nProtect via E2EE / CMEK"
s3: "3. TTL Monitoring & Deletion\nAutomated expiration check\nLinked to key rotation"
s4: "4. Cryptographic Erasure\nCrypto-Shredding\nUnrecoverable disposal"

g1: "Asset Inventory Registry\nOwner, classification, TTL\nExplicit erasure method" { shape: cylinder }
g2: "Shadow Data Reconciliation\nQuarterly audit & auto-detect\nRemediate unregistered assets"
g3: "KMS / HSM Key Destruction\nZeroize & destroy DEK\nRenders backups unreadable" { shape: cylinder }
g4: "Non-PII Erasure Evidence\nRecord in WORM audit log\nDisposal completion proof" { shape: cylinder }

s1 -> s2 -> s3 -> s4
s1 -> g1: "Register"
s2 -> g2: "Reconcile"
s3 -> g3: "On Expiry"
s4 -> g4: "Attest"
g2 -> g1: "Sync Registry"
```

### Standard Retention Periods (TTL) and Erasure Methods by Asset Type

Unless longer retention is mandated by law, contract, or regulation, the following standard upper bounds apply:

| Asset Type | Standard Retention Ceiling | Trigger Point | Erasure Method | Backup & Replica Handling |
| --- | --- | --- | --- | --- |
| Client-side processed data (Wasm, etc.) | **0 seconds** (cleared on tab close) | End of processing | Memory release (`no_storage`) | No server transmission or backups exist |
| Transient auth sessions / tokens | **{{retention_session_hours}} hours** | Issuance | Automated TTL expiry | Volatile store only; excluded from backups |
| Ephemeral AI remediation forks / worktrees | **{{retention_fork_hours}} hours** | Creation or merge | Forced destruction + token revocation | Excluded from backups |
| Encrypted relay / transient shared attachments | **{{retention_relay_days}} days** (or immediate on download completion) | Upload | **[[term:crypto-shredding]]** + object deletion | DEK destruction renders historical replicas unreadable |
| Application, WAF, and edge logs | **{{retention_app_log_days}} days** | Event timestamp | Automated storage lifecycle deletion | Pseudonymized; identical TTL applied |
| Audit logs, release provenance, vulnerability evidence | **{{retention_audit_log_years}} years** | Fiscal year-end or publication | Automated deletion after WORM expiry | Tamper-evident archive; PII-free |
| User account / contract-related data | **Within 30 days** of contract termination or deletion request | Request receipt | Logical deletion + DEK destruction (`verified_purge`) | Statutorily retained subsets segregated into a separate store |

### Design Requirements for Cryptographic Erasure (Crypto-Shredding)

Physically overwriting an individual record across distributed storage and immutable backups is operationally impractical. Consequently, **cryptographic erasure** aligned with NIST SP 800-88 Rev. 1 is the standard disposal mechanism:

1. **Per-Tenant / Per-Dataset Key Isolation**: Generate a dedicated Data Encryption Key (DEK) per dataset, user, or shared item, wrapped by a Key Encryption Key (KEK) protected inside [[term:cloud-kms]] or a client-side key store.
2. **Guaranteed Unrecoverability**: Upon an erasure request or retention expiry, delete the data payload and schedule/execute destruction of the corresponding DEK (and any replicated copies) in KMS / HSM, recording non-PII erasure evidence (asset ID, target key ID, timestamp, approver role) in the audit log.
3. **Erasure SLA and Verification**: Fulfill right-to-erasure requests (such as GDPR Article 17) within 30 days as a rule, and verify removal from re-indexing pipelines, caches, and search snapshots through periodic testing.

## 2.5 Normative Requirements

:::requirement{id=SEC-DATA-01 title="Data Minimization and Collect-Nothing-First" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=architecture profile=all}
New systems and functional modifications MUST collect, process, and retain only the minimum data strictly necessary to accomplish their stated operational purpose. Processing that can be completed locally on client devices MUST NOT perform unnecessary server transmission or plaintext storage.
:::

:::requirement{id=SEC-DATA-02 title="Comprehensive Information Asset Inventory" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=governance profile=all}
All information assets (business data, keys and credentials, source code and artifacts, logs and telemetry, and AI-related assets) MUST be registered in a machine-readable inventory specifying owner, data classification, TLP label, PII presence, storage location, encryption method, retention period, and erasure method, and MUST be reviewed at least quarterly.
:::

:::requirement{id=SEC-DATA-03 title="Mandatory Data Classification and TLP Labeling" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=all profile=all}
All production data stores, business documents, artifacts, APIs, and AI ingestion datasets MUST be assigned a four-tier sensitivity classification (`PUBLIC`, `INTERNAL`, `CONFIDENTIAL`, or `RESTRICTED`) and a TLP 2.0 label. Under strict profiles (public publishing, business document management, and AI/RAG ingestion gates), unclassified resources MUST be treated by default as `CONFIDENTIAL` equivalent, and public release or external sharing without valid labels MUST be prohibited (excluding routine local CLI conversions on developer workstations).
:::

:::requirement{id=SEC-DATA-04 title="Retention Schedules (TTL) and Automated Expiration" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=operations profile=all}
All data assets MUST define an explicit retention period (TTL) and trigger point at creation time and MUST be expired and deleted via automated lifecycle policies or scheduled jobs. Indefinite retention without statutory or audit justification MUST be prohibited.
:::

:::requirement{id=SEC-DATA-05 title="Cryptographic Erasure (Crypto-Shredding) and Erasure Evidence" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=cloud profile=all}
Long-term stored or backed-up data classified as `CONFIDENTIAL` or higher MUST apply per-tenant or per-dataset cryptographic key isolation, execute cryptographic erasure upon retention expiry or deletion request, and record non-PII erasure evidence in the audit log.
:::

:::requirement{id=SEC-DATA-06 title="Automated Cloud Resource Inventory Reconciliation" level=SHOULD status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=governance profile=cloud}
Systems SHOULD implement automated reconciliation between cloud buckets, databases, secrets, and log stores and the information asset inventory to detect and report unregistered resources (shadow data) and resources missing mandatory labels.
:::

## 2.6 Reference Implementation (Sorane Stack)

:::informative[Reference Implementation (Non-Normative): Data Management Controls in the Sorane Stack]
The table below illustrates concrete implementations satisfying the normative requirements of this chapter:

| Requirement | General Architectural Approach | Sorane Stack Reference Implementation |
| --- | --- | --- |
| `SEC-DATA-01` Data Minimization | Zero server retention via client-local execution | Wasm inspection in `sorane-xml` / `sorane-pdf` (`connect-src 'none'`; documents are never uploaded) |
| `SEC-DATA-02` Asset Inventory | Machine-readable schema validation of registries | `table-schema`, `dcat`, and `dpia` fences in `sorane-mark` with `spec-ir.json` extraction |
| `SEC-DATA-03` Classification & TLP | Document metadata with automated build-time filtering | `classification` (TLP 2.0 banners), `watermark`, and build-time stripping of `:::internal-only` and `[redacted:]` in `sorane-mark` |
| `SEC-DATA-04` Retention & Expiry | Creation-time TTL enforcement and automated disposal | Automated TTL expiration of delivery attachments in `soraneSend` and static artifact generation management in `sorane-sites` |
| `SEC-DATA-05` Crypto-Shredding | Key isolation and key destruction for unrecoverability | Per-item E2EE key destruction in `soraneSend` and client-side [[term:owner-vault]] in `mikaki` (invalidating ciphertext by destroying the device key) |
:::
