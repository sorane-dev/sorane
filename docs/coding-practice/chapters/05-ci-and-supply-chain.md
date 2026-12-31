---
title: Chapter 5. CI/CD Hardening, Security Scanners, and Supply-Chain Practice
description: Standard GitHub Actions hardening, SHA pinning, Gitleaks/zizmor/OSV-Scanner integration, advisory exception governance, SBOM/CBOM generation, and SLSA v1.1 Build L3 release pipelines.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-30"
status: draft
---

# Chapter 5. CI/CD Hardening, Security Scanners, and Supply-Chain Practice

Every `sorane-dev` repository enforces uniform CI hygiene and supply-chain verification derived from `SORANE-SEC-GL` Chapter 7 and operationalized in `mikaki` and `send`.

## 5.1 GitHub Actions Hardening Baseline

```yaml title="Standard hardened workflow header (.github/workflows/ci.yml)"
permissions:
  contents: read

concurrency:
  group: ci-${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}

steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
    with:
      persist-credentials: false
```

1. **Full Commit SHA Pinning**: Pin every third-party GitHub Action to an immutable 40-character commit SHA with a version comment (never mutable tags like `@v4` or `@main`).
2. **Minimal Permissions & No Credential Persistence**: Declare top-level `permissions: contents: read` (elevating only on the narrow job that requires OIDC or release upload) and pass `persist-credentials: false` to `actions/checkout`.
3. **Explicit Secret Passing**: Never use `secrets: inherit` on reusable workflows; pass only explicitly named secrets required by the called job.
4. **Dependabot Cooldown**: Configure a minimum {{dependabot_cooldown_days}}-day release cooldown on automated version updates in `.github/dependabot.yml` while keeping automated security updates immediate.
5. **Locked Dependency Resolution**: Always run `cargo build/test/clippy --locked` and `npm ci` in CI so lockfiles cannot drift silently.

## 5.2 Automated Security Scanners (Gitleaks, zizmor, OSV-Scanner)

Tier 1 repositories MUST run—and Tier 2/3 repositories SHOULD adopt—the checksum-pinned security scanner triad proven in `mikaki/docs/security-ci.md`:

| Tool | Pinned Version | Enforcement Policy |
| --- | --- | --- |
| **Gitleaks** | `{{gitleaks_version}}` | Scan full reachable Git history (`--log-opts=HEAD`), `--ignore-gitleaks-allow`, `--redact=100`. Permit only exact reviewed historical fingerprints in `.gitleaksignore`; never exclude whole directories. |
| **zizmor** | `{{zizmor_version}}` | `--offline --strict-collection --min-severity=medium .github`. Block Medium/High GitHub Actions vulnerabilities (template injection, excessive permissions, secret inheritance, missing cooldowns). |
| **OSV-Scanner** | `{{osv_scanner_version}}` | Enumerate every tracked `Cargo.lock`, `package-lock.json`, and `gradle.lockfile` explicitly with `--all-packages --all-vulns`. Reject stale reports, malformed output, or incomplete lockfile coverage. |

- **Scanner Binary Integrity**: Download scanner binaries via an installer script that verifies pinned SHA-256 digests per OS/architecture and aborts on mismatch.
- **Advisory Exception Governance**: Temporary advisory exceptions MUST live in a structured file (e.g., `.github/dependency-advisory-exceptions.json`) naming one exact lockfile, package, version, advisory ID, owner, rationale, and expiry date (at most {{exception_max_days}} days). Wildcard versions, expired entries, or unused exceptions MUST fail the CI gate. `unsound` RustSec records remain actionable; only `informational = unmaintained` may be tracked as maintenance notices.

## 5.3 Release Provenance, SBOM/CBOM, and PQC Signatures

```d2 alt="Release pipeline moving from locked build and verification to CycloneDX SBOM/CBOM generation, independent SLSA v1.1 Build L3 attestation, ML-DSA release signing, and Trusted Publishing" caption="Figure 5.1 Supply-Chain Release Pipeline"
direction: right

build: "1. Locked Build & Gates\nfmt / clippy / fuzz / SARIF\nGitleaks / zizmor / OSV"
bom: "2. CycloneDX 1.6 BOMs\nSBOM + CBOM (+ AI BOM)\nCBOM Drift Verification"
slsa: "3. SLSA v1.1 Build L3\nIsolated Reproducible Build\nin-toto Provenance"
sign: "4. PQC Release Signing\nChecksums + ML-DSA-65/87\nPasskey Human Approval"
pub: "5. Trusted Publishing\ncrates.io / npm / GitHub\nCSAF 2.0 / OpenVEX"

build -> bom -> slsa -> sign -> pub
```

- **Trusted Publishing (OIDC)**: Publish Rust crates to crates.io and npm packages via short-lived GitHub Actions OIDC Trusted Publishing instead of long-lived static API tokens.
- **SBOM & CBOM**: Generate CycloneDX 1.6 [[term:sbom]] on every stable release. Cryptographic crates and Tier 1 services also generate and diff CycloneDX 1.6 [[term:cbom]] to detect unapproved algorithm drift before merge (`SEC-PQC-04`).
- **Release Signing**: Sign release checksums with organization post-quantum release keys (`ML-DSA-65`/`ML-DSA-87`, backup `SLH-DSA-SHAKE-256f`) and attach SLSA v1.1 provenance (`DLV-17`, `DLV-18`).

## 5.4 Chapter 5 Normative Requirements

:::requirement{id=CODE-CI-01 title="SHA-Pinned Actions, Minimal Permissions, and Locked Builds" level=MUST status=active basis=SEC-SC-03 since=2026.12 component=ci-cd profile=all}
All GitHub Actions workflows MUST pin external actions to full 40-character commit SHAs, declare minimal `permissions`, disable `persist-credentials`, avoid `secrets: inherit`, and execute builds with `--locked` / `npm ci`.
:::

:::requirement{id=CODE-CI-02 title="Secret, Workflow, and Lockfile Advisory Scanning with Bounded Exceptions" level=MUST status=active basis=SEC-SC-05 since=2026.12 component=ci-cd profile=all}
Tier 1 repositories MUST (and Tier 2/3 repositories SHOULD) gate merges on checksum-verified Gitleaks, zizmor (Medium+), and OSV-Scanner runs. Any advisory exception MUST specify exact lockfile, package, version, advisory ID, owner, rationale, and expiry date, failing CI upon expiry or disuse.
:::

:::requirement{id=CODE-CI-03 title="OIDC Trusted Publishing, CycloneDX BOMs, and SLSA Release Provenance" level=MUST status=active basis=SEC-SC-01 since=2026.12 component=ci-cd profile=all}
Stable releases of Sorane crates, packages, and services MUST publish via short-lived OIDC Trusted Publishing where supported, emit CycloneDX 1.6 SBOM (and CBOM for crypto-bearing targets), and produce verifiable SLSA v1.1 provenance and signed checksums.
:::
