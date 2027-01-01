---
title: Chapter 2. Data Lifecycle, Privacy, and Multi-Tenant Architecture
description: How over-retention amplifies minor bugs into catastrophic breaches, when local-first (Zero-Upload) works and where its trade-offs lie, enforcing TLP 2.0 classification and TTL policies in code, practical realities of crypto-shredding (search indexes, caches, audit logs), and choosing between Pool+RLS, Bridge, and Silo multi-tenancy.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 2. Data Lifecycle, Privacy, and Multi-Tenant Architecture

:::lead
Even the strongest authentication and firewalls cannot save a design that **dumps five years of unclassified customer plaintext into one shared bucket.** A single missing predicate turns a routine bug into an existential breach. This chapter walks end to end through not holding data at all, enforcing classification and retention in code, navigating the real-world traps of [[term:crypto-shredding]], and designing resilient [multi-tenant isolation]{.index term="multi-tenant isolation" sort="multi-tenant isolation"}.
:::

## 2.1 Incident Scenario: How Two Years of "Helpful" Features Primed a Total Breach

A growing B2B SaaS started cleanly with ten customers and a pragmatic architecture: one shared PostgreSQL database, a `tenant_id` column on every table, and `WHERE tenant_id = ?` in application queries. "Cloud disk encryption is enabled and we're small—this is plenty," the team reasoned.

Over the next two years, reasonable customer and sales requests stacked up one small change at a time. To power instant search across contracts and quotes, the team synced full document plaintext into Elasticsearch. To guard against operational mistakes, daily backup retention grew to 90 days. To preserve foreign keys when customers churned, deletions switched to soft deletes (`deleted_at`). And hoping to train analytics or AI summarization later, the team postponed hard-deleting churned tenants' data indefinitely.

Then came a rushed feature: "Export quotes to CSV." A developer asked an AI assistant to scaffold the endpoint based on an existing query, verified that their own test account downloaded a valid CSV, and shipped it. Inside one subquery, `WHERE tenant_id = ?` was missing—a classic [[term:idor]] letting callers export other companies' quotes.

What escalated that one-line bug from an isolated defect into a company-threatening breach was the previous two years of data design. Because single-layer shared tables lacked [[term:defense-in-depth]], every active customer sat in the same blast radius. Worse, indefinite retention, soft deletes, search-index copies, and long-lived backups meant **five years of data belonging to churned customers who believed their records had been erased** were swept into the incident and disclosure scope.

Data security is never just a checkbox asking whether disk encryption is turned on. **Across birth, storage, replication, and destruction, your architecture must minimize, isolate, and verifiably erase data.**

## 2.2 Local-First Design: Data Minimization and Zero-Upload

As Chapter 1 emphasized, the strongest leak prevention is **never sending or persisting sensitive data on a server.** Modern browser capabilities and WebAssembly (Wasm) let endpoints execute work locally that previously demanded server uploads.

Great candidates include validating structured XML or PDF documents, verifying digital signatures locally, sanitizing/converting files, and encrypting personal vaults with keys derived from device-bound secrets ([[term:owner-vault]]). When a server stores zero payload—or better, the browser never transmits the file at all (Zero-Upload)—you dramatically shrink breach exposure, regulatory scope under GDPR/CCPA and sectoral privacy laws, and deletion-request overhead.

### Honest Trade-Offs: Local-First Cannot Solve Every Workflow

Telling every architect to "keep everything on the client" would be unrealistic. Zero-Upload and end-to-end encryption (E2EE) carry clear constraints:

| Dimension | Local-First / E2EE Design | Server-Centralized Storage |
| --- | --- | --- |
| **Impact of server compromise** | Minimal—no plaintext exists on the server | All stored customer data is exposed |
| **Device loss / lost-key recovery** | If the user loses keys, **the provider often cannot recover data** | Admin recovery and re-issuance are straightforward |
| **Cross-doc search, BI & AI analytics** | Limited to data decrypted on the local device | Easy to index, aggregate, and batch-process centrally |
| **Enterprise audit & eDiscovery** | Admins may be unable to inspect plaintext contents | Controlled inspection and evidence preservation are simpler |

The pragmatic sweet spot is **splitting placement by workflow.** Run inspect-and-view operations inside client-side Wasm with zero upload, and send to the server *only* data that genuinely requires multi-user workflows or long-term retention. Whatever does land on the server must carry four mandatory controls: **TLP classification, explicit retention policy, [[term:envelope-encryption]], and tenant isolation.**

## 2.3 Enforcing TLP 2.0 Classification and Retention in Code

Many organizations maintain impressive PDF security policies declaring that "confidential data must be handled with restricted sharing." Open the codebase, however, and neither database columns nor application types know a value's sensitivity, deletion deadline, or whether it may be sent to an external LLM API. Unsurprisingly, humans and AI agents alike log sensitive payloads, send them to third-party APIs, and store them forever.

This book treats **[[term:tlp]] (TLP 2.0: `CLEAR` / `GREEN` / `AMBER` / `RED`) and retention policy (a hard TTL or an explicitly documented legal/contractual retention class)** as mandatory metadata attached at creation time. The rule is **fail-closed**: unclassified data or data lacking a retention policy cannot be written to persistent storage or transmitted to external AI APIs.

Here is how TypeScript can enforce an external AI egress gate with both static types and runtime checks:

```ts title="good/classified-egress.ts"
export type TlpLevel = "CLEAR" | "GREEN" | "AMBER" | "RED";

export interface ClassifiedPayload<T> {
  readonly tlp: TlpLevel;
  readonly expiresAtUnix: number; // Mandatory TTL on transient/outbound payloads
  readonly value: T;
}

export class ClassificationPolicyError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ClassificationPolicyError";
  }
}

/** Only TLP:CLEAR, unexpired payloads may cross to an external LLM API */
export function assertExternalAiEgressAllowed<T>(
  payload: ClassifiedPayload<T>,
  nowUnix: number,
): T {
  if (payload.expiresAtUnix <= nowUnix) {
    throw new ClassificationPolicyError("expired payload cannot be processed");
  }
  if (payload.tlp !== "CLEAR") {
    // GREEN, AMBER, RED, and any unknown value fail closed
    throw new ClassificationPolicyError(`TLP:${payload.tlp} is blocked from external AI egress`);
  }
  return payload.value;
}
```

Because `assertExternalAiEgressAllowed` is the single entry point to the outbound AI client, **neither a new hire nor an AI agent can accidentally pass a bare `string`.** Any accidental attempt to forward `AMBER` customer records fails both negative tests and runtime enforcement. Apply the exact same pattern to structured logging sinks so confidential bodies never slip into observability pipelines.

Real enterprise systems also hold accounting ledgers, contracts, and master records that cannot carry a short fixed TTL due to statutory mandates or active accounts. The goal is never forcing absurdly short TTLs onto every table—it is **eliminating unmanaged data sitting around forever.** Explicitly classify persistent records using retention categories such as `fixed_ttl` (time-bound expiry), `account_lifecycle` (deleted upon contract termination), or `statutory_hold` (documented legal basis and review date), while keeping strict `expiresAtUnix` enforcement on transient and outbound payloads.

:::{note} Practical Note: Mapping Public-Sector & Enterprise Confidentiality Tiers to TLP 2.0
Public agencies and regulated enterprises often classify assets by **impact severity** (e.g., Public / Internal Non-Sensitive / Restricted PII / Secret), whereas TLP 2.0 encodes **sharing scope**. Because the two axes are not a strict 1-to-1 bijection, document an explicit mapping table in policy and enforce **separate destination profiles** in code—keeping `TLP:CLEAR` as the fail-closed default for general external LLM endpoints while routing approved non-PII internal materials (`TLP:GREEN`) only to contractually governed, opt-out / [[term:zdr]] enterprise or private AI tenants with audit logging.
:::

:::{note} Background Note: The "Encryption at Rest Is Enough" Myth
Cloud databases and object stores usually enable encryption at rest by default, tempting engineers to assume their data is "encrypted and safe."
Disk encryption protects **only against physical theft of storage media or improper disposal.** While the application is running, the database transparently decrypts rows for authorized queries—offering virtually zero defense against **SQL injection, [[term:idor]], or stolen admin tokens.** Application-layer key separation, atomic authorization, and [data minimization]{.index term="data minimization" sort="data minimization"} are what stop real-world breaches.
:::

## 2.4 Practical Crypto-Shredding — And Its Three Real-World Traps

When a customer demands complete erasure—or when a record's TTL expires—the naive impulse is `DELETE FROM docs WHERE tenant_id = ?`. In production, however, copies scatter across read replicas, daily snapshots, PITR WAL archives, object-store version histories, and offline backups. Surgically purging one tenant's rows out of immutable historical snapshots is slow, risky, and often impractical.

Pairing **[[term:envelope-encryption]]** with **[[term:crypto-shredding]]** solves that cleanly with two layers of keys:

```d2 alt="Data lifecycle diagram showing ingestion, local-first zero-upload option, mandatory TLP and TTL classification, per-tenant DEK envelope encryption inside KMS/HSM, and crypto-shredding via DEK destruction with WORM evidence" caption="Figure 2.1 Data minimization and crypto-shredding lifecycle"
direction: right

ingest: "Data Created / Ingested"
local: "Local-First (Preferred)\nBrowser / Wasm only\nZero server upload"
classify: "When Storage Is Required\n• TLP 2.0 label mandatory\n• Retention / TTL mandatory\n• Unclassified rejected"
store: "Per-Tenant DEK Encryption\n• DB & object storage\n• Backups hold ciphertext only\n• KEK stays in KMS/HSM" { shape: cylinder }
shred: "Crypto-Shredding\n• Destroy DEK in KMS/HSM\n• All backups unrecoverable\n• Log event to WORM audit"

ingest -> local: "No server needed"
ingest -> classify: "Sharing / persistence required"
classify -> store: "Store minimum"
store -> shred: "TTL expired / erasure request"
```

Data payloads are encrypted using a dedicated **DEK (Data Encryption Key)** per tenant (or per sensitive scope). That DEK is itself wrapped by a **KEK (Key Encryption Key)** that never leaves **[[term:cloud-kms]]**. Upon erasure or TTL expiration, you do not dig through historical backups—you **securely destroy the DEK inside KMS/HSM**, instantaneously turning live tables, replicas, and every archived snapshot into mathematically unrecoverable ciphertext. Recording *who approved destroying which key ID and when* in a tamper-resistant audit log produces crisp compliance evidence.

### Three Traps Engineers Hit in Practice

Beautiful diagrams hide messy operational realities. Architects need concrete answers to three predictable traps up front:

1. **Full-text search indexes, data warehouses (DWH), and AI derived data.** Encrypting primary database columns with a DEK accomplishes nothing if plaintext gets replicated into OpenSearch, Elasticsearch, BigQuery, Snowflake, or—increasingly—into **AI memory stores, conversation histories, and [[term:rag]] derivatives (embeddings, vector indexes, and semantic caches).** **Bind the lifetime and deletion path of every derived copy to its source record**—isolate tenants into dedicated indexes/namespaces/partitions for automated drop, and require a written **deletion completion report** (key destruction or purge evidence) covering all AI derivatives upon contract termination.
2. **In-memory caches (Redis) lagging behind key destruction.** Caching decrypted DEKs or plaintext bodies lets deleted data remain readable until cache eviction. Enforce short cache TTLs and wire key-revocation events to purge the entire tenant namespace (`tenant:{id}:*`).
3. **Legal holds on audit logs.** Even after a tenant churns and its DEK is destroyed, regulations and contracts typically require keeping access audit logs for years. **Never write document bodies, names, or emails into audit logs.** Record opaque identifiers (salted/hashed IDs, key IDs, action verbs, and result codes) so erasure requests and statutory audit retention never collide.

**Key granularity and cost** also demand pragmatism. Issuing a separate Cloud KMS key for every single document across tens of millions of records quickly hits API quotas and budget ceilings. In practice, reserve **per-tenant DEKs (or envelope keys wrapped by a tenant KEK) for Tier 1 confidentiality and immediate crypto-shredding**, and pair legacy search/DWH/vector stores with **soft delete plus scheduled hard purge and index-rebuild batches carrying an explicit erasure SLA window and completion evidence.** Document your chosen granularity and SLA window in an [[term:adr]] so privacy notices stay truthful.

## 2.5 Multi-Tenant Isolation: Pool+RLS vs. Bridge vs. Silo

B2B SaaS and platform teams always face a fundamental trade-off between **safety, cost, and operational complexity** when isolating customer tenants:

| Model | Isolation Level | Strengths | Weaknesses / Traps | Best Fit |
| --- | --- | --- | --- | --- |
| **Pool (Shared DB + Shared Tables + [[term:rls]])** | Logical (row level) | Lowest cost; scales easily to thousands of tenants; single schema migration | A single misconfiguration or connection-pool leak can expose all tenants; noisy-neighbor risk | High-volume SMB SaaS (mandatory RLS + app-layer authz) |
| **Bridge (Shared DB + Per-Tenant Schema)** | Logical (schema level) | Slightly cleaner boundaries for search path and selective restores | Schema migrations, connection counts, and catalog bloat grow painful at scale | Mid-size B2B SaaS (dozens to hundreds of tenants) |
| **Silo (Per-Tenant DB / Account)** | Physical / boundary | Failure or breach in one tenant cannot spill into others; clean per-tenant keys and regions | Higher cost; demands fully automated provisioning and migrations | Enterprise, government, healthcare, and finance (Tier 1) |

The strongest real-world architecture is usually **hybrid**: serve standard tenants on Pool+RLS backed by per-tenant DEKs, and provision Silo environments (dedicated database or cloud project) for Tier 1 or regulated enterprise customers requiring hard physical separation, regional pinning, or customer-managed keys.

### The Connection-Pool Contamination Trap in PostgreSQL RLS

On a shared database, trusting application `WHERE tenant_id = ?` clauses alone is fragile. Adding database-level **[[term:rls]] (Row-Level Security)** alongside the atomic authorization predicates from Chapter 3 guarantees that even if a developer or AI omits `WHERE tenant_id = ?`, PostgreSQL refuses to return another tenant's rows.

Yet engineers routinely hit **two dangerous PostgreSQL RLS traps**:
1. Connecting as the table owner, `SUPERUSER`, or a role with `BYPASSRLS` **silently bypasses every RLS policy.**
2. Using session-scoped `SET app.tenant_id = ...` behind connection poolers like PgBouncer **leaks the previous customer's tenant ID into the next customer's pooled request.**

The setup below eliminates both traps structurally:

```sql title="good/rls-setup.sql"
-- 1. Use a non-privileged runtime role without BYPASSRLS
CREATE ROLE app_runtime NOINHERIT LOGIN PASSWORD '...';

-- 2. Enable RLS AND force it even against the table owner
ALTER TABLE documents ENABLE ROW LEVEL SECURITY;
ALTER TABLE documents FORCE ROW LEVEL SECURITY;

-- 3. Fail closed to 0 rows when app.tenant_id is empty or unset via NULLIF
CREATE POLICY documents_tenant_isolation ON documents
  USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE, DELETE ON documents TO app_runtime;
```

Always set the tenant inside a transaction using `SET LOCAL` (or `set_config(..., true)` with `is_local = true`) so the setting vanishes automatically on commit or rollback:

```sql title="good/rls-tx.sql"
BEGIN;
-- Third argument true = transaction-local (cleared before returning to pool)
SELECT set_config('app.tenant_id', $1, true);
SELECT id, title, tlp_level FROM documents WHERE id = $2;
COMMIT;
```

Your deterministic verifier must connect **as the unprivileged `app_runtime` role** in CI and prove three invariants: (a) querying with `app.tenant_id` unset returns zero rows (or raises a cast error), (b) querying/updating/deleting tenant B's ID under tenant A's context affects zero rows, and (c) inserting a row with `tenant_id = B` under tenant A's context fails the `WITH CHECK` policy. Running tests as `superuser` hides broken RLS completely.

:::{note} Operational Reality: Databases Without PostgreSQL-Style RLS
Not every stack runs PostgreSQL. If you use MySQL, SQL Server, Oracle, or NoSQL stores without identical `FORCE RLS` + transaction-local variables, establish the same boundary with three controls: (1) **ban raw queries and unwrapped DB clients via ESLint/Semgrep**, funneling every call through a repository wrapper requiring a typed `tenant_id`; (2) adopt **Bridge (separate schemas/databases)** or **tenant-prefixed NoSQL partition keys (`TENANT#<id>#...`)** where risk justifies it; and (3) **run Chapter 3's negative authorization matrix against cross-tenant reads, updates, and deletes on every CI build.**
:::

## 2.6 Design Review & Vendor Acceptance Checklist

- [ ] Is sensitive processing that can run locally (e.g., Wasm in browser) kept off the server instead of unnecessarily uploaded and stored?
- [ ] Does every stored dataset carry a **[[term:tlp]] label and retention policy (hard TTL or documented statutory/account category)**, failing closed when unclassified data hits storage or external AI APIs (with separate destination profiles where regulated internal classifications map onto approved opt-out/ZDR AI tenants)?
- [ ] On erasure, expiry, or contract termination, do **[[term:crypto-shredding]]** (for Tier 1 / per-tenant DEKs) or scheduled hard-purge batches with explicit SLA windows cover **search indexes, DWH copies, caches, and AI memory / RAG derived data (embeddings and vector indexes)** with written deletion completion reports?
- [ ] Are audit logs stripped of document bodies, PII, and secrets so statutory log retention never conflicts with erasure obligations?
- [ ] Is the multi-tenancy model (Pool+RLS / Bridge / Silo) documented in an [[term:adr]] and verified in CI using an unprivileged runtime role (including **pooled-connection reuse tests** for RLS, or mandatory tenant-scoped wrapper tests on non-PostgreSQL stacks)?

:::{tip} Design Exercise 2.1: Fix a Flawed Contract-Management SaaS
An AI assistant proposed this architecture for a multi-tenant contract SaaS: "(1) Store plaintext contracts in a shared DB—cloud disk encryption keeps them safe. (2) Sync full text to Elasticsearch for search. (3) Keep share links at `/share/:token` in plaintext inside `share_tokens`, adding expiry checks later. (4) On churn, simply set `tenants.deleted = true`." Identify **four critical flaws** using this chapter's principles, and redesign the flow with [[term:envelope-encryption]], [[term:crypto-shredding]], isolated search indexes, and hashed share tokens.
:::

## 2.7 References & Primary Standards

- NIST SP 800-88 Rev.1 (Guidelines for Media Sanitization / Cryptographic Erasure)
- NIST SP 800-57 Part 1 Rev.5 (Recommendation for Key Management)
- EU GDPR Article 5 (Data Minimization) & Article 17 (Right to Erasure)
- PostgreSQL Documentation: Row Security Policies (RLS)
