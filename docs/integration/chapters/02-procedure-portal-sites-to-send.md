---
title: Chapter 2. End-to-End ADR-0003 Procedure Portal and AI FAQ Pipeline (sites to send)
description: Layer 1 cross-service integration guide implementing ADR-0003 from sites OKF authoring and scheduled rebuilds through unsigned OKFC and .well-known/sorane-portal.json to send organizer signing, /app/guide/ interactive forms, E2EE submission, and ledger collection.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 2. End-to-End ADR-0003 Procedure Portal and AI FAQ Pipeline (`sites` to `send`)

This chapter specifies the cross-repository integration contract defined in **ADR-0003**, connecting `sorane-dev/okfc` (L0), `sorane-dev/sites` (L1), `sorane-dev/send` (L1), and `sorane-dev/sorane` (L2) to deliver continuously updated, cryptographically verified public-service FAQs and interactive end-to-end encrypted (E2EE) procedure applications without duplicating CMS or cryptographic engines.

## 2.1 Four-Layer Responsibility Split and Non-Overlap Invariants

| Layer | Repository | Owned Responsibilities | Explicitly Out of Scope |
| --- | --- | --- | --- |
| **L0** | `sorane-dev/okfc` | [[term:okfc]] Schema {{okfc_schema_version}} SQLite + FTS5 container specification, reader, search, and metadata inspection | `send` E2EE envelopes; `sites` HTML SSG |
| **L1** | `sorane-dev/sites` | `{{okf_spec_version}}` source authoring (`faq` / `procedure` / `portal`), human approval (`admin-worker`), nightly Cron & release rebuilds (`ssg-worker` / CI), unsigned `.okfc`, `data/faq.json`, `okf/registry.json`, and `/.well-known/sorane-portal.json` hosting | Organizer private signing keys; COSE envelopes; applicant PII; submission ledgers |
| **L1** | `sorane-dev/send` | Organizer [[term:did-jwk]] [[term:cose-sign1]] signing of `ProcedurePortalV1` / `SpotFormV2`, `/app/guide/` client-side verification, interactive chat-assisted form completion, Wallet / OID4VP / GitHub OAuth attribute pull, E2EE submission, ledger collection, and VC issuance | FAQ CMS authoring UI; static HTML site generation |
| **L2** | `sorane-dev/sorane` | Cross-repo ADR authority and deterministic AI FAQ curation tools (`faq_diff_sources`, `faq_lint`, `faq_eval`, `faq_propose`) over CLI and MCP | Production runtime data; organizer private keys |

Figure 2.1 depicts the complete data, approval, signing, and E2EE submission flow across the four repositories.

```d2 alt="End-to-end ADR-0003 pipeline showing primary specifications and procedure templates feeding L2 sorane CLI/MCP AI curation tools (faq_diff_sources, faq_lint, faq_eval, faq_propose with verified null), which submit isolated proposals to L1 sites admin-worker for human verification; approved content triggers ssg-worker or CI via approval webhook, nightly Cron, or release to emit unsigned Schema 1 OKFC with deterministic sorane.content_sha256 and data/faq.json; L1 send signs ProcedurePortalV1 with organizer did:jwk COSE_Sign1 and updates .well-known/sorane-portal.json with monotonic seq; finally /app/guide/ verifies signatures fail-closed, guides interactive form entry with Wallet/GitHub pull, submits X-Wing E2EE payloads to the relay, and feeds organizer decryption and ledger collection" caption="Figure 2.1 End-to-End ADR-0003 Pipeline from OKF Authoring and AI Curation to Signed Procedure Portals and E2EE Ledger Collection"
direction: right

src: "1. Primary Sources\nSpecs & .procedure.md\nGit / Artifacts"
curation: "2. L2 AI Curation\nfaq_diff_sources -> faq_lint\nfaq_eval -> faq_propose\n(verified: null)"
sites: "3. L1 sites (No Signing Keys)\nadmin-worker Human Verify\nCron / Release -> ssg-worker\nUnsigned .okfc + data/faq.json"
sign: "4. L1 send Signing Boundary\npack-procedure-portal.mjs\ndid:jwk COSE_Sign1 + seq\n.well-known/sorane-portal.json"
guide: "5. /app/guide/ Browser Client\nFail-Closed Sig & Hash Check\nInteractive Form + Wallet Pull\nX-Wing / ML-KEM-1024 E2EE"
ledger: "6. Relay & Organizer Ledger\nCiphertext Relay (<= 7d TTL)\nOrganizer Decrypt & VC Issue" { shape: cylinder }

src -> curation -> sites -> sign -> guide -> ledger
```

## 2.2 AI FAQ Curation and Human Verification Gate

`sorane-dev/sorane` exposes four deterministic curation tools over both CLI (`sorane faq`) and MCP (`sorane mcp`) leveraging `{{okf_spec_version}}` provenance metadata (`generated`, `verified`, `sources`, `stale_after`, `digitalSourceType`, `aiDisclosureNote`):

1. **`faq_diff_sources`**: Diffs primary Git sources (`sorane/docs/`, `SORANE-SEC-GL`, `.procedure.md` templates) to emit a structured JSON report of stale FAQs whose citations changed and newly uncovered topics.
2. **`faq_lint`**: Deterministically validates citation link liveness, version/number consistency, `related_procedure_ids` existence, length ceilings, duplicate questions, zero PII leakage, and mandatory `aiDisclosureNote`, returning actionable diagnostics for bounded AI self-correction.
3. **`faq_eval`**: Benchmarks `searchPortalFaqs` / OKFC FTS5 against a golden question corpus (`docs/faq/eval.json`) to score Top-1 / Top-3 recall and out-of-scope fallback accuracy.
4. **`faq_propose`**: Submits passing diffs exclusively to an isolated PR branch or [[term:artifacts]] proposal (`admin-worker`) with **`verified: null`**. Unverified AI drafts and `faq_lint`-failing entries MUST never enter production `.okfc` or portal builds.

Human `publisher` / `owner` reviewers authenticate via `mikaki` Passkey in `sites` `admin-worker`, inspect the structured diff and `faq_eval` score, set `verified`, and fire `publish-webhooks.ts`.

## 2.3 OKFC Schema 1 Packing and Three Rebuild Triggers

`sites` (`@sorane/okf`, `okfc-pack.ts`, `ssg-worker`) packs all three `{{okf_spec_version}}` concept types into a single Schema {{okfc_schema_version}}-compatible `.okfc` container (preserving full backward compatibility with `sorane-okfc` v0.1.0 without schema changes):

| Concept Type | `concepts.id` | `concepts.type` | `body_format` | Stored Payload |
| --- | --- | --- | --- | --- |
| **FAQ** | `faq/<slug>` | `faq` | `markdown` | FAQ Markdown + frontmatter (`keywords`, `category`, `related_procedure_ids`, `contact`, `sources`, `verified`) |
| **Procedure Schema** | `procedure/<procedure_id>` | `procedure` | `procedure-md` | `frontmatter` = `sorane.procedure.template.v1` YAML; `body` = guidance Markdown |
| **Portal Definition** | `portal/<portal_id>` | `portal` | `json` | `triage_questions`, recommendation rules, `triggers`, `eligibility`, `fallback_guidance`, `quick_prompts` |

### Deterministic Content Digest and Rebuild Triggers

- **Deterministic Digest (`sorane.content_sha256`)**: `okfc-pack` sorts `concepts` by ascending `id` and computes a canonical SHA-256 digest over `(id, type, source_hash)`, recording it in `okfc_meta`.
- **Three Identical Rebuild Triggers**:
  1. **Nightly Cron**: Evaluates `stale_after` expirations, checks source links, and rebuilds approved deltas.
  2. **Specification / Template Merge**: Rebuilds automatically whenever `sorane/docs/`, `SORANE-SEC-GL`, or `.procedure.md` templates update.
  3. **Immediate `admin-worker` Approval**: Triggered via signed `publish-webhooks.ts` upon human publisher sign-off.
- **Strict Key & PII Isolation**: `ssg-worker` and `public-worker` never hold organizer private keys and never ingest applicant PII.

## 2.4 Organizer Cryptographic Signing and Stable Discovery Pointer

Crossing from `sites` into `send` introduces an independent signing boundary (`scripts/pack-procedure-portal.mjs` running on an organizer workstation, HSM, or dedicated signing CI):

1. **Schema Validation & Compilation**: Validate every `procedure` concept inside the unsigned `.okfc` / `data/faq.json` and compile each template into `SpotFormV2`.
2. **Organizer `COSE_Sign1` Signature**: Bind `sorane.content_sha256` (and artifact `okfc_sha256`) into `ProcedurePortalV1` and sign with the organizer's [[term:did-jwk]] key using [[term:cose-sign1]].
3. **Dual Distribution Modes**:
   - **Offline Signed OKFC**: Embed `sorane.send.organizer_did`, `sorane.send.portal_id`, and `sorane.send.portal_token` inside `okfc_meta` for air-gapped or local distribution.
   - **Online High-Scale Portal**: Publish the compact `ProcedurePortalV1` manifest to the relay `/api/delivery/v1/forms/:id` (within the **{{relay_form_max_kib}} KiB** relay cap) referencing hundreds of FAQs via SHA-256-pinned `faq_pack_ref` / `okfc_pack_ref` URLs hosted on `sites`.
4. **Stable Discovery Pointer (`/.well-known/sorane-portal.json`)**: `sites` serves a signed pointer JSON containing `schema`, `organizer_did`, monotonically increasing `seq`, `portal_id`, optional `okfc_url` / `okfc_sha256`, `updated_at`, and organizer `proof`. Clients open `/app/guide/#site=<host>&owner=<keyHash>` (or legacy direct `/app/guide/#<portal_id>`) to resolve the latest verified portal automatically while rejecting rollback attacks (`seq` regression).

## 2.5 Fail-Closed Client Verification, Interactive Forms, and E2EE Ledger Collection

1. **Fail-Closed Startup**: `/app/guide/` fetches `/.well-known/sorane-portal.json`, verifies the organizer `did:jwk` proof matches `<keyHash>`, checks monotonic `seq`, fetches the referenced portal and `faq_pack_ref` / `.okfc`, and recomputes byte-exact SHA-256 / `sorane.content_sha256`. Any 1-byte mismatch halts portal startup with an explicit integrity error.
2. **Guided Concierge & Attribute Pull**: Applicants consult the verified FAQ subset, answer triage prompts, complete recommended `SpotFormV2` forms inline, and optionally pull verified attributes from `mikaki` Owner Vault, OID4VP Wallet, or GitHub OAuth directly inside the browser.
3. **E2EE Submission & Ledger Collection**: The client encrypts the filled submission locally using `X-Wing` (`ML-KEM-768 + X25519 + SHA3-256`) or `ML-KEM-1024` + `AES-256-GCM` to the organizer's pinned public key, uploads ciphertext-only envelopes to the `send` relay (maximum **{{retention_relay_days}}-day** TTL), and allows the organizer to decrypt locally into the submission ledger and optionally issue a verifiable receipt or VC.

## 2.6 Chapter 2 Normative Requirements

:::requirement{id=INT-PORTAL-01 title="Strict Key Isolation and Human Verification Gate Between sites and send" level=MUST status=active basis=SEC-SYS-03 since=2026.12 component=services profile=cloud}
`sorane-dev/sites` build and hosting workers (`ssg-worker`, `public-worker`) MUST NOT hold organizer private signing keys and MUST exclude any `faq` or `procedure` entry lacking human `verified` metadata or failing `faq_lint`.
:::

:::requirement{id=INT-PORTAL-02 title="Fail-Closed Content-Hash Pinning and Monotonic Sequence Verification" level=MUST status=active basis=SEC-PQC-02 since=2026.12 component=services profile=all}
`/app/guide/` MUST verify the organizer `did:jwk` `COSE_Sign1` signature, monotonic `seq` counter in `/.well-known/sorane-portal.json`, and byte-exact `sorane.content_sha256` / `okfc_sha256` digest of all loaded FAQ and procedure packs, refusing to render or accept submissions upon any mismatch.
:::

:::requirement{id=INT-PORTAL-03 title="Client-Side Hybrid PQC E2EE Submission and Ciphertext-Only Relay Handling" level=MUST status=active basis=SEC-ARCH-03 since=2026.12 component=services profile=cloud}
All applicant form submissions produced through `/app/guide/` MUST be encrypted client-side with Appendix B hybrid post-quantum KEM (`X-Wing` or `ML-KEM-1024`) + `AES-256-GCM` prior to transmission so `send` relays store only bounded-TTL (`<= {{retention_relay_days}}` days) ciphertext.
:::

:::requirement{id=INT-PORTAL-04 title="Zero Applicant PII in OKFC Containers and Public sites Artifacts" level=MUST status=active basis=SEC-DATA-01 since=2026.12 component=services profile=all}
Published `.okfc` archives, `data/faq.json`, `okf/registry.json`, and `/.well-known/sorane-portal.json` pointers MUST contain zero personal data; all applicant PII MUST remain confined to client memory and organizer-encrypted `send` envelopes.
:::
