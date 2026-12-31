---
title: Chapter 7. Software Supply Chain Security
description: Defines SLSA v1.1 Build L3, independent observer signing, reproducible builds, IaC/CI controls, CycloneDX 1.6 SBOM, CSAF 2.0 VEX, OSV, and Viewer Attestation.
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 7. Software Supply Chain Security

Because autonomous attacks increasingly target supply chain vectors such as CI/CD workflows, package registries, and backup integrations, this chapter establishes cryptographically verifiable integrity end to end across **source code → dependencies → build environment → artifact distribution → runtime loading**.

## 7.1 SLSA v1.1 Build Level 3 Release Workflow DAG

The standard release procedure mandates **[[term:slsa]] Provenance signing by an independent Observer workflow (`slsa-attester`) running outside the build job's trust boundary**. Even if the build job itself is compromised, the Observer workflow's signing keys and provenance records remain tamper-resistant. Any CI/CD platform achieving equivalent isolation—such as Google Cloud Build with Binary Authorization or GitHub Actions with Sigstore—satisfies conformance.

```github-actions preview layout=diagram alt="DAG diagram of the standard release pipeline covering SHA pinning, static auditing, reproducible builds, SBOM/CBOM generation, independent SLSA L3 provenance attestation, and post-quantum release signing" caption="Figure 7.1 Standard Release Pipeline DAG (GitHub Actions Implementation Example)"
name: SLSA L3 Release Pipeline
on:
  push:
    tags: ["v*.*.*"]
permissions:
  contents: read
jobs:
  audit_and_deny:
    runs-on: ubuntu-latest
    steps:
      - run: cargo deny check
      - run: npm run bom:check
  reproducible_build:
    runs-on: ubuntu-latest
    needs: [audit_and_deny]
    steps:
      - run: cargo build --locked --release
      - run: sha256sum dist/* > SHA256SUMS.txt
      - run: sha384sum dist/* > SHA384SUMS.txt
  slsa_observer_attest:
    runs-on: ubuntu-latest
    needs: [reproducible_build]
    steps:
      - run: echo "Isolated slsa-framework/actions Build L3 provenance"
  pqc_release_sign:
    runs-on: ubuntu-latest
    needs: [slsa_observer_attest]
    steps:
      - run: node scripts/release-pqc-sign.mjs sign --in SHA384SUMS.txt
  publish_release:
    runs-on: ubuntu-latest
    needs: [pqc_release_sign]
    steps:
      - run: echo "Publish verified archives, SBOM, CBOM, VEX, and attestations"
```

## 7.2 Build Provenance (SLSA v1.1 / in-toto Statement v1)

Build metadata (`invocationId`, `startedOn`, and `finishedOn`) is mandatory so that post-hoc audits and incident investigations can uniquely trace which commit produced a given artifact and at what exact time.

```slsa preview
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {
      "name": "app-cli-linux-x86_64.tar.gz",
      "digest": {
        "sha256": "a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0"
      }
    }
  ],
  "predicateType": "https://slsa.dev/provenance/v1",
  "predicate": {
    "buildDefinition": {
      "buildType": "https://actions.github.io/buildtypes/workflow/v1",
      "resolvedDependencies": [
        {
          "uri": "git+https://github.com/example-org/app@refs/tags/v2026.12.0",
          "digest": { "gitCommit": "2061bdc000000000000000000000000000000000" }
        }
      ]
    },
    "runDetails": {
      "builder": {
        "id": "https://github.com/slsa-framework/github-actions-builder"
      },
      "metadata": {
        "invocationId": "https://github.com/example-org/app/actions/runs/20261230001",
        "startedOn": "2026-12-30T01:00:00Z",
        "finishedOn": "2026-12-30T01:08:42Z"
      }
    }
  }
}
```

### Consumer Artifact Verification Commands

```sh title="Release Archive, Provenance, and ML-DSA-87 Signature Verification Procedure (Example)"
# 1. Verify SHA-384 checksums
sha384sum -c SHA384SUMS.txt

# 2. Verify SLSA Build Provenance and CycloneDX 1.6 SBOM/CBOM attestations
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --signer-workflow example-org/app/.github/workflows/release.yml
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --predicate-type https://cyclonedx.org/bom

# 3. Verify ML-DSA-87 release signature against an independently authenticated public key
node scripts/release-pqc-sign.mjs verify \
  --in SHA384SUMS.txt \
  --sig SHA384SUMS.txt.pqc.sig.json \
  --pubkey-file "$TRUSTED_SIGNER_JWK"
```

## 7.3 Dependency, License Boundary, and Viewer Attestation Controls

| Control Domain | Enforcement Mechanism | Verification Command / Mechanism |
| --- | --- | --- |
| CI plugin tamper prevention | Pin all third-party Actions and build steps to 40-character commit SHAs or image digests | CI policy check + Dependabot / Renovate |
| Dependency locking | Strict lockfile match for `Cargo.lock`, `package-lock.json`, etc. | `cargo build --locked` / `npm ci` |
| Vulnerability & license audit | Block known CVEs, enforce allowlisted licenses, and prevent strong-copyleft backflow into core layers | `cargo deny check` + OSV lookup |
| Reproducible builds | Strip host path mappings and enforce deterministic timestamps | Host-path leak check + `SHA256SUMS.txt` |
| Viewer authenticity verification | SHA-384 SRI + Ed25519 / ML-DSA signed manifest | Pre-handoff verification gate |
| Release signing | Mandatory ML-DSA-87 public key pinning on stable tags (block publication on mismatch) | `SHA384SUMS.txt.pqc.sig.json` |

### 7.3.1 CI/CD Runner Isolation, Static IaC Analysis, and Test Data Controls (DS-202 Alignment)

In alignment with Japan Digital Agency **DS-202**, organizations prevent compromise, misconfiguration, and data leakage within CI/CD pipelines themselves.

- **Static IaC Security Analysis**: Infrastructure-as-Code definitions—including Terraform, Kubernetes manifests, and Dockerfiles—MUST pass automated pre-merge policy checks blocking public storage exposures, excessive IAM permissions, and disabled encryption.
- **CI Runner Egress Restrictions**: Outbound traffic from build and deployment runners is restricted to allowlisted destinations such as package registries and signing services, cutting off exfiltration paths in the event of runner compromise.
- **Prohibition of Production Personal Data in Test Environments**: Production personal data and confidential records MUST NOT be copied into development, testing, or CI environments; only synthetic data or irreversibly anonymized datasets may be used.

:::informative[CI Reuse and Signing Key Consolidation in Multi-Repository Operations]
When operating many repositories, organizations are encouraged to consolidate static analysis, secret scanning, dependency/license auditing, [[term:slsa]] provenance generation, and post-quantum release signing into **organization-wide reusable workflows** (referenced by pinned 40-character commit SHAs) to curb configuration drift and maintenance overhead. Similarly, rather than provisioning and scattering separate post-quantum release signing keys per repository, maintaining a **limited set of signing keys scoped at the organization or architectural-layer (core/service) level** inside an isolated environment or HSM—while distributing pinned verification public keys—achieves both high key-custody assurance and straightforward consumer verification.
:::

## 7.4 Vulnerability Information Distribution (OSV 1.6.0 & OASIS CSAF 2.0 VEX)

When a vulnerability is reported in a dependent library, publishing machine-readable [[term:vex]] statements (CSAF 2.0 / OpenVEX) promptly for configurations in which the vulnerable function is unreachable reduces unnecessary emergency response overhead and false positives for downstream consumers. The diagram below depicts the end-to-end supply chain cycle from build provenance and SBOM/CBOM publication through consumer verification to vulnerability intake and disclosure via `security.txt`, OSV, and CSAF VEX.

```d2 alt="End-to-end supply chain security cycle showing isolated CI reproducible builds generating SLSA L3 provenance, SBOM, CBOM, and post-quantum signatures, offline consumer verification, and vulnerability intake and distribution via security.txt, OSV, and CSAF VEX" caption="Figure 7.2 Supply Chain Provenance Verification & Vulnerability Distribution (OSV / CSAF VEX) Cycle"
direction: right

ci: "1. Isolated CI Reproducible Build\nSHA pinning & IaC checks\nEgress allowlist"
attest: "2. Independent Observer Signing\nSLSA L3 Provenance\nSBOM / CBOM / PQC signature" { shape: cylinder }
verify: "3. Offline Consumer Verification\nChecksum & SLSA check\nPinned public key verify"
vex: "4. Vulnerability Intake & VEX\nsecurity.txt & OSV 1.6\nCSAF 2.0 VEX distribution"

ci -> attest: "Build evidence"
attest -> verify: "Verified adoption"
verify -> vex: "Report & query"
vex -> ci: "Trigger remediation"
```

### OSV 1.6.0 Vulnerability Advisory Example

```osv preview
{
  "schema_version": "1.6.0",
  "id": "GHSA-2026-secstd-example",
  "modified": "2026-12-28T00:00:00Z",
  "published": "2026-12-27T00:00:00Z",
  "summary": "Synthetic bounded recursion example in optional decoder",
  "aliases": ["CVE-2026-99901"],
  "severity": [
    { "type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H" }
  ],
  "affected": [
    {
      "package": {
        "ecosystem": "crates.io",
        "name": "example-decoder",
        "purl": "pkg:cargo/example-decoder"
      },
      "ranges": [
        { "type": "SEMVER", "events": [{ "introduced": "0.1.0" }, { "fixed": "0.3.1" }] }
      ]
    }
  ]
}
```

### OASIS CSAF 2.0 VEX Advisory Example

```csaf preview
{
  "document": {
    "category": "csaf_vex",
    "csaf_version": "2.0",
    "title": "Dependent Crate Impact Assessment (Synthetic Example)",
    "publisher": { "category": "vendor", "name": "Example Security Team" },
    "tracking": {
      "id": "SEC-SA-2026-EX01",
      "status": "final",
      "version": "1",
      "current_release_date": "2026-12-28T00:00:00Z"
    }
  },
  "product_tree": {
    "full_product_names": [
      { "product_id": "XML-PARSER-130", "name": "example-xml-parser 1.3.0" }
    ]
  },
  "vulnerabilities": [
    {
      "cve": "CVE-2026-99901",
      "product_status": { "known_not_affected": ["XML-PARSER-130"] },
      "flags": [
        { "label": "vulnerable_code_not_in_execute_path", "product_ids": ["XML-PARSER-130"] }
      ]
    }
  ]
}
```

## 7.5 Vulnerability Disclosure Contact (RFC 9116 `security.txt`)

Every public domain serves an RFC 9116 file over HTTPS at `/.well-known/security.txt` containing an expiration timestamp, canonical URL, and security contact channels.

```security-txt preview
Contact: https://github.com/example-org/app/security/advisories/new
Contact: mailto:security@example.org
Canonical: https://example.org/.well-known/security.txt
Policy: https://example.org/security/
Preferred-Languages: en, ja
Expires: 2027-12-31T23:59:59Z
```

## 7.6 Chapter 7 Normative Requirements

:::requirement{id=SEC-SC-01 title="SLSA v1.1 Build L3 Independent Provenance Attestation" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=release}
Every stable release (`v*.*.*`) MUST be built on ephemeral runners and MUST include [[term:slsa]] v1.1 Build Level 3 provenance evidence generated by an independent Observer workflow operating outside the build job's trust boundary.
:::

:::requirement{id=SEC-SC-02 title="Post-Quantum Release Signature Verification" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=release}
Checksum manifests for stable releases MUST be accompanied by a post-quantum signature verifiable against an independently authenticated out-of-repository public key (see Appendix B for the current recommended profile), and the publication job MUST halt automatically upon any verification mismatch.
:::

:::requirement{id=SEC-SC-03 title="40-Character SHA Pinning and Least Privilege for CI Dependencies" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=ci-cd profile=all}
All third-party Actions, containers, and scripts within CI/CD pipelines MUST be pinned to full 40-character commit SHAs or SHA-256 digests, and workflow- and job-level permissions MUST be constrained to least privilege (read-only by default).
:::

:::requirement{id=SEC-SC-04 title="Locked Builds and License Boundary Enforcement" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
CI builds MUST enforce exact lockfile consistency (such as `--locked` or `npm ci`), and automated audit tooling MUST block known vulnerabilities, incompatible licenses, and isolated license categories (such as strong copyleft) from entering core layers.
:::

:::requirement{id=SEC-SC-05 title="SBOM/CBOM Attestation and 72-Hour VEX Publication" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=ci-cd profile=release}
All release artifacts MUST carry CycloneDX 1.6 [[term:sbom]] and [[term:cbom]] attestations, and a CSAF 2.0 [[term:vex]] or OpenVEX document assessing impact MUST be published within {{cra_vuln_report_hours}} hours of notification of a critical dependency vulnerability.
:::

:::requirement{id=SEC-SC-06 title="Viewer Authenticity and Pre-Release SRI Verification Gate" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=viewer profile=web}
Distributed public-document viewers and Wasm bundles MUST carry Subresource Integrity (SRI) attributes and signed manifests (see Appendix B for required cryptographic strength), and MUST pass an automated pre-distribution authenticity verification gate.
:::

:::requirement{id=SEC-SC-07 title="Static IaC Analysis, CI Egress Restrictions, and Prohibition of Production PII" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=ci-cd profile=all}
IaC configuration changes MUST undergo static security analysis prior to merge, and CI runner outbound network traffic MUST be restricted to required allowlisted destinations. Copying production personal data or confidential records into development, testing, or CI environments MUST be prohibited.
:::

## 7.7 Implementation Example (Sorane Stack)

:::informative[Implementation Example (Informative): Sorane Stack Supply Chain Controls]
- Independent Observer provenance signing and ML-DSA-87 release signing pioneered in `soraneSend` are being rolled out as the stack-wide standard.
- `cargo deny check` enforces the strictly one-way dependency boundary between Layer 0–2 (`MIT OR Apache-2.0`) and the downstream `sorane-dev/docs` (`AGPL-3.0-only`).
- `sorane verify-viewer` pre-verifies the authenticity and SRI integrity of viewer Wasm bundles prior to distribution.
:::
