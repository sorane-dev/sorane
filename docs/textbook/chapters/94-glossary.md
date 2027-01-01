---
title: Appendix E. Glossary & Attack Quick Reference
description: Complete 106-term glossary of security architecture terms, attack techniques, protocols, and standards used throughout the book, organized in six categories in alphabetical order.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Appendix E. Glossary & Attack Quick Reference

:::lead
A quick-reference guide to all **106 key terms, attack techniques, and standards** referenced across Chapters 0–11, grouped into six categories in alphabetical order for PDF/EPUB readers and study groups.
:::

## E.1 Attacks & Vulnerabilities

| Term | Definition |
| --- | --- |
| **Agentic AI Attacks** | Multi-agent LLM workflows that chain reconnaissance, exploitation, lateral movement, and exfiltration at machine speed. |
| **Confused Deputy** | Vulnerability where a privileged intermediary executes unauthorized actions on a caller's behalf due to missing checks or blind token forwarding. |
| **CSRF** | Cross-Site Request Forgery: abusing automatically attached browser cookies to trigger unintended state-changing requests from another origin. |
| **Denial of Wallet (EDoS)** | Economic Denial of Sustainability: flooding metered cloud or expensive LLM/conversion APIs to exhaust budgets and force service shutdown. |
| **DNS Rebinding** | Returning a public IP during validation and an internal IP (e.g., 127.0.0.1) on short-TTL re-resolution to bypass SSRF checks. |
| **IDOR** | Insecure Direct Object Reference: accessing another user's or tenant's object simply by changing an identifier in the request. |
| **Mass Assignment** | Binding unvalidated client JSON straight into an ORM model, allowing attackers to overwrite internal fields such as role. |
| **Privilege Escalation** | Gaining roles, actions, or cross-tenant access beyond what was granted due to missing checks or improper token forwarding. |
| **Prompt Injection** | Attack embedding malicious instructions inside untrusted data to hijack an AI agent's objective or violate its constraints. |
| **ReDoS** | Regular Expression Denial of Service: exploiting catastrophic backtracking in regex engines to exhaust CPU. |
| **SQL Injection** | SQLi: building queries via string concatenation so untrusted data is interpreted as executable SQL. |
| **SSRF** | Server-Side Request Forgery: tricking a server into sending requests to arbitrary URLs, reaching internal networks or cloud metadata endpoints. |
| **TOCTOU** | Time-of-Check to Time-of-Use: race-condition vulnerability exploiting the gap between verifying a state or permission and acting on it. |
| **Tool Poisoning** | Embedding hidden instructions inside MCP tool descriptions or silent post-approval updates (rug pulls) to hijack agent behavior. |
| **Typosquatting** | Publishing malicious packages mimicking legitimate names—or hallucinated by AI—to trick developers and agents into installing them. |
| **XSS** | Cross-Site Scripting: untrusted input interpreted as HTML/JavaScript by a browser, enabling arbitrary script execution. |

## E.2 Authentication, Sessions, Tokens & Authorization

| Term | Definition |
| --- | --- |
| **AuthZEN** | OpenID Foundation working group standardizing the authorization protocol between PDP and PEP. |
| **Bearer Token** | Credential usable by anyone who presents it. Requires short lifetimes, least privilege, and sender-constraining (e.g., DPoP or mTLS). |
| **BFF** | Backend for Frontend: server-side proxy holding and refreshing OAuth tokens so browsers receive only HttpOnly/Secure/SameSite cookies. |
| **Break-Glass** | Dedicated emergency privileged accounts protected by split-custody hardware keys, instant alerts, 24-hour review, and key rotation. |
| **Cookie Security Attributes** | HttpOnly, Secure, SameSite, and `__Host-` prefix protections defending browser sessions against XSS theft and CSRF. |
| **Device Posture** | Zero Trust control (NIST SP 800-207 / CISA ZTMM) verifying disk encryption, OS patch level, EDR health, and device enrollment on access. |
| **DPoP** | Demonstrating Proof of Possession (RFC 9449): application-layer sender-constraining for OAuth 2.0 tokens via client-key signatures. |
| **IAL / AAL / FAL** | Three assurance dimensions defined by NIST SP 800-63-4: Identity (IAL), Authentication (AAL), and Federation (FAL) Assurance Levels. |
| **JWT** | JSON Web Token (RFC 7519): signed or encrypted claim set. JWS payloads are only Base64URL-encoded, never secret. |
| **mTLS** | Mutual TLS (RFC 8705): authenticating both server and client via X.509 certificates and binding tokens to the client certificate. |
| **OAuth 2.0 / 2.1** | Authorization framework for delegating API access safely—distinct from authentication protocols such as OIDC. |
| **OIDC** | OpenID Connect: standard authentication and federation protocol layered on OAuth 2.0, also used for secretless CI/CD identity tokens. |
| **PDP / PEP** | Authorization architecture separating the Policy Decision Point (evaluating rules) from the Policy Enforcement Point (enforcing them). |
| **PKCE** | Proof Key for Code Exchange (RFC 7636): challenge-response defense against authorization code interception; required for all OAuth 2.1 clients. |
| **RBAC / ABAC / ReBAC** | Major authorization models: Role-Based (RBAC), Attribute-Based (ABAC), and Relationship-Based (ReBAC) access control. |
| **Token Exchange** | OAuth 2.0 Token Exchange (RFC 8693): exchanging an upstream token for a short-lived, narrowly scoped, audience-bound downstream token. |
| **ZSP / JIT** | Zero Standing Privileges / Just-in-Time: eliminating permanent privileges and granting time-bound, approved elevated sessions only when needed. |

## E.3 Web, API, Secure Coding & Verification Engineering

| Term | Definition |
| --- | --- |
| **CDR** | Content Disarm & Reconstruction: statically strips dangerous active elements from files and rebuilds safe output. |
| **Contract Testing** | Validating API and event payloads automatically against machine-readable schemas (JSON Schema, OpenAPI) to prevent drift and leaks. |
| **CORS** | Cross-Origin Resource Sharing: response-header mechanism relaxing the Same-Origin Policy. Never a substitute for authorization. |
| **Dependency Injection** | Supplying authenticators, clocks, and external I/O via interfaces so production code stays bypass-free while remaining testable. |
| **Fuzzing** | Dynamic testing technique feeding mutated, extreme, or deeply nested inputs at high volume to uncover crashes, panics, and hangs. |
| **Idempotency** | Ensuring repeated requests carrying the same `Idempotency-Key` leave the system in the same state as a single execution. |
| **Property-Based Testing** | Testing invariants against hundreds or thousands of generated inputs to search for counterexamples beyond hand-picked examples. |
| **Regression Test** | Automated test locking down a discovered bug or vulnerability (failing before the fix, passing after) to prevent recurrence. |
| **Same-Origin Policy** | Browser security boundary restricting reads and DOM manipulation across documents with differing scheme, host, or port. |
| **Sans-IO** | Design pattern keeping external I/O, clocks, and randomness out of the core module and injecting them from the caller. |
| **Smoke Test** | Fast automated check run immediately after deployment to confirm core health and auth rejections and trigger rollback on failure. |
| **SRI** | Subresource Integrity: verifying cryptographic hashes (e.g., SHA-384) of external scripts and stylesheets so browsers refuse tampered assets. |
| **Strict-CSP** | Content-Security-Policy delivery model eliminating `unsafe-inline` and `unsafe-eval` using nonces or hashes. |
| **Trusted Types** | Browser API blocking raw string assignment to dangerous DOM sinks (such as `innerHTML`) unless wrapped in a validated policy type. |
| **Verifier Loop** | Closed development loop checking probabilistic AI output against deterministic verifiers and iterating to convergence. |

## E.4 Cloud, Data Lifecycle & Governance

| Term | Definition |
| --- | --- |
| **ADR** | Architecture Decision Record: concise version-controlled document capturing a key design decision, alternatives, trade-offs, and rationale. |
| **ASM / CSPM** | Attack Surface Management (external exposure discovery) and Cloud Security Posture Management (cloud misconfiguration detection). |
| **Cloud KMS / HSM** | Managed key management services and hardware security modules providing generation, rotation, audit logs, and crypto-shredding. |
| **Cloud Security Assurance** | Independent third-party assessments verifying cloud providers (e.g., ISO/IEC 27001, SOC 2 Type II, FedRAMP, EUCS). |
| **Confidential Computing** | Hardware TEEs (AMD SEV-SNP, Intel TDX) encrypting data in use and providing remote attestation of the execution environment. |
| **Crypto-Shredding** | Making encrypted data permanently unrecoverable—including in backups—by securely destroying its Data Encryption Key (DEK). |
| **CTEM / ISCM** | Continuous Threat Exposure Management and Information Security Continuous Monitoring (NIST SP 800-137). |
| **Data Minimization** | Principle of collecting, processing, and retaining only minimum required data and deleting it promptly afterward. |
| **Defense in Depth** | Layering independent controls across design, code, boundaries, and operations so failure of one layer never becomes catastrophic. |
| **Egress Control** | Allowlisting outbound network traffic from systems and build runners to block exfiltration, C2 traffic, and unauthorized downloads. |
| **IaC** | Infrastructure as Code: codifying networks, IAM, and storage so changes undergo peer review and automated policy verification. |
| **Owner Vault** | Client-side encrypted personal vault whose key derives from a device-bound secret such as WebAuthn PRF. |
| **RLS** | Row-Level Security: database-engine enforcement of per-row access policies defending against missing `WHERE` clauses. |
| **Secret Manager** | Encrypted store for API keys and DB credentials outside source code, providing audit logging, dynamic issuance, and rotation. |
| **Shared Responsibility** | Explicit matrix defining which party (cloud provider, vendor, or customer) owns security controls and evidence at each layer. |
| **SPIFFE / SPIRE** | Open standard automatically issuing cryptographic identities and short-lived certificates to workloads across clouds and containers. |
| **TLP 2.0** | Traffic Light Protocol 2.0: FIRST's four-label sharing-boundary classification (CLEAR / GREEN / AMBER / RED). |
| **Waiver** | Time-bounded exception record documenting compensating controls, named risk owner, and mandatory expiration date. |
| **Workload Identity** | Authenticating workloads via short-lived platform-issued credentials (OIDC, SPIFFE) instead of static long-lived access keys. |

## E.5 Cryptography, Crypto-Agility & Post-Quantum (PQC)

| Term | Definition |
| --- | --- |
| **AEAD** | Authenticated Encryption with Associated Data: combined confidentiality and integrity primitive (e.g., AES-256-GCM, ChaCha20-Poly1305). |
| **Blind Index** | Keyed deterministic search tag (e.g., HMAC) enabling exact-match lookups over encrypted columns with versioned dual-lookup agility. |
| **CBOM** | Cryptography Bill of Materials: CycloneDX inventory tracking cryptographic algorithms, keys, libraries, and protocols. |
| **CSPRNG** | Cryptographically Secure Pseudorandom Number Generator required for tokens, nonces, and keys (never `Math.random()`). |
| **Envelope Encryption** | Encrypting data with a Data Encryption Key (DEK) wrapped by a Key Encryption Key (KEK) inside a KMS/HSM. |
| **HNDL** | Harvest Now, Decrypt Later: intercepting and storing ciphertext today to decrypt it with future quantum computers. |
| **KDF** | Key Derivation Function: deriving safe cryptographic keys from passwords (Argon2id) or shared secrets (HKDF). |
| **KEM** | Key Encapsulation Mechanism: public-key primitive securely encapsulating and establishing a shared symmetric secret. |
| **LOTL** | List of Trusted Lists: top-level root list referencing eIDAS member-state trust lists. |
| **PQC** | Post-Quantum Cryptography: algorithms resistant to quantum cryptanalysis (NIST FIPS 203/204/205). |
| **TNFL** | Trust Now, Forge Later: long-lived signature verification risk from future quantum-enabled forgery. |
| **X-Wing** | Hybrid post-quantum KEM combining ML-KEM-768, X25519, and SHA3-256. |

## E.6 Supply Chain, AI Governance & Production Operations

| Term | Definition |
| --- | --- |
| **A2A** | Agent2Agent Protocol: interoperability protocol enabling AI agents to coordinate tasks securely via Agent Cards and auth schemas. |
| **AI BOM** | ML-BOM: machine-readable inventory documenting models, datasets, evaluation metrics, and known limitations. |
| **CISA BOD 26-04** | Binding Operational Directive 26-04: four-tier risk-based patching SLA (3-day + forensic triage / 14-day / 60-day / next refresh). |
| **CVSS** | Common Vulnerability Scoring System (0.0–10.0) measuring intrinsic technical severity—without exploitation or exposure context alone. |
| **EPSS** | Exploit Prediction Scoring System: FIRST model estimating the probability a CVE will be exploited within 30 days. |
| **FEEL Decision Table** | Friendly Enough Expression Language decision table enabling formal verification of rule overlaps, gaps, and tests. |
| **Forensic Triage** | Parallel scoping, volatile evidence preservation, and compromise assessment run alongside emergency patching for high-risk flaws. |
| **HITL** | Human-in-the-Loop: phishing-resistant human approval required before irreversible actions such as prod releases or privilege changes. |
| **Immutable Backup** | Recovery backup in an isolated account with separate keys and WORM deletion protection against ransomware and admin compromise. |
| **in-toto Provenance** | Cryptographically signed attestation format recording which commit, workflow, and dependencies produced a build artifact. |
| **Isolated Git Workspace** | Ephemeral forked Git execution environment with short-lived, auto-revoked tokens and zero prod secrets. |
| **KEV** | Known Exploited Vulnerabilities: CISA catalog of vulnerabilities confirmed to be actively exploited in the wild. |
| **Kill Switch** | Pre-engineered emergency cutoff isolating a tenant, route, API key, or agent within seconds upon compromise or runaway behavior. |
| **Kill-on-Anomaly** | Automatically revoking short-lived tokens and terminating an agent session upon anomalous loops, forbidden paths, or bad egress. |
| **MCP** | Model Context Protocol: open standard letting AI agents invoke external tools and data sources through structured schemas. |
| **PSIRT** | Product Security Incident Response Team owning vulnerability intake (`security.txt`), triage, fixes, VEX advisories, and disclosure. |
| **RAG** | Retrieval-Augmented Generation: supplying retrieved document chunks from an external knowledge base into an LLM prompt. |
| **Reproducible Builds** | Property guaranteeing bit-for-bit identical artifacts from identical sources, pinned dependencies, and build environments. |
| **RPO / RTO** | Recovery Point Objective (max tolerable data loss) and Recovery Time Objective (max tolerable downtime). |
| **SBOM** | Software Bill of Materials: machine-readable inventory of software components (CycloneDX 1.6 / SPDX). |
| **Security FinOps** | Visibility and optimization of cloud, AI token, logging, KMS, and CI security costs to sustain controls and resist billing attacks. |
| **Sigma** | Vendor-neutral YAML format for authoring, version-controlling, and testing behavioral log-detection rules across SIEMs. |
| **SLSA** | Supply-chain Levels for Software Artifacts (v1.1): framework for build provenance and artifact integrity. |
| **SSVC** | Stakeholder-Specific Vulnerability Categorization: decision tree combining exploitation, automatability, and impact to prioritize patching. |
| **VEX** | Vulnerability Exploitability eXchange: machine-readable assertion of whether a vulnerability actually affects a product. |
| **WORM** | Write Once, Read Many: tamper-resistant storage (e.g., Object Lock) blocking overwrite or deletion—even by administrators. |
| **ZDR** | Zero Data Retention: contractual and technical guarantee prohibiting external AI APIs from retaining or training on prompts/data. |
