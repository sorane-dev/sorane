---
title: Chapter 1. Identity, Sender-Constrained Tokens, and AuthZEN Human Consent via mikaki
description: Layer 1 integration guide for uniting mikaki Passkey/OIDC authentication, RFC 9700/DPoP sender-constrained tokens, and AuthZEN human consent across sorane-send, Remote MCP, and Mode 3 sorane studio.
lang: en
author: Sorane Architecture Working Group
date: "2026-12-30"
status: draft
---

# Chapter 1. Identity, Sender-Constrained Tokens, and AuthZEN Human Consent via `mikaki`

`sorane-dev/mikaki` (`auth.mikaki.org`) is the unified Passkey/WebAuthn, OIDC, and externalized consent plane for all hosted Sorane Layer 1 and Layer 2 surfaces. Rather than reimplementing login flows, session stores, or approval dialogs in each service, `send`, Remote MCP (`sorane mcp` over Streamable HTTP), and Mode 3 `sorane studio` integrate directly with [[term:mikaki]] (`crates/webauthn`, `crates/oidc`, `crates/auth`, `crates/identity`, and `crates/worker`).

## 1.1 Cross-Service Identity Architecture and Assurance Tiers

Figure 1.1 shows how a single `mikaki` identity and policy plane mediates authentication, sender-constrained token issuance, and explicit human consent across all three relying parties.

```d2 alt="Cross-service identity integration diagram showing a human operator or user authenticating with a Passkey to mikaki (auth.mikaki.org), which issues RFC 9700 and DPoP sender-constrained tokens and evaluates AuthZEN policies for three relying parties: sorane-send for organizer signing and ledger collection, Remote MCP (Streamable HTTP) for read-only vs. human-confirmed mutating tools, and Mode 3 sorane studio for env.ARTIFACTS fork provisioning and AAL3 mainline merge approval, with all events logged to a WORM audit store" caption="Figure 1.1 Unified mikaki Passkey/OIDC, DPoP Token Binding, and AuthZEN Consent Integration"
direction: right

user: "Human Operator / User\nWebAuthn Passkey (AAL2+/AAL3)\nDPoP Client Key Pair"
mikaki: "mikaki (auth.mikaki.org)\nOIDC (RFC 9700) + DPoP\nAuthZEN PDP & Consent UI" { shape: cylinder }
send: "sorane-send\nOrganizer Signing Gate\nVault / OID4VP & Ledger Pull"
mcp: "Remote MCP (Streamable HTTP)\nDefault Read-Only Tools\nHuman Consent for Mutations"
studio: "Mode 3 sorane studio\nenv.ARTIFACTS Fork Control\nPasskey AAL3 Merge Approval"
worm: "WORM Audit Store\nPseudonymous Principal ID\nAAL, jkt, AuthZEN Decision" { shape: cylinder }

user -> mikaki: "1. Passkey Auth + PKCE S256"
mikaki -> send: "2a. DPoP Token (aud=send)"
mikaki -> mcp: "2b. DPoP Token (aud=mcp)"
mikaki -> studio: "2c. DPoP Token (aud=studio)"
send -> mikaki: "AuthZEN Check"
mcp -> mikaki: "AuthZEN + Consent"
studio -> mikaki: "AAL3 Step-Up Check"
mikaki -> worm: "Non-PII AuthN/AuthZ Events"
```

### Assurance Mapping (DS-511 / NIST SP 800-63-4)

| Relying Party Surface | Required IAL / AAL / FAL | Step-Up Trigger |
| --- | --- | --- |
| Standard contributor login (`sites` draft review, `studio` read/preview, `send` applicant session) | IAL2 equivalent / **AAL2+** (synced passkeys permitted) / FAL2 | Routine session authentication |
| Privileged release approval, `studio` main-branch promotion, `send` organizer signing & ledger export, `sites` `publisher`/`owner` live publish, Remote MCP destructive tools | IAL2+ / **AAL3 (device-bound FIDO2 hardware key)** / FAL3 target | Fresh WebAuthn assertion per high-risk action |

## 1.2 RFC 9700 Hardening, DPoP Sender Constraints, and Token Exchange

Every relying party integrating `mikaki` MUST enforce strict OAuth 2.0 / OIDC hardening:

1. **Grant & PKCE Enforcement (RFC 9700)**: Only Authorization Code with **PKCE (`S256`)** and exact byte-for-byte `redirect_uri` matching is permitted. Implicit and Resource Owner Password Credentials (ROPC) grants are disabled at the IdP and rejected by relying parties.
2. **Sender-Constrained Tokens ([[term:dpop]], RFC 9449)**: Browser SPAs (`studio`, `send`, `sites` admin) and Remote MCP clients generate a non-extractable client key pair (`WebCrypto` / hardware keystore), attach a fresh `DPoP` proof JWT (`htm`, `htu`, `iat`, `jti`, `ath`) on every protected API call, and rely on `mikaki` binding the public key thumbprint (`cnf.jkt`) into the issued access token. Bare bearer tokens are rejected on privileged endpoints.
3. **Strict Audience, Scope, and TTL Ceilings**:
   - Every access token targets a single `aud` / `resource` (`send`, `mcp`, `studio`, or `sites-admin`) with narrow functional scopes—wildcard scopes are prohibited.
   - Access token lifetime MUST NOT exceed **{{access_token_ttl_minutes}} minutes**; session lifetime MUST NOT exceed **{{retention_session_hours}} hours**.
   - Refresh tokens are **prohibited for privileged AAL3 operations**; where used for low-risk sessions, they enforce single-use rotation with immediate token-family revocation upon reuse detection.
4. **Narrowed Downstream Delegation (RFC 8693)**: When a backend Worker (such as `studio` Worker calling an internal verification service) acts on a user's behalf, it performs RFC 8693 Token Exchange to mint a strictly down-scoped, short-lived downstream token—never forwarding the caller's original token across trust boundaries.

## 1.3 AuthZEN Human Consent Across Relying Parties

Authorization decisions are externalized to `mikaki`'s [[term:authzen]] / OPA Rego Policy Decision Point (PDP) rather than hardcoded inside application handlers.

### Integrating `sorane-send`

- **Organizer Administration**: `send` delegates organizer identity verification and high-risk actions (portal signing authorization, encrypted ledger batch download, and VC issuance approval) to `mikaki` AAL3 + AuthZEN evaluation.
- **Applicant Claim Pull**: Inside `/app/guide/`, applicants may optionally draw verified attributes from [[term:owner-vault]] (client-side AEAD decryption keyed by Passkey), OID4VP Wallet presentations, or GitHub OAuth—keeping raw PII strictly inside client memory and E2EE envelopes without exposing plaintext to `mikaki` or `send` relays.
- **X.509 / CSCA Convergence**: `mikaki/crates/identity` delegates X.509 and CSCA CRL validation to `sorane-trust`, ensuring identical trust-anchor semantics across `mikaki` and `send`.

### Integrating Remote MCP (`sorane mcp` Streamable HTTP)

- **Default Read-Only Baseline**: Unattended AI agents connecting to Remote MCP receive only read-only tool scopes (`readOnlyHint: true`, `destructiveHint: false` such as `workspace_list`, `mark_lint`, `xml_audit`, `pdf_audit`, `faq_eval`).
- **Explicit AuthZEN + Human Consent Gate**: Any tool carrying `destructiveHint: true` or causing external state transitions (e.g., `faq_propose` submission or triggering a fork write) submits an AuthZEN request (`subject`, `action`, `resource`, `context`). Policy evaluation denies autonomous agent execution without an active, scoped human consent grant—and strictly prohibits injecting a human operator's broad Passkey session token into an agent runtime (`SEC-AI-02`).

### Integrating Mode 3 `sorane studio`

- **Task Start & Ephemeral Fork Minting**: Authenticated via `mikaki` DPoP, the human operator initiates an AI editing task; Studio Worker verifies AuthZEN permission, forks the target [[term:artifacts]] repository, and mints an agent-only write token capped at **{{fork_token_ttl_seconds}} seconds** (never a `mikaki` user token).
- **Passkey AAL3 Merge Approval**: Promoting an AI fork to the main branch invokes a fresh `mikaki` AAL3 WebAuthn challenge over the exact commit SHA and diff summary, followed immediately by `revokeToken()` on the ephemeral fork token.

## 1.4 Revocation Propagation and Cross-Service Audit Correlation

- **Atomic Emergency Revocation**: Offboarding or compromise revocation in `mikaki` terminates active IdP sessions, invalidates refresh token families, and propagates revocation events across `send`, Remote MCP, and `studio` within **{{offboarding_emergency_minutes}} minutes** (and immediately for active AI fork tokens).
- **Correlated WORM Audit Trail**: Every authentication, DPoP verification failure, AuthZEN denial, and AAL3 approval emits a structured UTC JSON record containing pseudonymous `principal_id`, `aal`, `dpop_jkt`, `aud`, `authzen_decision_id`, and `outcome`—strictly excluding plaintext PII and secrets—to the 3-year WORM audit store.

## 1.5 Chapter 1 Normative Requirements

:::requirement{id=INT-IAM-01 title="Unified mikaki Passkey/OIDC Integration Across Hosted Layer 1 and Layer 2 Services" level=MUST status=active basis=SEC-SYS-08 since=2026.12 component=iam profile=cloud}
`sorane-send`, Remote MCP (`sorane mcp`), and Mode 3 `sorane studio` MUST authenticate human operators exclusively via `mikaki` Passkey/OIDC, enforcing AAL2+ for standard sessions and fresh device-bound FIDO2 AAL3 assertions for release, merge, signing, and ledger-export approvals.
:::

:::requirement{id=INT-IAM-02 title="RFC 9700, DPoP Sender-Constrained Tokens, and Single-Audience Isolation" level=MUST status=active basis=SEC-SYS-09 since=2026.12 component=iam profile=cloud}
All cross-service OAuth 2.0 / OIDC integrations MUST enforce Authorization Code + PKCE (`S256`), exact redirect URI matching, DPoP (RFC 9449) sender constraints on privileged paths, single-audience tokens with TTL `<= {{access_token_ttl_minutes}}` minutes, and zero raw token forwarding across service boundaries.
:::

:::requirement{id=INT-IAM-03 title="AuthZEN Externalized Policy and Human Consent for Remote MCP and Hosted Actions" level=MUST status=active basis=SEC-AI-02 since=2026.12 component=mcp profile=cloud}
Remote MCP servers and hosted Layer 1 control planes MUST evaluate externalized AuthZEN/Rego policies before invoking state-mutating or destructive actions, MUST require explicit human consent for non-idempotent effects, and MUST prohibit passing human Passkey tokens into autonomous AI agent contexts.
:::
