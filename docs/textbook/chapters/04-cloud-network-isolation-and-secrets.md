---
title: Chapter 4. Cloud Boundaries, Network Isolation, Execution Sandboxes, and Secrets Management
description: How a single SSRF plus a static key escalates to full cloud compromise, Zero Trust network boundaries and high-leverage egress controls, eliminating static keys with Workload Identity (OIDC/SPIFFE) and pragmatic alternatives, Secret Manager and type-level log redaction, sandbox options (Wasm, hardened containers, MicroVMs, Confidential Computing), IaC policy gates, and continuous CSPM/CTEM drift detection.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 4. Cloud Boundaries, Network Isolation, Execution Sandboxes, and Secrets Management

:::lead
Even after Chapters 1–3 lock down your data, authentication, tokens, and authorization, a fragile **cloud, network, and secrets foundation** lets a single bug take down the entire environment. This chapter shows how to stop lateral movement and exfiltration inside the boundary—and how to break your dependence on static access keys and `.env` files.
:::

## 4.1 Incident Scenario: How One "Helper" Link-Preview Service Owned the Whole Cloud

A product team added a small Kubernetes microservice that fetched external URLs pasted into chats and rendered thumbnail previews. The application code passed careful review; everyone viewed it as a minor helper service worth shipping fast.

On the infrastructure side, however, four classic "we'll tighten this later" compromises survived into production:
1. It shipped on the standard `node:22` base image (`root` user, writable root filesystem), deferring Distroless hardening.
2. Because fetching external sites was the service's job, outbound (egress) traffic stayed wide open (`0.0.0.0/0`), with cloud metadata ([IMDSv1]{.index term="IMDSv1 / IMDSv2" sort="imds"}) left reachable.
3. For consistency across local, staging, and production, a long-lived static cloud access key (`CLOUD_ACCESS_KEY_ID`) rode in via `.env` and environment variables—attached to a broad role cloned from another project.
4. A startup troubleshooting line that dumped environment keys on error stayed active in production logging.

Weeks later, a small [[term:ssrf]] flaw in URL redirect handling opened the door. The attacker redirected the fetcher at the cloud metadata endpoint and internal admin paths, read credentials and environment variables from rendered output and errors, exfiltrated the long-lived key over unrestricted egress to an external C2 host, and pivoted straight into production storage and database snapshots using the oversized IAM role. **One tiny bug in a "helper" feature compromised the entire production cloud account in ten minutes.**

## 4.2 Zero Trust Network Boundaries and the Leverage of Egress Control

Legacy castle-and-moat designs trusted anything that got past the perimeter firewall. Across modern cloud, SaaS, CI/CD, and third-party container environments, **"inside the network means safe" is dead.** Zero Trust networking breaks lateral movement structurally across three layers:

```d2 alt="Cloud boundary diagram routing Internet ingress through TLS termination and WAF to private non-root app subnets using Workload Identity, private endpoints with mTLS/IAM to DB KMS and Secret Manager, and mandatory default-deny egress allowlist proxy blocking IMDSv1 and unknown C2" caption="Figure 4.1 Zero Trust VPC, Private Endpoints, mTLS, and egress allowlist architecture"
direction: down

inet: "Internet\nUsers & Attackers"
edge: "Public Edge / WAF\nTLS Termination & Rate Limits\nMinimal Ingress Ports"
vpc_app: "App Subnet (Private)\nNon-root / Read-only FS\nWorkload Identity\n(No static keys)"
vpc_data: "Data Boundary\nPrivate Endpoint Only\nDB / KMS / Secret Manager\n(No public IP)" { shape: cylinder }
egress: "Egress Allowlist\nProxy / Firewall\nDefault Deny\nIMDSv1 Blocked"
ext_ok: "Approved External APIs\nPayments / IdP / ZDR LLM\n(Explicit FQDN allowlist)"

inet -> edge: "Ingress (minimal surface)"
edge -> vpc_app: "mTLS / internal auth"
vpc_app -> vpc_data: "Private Endpoint\n+ Least-Privilege IAM + RLS"
vpc_app -> egress: "Force all outbound traffic"
egress -> ext_ok: "Allowlist match only"
```

### Why Egress Control Delivers Outsized ROI

Teams routinely obsess over ingress rules while leaving **[[term:egress-control]]** completely open. Yet once an attacker gains initial execution, almost every next step depends on outbound calls: pulling down tools, opening a reverse shell to a C2 server, pushing stolen database dumps to an external bucket, or letting a compromised npm package beacon secrets out.

**Default-deny egress with an FQDN allowlist stops all of those dead in their tracks.** Roll it out practically: run in **log-only observation mode for two weeks**, catalog legitimate destinations (payments, IdP, observability), allowlist them, and then flip enforcement on. Pair egress controls with **Private Endpoints** for databases, object stores, [[term:cloud-kms]], and [[term:secret-manager]], plus IMDSv2 enforcement (`hop limit = 1`, IMDSv1 disabled). Add **[[term:mtls]]** between internal workloads so services verify cryptographic peer identity instead of trusting VPC placement.

```yaml title="good/k8s-egress-policy.yaml"
# GOOD: default deny; allow only cluster DNS and the FQDN-allowlisting egress proxy
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: pdf-worker-egress-restrict
  namespace: tier1-apps
spec:
  podSelector:
    matchLabels:
      app: pdf-worker
  policyTypes: ["Ingress", "Egress"]
  ingress:
    - from:
        - podSelector:
            matchLabels:
              app: api-gateway
      ports:
        - protocol: TCP
          port: 8080
  egress:
    # 1. Cluster DNS only
    - to:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: kube-system
      ports:
        - protocol: UDP
          port: 53
        - protocol: TCP
          port: 53
    # 2. Mandatory FQDN-allowlisting egress proxy
    - to:
        - podSelector:
            matchLabels:
              app: egress-allowlist-proxy
      ports:
        - protocol: TCP
          port: 3128
```

Notice that `169.254.169.254` (cloud IMDS) and internal RFC 1918 ranges are absent from the policy: even if an [[term:ssrf]] bug survives in application code, the network layer drops the packet. For Tier 1 systems, layer DNS firewalls or DNS anomaly monitoring on top to detect DNS-tunneling exfiltration.

## 4.3 Cloud IAM & Workload Identity (Eliminating Static Keys + Pragmatic Fallbacks)

The most frequent—and most preventable—cloud breach vector is **leaked long-lived static credentials** (`AWS_ACCESS_KEY_ID`, GCP service-account JSON keys, perpetual API tokens). Static keys are cloud-scale [[term:bearer-token]]s: copyable, non-expiring, and usable from anywhere.

The modern standard is **banning static access key creation via organization policy and replacing them with [[term:workload-identity]]:**

| Dimension | Static Access Keys (Legacy) | Workload Identity (OIDC / SPIFFE) |
| --- | --- | --- |
| Lifetime | Perpetual unless manually rotated | **Minutes to ~1 hour**, auto-rotated |
| Storage | `.env`, config files, CI secrets, laptops | **No persistent secret key file** (minted at runtime) |
| What is verified | Possession of the string | **Runtime identity** (repo, branch, pod, service account) |
| Blast radius if leaked | Reusable indefinitely from anywhere | Expires quickly; unrenewable outside execution boundary |

Use **[[term:oidc]] federation** for CI/CD deployments (scoping trust strictly to a specific repo/branch/environment) and **[[term:spiffe]]** for cryptographic cross-cloud or container service identities.

### When Workload Identity Isn't Available (On-Prem, Regional IaaS, Legacy APIs)

Practitioners rightly ask: *"What about on-premises servers, legacy clouds, air-gapped CI runners, or third-party APIs that only accept static API keys?"* Keep Workload Identity as your target ideal, and apply **two pragmatic fallback tiers** wherever constraints block full adoption:

1. **Fallback 1 (Preferred): Short-lived certificates & dynamic credentials.** Bridge on-prem hosts into short-lived role assumption (e.g., AWS IAM Roles Anywhere), issue **short-lived client certificates ([[term:mtls]])** from an internal PKI, or mint **short-TTL dynamic DB credentials** via [[term:secret-manager]] / Vault.
2. **Fallback 2 (Unavoidable static keys): Five compensating controls.**
   - **Least privilege + source restrictions**: narrow resource scope plus mandatory source-IP or Private Endpoint allowlists so the raw key string fails elsewhere.
   - **Storage isolation**: never place keys in Git, container images, or shared `.env` files; load from locked-down secret stores into memory at startup.
   - **Zero-downtime dual-slot rotation**: maintain two concurrent slots and rotate automatically (≤ 90 days recommended).
   - **Anomaly alerting + instant Kill Switch**: alert immediately on unexpected source IPs or API calls and keep a one-step revocation procedure ready.
   - **Inventory + expiring [[term:waiver]]**: record owner, purpose, and migration trigger so orphaned keys never linger.

### Least Privilege & Organization-Level Guardrails

Because humans and AI routinely fall back to `Action: "*"` / `Resource: "*"`, establish **hard ceilings above individual IAM roles** (AWS SCPs, GCP Organization Policies, Permission Boundaries): forbid unapproved regions, unencrypted storage, disabling audit logs, or creating static access keys. Even a sloppy service role then cannot disable logging or blow past blast-radius walls.

## 4.4 Secrets Lifecycle: Structuring Out `.env` and Log Leaks

Even with cloud IAM keyless, applications still handle third-party payment keys, email tokens, legacy DB passwords, and webhook signing secrets. Keep plaintext files out of the entire lifecycle:

- **Eliminate shared `.env` files** containing real production keys on developer laptops. Production fetches secrets exclusively from **[[term:secret-manager]]** backed by **[[term:cloud-kms]]** via [[term:workload-identity]].
- **Automate dual-key zero-downtime rotation**: issue new key → accept both → verify zero traffic on old key → revoke old key.
- **Wrap secrets in redacting types** so `console.log(config)` or `dbg!(&config)` can never spill raw values into logs or stack traces:

```rust title="good/secret_wrapper.rs"
use core::fmt;
use zeroize::Zeroizing;

/// Structurally prevents accidental secret leaks in Debug/Display logs
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    /// Funnel every secret read through an explicit, auditable method name
    pub fn expose_secret(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
```

Pairing `SecretString` with `zeroize` wipes plaintext memory on drop and makes every access point trivially searchable via `expose_secret()`.

:::{note} Background Note: "I Removed the Key With `git revert`" Is Not Remediation
Once a secret is pushed to a remote repository—even briefly—assume automated scanners have already harvested it. History cleanup is optional hygiene; **immediate revocation and rotation is mandatory.**
:::

## 4.5 Execution Isolation: Wasm, Hardened Containers, MicroVMs, and TEEs

:::{note} Background Note: Containers vs. MicroVMs vs. Wasm vs. TEEs
**Containers** share the host OS kernel and isolate process namespaces—fast, but exposed to kernel escapes. **MicroVMs** (e.g., Firecracker) boot a minimal dedicated kernel per workload for stronger isolation. **Wasm sandboxes** run capability-based memory boxes with zero network or filesystem access unless explicitly granted. **TEEs (Confidential Computing)** encrypt data in use inside CPU hardware so even host administrators cannot inspect memory.
:::

Place higher-risk workloads—untrusted document parsers, customer plugins, AI-generated code runners—inside tighter execution boundaries:

| Technology | Isolation Boundary | Key Strength | Best Fit / Tier |
| --- | --- | --- | --- |
| **Wasm Sandbox** | Linear memory + capability permissions | Sub-millisecond startup; zero default OS/network rights | Untrusted PDF/XML parsing, [[term:cdr]], plugins, edge logic (Tier 2) |
| **Hardened Container (Rootless / Distroless)** | Linux namespaces, cgroups, seccomp, AppArmor | Full ecosystem compatibility; strips shells and tools | Standard web APIs and backends (shared host kernel) |
| **MicroVM / gVisor (e.g., Firecracker)** | Minimal guest kernel or syscall mediation | Strongly resists container escapes | AI agent code execution, customer scripts, isolated CI runners |
| **[[term:confidential-computing]] (TEE)** | AMD SEV-SNP / Intel TDX encrypted RAM + attestation | Protects data in use even from cloud host admins | High-assurance key custody and regulated confidential AI (Tier 1) |

Enforce five **non-negotiable container defaults** via IaC and CI gates:
1. **`runAsNonRoot: true`** on minimal Distroless/Scratch images (no `curl`, `sh`, or package managers inside runtime images).
2. **`readOnlyRootFilesystem: true`** (bounded `tmpfs` only where strictly required).
3. **`drop: ["ALL"]` Linux capabilities** and `allowPrivilegeEscalation: false`.
4. **CPU, memory, and PID limits** to stop fork bombs and noisy-neighbor DoS.
5. **Immutable `@sha256:...` digest pinning** (no mutable `:latest` tags).

## 4.6 IaC Policy Gates and Continuous Drift Detection

Manual console edits (`0.0.0.0/0` security groups) and AI-generated Terraform defaults (`public-read` buckets) break architecture diagrams instantaneously. Apply the **[[term:verifier-loop]]** to infrastructure via **[[term:iac]]** (Terraform, OpenTofu, CDK, Kubernetes manifests) with Policy-as-Code gates (OPA/Conftest, Checkov, Trivy) blocking PRs that:

- Open unneeded `0.0.0.0/0` ingress or unapproved `0.0.0.0/0` egress.
- Create public buckets, disable encryption at rest, or omit customer-managed KMS keys.
- Grant wildcard IAM (`*`) or create new static access keys.
- Run `privileged: true`, `root`, writable root filesystems, or `:latest` image tags.
- Disable audit-log encryption or [WORM]{.index term="WORM (tamper-resistant storage)" sort="worm"} retention.

After merge, runtime drift still happens. Pair pre-merge IaC checks with **[[term:asm-cspm]]** driving **[[term:ctem]]** (continuous threat exposure management, NIST SP 800-137) to detect exposed ports, expired certificates, misconfigured buckets, and unused IAM roles continuously.

## 4.7 Design Review & Vendor Acceptance Checklist

- [ ] Is **[[term:egress-control]] (default deny + FQDN allowlist)** enforced alongside ingress minimization, with DB/KMS/Secret Manager behind **Private Endpoints + TLS 1.3** (plus **[[term:mtls]]** or IAM auth internally) and IMDSv1 disabled?
- [ ] Are static access keys eliminated via **[[term:workload-identity]] ([[term:oidc]] / [[term:spiffe]])** where supported—with the five compensating controls applied wherever legacy/external constraints retain static keys—plus org-level IAM guardrails?
- [ ] Are production secrets kept out of Git and shared `.env` files, managed in **[[term:secret-manager]]**, wrapped in redacting types, and rotated with zero downtime?
- [ ] Are workloads matched to **Wasm / hardened containers / MicroVMs / [[term:confidential-computing]]**, enforcing non-root, read-only FS, dropped capabilities, resource limits, and digest pinning?
- [ ] Is infrastructure codified in **[[term:iac]]** with pre-merge Policy-as-Code gates and continuous **[[term:asm-cspm]]** / **[[term:ctem]]** drift monitoring?

:::{tip} Design Exercise 4.1: Contain an SSRF Across Five Defense Layers
An organization deployed a Kubernetes service that downloads PDFs from user-supplied URLs, extracts text, and summarizes them with an AI API. Currently the container runs as `root`, egress is wide open, a long-lived AWS key sits in `.env`, the IAM role is `PowerUserAccess`, and error logs dump all environment variables. **(1)** Trace the four-step kill chain from SSRF to full account takeover. **(2)** Specify controls across egress/network, IAM (Workload Identity), secrets, sandboxing (Wasm / hardened containers), and IaC gates so even an unpatched SSRF stays contained.
:::

## 4.8 References & Primary Standards

- NIST SP 800-207 (Zero Trust Architecture) & NIST SP 800-137 (ISCM)
- [SPIFFE]{.index term="SPIFFE / SPIRE" sort="spiffe"} / SPIRE Specification ([Workload Identity]{.index term="workload identity" sort="workload identity"})
- [Confidential Computing]{.index term="Confidential Computing (TEE)" sort="confidential computing"} Consortium Technical Overview (TEE / Remote Attestation)
- Kubernetes Documentation: Network Policies & Pod Security Standards
- Open Policy Agent (OPA), Conftest, Checkov & Trivy
