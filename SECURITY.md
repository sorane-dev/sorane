# Security Policy

## Supported Versions

Security fixes and governance updates are maintained on `main` and follow `SORANE-SEC-GL` (`docs/security/`).

## Reporting a Vulnerability

**Do not open public GitHub issues for suspected security vulnerabilities.**

Report vulnerabilities privately via:

- **GitHub Security Advisories (preferred):** <https://github.com/sorane-dev/sorane/security/advisories/new>
- **Direct contact:** `security@sorane.dev` (`https://sorane.dev/.well-known/security.txt`)

Please include affected crate/script (`sorane-cli`, `sorane-mcp`, `sorane-workspace`, or security workflow tooling), commit/version, reproduction steps, and expected security boundary.

## Response & Disclosure Timeline

- Acknowledgement target: **3 business days**.
- Actively exploited vulnerabilities follow the Sorane EU CRA runbook ([`docs/security/governance/vex-and-cra-runbook.md`](docs/security/governance/vex-and-cra-runbook.md)): **24h** early warning / **72h** vulnerability notification / **14d** final report with CSAF 2.0 / OpenVEX publication.

## Governance & Supply Chain Assets

- Normative standard: `SORANE-SEC-GL` ([`docs/security/spec-suite.toml`](docs/security/spec-suite.toml))
- AI BOM: [`docs/security/aibom.cdx.json`](docs/security/aibom.cdx.json)
- Asset/API/Waiver ledgers: [`docs/security/governance/`](docs/security/governance/)
- OPA Rego / Cedar / Sigma policy bundles: [`docs/security/policies/`](docs/security/policies/)
- Reusable security and SLSA Build L3 + PQC dual-key release workflows: `.github/workflows/reusable-*.yml`
