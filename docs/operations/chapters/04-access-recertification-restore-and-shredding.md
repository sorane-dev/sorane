---
title: Chapter 4. Access Recertification, Break-Glass Audits, Clean Restore Drills, and Crypto-Shredding
description: Operational runbook fulfilling SORANE-SEC-GL DLV-20, DLV-21, and DLV-23 for quarterly access recertification, 90-day inactive freeze, Break-Glass split-custody audits, annual clean-room immutable backup restore drills, and Crypto-Shredding with non-PII erasure receipts.
lang: en
author: Sorane Security Operations Working Group
date: "2026-12-30"
status: draft
---

# Chapter 4. Access Recertification, Break-Glass Audits, Clean Restore Drills, and Crypto-Shredding

This chapter completes the operational assurance catalog (`DLV-20`, `DLV-21`, and `DLV-23`) by defining repeatable runbooks for ongoing privilege hygiene, emergency credential custody, cyber-resilient recovery, and verifiable end-of-life data disposal.

## 4.1 Quarterly Access Recertification and 90-Day Inactive Freeze (`DLV-21`)

Under [[term:zsp-jit]], standing administrative privileges are prohibited across GitHub organizations, Cloudflare accounts, KMS/HSM consoles, and `mikaki` administration. Every calendar quarter, the IAM Owner executes the following recertification runbook:

1. **Enumerate All Principals & Grants**: Export complete membership and role rosters from `mikaki`, GitHub (`sorane-dev`), Cloudflare, and cloud KMS/IAM policies, plus active [[term:zsp-jit]] elevation policies (verifying maximum elevation `<= {{jit_session_max_hours}}` hours and idle timeout `<= {{jit_idle_timeout_minutes}}` minutes).
2. **Enforce 90-Day Inactive Account Freeze**: Automatically identify and suspend every human or service identity with zero authenticated activity for **>= {{inactive_account_days}} calendar days**. Reactivation requires fresh identity re-verification and manager/owner approval.
3. **Verify JML & Offboarding Completeness**: Reconcile active rosters against maintainer and contractor registries to confirm all role transfers revoked prior privileges and all offboarded identities were revoked same-day (within **{{offboarding_emergency_minutes}} minutes** for emergency revocations).
4. **Audit Exception Waivers and Dead APIs**: Verify every open security waiver is within its **{{exception_max_days}}-day** maximum expiry with a valid MFA signature, and verify any Dead APIs flagged over the quarter were decommissioned (`410 Gone` or removed) within **{{dead_api_days}} calendar days**.
5. **Manager Sign-Off & Archival (`DLV-21`)**: Accountable role owners explicitly attest (`retain` or `revoke`) every privileged entitlement using phishing-resistant MFA; revoke any uncertified entitlement within 24 hours; export the signed JSON/PDF recertification record to WORM storage for **{{retention_audit_log_years}} years**.

## 4.2 Break-Glass Split-Custody Audit and Post-Use Rotation (`DLV-21`)

[[term:break-glass]] accounts exist solely to recover control planes if primary IdP (`mikaki`) or federated OIDC authentication fails catastrophically.

### Quarterly Custody Inspection

- Confirm each Break-Glass credential uses **two-person split custody** (separate physical hardware FIDO2 security keys or sealed Shamir/split recovery shards stored in tamper-evident containers held by two distinct custodians).
- Verify zero routine sign-ins occurred outside authorized exercises, confirm automated P0 alerting triggers on any authentication attempt, and record container seal IDs and custodian attestations inside the quarterly `DLV-21` report.

### Post-Activation Forensic Audit (Within {{break_glass_audit_hours}} Hours)

1. Immediately upon Break-Glass activation, capture the triggering incident ticket and stream all Break-Glass session actions to the isolated WORM audit store.
2. Restore normal federated Passkey/OIDC authentication as quickly as possible and terminate the Break-Glass session.
3. Within **{{break_glass_audit_hours}} hours**, conduct an independent forensic review of every executed command, rotate and re-seal all Break-Glass credentials/keys under fresh two-person custody, and archive the signed incident and rotation record.

## 4.3 Annual Clean-Room Immutable Backup Restore and RTO Drill (`DLV-20`)

In alignment with Japan Digital Agency DS-220 and NIST CSF 2.0 Recover, critical services (`mikaki`, `send` relay metadata/config, `sites` publishing configs, and WORM audit/provenance indexes) maintain **immutable (WORM / Object Lock) backups** in an isolated region and separate administrative account that production operators can neither delete nor decrypt unilaterally.

### Annual Clean-Room Restore Drill Runbook

1. **Define Target RPO / RTO**: Validate documented RPO and RTO targets per Tier 1/Tier 2 service prior to the exercise.
2. **Provision Isolated Clean-Room Target**: Instantiate a fresh, network-isolated staging environment from version-controlled IaC (after passing static IaC checks `DLV-11`) with zero connectivity to production traffic or production credentials.
3. **Execute Timed Restoration**: Start the UTC drill clock, restore immutable backup snapshots and infrastructure state into the clean-room target, and verify cryptographic checksums of restored artifacts and configurations.
4. **Validate Functional Integrity**: Execute smoke tests, schema checks, and synthetic end-to-end transactions (never injecting production PII) to prove service operability.
5. **Measure RTO and Archive (`DLV-20`)**: Stop the clock, compare empirical restoration time against target RTO, file mandatory remediation tickets for any gap, tear down the clean-room environment, and archive the signed Markdown/PDF Restore Drill Report (`DLV-20`) for **{{retention_audit_log_years}} years**.

Figure 4.1 maps the operational loop linking quarterly access/Break-Glass audits, annual clean-room recovery drills, and verifiable cryptographic erasure.

```d2 alt="Operational governance diagram showing three parallel assurance tracks feeding a three-year WORM audit store: Track 1 runs quarterly access recertification, 90-day inactive freezes, and Break-Glass split-custody audits producing DLV-21; Track 2 restores cross-account immutable backups into an isolated clean room annually to measure empirical RTO for DLV-20; Track 3 executes TTL or deletion-triggered Crypto-Shredding by destroying per-dataset DEKs in KMS/HSM and emitting non-PII erasure receipts for DLV-23" caption="Figure 4.1 Access Recertification, Clean-Room Immutable Restore, and Cryptographic Erasure Governance Flow"
direction: right

t1: "Track 1: Access & Break-Glass\nQuarterly Recertification\n90d Freeze & Split-Custody Audit\n[DLV-21]"
t2: "Track 2: Clean-Room Restore\nSeparate-Account WORM Backups\nAnnual Isolated RTO Drill\n[DLV-20]"
t3: "Track 3: Crypto-Shredding\nTTL Expiry / Erasure Request\nDelete Payload + Destroy DEK\n[DLV-23]"
worm: "WORM Audit & Evidence Store\nSeparate Privilege Domain\nUTC Synced, 3-Year Retention" { shape: cylinder }

t1 -> worm: "Signed Recert & Custody Log"
t2 -> worm: "Measured RTO/RPO Report"
t3 -> worm: "Non-PII Erasure Receipt"
```

## 4.4 Cryptographic Erasure (Crypto-Shredding) and Non-PII Erasure Receipts (`DLV-23`)

Because encrypted records may reside across distributed object storage, edge replicas, and immutable backups, Sorane enforces **[[term:crypto-shredding]]** aligned with NIST SP 800-88 Rev. 1 as the authoritative disposal method for `CONFIDENTIAL` and `RESTRICTED` data.

### Key Isolation Prerequisites

- Every tenant, user vault (`mikaki` Owner Vault), or transient encrypted delivery payload (`send` relay, max **{{retention_relay_days}} days** TTL) uses a dedicated **Data Encryption Key (DEK)** wrapped under a KMS/HSM Key Encryption Key (KEK) or client-side Passkey-derived key.
- Ephemeral sessions (**{{retention_session_hours}} hours**) and AI isolated forks (**{{retention_fork_hours}} hours**) are excluded from persistent backups entirely and purged automatically on expiry.

### Erasure Execution and Verification Procedure

1. **Trigger & SLA Intake**: Trigger erasure automatically upon TTL expiration (`SEC-DATA-04`) or upon receipt of a verified user erasure / decommissioning request (fulfilling right-to-erasure requests within **{{erasure_sla_days}} calendar days**).
2. **Logical Payload & Cache Purge**: Delete primary ciphertext objects, invalidate CDN/edge caches, and remove any derived search/RAG index entries.
3. **DEK Destruction (Crypto-Shredding)**: Execute verified zeroization and destruction of the target DEK (and all replicated key versions) inside Cloud KMS / HSM (or confirm client key destruction for client-held vaults). Once the DEK is destroyed, all historical replicas and immutable backups containing that ciphertext become cryptographically unrecoverable.
4. **Emit Non-PII Erasure Receipt (`DLV-23`)**: Record an immutable, **strictly PII-free** erasure proof in JSON/PDF format inside the WORM audit store (and issue a Data Return / Disposal Certificate upon tenant offboarding or system decommissioning):

```json title="Non-PII Cryptographic Erasure Receipt Schema (DLV-23)"
{
  "schema": "sorane.erasure-receipt.v1",
  "receipt_id": "ERS-2026-12-30-0001",
  "asset_id": "AST-002",
  "data_class": "CONFIDENTIAL",
  "erasure_method": "crypto_shredding",
  "destroyed_key_id": "kms://asia-northeast1/keys/dek-relay-20261223-9f2a",
  "trigger": "ttl_expiry",
  "payload_purged_at_utc": "2026-12-30T00:05:11Z",
  "dek_destroyed_at_utc": "2026-12-30T00:05:14Z",
  "cache_and_index_verified": true,
  "approver_role": "service_owner_automated_policy",
  "receipt_sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
}
```

## 4.5 Deliverables Traceability Matrix (`DLV-14` through `DLV-23`)

| Deliverable | `SORANE-OPS` Chapter | Governing `OPS-*` Requirements | Parent `SORANE-SEC-GL` Basis |
| --- | --- | --- | --- |
| `DLV-14` (SBOM) | Chapter 3 | `OPS-REL-03`, `OPS-GOV-01` | `SEC-SC-05`, `SEC-GOV-06` |
| `DLV-15` (CBOM & PQC Failover) | Chapters 2, 3 | `OPS-CRYPTO-02`, `OPS-CRYPTO-03`, `OPS-REL-03` | `SEC-PQC-03`, `SEC-PQC-04`, `SEC-SC-05` |
| `DLV-16` (AI BOM / ML-BOM) | Chapter 3 | `OPS-REL-03`, `OPS-GOV-01` | `SEC-SC-05`, `SEC-GOV-06` |
| `DLV-17` (SLSA v1.1 Build L3) | Chapter 3 | `OPS-REL-02`, `OPS-REL-05` | `SEC-SC-01`, `SEC-SYS-02` |
| `DLV-18` (Checksums & PQC Sigs) | Chapter 3 | `OPS-REL-01`, `OPS-REL-04` | `SEC-SYS-08`, `SEC-SC-02` |
| `DLV-19` (VEX & Trust Anchors) | Chapters 1, 2 | `OPS-IR-04`, `OPS-CRYPTO-04` | `SEC-REM-04`, `SEC-PQC-05` |
| `DLV-20` (Restore & RTO Drill) | Chapter 4 | `OPS-RES-01`, `OPS-GOV-01` | `SEC-SYS-14`, `SEC-GOV-06` |
| `DLV-21` (Recert & Break-Glass) | Chapter 4 | `OPS-ACC-01`, `OPS-GOV-01` | `SEC-SYS-10`, `SEC-GOV-06` |
| `DLV-22` (Incident & 42m Drill) | Chapter 1 | `OPS-IR-01`..`06` | `SEC-REM-01`, `SEC-REM-02`, `SEC-REM-04`, `SEC-REM-07`, `SEC-AI-04`, `SEC-GOV-04` |
| `DLV-23` (Crypto-Shred Receipt) | Chapter 4 | `OPS-SHRED-01`, `OPS-GOV-01` | `SEC-DATA-05`, `SEC-GOV-06` |

## 4.6 Chapter 4 Normative Requirements

:::requirement{id=OPS-ACC-01 title="Quarterly Access Recertification, 90-Day Inactive Freeze, and Split-Custody Break-Glass Audits" level=MUST status=active basis=SEC-SYS-10 since=2026.12 component=iam profile=all}
IAM owners MUST perform quarterly access recertification with MFA-authenticated owner attestation, automatically suspend accounts inactive for {{inactive_account_days}} days, enforce emergency offboarding within {{offboarding_emergency_minutes}} minutes, inspect two-person split-custody Break-Glass accounts quarterly, and complete forensic audit plus credential rotation within {{break_glass_audit_hours}} hours of any Break-Glass use (`DLV-21`).
:::

:::requirement{id=OPS-RES-01 title="Annual Clean-Room Immutable Backup Restore Drill and Empirical RTO Verification" level=MUST status=active basis=SEC-SYS-14 since=2026.12 component=operations profile=cloud}
SRE MUST maintain cross-region, separate-account immutable (WORM) backups for critical services and execute an annual clean-room restoration drill measuring actual recovery time against documented RTO/RPO targets without exposing production PII (`DLV-20`).
:::

:::requirement{id=OPS-SHRED-01 title="Cryptographic Erasure (DEK Destruction) and Non-PII Erasure Receipt Issuance" level=MUST status=active basis=SEC-DATA-05 since=2026.12 component=operations profile=all}
Upon TTL expiration, decommissioning, or verified deletion request (within {{erasure_sla_days}} days SLA), operators MUST purge primary payloads and derived caches/indexes, destroy the corresponding per-tenant or per-dataset DEK in KMS/HSM so backups become unrecoverable, and archive a strictly non-PII erasure receipt (`DLV-23`) in WORM storage.
:::

:::requirement{id=OPS-GOV-01 title="Three-Year WORM Preservation of Operational Assurance Deliverables (DLV-14..DLV-23)" level=MUST status=active basis=SEC-GOV-06 since=2026.12 component=governance profile=all}
All operational and release assurance deliverables (`DLV-14` through `DLV-23`) MUST be stamped with classification and TLP 2.0 labels, generated in their mandated machine-readable formats, and preserved in tamper-evident WORM storage for at least {{retention_audit_log_years}} years.
:::
