# Sorane Ecosystem System Architecture (`SORANE-ARCH`)

> **Canonical Specification**: Per [ADR-0004](adr/0004-documentation-hierarchy-and-english-canonical.md), the ecosystem-wide system architecture has been promoted into the English-canonical specification suite **`SORANE-ARCH`** under [`docs/architecture/`](architecture/spec-suite.toml), subordinate to **`SORANE-SEC-GL`** (`docs/security/`) and paired with **`SORANE-CODE`** (`docs/coding-practice/`).

## Chapters

1. [Chapter 1. Ecosystem Vision, Four-Layer Topology, and Conformance Tiers](architecture/chapters/01-vision-and-layer-map.md)
2. [Chapter 2. Dependency Invariants, Licensing, and Clean-Room Boundaries](architecture/chapters/02-licensing-and-boundaries.md)
3. [Chapter 3. Cross-Repository Trust Boundaries, Data Flow, and STRIDE Threat Model (`DLV-04` / `DLV-05`)](architecture/chapters/03-trust-boundaries-and-threats.md)
4. [Chapter 4. Identity, Cryptography, PQC Placement, and Data Architecture (`DLV-07` / `DLV-08`)](architecture/chapters/04-identity-crypto-and-data.md)
5. [Chapter 5. Unified CLI, Integrated MCP, and Sorane Studio Workbench](architecture/chapters/05-workbench-cli-mcp-and-studio.md)
6. [Chapter 6. Domain Service Boundaries and Execution Roadmap](architecture/chapters/06-domain-integration-and-roadmap.md)

## Related Records

- [ADR-0001: Ecosystem Boundaries & `docs` Separation](adr/0001-ecosystem-boundaries-and-docs-separation.md)
- [ADR-0002: Phase 1B `sorane-gov` & `sorane-trust` Migration](adr/0002-phase1b-gov-and-trust-migration.md)
- [ADR-0003: OKFC Procedure Portal & AI FAQ Pipeline](adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md)
- [ADR-0004: Documentation Hierarchy & English-Canonical Policy](adr/0004-documentation-hierarchy-and-english-canonical.md)
- [`sorane-dev/docs` Migration Audit](docs-audit.md)

## Build

```bash
./scripts/build-architecture.sh dist/architecture
```
