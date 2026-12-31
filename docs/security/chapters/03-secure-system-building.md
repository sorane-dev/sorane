---
title: "Chapter 3. Secure System Building, Identity Assurance, and Operational Resilience"
description: "Defines trust boundaries, three execution modes, multi-CSP capability mapping, Strict-CSP, identity assurance (IAL/AAL/FAL), token governance, least privilege, AuthZEN/Rego/Cedar authorization, CDR, hardened containers, Confidential Computing, audit logging, CRSA, and recovery criteria."
lang: en
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 3. Secure System Building, Identity Assurance, and Operational Resilience

Operating under the assumption that adversaries rapidly enumerate misconfigurations, exposed or obsolete endpoints, and privilege gaps at machine speed, systems MUST be designed with a topology that is both hard to breach and structurally incapable of yielding plaintext data or permitting lateral movement if compromised. This chapter defines abstract trust boundaries, multi-CSP capability mapping, browser hardening headers, identity assurance, token governance, externalized authorization policies, hardened containers and Confidential Computing, tamper-evident audit logging, and operational resilience criteria.

## 3.1 Abstract Trust Boundaries and License / Isolation Architecture

Figure 3.1 illustrates the five-zone architecture and its trust boundaries, including unidirectional dependency isolation, a zero-knowledge end-to-end encrypted (E2EE) relay, an [[term:isolated-git-workspace]], and [[term:cloud-kms]] separation.

```d2 alt="Data flow diagram showing five trust zones with Zero-Upload client execution, an Edge/Serverless zone, Zero-Knowledge Storage, an Isolated Git Workspace, and Cloud KMS isolation" caption="Figure 3.1 Abstract Trust Boundaries and Data Flow"
direction: right

client: "Client / Browser Zone\nWasm / Local CLI\nconnect-src 'none'" {
  shape: rectangle
}
edge: "Edge / Serverless Zone\nWAF + Strict-CSP + OIDC\n(Workers / Cloud Run, etc.)" {
  shape: rectangle
}
relay: "Zero-Knowledge Storage\nE2EE Ciphertext + TTL Auto-Expiry\n(R2 / Cloud Storage / S3)" {
  shape: cylinder
}
gitws: "Isolated Git Workspace\nIsolated Fork + Short-Lived Token\n(TTL 1800s)" {
  shape: cylinder
}
kms: "Cloud KMS / HSM\nKey Isolation / CMEK / Crypto-Shred\n(Cloud KMS / AWS KMS)" {
  shape: rectangle
}

client -> edge: "TLS 1.3 / Passkey"
client -> relay: "E2EE Ciphertext Only"
edge -> gitws: "Short-Lived Bearer Token"
relay -> kms: "DEK Wrap / Destruction"
edge -> kms: "Audited Signing"
```

### Data Boundaries Across Three Execution Modes

| Execution Mode | Execution & Persistence Location | Outbound Network Boundary | Credential & Key Custody |
| --- | --- | --- | --- |
| **Mode 1: Zero-Backend (PWA)** | In-browser Wasm + OPFS / File System Access API | `connect-src 'none'` (zero outbound transmission) | None (fully self-contained offline) |
| **Mode 2: Local Workstation** | Local server bound exclusively to `127.0.0.1` | None by default (local MCP only when explicitly configured) | OS keychain / smart card (PC/SC) |
| **Mode 3: Multi-CSP Cloud** | Serverless / edge runtime + [[term:isolated-git-workspace]] + Remote MCP | Same-Origin by default; allowlisted destinations only | Short-lived tokens (TTL {{fork_token_ttl_seconds}} seconds) + Passkey |

**Standard Transaction Sequence for Mode 3 (Cloud Execution)**:
1. A human operator authenticates with phishing-resistant MFA (Passkey / WebAuthn) and initiates an AI task against a target repository.
2. The orchestrator creates an ephemeral isolated fork inside the [[term:isolated-git-workspace]] and issues only a short-lived write token scoped to that fork with a TTL of {{fork_token_ttl_seconds}} seconds.
3. The AI agent pushes changes exclusively to the isolated fork. The push event triggers automated linting, CDR sanitization, and diff summary generation.
4. The human operator inspects rendered output, signatures, and diffs in a client-side verification environment and executes Passkey approval.
5. Immediately upon merge to the mainline branch (or upon failure or timeout), the write credential is revoked and destroyed.

## 3.2 Multi-CSP Architecture Capability Mapping

To ensure identical design principles apply across multiple cloud service providers—including **Google Cloud**—and on-premises environments, the table below maps abstract security capabilities to representative platform services.

| Abstract Security Capability | Google Cloud Example | Cloudflare Example | AWS / On-Premises Example |
| --- | --- | --- | --- |
| Serverless / edge execution | Cloud Run / Cloud Run functions | Workers / Pages Functions | AWS Lambda / Fargate / k8s |
| WAF, rate limiting, and edge defense | Cloud Armor | Cloudflare WAF / Rate Limiting | AWS WAF / Envoy |
| Isolated Git workspace platform | Secure Source Manager (short-lived IAM) | Cloudflare Artifacts (isolated forks) | CodeCommit / self-hosted GitLab / ephemeral worktree |
| Key management, HSM, and cryptographic erasure | Cloud KMS / Cloud HSM (CMEK) | Keyless / external KMS integration | AWS KMS / CloudHSM / Vault |
| Workload authentication (keyless) | Workload Identity Federation | OIDC + short-lived API tokens | IAM Roles Anywhere / OIDC |
| Encrypted storage and TTL expiration | Cloud Storage (Object Lifecycle) | R2 (Lifecycle Rules) | S3 (Lifecycle) / MinIO |
| Audit logging and WAF telemetry | Cloud Logging / Log Bucket Lock | Cloudflare Logs / Logpush | CloudWatch / OpenSearch / Loki |
| Resource inventory reconciliation | Cloud Asset Inventory | API / Terraform State export | AWS Config / Terraform State |
| Data-in-use protection ([[term:confidential-computing]]) | Confidential GKE Nodes / Confidential Space / Confidential VMs (AMD SEV-SNP / Intel TDX) | Not applicable (edge layer holds no plaintext; restricted to E2EE ciphertext handling) | AWS Nitro Enclaves / Azure Confidential Containers / SEV-SNP or TDX hosts |

:::informative[Invariants of Multi-CSP Design]
Regardless of which CSP is selected, implementations maintain four invariants: **(1) prohibition of permanent static service account keys (such as JSON key files) in favor of OIDC / Workload Identity; (2) uniform data classification labels and retention tags; (3) CMEK / E2EE key isolation capable of cryptographic erasure; and (4) encapsulation of vendor-specific SDK dependencies within adapter layers.**
:::

### Hybrid Multi-CSP Division of Responsibility

Rather than concentrating all workloads onto a single cloud provider, architectures SHOULD combine lightweight edge platforms and high-assurance cloud platforms according to data classification and assurance requirements.

| Layer / Workload | Recommended Platform Profile | Rationale & Control Points |
| --- | --- | --- |
| Static delivery, Strict-CSP Wasm viewers, zero-knowledge E2EE relays, and isolated Git workspaces | Lightweight edge platform | Low latency, low cost, and strong DDoS resilience. Achieves conformance by ensuring no plaintext sensitive data is held at the edge layer. |
| Production plaintext processing at `CONFIDENTIAL` or above, HSM/CMEK key management, WORM audit log archival, and public-sector procurement ([[term:ismap]] / domestic region pinning) | High-assurance cloud platform | Enforces strict controls using [[term:confidential-computing]] (TEE), [[term:cloud-kms]], separately governed WORM bucket locks, and asset inventory APIs. |

### 3.2.1 Cloud Selection, Shared Responsibility, Data Residency, and Exit Strategy (DS-310 Alignment)

In alignment with Japan Digital Agency **DS-310**, organizations adopting or continuing use of cloud services MUST document the following four items during procurement and architecture reviews:

1. **Shared Responsibility Model**: Explicitly define the boundary between controls operated by the CSP (physical security, hypervisor, managed infrastructure) and controls operated by the tenant (IAM, data classification, configuration, auditing) across IaaS, PaaS, and SaaS models.
2. **Third-Party Security Assurance**: For platforms handling data classified as `CONFIDENTIAL` or higher, verify third-party assurance reports—such as **[[term:ismap]]** registration status, SOC 2 Type II, or ISO/IEC 27017—prior to onboarding and annually thereafter.
3. **Data Residency Constraints**: Pin storage regions for primary data, backups, and audit log destinations in accordance with statutory, contractual, and operational requirements, and block unintended cross-border transfers via policy.
4. **Exit Strategy**: Prevent permanent single-vendor lock-in by defining procedures in advance for exporting data in standard formats, achieving full data return upon contract termination, and obtaining certificates of cryptographic erasure.

## 3.3 Browser and Static Delivery Hardening (Strict-CSP and Isolation)

Official document viewers and static public websites MUST be served with a [Strict-CSP]{.index} header and Subresource Integrity (SRI; see Appendix B for hash strength requirements).

```csp preview
Content-Security-Policy:
  default-src 'self';
  script-src 'self' 'wasm-unsafe-eval';
  style-src 'self';
  img-src 'self' data:;
  worker-src 'self';
  connect-src 'none';
  object-src 'none';
  base-uri 'self';
  frame-ancestors 'none'
```

- **Isolation of Transformed HTML**: HTML forms generated from untrusted XML or XSLT inputs MUST be rendered inside a sandboxed `iframe` (`default-src 'none'`, script execution disabled, and safe link rewriting) so they cannot access the parent origin's DOM, cookies, or OPFS.
- **PDF Shadow Attack Detection**: Incremental update byte ranges appended after a digital signature MUST be inspected to strictly distinguish legitimate Long-Term Validation (LTV) evidence additions from display-altering Shadow Attacks.
- **Local Preview Server Protection**: Local preview servers MUST bind exclusively to the loopback interface (`127.0.0.1`) and enforce a randomly generated per-launch capability token, `Referrer-Policy: no-referrer`, and CSRF validation on all state-changing requests.

## 3.4 Authentication, Authorization, Identity Assurance, Token Governance, and Least Privilege

Authentication infrastructure MUST be unified on phishing-resistant MFA (Passkey / WebAuthn + OpenID HAIP), eliminating permanent static API keys. Authorization decisions MUST NOT be hardcoded into application logic; they MUST be externalized in a declarative, unit-testable form using [[term:authzen]], OPA Rego, or Cedar.

### 3.4.1 Developer and Operator Identity Assurance (DS-511 / DS-512 and NIST SP 800-63-4 Alignment)

In alignment with Japan Digital Agency **DS-511 / DS-512** and **NIST SP 800-63-4**, identity assurance is decomposed into three components—**Identity Proofing (IAL)**, **Authenticator Assurance (AAL)**, and **Federation Assurance (FAL)**—with [[term:ial-aal-fal]] levels assigned according to role risk.

| Role Category | Identity Proofing (IAL) | Authenticator Assurance (AAL) | Federation Assurance (FAL) | Lost Authenticator & Re-Enrollment Recovery |
| --- | --- | --- | --- | --- |
| **General Developers & Reviewers** | Equivalent to IAL2 (government-issued ID + employment/contract registry verification) | AAL2 or higher (phishing-resistant MFA; synced passkeys permitted) | FAL2 (signed and encrypted assertions) | Re-proofing at equal or higher assurance + manager approval |
| **Privileged Operators, Release Approvers & Key Custodians** | Equivalent to IAL2+ / IAL3 (in-person or strict verification) | **AAL3** (hardware-bound, device-bound FIDO2 key) | **FAL3-aligned** (with holder-of-key verification) | In-person or liveness check + deepfake countermeasures + two-person approval |
| **External Contractors & Temporary Contributors** | Equivalent to IAL2 (including contracting entity verification) | AAL2 or higher (AAL3 for privileged work) | FAL2 (time-bounded and scoped to engagement) | Re-verification witnessed by contract owner (phone/chat-only resets prohibited) |

### 3.4.2 Token Scope Minimization, Sender-Constrained Tokens, and Per-Type Lifetimes (RFC 9700 et al.)

All systems using OAuth 2.0 / OIDC MUST conform to **RFC 9700 (BCP 240)**: **Implicit and Resource Owner Password Credentials (ROPC) grants are prohibited**, and **PKCE** together with **exact redirect URI matching** MUST be enforced across all client types.

- **Scope and Audience Minimization**: Each token MUST serve a single purpose, and wildcard scopes are prohibited. Receiving services MUST validate `aud` / `resource` claims, and service-to-service delegation MUST use narrowed-privilege token exchange (**RFC 8693**).
- **Sender-Constrained Tokens**: On high-risk paths—including high-privilege APIs, administrative operations, and browser SPAs—bare bearer tokens MUST be avoided in favor of cryptographically binding tokens to a client private key or certificate via **[[term:dpop]] (RFC 9449)** or **mTLS (RFC 8705)**.

| Token Type | Maximum Lifetime (TTL) | Scope & Audience Constraints | Sender Constraint & Revocation Rules |
| --- | --- | --- | --- |
| Access token (API usage) | **{{access_token_ttl_minutes}} minutes** | Single `aud`; minimal scope | DPoP / mTLS (mandatory for privileged APIs) |
| Refresh token | Short-lived (**prohibited** for privileged operations) | Bound to authorized client | Single-use rotation + immediate family revocation on reuse detection |
| CI/CD & workload OIDC | **{{workload_oidc_ttl_minutes}} minutes** (job lifetime) | Pinned to specific repo, branch, and environment claims | Static keys prohibited; reject claim mismatches |
| AI isolated fork write token | **{{fork_token_ttl_seconds}} seconds** | Single isolated fork; default branch forbidden | Immediate revocation upon approval, failure, or timeout |
| JIT privileged elevation session | **{{jit_session_max_hours}} hours** (idle timeout **{{jit_idle_timeout_minutes}} minutes**) | Scoped to ticket and target resource | Automatic expiration and revocation; full audit logging |

### 3.4.3 Least Privilege, Zero Standing Privileges (ZSP), Separation of Duties (SoD), and Break-Glass

In alignment with NIST SP 800-53 Rev. 5 (AC-2 / AC-5 / AC-6) and NIST SP 800-207 (Zero Trust Architecture), the following privilege controls MUST be enforced:

- **[[term:zsp-jit]]**: Standing privileges for production changes, key management, and confidential data access MUST be eliminated and granted solely through time-bounded JIT elevation linked to a ticket and approved by an independent reviewer.
- **Separation of Duties (SoD)**: Technical controls MUST enforce separation between (1) code authors and production release approvers, (2) cryptographic key custodians and audit log administrators, and (3) privilege requesters and approvers.
- **Account Lifecycle (JML) and Access Recertification**: Role transfers MUST automatically revoke prior permissions; offboarding or contract termination MUST revoke all IdP, Git, cloud, and active token sessions on the same day (within **{{offboarding_emergency_minutes}} minutes** for emergency revocations). All privileges MUST undergo **quarterly access recertification**, and accounts inactive for **{{inactive_account_days}} days** MUST be automatically suspended.
- **[[term:break-glass]] Accounts**: Emergency accounts MUST be isolated from routine operations with physical security keys held under two-person split custody. Any activation MUST trigger an immediate highest-priority alert, followed by a post-use audit and credential rotation within 24 hours.

### 3.4.4 Endpoint Device Posture Verification and Dynamic Access Control (DS-210 Alignment)

In alignment with Japan Digital Agency **DS-210** (Zero Trust Architecture Policy), systems MUST verify the caller's **[[term:device-posture]]** on every access in addition to verifying user identity.

- **Verification Criteria**: Full-disk encryption enabled, current OS and browser security patches applied, active EDR / MDM agent, and possession of an organization-issued managed device certificate.
- **Dynamic Enforcement**: Access from unmanaged or non-compliant endpoints (e.g., missing security patches or disabled disk encryption) to source code repositories, production cloud consoles, and sensitive data stores MUST be dynamically denied or downgraded to read-only.

Figure 3.2 depicts the standard access sequence combining strict identity assurance (IAL3 / AAL3), device posture verification (DS-210), sender-constrained token issuance (DPoP / mTLS), JIT/Break-Glass privilege elevation under Zero Standing Privileges (ZSP), and WORM audit logging.

```mermaid alt="Sequence diagram showing a developer or operator completing strict identity proofing, Passkey authentication, and DS-210 device posture checks to obtain a sender-constrained token, requesting JIT privilege elevation with Separation of Duties and two-person approval, accessing production infrastructure or Cloud KMS with a short-lived scoped grant, and recording all actions to a WORM audit log" caption="Figure 3.2 Identity Assurance (IAL/AAL), Device Posture, Sender-Constrained Token, and JIT/ZSP Elevation Sequence"
sequenceDiagram
  actor User as Developer / Operator
  participant IdP as Identity Proofing / IdP (IAL3 / AAL3)
  participant PDP as Dynamic AuthZ / JIT (Rego / Cedar)
  participant Target as Production Platform / Cloud KMS

  User->>IdP: 1. Strict Identity Proofing + Passkey (FIDO2)
  Note over IdP: Verify Device Posture (DS-210) and deny non-compliant endpoints
  IdP-->>User: 2. Sender-Constrained Token (DPoP / mTLS, short TTL)
  User->>PDP: 3. JIT Privilege Elevation / Break-Glass Request
  Note over PDP: Zero Standing Privileges (ZSP) / SoD / 2-Person Approval
  PDP-->>Target: 4. Issue Least-Scope Ephemeral Grant (TTL 1h)
  Target-->>User: 5. Return Execution Result & Write WORM Audit Log
```

### OPA Rego Authorization Policy (Isolated Fork and Passkey Approval Gate)

```rego preview
package secstd.authz.workspace

default allow := false

# Permit repository reads only for principals authenticated with phishing-resistant MFA and authorized for the repository
allow if {
  input.action == "repo:read"
  input.authenticated == true
  input.mfa_phishing_resistant == true
  input.repo in input.principal.allowed_repos
}

# Permit AI agent pushes only to isolated non-default forks with a short-lived token (TTL <= 1800s)
allow if {
  input.action == "fork:push"
  input.principal.kind == "ai_agent"
  input.target.is_isolated_fork == true
  input.target.is_default_branch == false
  input.token.ttl_seconds <= 1800
}

# Require human Passkey approval for mainline merges, production releases, and key rotations
allow if {
  input.action in {"main:merge", "release:publish", "key:rotate"}
  input.principal.kind == "human"
  input.mfa_phishing_resistant == true
  input.approval.webauthn_verified == true
}
```

### Cedar Authorization Policy (Production Operation Protection)

```cedar preview
@id("POL-MAIN-RELEASE-GATE")
permit(
  principal,
  action in [Action::"MergeMain", Action::"PublishRelease"],
  resource
) when {
  principal.kind == "human" &&
  context.passkey_verified == true &&
  context.ci_all_gates_passed == true &&
  context.slsa_attestation_verified == true
};
```

## 3.5 IAM Authorization Matrix and Network Boundary Matrix

```iam-matrix
title: Principal Authorization Matrix
rules:
  - principal: Operator
    read_source: allow
    push_isolated_fork: allow
    merge_main_or_release: "allow (Passkey)"
    access_prod_keys: "allow (KMS/HSM/OIDC)"
    execute_content: deny
  - principal: Author (Human)
    read_source: allow
    push_isolated_fork: allow
    merge_main_or_release: "deny (PR review required)"
    access_prod_keys: deny
    execute_content: deny
  - principal: AI Agent (MCP/Remediation)
    read_source: "allow (edition-filtered)"
    push_isolated_fork: "allow (TTL 1800s)"
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
  - principal: Encrypted Relay Service
    read_source: "deny (E2EE ciphertext only)"
    push_isolated_fork: deny
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
  - principal: Reader / Browser
    read_source: "allow (public static only)"
    push_isolated_fork: deny
    merge_main_or_release: deny
    access_prod_keys: deny
    execute_content: deny
```

```network-matrix
title: Network and Egress Boundary Matrix
rules:
  - id: NET-01
    source: Offline Viewer / Mode 1
    destination: Any External Host
    protocol: "*"
    action: deny
    control: "connect-src 'none' + Zero-Upload"
  - id: NET-02
    source: Local Preview Server
    destination: "127.0.0.1"
    protocol: HTTP/1.1
    action: allow
    control: "Loopback only + Capability Token + CSRF check"
  - id: NET-03
    source: Cloud Orchestrator (Mode 3)
    destination: Isolated Git Workspace API
    protocol: TLS 1.3
    action: allow
    control: "Scoped short-lived token (TTL 1800s)"
  - id: NET-04
    source: Cloud Orchestrator (Mode 3)
    destination: Arbitrary User-Supplied URL
    protocol: HTTP/HTTPS
    action: deny
    control: "SSRF Guard (no arbitrary outbound fetch)"
  - id: NET-05
    source: Encrypted Relay Service
    destination: Push / Webhook Endpoint
    protocol: TLS 1.3 (HTTPS)
    action: "allow (allowlist)"
    control: "Private IP / Metadata IP block + Signed payload"
```

### Dead API Inventory and Decommissioning Procedure

All API gateways and serverless functions MUST automatically extract exposed endpoint inventories from OpenAPI specifications or route definitions. Any route matching (1) zero traffic over 90 days, (2) no registered owner, or (3) a retired API version MUST be converted to return `410 Gone` or removed within {{dead_api_days}} calendar days of detection.

## 3.6 Hardened Container Standards and Confidential Computing (TEE)

Containerized components MUST use multi-stage builds, non-`root` execution, minimal base images (`distroless`), and explicit `HEALTHCHECK` directives. Production deployment manifests MUST enforce SHA-256 digest pinning verified in CI.

```dockerfile preview
FROM rust:1.96-slim AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --locked --release --bin relay-service

FROM gcr.io/distroless/cc-debian12:nonroot
USER nonroot
COPY --from=builder /src/target/release/relay-service /usr/local/bin/relay-service
HEALTHCHECK CMD ["/usr/local/bin/relay-service", "--health"]
ENTRYPOINT ["/usr/local/bin/relay-service"]
```

### Applicability Conditions for Confidential Computing (Data-in-Use Protection)

The primary principle of this guideline is **local-only processing (Zero-Upload) and zero plaintext retention via E2EE**. Because lightweight edge runtimes such as Cloudflare Workers do not directly expose hardware TEEs, **the edge layer achieves conformance by restricting its scope to static delivery, authorization proxying, and ciphertext relaying without holding plaintext sensitive data**.

Where operational requirements unavoidably require processing **plaintext data classified as `CONFIDENTIAL` or higher** inside a server-side container (e.g., decryption, aggregation, signing-key operations, or confidential AI inference), systems MUST protect **data in use** with [[term:confidential-computing]] in addition to data in transit (TLS 1.3) and data at rest (CMEK / E2EE):

1. **Hardware Memory Encryption (TEE)**: Run the container on a node or enclave supporting AMD SEV-SNP, Intel TDX, or an equivalent hardware TEE to block memory inspection by the hypervisor and cloud provider operators.
2. **Attestation-Gated Key Release**: Release decryption keys via Workload Identity Federation and [[term:cloud-kms]] (e.g., Google Cloud Confidential Space with Workload Identity Pool, or AWS Nitro Enclaves KMS attestation conditions) solely to workloads whose hardware TEE measurements and SHA-256 pinned container image digest pass remote attestation.
3. **Operational and Debug Surface Lockdown**: Disable SSH, interactive debug shells, serial console access, and unencrypted core dumps for all confidential workloads.

```d2 alt="Architecture diagram showing encrypted client payloads decrypted inside a hardware-isolated TEE container where Cloud KMS releases decryption keys only after remote attestation verifies hardware measurements and the pinned container digest, while non-PII audit events are recorded in a separately governed WORM audit log" caption="Figure 3.3 Confidential Computing (TEE) Remote Attestation and Conditional KMS Key Release Flow"
direction: right

client: "Client / Caller\nSend Encrypted Payload\n(In-Transit TLS)"
tee: "Hardware-Isolated TEE\nEncrypted Memory (SEV-SNP / TDX)\nSSH & Debug Surfaces Disabled"
attest: "Remote Attestation\nVerify Hardware Measurement &\nPinned Container Digest"
kms: "Cloud KMS / HSM\nConditional Key Release Policy\n(Only on Attestation Pass)" { shape: cylinder }
audit: "WORM Audit Log\nKey Release & Execution Evidence\n(Isolated Separate-Privilege Account)" { shape: cylinder }

client -> tee: "Encrypted Data"
tee -> attest: "Submit Hardware Evidence"
attest -> kms: "Attestation Token"
kms -> tee: "Release DEK (Inside TEE Only)"
tee -> audit: "Non-PII Audit Event"
```

## 3.7 Audit Logging, Continuous Risk Assessment (CRSA), and Recovery Resilience (DS-211 / DS-220 / DS-222 Alignment)

Early intrusion detection, continuous external attack surface reduction, and verified recovery from security incidents are operated as an integrated four-stage resilience loop shown in Figure 3.4.

```d2 alt="Operational resilience loop cycling from separately governed WORM audit log collection (DS-222) to continuous risk assessment CRSA via ASM/CSPM (DS-211), behavioral detection with automated containment and Dead API removal, and annual clean-room restoration drills from immutable backups (DS-220)" caption="Figure 3.4 Operational Resilience Loop (WORM Audit Logs -> CRSA -> Containment -> Recovery Drills)"
direction: right

log: "1. WORM Audit Logs\nStructured JSON / UTC Sync\nIsolated Account (DS-222)" { shape: cylinder }
crsa: "2. Continuous Risk Assessment (CRSA)\nASM Asset Discovery\nCSPM Drift Detection (DS-211)"
contain: "3. Detection, Containment & Removal\nSigma Anomaly Alert / Auto-Block\nDead API Removal within 14 Days"
recover: "4. Recovery & Resilience\nImmutable Backups\nAnnual Clean Restore Drill (DS-220)" { shape: cylinder }

log -> crsa: "SIEM Aggregation & Correlation"
crsa -> contain: "Drift / Anomaly Alerts"
contain -> recover: "Clean Restore on Compromise"
recover -> log: "Measured RTO & Design Feedback"
```

### Audit Log Capture and Tamper Resistance (DS-222)

To enable intrusion detection and post-incident forensics, all systems MUST capture the required logs below in structured JSON format synchronized to **UTC (NTP)**. Logs MUST be streamed in real time to a **tamper-resistant store (WORM / Object Lock) in a separate account or privilege domain** isolated from production operator credentials and aggregated into a SIEM.

| Log Category | Mandatory Fields (No PII) | Tamper Resistance & Retention |
| --- | --- | --- |
| Authentication & MFA logs | Pseudonymous principal ID, authentication method (AAL), outcome, device posture result, UTC timestamp | WORM forwarding; 3-year retention |
| Authorization & privileged action logs | Principal ID, target resource, requested/granted decision, JIT ticket ID | WORM forwarding; hash chaining |
| Data access & erasure logs | Asset ID, data classification, operation type, cryptographic erasure key ID | WORM forwarding; audit record |
| Configuration change & CI/CD logs | Change diff reference, approver MFA result, build provenance ID | WORM forwarding; tamper detection |
| Network, WAF, DNS & Egress logs | Source IP/ASN, destination, HTTP status, blocking rule ID | Aggregated analysis; 90-day retention |

### Continuous Risk Assessment and Remediation (DS-211: [[term:crsa]])

- **Continuous [[term:asm-cspm]] Operation**: Automatically discover externally exposed assets (domains, IP addresses, APIs, certificates) and continuously detect cloud misconfigurations, public buckets, overly broad IAM grants, and configuration drift.
- **Automated Ticketing and Dead API Decommissioning**: Unregistered external exposures and high-severity configuration drift MUST automatically generate remediation tickets, and Dead APIs MUST be decommissioned or disabled within {{dead_api_days}} calendar days.

### Cyber Resilience and Recovery (DS-220 / NIST CSF 2.0 Recover)

- **RPO / RTO and Immutable Backups**: Define Recovery Point Objectives (RPO) and Recovery Time Objectives (RTO) for each critical system, and store **immutable (WORM) backups**—which production administrators cannot delete or decrypt—in an isolated region and separate account.
- **Clean-Room Restoration Drills**: At least annually, restore critical systems from immutable backups into an environment isolated from production to verify integrity and measure actual recovery time against the target RTO.

## 3.8 Chapter 3 Normative Requirements

:::requirement{id=SEC-SYS-01 title="Enforcement of Strict-CSP and SRI Integrity Verification" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=viewer profile=web}
All publicly delivered HTML pages and official document viewers MUST be served with a [[term:strict-csp]] header that prohibits `'unsafe-inline'`, `'unsafe-eval'`, and `object-src`, together with Subresource Integrity (SRI; see Appendix B for required hash strength) attributes.
:::

:::requirement{id=SEC-SYS-02 title="Mandatory Phishing-Resistant MFA and Keyless Workload Authentication" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=cloud}
Operator privileges, mainline branch integration, production release signing, and key rotation MUST require phishing-resistant MFA (WebAuthn Passkey), and workload-to-workload authentication MUST use short-lived OIDC or Workload Identity. Distributing static passwords or permanent service account keys MUST be prohibited.
:::

:::requirement{id=SEC-SYS-03 title="Isolated Forks and Short-Lived Write Tokens" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=studio profile=cloud}
Repository write credentials issued to AI agents MUST be restricted to an isolated fork inside an [[term:isolated-git-workspace]] and MUST have a lifetime (TTL) of no more than {{fork_token_ttl_seconds}} seconds.
:::

:::requirement{id=SEC-SYS-04 title="CDR Sanitization Pipeline and iframe Isolation" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=xml-pdf profile=all}
Processing pipelines that render or transform externally sourced XML, PDF, or ZIP inputs MUST pass only data that has cleared static security auditing and [[term:cdr]] sanitization to downstream renderers, and MUST isolate rendered HTML inside a sandboxed `iframe`.
:::

:::requirement{id=SEC-SYS-05 title="Hardened Containers and Digest Pinning" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=container}
Production containers MUST use multi-stage builds, a non-`root` execution user, a `HEALTHCHECK` definition, and SHA-256 digest-pinned base images, and MUST NOT retain build toolchains or interactive shells in the runtime image.
:::

:::requirement{id=SEC-SYS-06 title="Loopback-Only Local Preview and CSRF Protection" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=preview profile=local}
Local preview servers MUST bind exclusively to the loopback address `127.0.0.1` and MUST enforce a randomly generated capability token, `Referrer-Policy: no-referrer`, and CSRF verification on all state-changing requests.
:::

:::requirement{id=SEC-SYS-07 title="Confidential Computing for Server-Side Sensitive Plaintext Containers" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=container}
Where operational requirements necessitate running server-side containers in production that process plaintext data classified as `CONFIDENTIAL` or higher (including decryption, aggregation, signing-key operations, or confidential AI inference), those workloads MUST execute inside [[term:confidential-computing]] (hardware TEEs such as AMD SEV-SNP or Intel TDX) and release decryption keys only to digest-pinned containers verified via remote attestation. Lightweight edge runtimes without hardware TEE support MUST NOT enable production capabilities that retain or decrypt sensitive plaintext (where required, workloads MUST be migrated to a TEE platform, redesigned for direct client-side presentation, or governed by a time-bounded exception approved under `SEC-GOV-03`).
:::

:::requirement{id=SEC-SYS-08 title="Developer and Operator Identity Proofing, Assurance Levels, and Recovery Controls" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=all}
Developer and operator onboarding MUST perform identity proofing aligned with DS-511 / NIST SP 800-63-4 (IAL2 or higher), and privileged operators, release approvers, and key custodians MUST use hardware-bound, phishing-resistant authentication (equivalent to AAL3). Lost-authenticator recovery MUST undergo re-proofing at an equal or higher assurance level with deepfake countermeasures, and MFA resets conducted solely via telephone or chat MUST be prohibited.
:::

:::requirement{id=SEC-SYS-09 title="Token Scope Minimization, Per-Type TTLs, and Sender Constraints" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=cloud}
Systems using OAuth 2.0 / OIDC MUST conform to RFC 9700 (prohibiting Implicit and ROPC grants, requiring PKCE, and enforcing exact redirect URI matching), prohibit wildcard scopes, validate `aud` claims, and enforce per-type TTL ceilings ({{access_token_ttl_minutes}} minutes for access tokens, {{workload_oidc_ttl_minutes}} minutes for workload OIDC tokens, and {{fork_token_ttl_seconds}} seconds for isolated fork write tokens). High-privilege API tokens MUST be sender-constrained using [[term:dpop]] (RFC 9449) or mTLS (RFC 8705).
:::

:::requirement{id=SEC-SYS-10 title="Zero Standing Privileges, Separation of Duties, Access Recertification, and Break-Glass Governance" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=all}
Production and key-management privileges MUST enforce [[term:zsp-jit]] and Separation of Duties (separating authors, approvers, and audit administrators), and all access and active tokens MUST be revoked on the same day upon offboarding or contract termination (within {{offboarding_emergency_minutes}} minutes in emergencies). Quarterly access recertification, automatic suspension of accounts inactive for {{inactive_account_days}} days, and [[term:break-glass]] controls—including split custody, immediate usage alerting, and credential rotation within 24 hours—MUST be enforced.
:::

:::requirement{id=SEC-SYS-11 title="Endpoint Device Posture Verification and Dynamic Access Control" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=iam profile=cloud}
Endpoints used by privileged operators and developers accessing source code or sensitive data MUST undergo [[term:device-posture]] verification at access time (disk encryption, OS/browser patch currency, active EDR/MDM, and managed device certificate), and access from non-compliant endpoints MUST be dynamically denied or restricted.
:::

:::requirement{id=SEC-SYS-12 title="Cloud Evaluation, Shared Responsibility, Data Residency, and Exit Strategy" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=cloud profile=cloud}
Cloud platforms processing data classified as `CONFIDENTIAL` or higher MUST maintain documented shared-responsibility boundaries, pre-onboarding and annual verification of third-party assurance assessments (such as [[term:ismap]], SOC 2 Type II, or ISO/IEC 27017), region constraints covering data, logs, and backups, and an exit strategy addressing data return and verified erasure upon termination.
:::

:::requirement{id=SEC-SYS-13 title="Mandatory Audit Logging, UTC Synchronization, and Tamper-Evident Preservation" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=all}
All production systems MUST capture mandatory authentication, authorization, privileged operation, data access/erasure, configuration change, and WAF/DNS/Egress logs in structured format synchronized to UTC, and MUST forward them immediately to a tamper-evident store (such as WORM) isolated from production privileges.
:::

:::requirement{id=SEC-SYS-14 title="Continuous ASM/CSPM Assessment and Immutable Backup Restoration Drills" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
Externally exposed surfaces and cloud configurations MUST be continuously monitored via [[term:crsa]] using [[term:asm-cspm]]. In addition, RPO and RTO targets MUST be defined for each critical system, and clean-room restoration drills from isolated immutable backups MUST be executed at least annually.
:::

## 3.9 Implementation Examples (Sorane Stack)

:::informative[Implementation Example (Non-Normative): System Architecture in the Sorane Stack]
- **Four-Layer Separation and License Isolation**: Layer 0 core libraries (`MIT OR Apache-2.0`, Rust/Wasm), Layer 1 services (`soraneSend`, `mikaki`, `sorane-sites`, `moji`), and Layer 2 workbench components (`sorane` CLI / MCP / Studio) are unidirectionally isolated from downstream `AGPL-3.0-only` products.
- **Hybrid Multi-CSP Deployment**: Cloudflare serves as the primary platform for static delivery (`sorane-sites` / `sorane.dev` / `faq` / `pp2026` / `pqc`), the zero-knowledge E2EE relay (`soraneSend` public profile), and isolated Git workspaces (`sorane studio` Mode 3 / `env.ARTIFACTS`). Google Cloud handles (1) WORM audit log archival in a separate project and privilege domain, (2) regulated, [[term:ismap]]-aligned, domestic-region profiles for `soraneSend` (Cloud Run / Confidential Space + Cloud KMS), and (3) hardware TEE execution if future production workloads require server-side decryption of `CONFIDENTIAL` or higher plaintext (e.g., `mikaki` UserInfo decryption).
:::
