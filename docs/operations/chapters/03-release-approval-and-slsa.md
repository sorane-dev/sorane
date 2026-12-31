---
title: Chapter 3. Release Approval, SLSA v1.1 Build L3, BOM Generation, and OIDC Trusted Publishing
description: Operational runbook fulfilling SORANE-SEC-GL DLV-14 through DLV-18 for Passkey AAL3 human release approval, SLSA v1.1 Build L3 independent provenance, CycloneDX 1.6 SBOM/CBOM/AI BOM generation, ML-DSA/SLH-DSA release signing, and OIDC Trusted Publishing.
lang: en
author: Sorane Security Operations Working Group
date: "2026-12-30"
status: draft
---

# Chapter 3. Release Approval, SLSA v1.1 Build L3, BOM Generation, and OIDC Trusted Publishing

This chapter operationalizes `{{parent_guideline_id}}` Chapter 7 and `{{parent_code_id}}` Chapter 5 to produce all five mandatory release deliverables for every stable release (`v*.*.*`):

| Deliverable ID | Artifact | Required Format | Accountable Role | WORM Retention |
| --- | --- | --- | --- | --- |
| **`DLV-14`** | Software Bill of Materials ([[term:sbom]]) | CycloneDX 1.6 JSON (`sbom.cdx.json`) | Release Engineering | {{retention_audit_log_years}} years |
| **`DLV-15`** | Cryptography Bill of Materials ([[term:cbom]]) | CycloneDX 1.6 JSON (`cbom.cdx.json`) | Crypto Owner | {{retention_audit_log_years}} years |
| **`DLV-16`** | AI BOM / ML-BOM ([[term:aibom]]) | CycloneDX 1.6 JSON (`aibom.cdx.json`) | AI Governance Lead | {{retention_audit_log_years}} years |
| **`DLV-17`** | [[term:slsa]] v1.1 Build L3 Provenance | in-toto Statement v1 JSON (`.intoto.jsonl`) | CI/CD Observer | {{retention_audit_log_years}} years |
| **`DLV-18`** | Checksums & Post-Quantum Release Signatures | `SHA256SUMS.txt`, `SHA384SUMS.txt`, `.pqc.sig.json` | Release Approver | {{retention_audit_log_years}} years |

## 3.1 Passkey AAL3 Human Release Approval and Separation of Duties

No AI agent, automated release bot, or single code author may unilaterally promote a stable tag (`v*.*.*`) to production registries or public release assets.

### Pre-Approval Verification Gate

Before triggering Passkey approval on a protected release environment, the independent **Release Approver** (distinct from the primary code author per Separation of Duties) verifies all five automated pre-flight checks:

1. **Workflow & Dependency Hygiene**: All third-party GitHub Actions pinned to 40-character commit SHAs; minimal job `permissions`; `persist-credentials: false`; no `secrets: inherit`; locked builds (`cargo build --locked`, `npm ci`); clean `cargo deny check` confirming the one-way license boundary (`MIT OR Apache-2.0` vs. downstream `AGPL-3.0-only`).
2. **Scanner Triad & SARIF Zero-Warning**: Passing checksum-pinned **Gitleaks**, **zizmor** (`--min-severity=medium`), **OSV-Scanner** (zero expired/unused advisory exceptions), and `gov-accessible --deny-warnings` SARIF reports (`DLV-10`, `DLV-11`).
3. **Automated E2E, Adversarial & Retest Closure**: Passing unattended end-to-end suites (exercising test-first HITL/IdP substitutes without production bypasses per `SEC-CODE-08`), fuzzing/regression suites (`DLV-12`), and—for initial Tier 1 launches or major authentication/architecture releases—separate real-hardware/live-IdP qualification and verified passing vulnerability retest evidence (`DLV-13`).
4. **Viewer Authenticity & SRI Gate**: For web/Wasm viewers, automated verification confirming `SHA-384` (or stronger) Subresource Integrity attributes and signed bundle manifests (`SEC-SC-06`).
5. **Passkey AAL3 Sign-Off**: Approve the protected GitHub Environment / `mikaki` release gate using a **device-bound FIDO2 hardware key (AAL3)**—the sole intentional HITL step in the routine release path. The approval event (pseudonymous approver ID, AAL3 assertion, target commit SHA, UTC timestamp) is streamed to the WORM audit store.

## 3.2 Independent SLSA v1.1 Build L3 Provenance and BOM Pipeline

Figure 3.1 details the isolated release workflow separating reproducible building, CycloneDX 1.6 BOM generation, independent Observer provenance signing, post-quantum release signing, and OIDC Trusted Publishing.

```d2 alt="Five-stage release assurance pipeline progressing from Passkey AAL3 human approval with Separation of Duties into an ephemeral locked build emitting SHA-256 and SHA-384 checksums, CycloneDX 1.6 SBOM/CBOM/AI BOM generation, an isolated Observer workflow signing SLSA v1.1 Build L3 in-toto provenance, post-quantum ML-DSA-65/87 (backup SLH-DSA) release signing with fail-closed out-of-repo key verification, and short-lived OIDC Trusted Publishing to crates.io, npm, and GitHub Releases" caption="Figure 3.1 End-to-End Release Approval, Independent SLSA L3 Attestation, PQC Signing, and OIDC Trusted Publishing Pipeline"
direction: right

approve: "1. Human Release Gate\nPasskey AAL3 + SoD\nVerify SARIF / Scanners"
build: "2. Ephemeral Locked Build\ncargo --locked / npm ci\nSHA256SUMS + SHA384SUMS"
bom: "3. CycloneDX 1.6 BOMs\nSBOM (DLV-14) + CBOM (DLV-15)\nAI BOM (DLV-16)"
slsa: "4. Isolated Observer\nSLSA v1.1 Build L3\nin-toto Provenance (DLV-17)" { shape: cylinder }
sign: "5. PQC Release Signing\nML-DSA-65/87 (Backup SLH-DSA)\nFail-Closed Pubkey Verify (DLV-18)"
pub: "6. OIDC Trusted Publish\ncrates.io / npm / GitHub\nTTL <= 30m (No Static Keys)"

approve -> build -> bom -> slsa -> sign -> pub
```

### Independent Observer Isolation (`DLV-17`)

- Build jobs run on clean, ephemeral CI runners with outbound egress restricted to allowlisted package registries and signing endpoints, stripping host paths for reproducible digests.
- **Observer Boundary**: SLSA v1.1 Build Level 3 provenance (`https://in-toto.io/Statement/v1`, `predicateType: https://slsa.dev/provenance/v1`) MUST be generated and signed by an **independent Observer workflow** (such as a SHA-pinned `slsa-framework/actions` builder or equivalent isolated Cloud Build / Binary Authorization service) running outside the build job's memory and credential boundary.
- Every provenance statement MUST record `invocationId`, `startedOn`, `finishedOn`, resolved Git commit SHA, and SHA-256 subject digests for all published archives.

### CycloneDX 1.6 SBOM, CBOM, and AI BOM Generation (`DLV-14`, `DLV-15`, `DLV-16`)

1. **SBOM (`DLV-14`)**: Generate `sbom.cdx.json` directly from locked build inputs (`Cargo.lock`, `package-lock.json`) on every stable release, covering component PURLs, exact versions, SPDX licenses, and SHA-256 digests, and attest it alongside the release archives.
2. **CBOM (`DLV-15`)**: Generate and validate `cbom.cdx.json` for all repositories containing cryptographic code or dependencies, confirming zero drift against `checkCbomSourceCoverage` and up-to-date sunset dates.
3. **AI BOM / ML-BOM (`DLV-16`)**: Whenever a release ships or updates AI models, prompt/agent profiles, or evaluation datasets (e.g., `sorane faq` evaluation corpora or remediation agent profiles), emit `aibom.cdx.json` recording model architecture/provider profile, synthetic evaluation dataset provenance (zero PII), quantitative pass-rate metrics, and documented technical limitations.

## 3.3 Post-Quantum Release Signing and OIDC Trusted Publishing

### Post-Quantum Checksum Signing (`DLV-18`)

1. Generate deterministic `SHA256SUMS.txt` and `SHA384SUMS.txt` covering all release binaries, Wasm bundles, and BOM JSON files.
2. Sign `SHA384SUMS.txt` inside an isolated signing environment or HSM using an organization- or architectural-layer-scoped **`ML-DSA-65`** or **`ML-DSA-87`** (FIPS 204) release key, producing `SHA384SUMS.txt.pqc.sig.json`. Maintain hot cutover readiness to **`SLH-DSA-SHAKE-256f`** (FIPS 205) per Chapter 2.
3. **Fail-Closed Verification Gate**: Immediately before publication, verify `SHA384SUMS.txt.pqc.sig.json` against an **independently authenticated, out-of-repository pinned public key** (never a key fetched solely from the same mutable branch). Any verification failure halts publication immediately.

### OIDC Trusted Publishing (Zero Static Registry Tokens)

- **crates.io & npm Publishing**: Authenticate publish jobs exclusively via short-lived GitHub Actions **OIDC Trusted Publishing** tokens capped at **{{workload_oidc_ttl_minutes}} minutes** and pinned to exact repository, workflow file, tag/branch, and protected environment claims. Long-lived static `CARGO_REGISTRY_TOKEN` or `NPM_TOKEN` secrets are prohibited for standard releases.
- **Consumer Offline Verification Runbook**: Every release note includes deterministic verification instructions allowing offline consumers to validate checksums (`sha384sum -c SHA384SUMS.txt`), SLSA provenance (`gh attestation verify`), CycloneDX SBOM/CBOM attestations, and the ML-DSA release signature against the pinned public key.

## 3.4 Chapter 3 Normative Requirements

:::requirement{id=OPS-REL-01 title="Passkey AAL3 Release Approval and Author/Approver Separation of Duties" level=MUST status=active basis=SEC-SYS-08 since=2026.12 component=ci-cd profile=release}
Every stable release (`v*.*.*`) MUST be authorized by a human Release Approver distinct from the code author using a device-bound FIDO2 Passkey (AAL3) after verifying zero-warning scanner, SARIF, license-boundary, and SRI gates, with the approval logged in WORM storage.
:::

:::requirement{id=OPS-REL-02 title="Independent Observer SLSA v1.1 Build L3 Provenance Attestation" level=MUST status=active basis=SEC-SC-01 since=2026.12 component=ci-cd profile=release}
Stable release artifacts MUST be built on ephemeral runners with locked dependencies and MUST carry SLSA v1.1 Build L3 in-toto provenance (`DLV-17`) signed by an independent Observer workflow outside the build job's trust boundary, recording `invocationId`, `startedOn`, and `finishedOn`.
:::

:::requirement{id=OPS-REL-03 title="CycloneDX 1.6 SBOM, CBOM, and AI BOM Generation and Archival" level=MUST status=active basis=SEC-SC-05 since=2026.12 component=ci-cd profile=release}
Every stable release MUST generate, attest, and archive for {{retention_audit_log_years}} years a CycloneDX 1.6 SBOM (`DLV-14`), a drift-verified CBOM (`DLV-15`) for cryptographic-bearing targets, and a CycloneDX 1.6 AI BOM (`DLV-16`) whenever AI models, agent profiles, or evaluation datasets are included or updated.
:::

:::requirement{id=OPS-REL-04 title="Post-Quantum Release Signing (ML-DSA-65/87, Backup SLH-DSA) with Fail-Closed Verification" level=MUST status=active basis=SEC-SC-02 since=2026.12 component=ci-cd profile=release}
Stable release checksum manifests (`SHA384SUMS.txt`) MUST be signed with `ML-DSA-65` or `ML-DSA-87` (with documented failover to `SLH-DSA-SHAKE-256f`) and verified fail-closed against an independently authenticated out-of-repository pinned public key prior to publication (`DLV-18`).
:::

:::requirement{id=OPS-REL-05 title="Short-Lived OIDC Trusted Publishing and Elimination of Static Publish Tokens" level=MUST status=active basis=SEC-SYS-02 since=2026.12 component=ci-cd profile=release}
Package publication to crates.io, npm, and GitHub Releases MUST use short-lived OIDC Trusted Publishing tokens (TTL `<= {{workload_oidc_ttl_minutes}}` minutes) bound to exact repository, workflow, ref, and protected environment claims rather than standing static API tokens.
:::
