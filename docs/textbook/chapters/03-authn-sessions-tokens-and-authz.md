---
title: Chapter 3. Authentication, Sessions, Tokens, and Authorization Architecture
description: Why passwords fail against AitM phishing and how Passkeys/WebAuthn solve it, a deep dissection of why omnipotent bearer tokens collapse (six lethal anti-patterns and five modern token principles covering BFF+hardened cookies, strict JWT validation, DPoP/mTLS, RFC 8693 Token Exchange, and PKCE), Zero Standing Privileges (ZSP/JIT), atomic authorization predicates, and negative authorization matrices.
lang: en
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# Chapter 3. Authentication, Sessions, Tokens, and Authorization Architecture

:::lead
Trace enough web and API breaches back to their root cause and two failures dominate: **mishandled tokens** and **authorization checks separated from data mutations.** Influenced by tutorials and generative AI defaults, teams casually ship designs where **one long-lived, omnipotent [[term:bearer-token]] unlocks the entire platform.** This chapter is the centerpiece of Part I—unpacking authentication, token handling, privileged access, and authorization from first principles.
:::

## 3.1 Incident Scenario: How "Reasonable" Choices Created an Unstoppable Master Key

A mid-sized B2B SaaS team rebuilt its legacy app into a React SPA backed by microservices. The engineers were neither careless nor inexperienced; they read popular blog posts, checked official quickstarts, and leaned on AI coding tools to move quickly. What makes this story frightening is that **every single compromise sounded completely reasonable in isolation.**

First came login architecture. "Since we're splitting into microservices, stateless [[term:jwt]] tokens scale better than looking up Redis on every request—and the quickstart uses JWT." So the auth server issued RS256-signed [JWTs]{.index term="JWT" sort="jwt"}. During internal testing, users complained about logging in every morning. Properly implementing refresh-token rotation felt like extra sprint work, so the team bumped access-token lifetime (`exp`) to seven days "for now" and stored the token in `localStorage`, just like the SPA tutorials showed. "We're on HTTPS and RS256 prevents tampering," everyone agreed.

As microservices multiplied—Documents, Billing, Approvals, Integrations—wiring service-to-service token exchange under RFC 8693 looked heavy. Instead, the API gateway forwarded the caller's raw `Authorization: Bearer <jwt>` straight to every downstream service. "Every service knows who the user is, and the code stays clean." Scopes collapsed into a single coarse `scope: "api:access"` because finer scopes felt tedious, and `aud` (Audience) validation was skipped because "we only have one product right now." Finally, while chasing a mysterious `401` shortly after launch, someone logged full request headers at the reverse proxy and forgot to turn it off.

The trigger was tiny: an update to an embedded third-party help widget (or one minor [XSS]{.index term="XSS (Cross-Site Scripting)" sort="xss"} bug) read the token string out of `localStorage`. Around the same time, engineers in another team viewing troubleshooting logs had access to historical plaintext `Authorization` headers.

What followed was devastating. The stolen string was a pure **[[term:bearer-token]]**, bound neither to a client device nor to a specific target service. From a laptop with `curl`, an attacker replayed that header for seven full days across Documents, Billing, and Approvals. When ops noticed anomalous traffic and clicked "Disable User," nothing stopped—stateless JWTs stay valid until expiration as long as their signature checks out. Worse, those same master tokens sat inside Billing logs, fueling lateral movement ([[term:privilege-escalation]]) until a hurried update endpoint missing `WHERE owner_id = ?` ([[term:idor]]) enabled cross-tenant tampering.

Nobody on that team wrote reckless code on purpose. **"Scales better," "follows the sample," "better UX," "fix next sprint," and "we're still small"** quietly assembled an irrevocable master key. Neither TLS nor RS256 signatures could rescue a flawed trust model.

## 3.2 Authentication Principles: Beyond Passwords to Phishing-Resistant Passkeys

Before dissecting tokens, let us lock down the front door: authentication (proving *who* is calling).

For years, organizations treated "password + SMS or 6-digit TOTP code" as the gold standard of MFA. Widespread **Adversary-in-the-Middle (AitM) phishing proxies** shattered that assumption. When a victim lands on a look-alike site (`login.example-corp.net`), the reverse proxy relays both the password and the live 6-digit code straight to the genuine server in real time, walking away with a real session cookie or token. Human vigilance cannot beat a proxy forwarding live codes in milliseconds.

The structural answer is **phishing-resistant authentication via Passkeys / WebAuthn (FIDO2).** In [WebAuthn]{.index term="WebAuthn" sort="webauthn"}, the browser cryptographically binds the *actual origin domain* into the signed assertion. Even if a phishing site clones the login page down to the last pixel, the browser signs `login.example-corp.net`—and the genuine server (`login.example.com`) **mathematically rejects it every time.**

:::{note} How the Attack Works: Why AitM Proxies Defeat SMS and TOTP
A traditional **AitM reverse proxy** sits invisibly between victim and real login server. Whatever the user types—password plus live 6-digit authenticator code—passes right through to the real site, which hands back an authentic session cookie directly to the attacker. [Passkeys]{.index term="Passkeys (WebAuthn / FIDO2)" sort="passkeys"} (WebAuthn) break this entire attack class because the browser cryptographically binds the origin domain into the signature; a bogus domain cannot produce a valid assertion for the genuine site.
:::

In production, scale authentication strength to action risk using [[term:ial-aal-fal]] (Identity, Authentication, and Federation Assurance Levels under NIST SP 800-63-4). Routine browsing uses a standard Passkey session, while irreversible operations—account recovery, privilege elevation, high-value transfers, and production release approvals ([[term:hitl]])—require recent re-authentication ([step-up authentication]{.index term="step-up authentication" sort="step-up authentication"}).

On consumer (B2C) apps or environments with legacy managed devices, mandating Passkeys for every user on day one can cause lockouts and support overload. Roll out pragmatically: **mandate Passkeys first for admins, engineers, privileged actions, and high-assurance paths**, while migrating general users via enrollment nudges, stronger anomaly detection, and phased deprecation of weaker factors.

:::{note} Background Note: AuthN vs. AuthZ, and OIDC vs. OAuth 2.0
- **Authentication (AuthN)** verifies *who* sent the request (e.g., signing in with a Passkey).
- **Authorization (AuthZ)** decides *whether that actor may perform this action on this resource* (e.g., updating invoice #42).
- **[[term:oauth2]]** is an *authorization* framework for delegating scoped API access—not an identity protocol.
- **[[term:oidc]]** layers an *authentication* protocol (ID tokens) on top of OAuth 2.0. Many real breaches start when teams confuse the proof of identity (ID token) with the key for calling APIs (access token).
:::

## 3.3 The Dark Side of Token Handling — Why Omnipotent Bearer Tokens Fail

Now for the core of this chapter. In design reviews, we constantly see *"we issue one JWT on login and pass `Authorization: Bearer ...` to every API."* Let us break down exactly why that fails.

### A Bearer Token Is Cash Dropped on the Sidewalk

The word *bearer* in **[[term:bearer-token]]** (RFC 6750) comes from finance: a bearer bond pays **whoever physically holds the paper.** Servers cannot distinguish the rightful owner from a thief. It is not a bank vault requiring ID—it is a hundred-dollar bill dropped on the pavement.

Engineers often comfort themselves that "HTTPS keeps tokens encrypted." TLS protects *only* bytes in transit on the wire. Tokens leak constantly off the wire:

- Browser XSS, compromised npm dependencies, or rogue browser extensions reading storage
- Reverse proxies, API gateways, error trackers (e.g., Sentry), and app logs recording `Authorization` headers
- Shell histories, crash dumps, and CI/CD build logs
- `Referer` headers or URL query parameters leaking to third-party origins
- Compromise of any downstream microservice that received the forwarded token

Never pray that tokens won't leak. Design so that **even if a token string leaks, it can do almost nothing, expires quickly, and cannot be replayed from another device or against another service.**

### Six Lethal Anti-Patterns to Reject Immediately in Review

1. **Catch-all scopes & missing `aud` (Audience) checks.** One token carries `scope: "api:*"`, and APIs never verify `aud`. Your profile service, billing service, and admin deletion API all open with the same master key.
2. **Confusing ID tokens with access tokens.** An [[term:oidc]] **ID token** proves login *to the client app*; its `aud` is the client itself. Accepting an ID token at a backend API "because our IdP signed it" lets tokens meant for one client be replayed elsewhere.
3. **Long-lived, unrevocable stateless [[term:jwt]]s.** Issuing 24-hour to 30-day stateless JWTs just to avoid a lookup means terminated employees, lost laptops, and revoked sessions **keep full access until `exp` finally runs out.**
4. **JWT validation bugs & the "Base64 equals encryption" myth.** Misconfigured libraries allow `alg: "none"` or key-confusion attacks (`HS256` verifying with an `RS256` public key). Missing checks on `iss`, `aud`, `exp`, `nbf`, and `typ` are rampant—as is cramming PII or secrets into signed JWS payloads under the false belief that Base64URL hides them.
5. **Storing raw tokens in `localStorage` / `sessionStorage`.** Any JavaScript executing in the page—XSS, compromised third-party widgets, ad tags—can read Web Storage effortlessly.
6. **Forwarding raw user tokens downstream ([[term:confused-deputy]] & token replay).** When Service A blindly passes the caller's bearer token to Services B, C, and D, compromising a low-trust log-aggregation service hands attackers valid user tokens for billing and admin APIs.

:::{note} Background Note: A JWT (JWS) Is Just Signed JSON on a Post-it Note
A standard [[term:jwt]] (JWS) is three Base64URL-encoded segments joined by dots: `header.payload.signature`. Anyone can decode the header and payload in one second with browser DevTools or `base64 -d`. A signature guarantees **integrity (not tampered with)**—never **confidentiality (hidden).** Keep secrets out of JWS payloads; use opaque server-side session IDs or explicit JWE encryption when payloads must stay secret.
:::

### Five Principles of Modern Token Architecture

Escape omnipotent bearer tokens by layering five standards-based patterns:

```d2 alt="Architecture showing browsers holding only HttpOnly Secure cookies to a BFF, the BFF using PKCE and DPoP or mTLS to acquire short-lived narrow tokens, and microservices downscoping via RFC 8693 Token Exchange instead of forwarding raw tokens" caption="Figure 3.1 Modern token handling without omnipotent bearer tokens"
direction: down

browser: "Browser / SPA\nHolds zero OAuth tokens\nHttpOnly/Secure cookie"
bff: "BFF (Tier 1)\nSession store & CSRF checks\nPKCE + token refresh"
idp: "Authorization Server / IdP\nPasskeys (WebAuthn)\nShort-lived AT + RT rotation" { shape: cylinder }
svc_a: "API Service A\naud=service-a / scope=docs:read\nDPoP proof & strict JWT checks"
svc_b: "API Service B\naud=service-b / scope=billing:read\nDownscoped via Token Exchange"

browser -> bff: "Cookie (__Host-sid)\n+ CSRF defense"
bff -> idp: "OAuth 2.1 + PKCE\n+ DPoP / mTLS"
bff -> svc_a: "Short-lived, narrow AT\n(+ DPoP proof)"
svc_a -> idp: "RFC 8693 Token Exchange\n(downscope for downstream)"
svc_a -> svc_b: "service-b scoped token\n(no raw token forwarding)"
```

#### Principle 1: Keep Tokens Out of Browsers — BFF + Hardened Cookies

For browser-based web apps and SPAs, **[[term:bff]] (Backend for Frontend)** is the strongest default. The [BFF]{.index term="BFF (Backend for Frontend)" sort="bff"} holds, refreshes, and attaches OAuth tokens entirely on the server; the browser receives only an opaque, CSPRNG-generated session identifier inside a hardened cookie carrying all four **[[term:cookie-attributes]]**:

- `HttpOnly`: blocks JavaScript access, stopping direct XSS session theft.
- `Secure`: restricts delivery strictly to HTTPS.
- `SameSite=Lax` (or `Strict` for admin consoles): curtails unintended cross-site sending.
- `__Host-` prefix (e.g., `__Host-sid`): forces browsers to require `Secure`, `Path=/`, and no `Domain` attribute, blocking subdomain cookie-tossing attacks.

Cookies require **[[term:csrf]]** defenses on every state-changing request (`POST`/`PUT`/`PATCH`/`DELETE`): combine Fetch Metadata (`Sec-Fetch-Site`) and `Origin` header validation, or pair them with synchronizer CSRF tokens. Serving the BFF same-origin also eliminates complex [[term:cors]] configurations entirely (and remember: [CORS]{.index term="CORS" sort="cors"} relaxes browser reads—it is never an authorization boundary).

#### Principle 2: Least Scope, Strict `aud`, Short TTLs, and Refresh Token Rotation

Bind every access token to **one purpose (minimal `scope`), one destination (single `aud`), and a short lifetime** (concrete defaults live in Appendix D.1).

Compare dangerous JWT parsing against strict, fail-closed verification:

```ts title="bad/verify-jwt.ts"
// BAD: decodes without verifying signature, algorithm, issuer, audience, or token type
import { decodeJwt } from "jose";

export function authenticate(authHeader: string) {
  const token = authHeader.replace("Bearer ", "");
  // Anyone can forge any sub or role!
  const payload = decodeJwt(token);
  return { userId: String(payload.sub), role: String(payload.role) };
}
```

AI assistants and hurried patches frequently call `decode` instead of `verify`, or omit `issuer`/`audience`/`algorithms`. Worse, **positive tests pass 100% of the time with valid tokens**, masking the bug completely.

A safe verifier fails closed on every claim:

```ts title="good/verify-jwt.ts"
import { jwtVerify } from "jose";

export interface VerifiedActor {
  readonly userId: string;
  readonly tenantId: string;
  readonly scopes: ReadonlySet<string>;
}

const EXPECTED_ISSUER = "https://idp.example.com";
const EXPECTED_AUDIENCE = "https://docs-api.example.com";
const ALLOWED_ALGS = ["ES256", "EdDSA"]; // Explicit allowlist blocks alg:none & key confusion

export async function verifyAccessToken(
  token: string,
  jwks: Parameters<typeof jwtVerify>[1],
  requiredScope: string,
): Promise<VerifiedActor> {
  const { payload, protectedHeader } = await jwtVerify(token, jwks, {
    issuer: EXPECTED_ISSUER,
    audience: EXPECTED_AUDIENCE,
    algorithms: ALLOWED_ALGS,
    clockTolerance: 30,
    requiredClaims: ["sub", "iss", "aud", "exp", "iat", "jti", "tenant_id"],
  });

  // Reject ID tokens replayed as access tokens (RFC 9068)
  if (protectedHeader.typ !== "at+jwt") {
    throw new AuthError("invalid token type: expected access token");
  }

  const scopeClaim = typeof payload.scope === "string" ? payload.scope : "";
  const scopes = new Set(scopeClaim.split(" ").filter(Boolean));
  if (!scopes.has(requiredScope)) {
    throw new AuthError(`missing required scope: ${requiredScope}`);
  }

  return {
    userId: String(payload.sub),
    tenantId: String(payload.tenant_id),
    scopes,
  };
}
```

Notice three structural defenses: (1) `algorithms` is explicitly allowlisted to block `alg: none` and key confusion; (2) `typ: "at+jwt"` (RFC 9068) rejects replayed ID tokens; (3) `audience` and `requiredScope` must match before a `VerifiedActor` can ever be constructed. To preserve smooth UX with short access tokens, enable **refresh token rotation**: rotate on every use, and if a previously spent refresh token reappears, treat it as theft and revoke the entire token family immediately. For Tier 1 immediate revocation, pair short TTLs with server-side session/family tracking or `jti` revocation checks.

#### Principle 3: Sender-Constrained Tokens (DPoP / mTLS)

Where a BFF does not fit—native mobile apps, CLIs, edge-to-edge calls, external developer APIs—or as extra [[term:defense-in-depth]] on Tier 1 systems, replace bearer tokens with **sender-constrained tokens**: **[[term:dpop]] (RFC 9449)** at the application layer or **[[term:mtls]] (RFC 8705)** at the transport layer.

With **[[term:dpop]]**, the client generates a non-exportable keypair locally and presents its public key during token issuance. The authorization server embeds that key's thumbprint (`jkt`) inside the token's `cnf` claim. On every API request, the client signs a fresh **DPoP Proof JWT** binding:

- `htm` (HTTP method) and `htu` (target URL)
- `iat` (timestamp) and `jti` (unique one-time nonce preventing replay)
- `ath` (SHA-256 hash of the attached access token, preventing token substitution)
- Optional server-issued `nonce` (preventing pre-computed proofs)

The API checks both the access token and the [DPoP]{.index term="DPoP (RFC 9449)" sort="dpop"} proof: thumbprint matches `cnf.jkt`, `htm`/`htu`/`ath` match the live request, and `jti` has not been seen. Stealing the access token string from logs or memory now yields **zero usable access without the client's private key.**

Stay honest about one limitation: **DPoP cannot fully defeat live in-tab XSS inside a browser SPA.** An attacker executing JS in the tab can ask WebCrypto (`extractable: false`) to sign fresh proofs on their behalf—even if they cannot export the private key. DPoP still kills offline replay and works wonderfully with hardware-backed mobile keystores (Secure Enclave / Android Keystore); for browsers, keep **BFF + hardened cookies + [[term:strict-csp]]** as your primary defense. For internal machine-to-machine links where you control TLS termination, certificate-bound **[[term:mtls]] (RFC 8705)** is exceptionally strong.

If legacy IdPs or B2B partners cannot adopt DPoP immediately, protect admin and privileged routes with Passkeys/mTLS first and constrain transitional bearer paths using **short TTLs (5–15 min), refresh-token rotation, tight `aud`/`scope`, and network allowlists.**

#### Principle 4: Downscope Across Services — Never Forward Raw Tokens (RFC 8693)

When Service A needs data from Billing Service B, never forward the user's raw `aud=service-a` token. Use **[[term:token-exchange]] (RFC 8693)**: Service A authenticates itself (e.g., via [mTLS]{.index term="mTLS (mutual TLS)" sort="mtls"}) and exchanges the upstream token for a **fresh, shorter-lived token restricted to `aud=service-b` and `scope=billing:summary:read`.** Even if Service B is later compromised, tokens harvested from its memory cannot touch Service A or admin endpoints.

If a commercial IdP lacks RFC 8693 support (or adds unacceptable latency), have your **BFF or API gateway mint short-lived, narrow-`aud`/`scope` internal tokens**, or pass **signed internal assertion headers protected by [[term:mtls]]**—achieving the same blast-radius reduction without blocking on IdP limits.

#### Principle 5: OAuth 2.1 Hygiene — Mandatory PKCE and Exact `redirect_uri`

**[[term:pkce]]** (RFC 7636) is no longer just for mobile apps—[OAuth 2.1]{.index term="OAuth 2.1" sort="oauth"} mandates it for **every authorization-code client, including confidential BFFs.** Lock `redirect_uri` to **exact string matches** (no wildcards like `https://*.example.com/*`), verify `state` against [CSRF]{.index term="CSRF" sort="csrf"} and `nonce` against [OIDC]{.index term="OIDC (OpenID Connect)" sort="oidc"} replay, and ban both the Implicit flow and ROPC (Resource Owner Password Credentials) in new systems.

## 3.4 Privileged Access: Zero Standing Privileges (ZSP/JIT) & Break-Glass

Production admin roles are attackers' top prize. Leaving permanent `AdministratorAccess` or DB-drop privileges attached to everyday developer accounts turns one stolen laptop into a total outage.

Adopt **[[term:zsp-jit]] (Zero Standing Privileges / Just-in-Time)**: in normal state, *nobody* holds standing production admin rights. When an incident or maintenance task requires elevation, an engineer requests a scoped role tied to a ticket and reason; after peer approval (or pre-authorized emergency rules), a **time-bound session (typically 30 minutes to 2 hours)** activates and automatically expires with full audit logging. Small teams do not need expensive commercial PAM suites on day one—**cloud-native short-lived role assumption (`AssumeRole` / temporary group elevation) with ticket linkage, Slack/chat notifications, and 1–2 hour expiry** captures most of the risk reduction immediately.

Keep a tiny, isolated set of **[[term:break-glass]]** emergency accounts in case the IdP or JIT workflow itself fails. Protect [break-glass]{.index term="break-glass accounts" sort="break-glass"} accounts with split-custody hardware security keys locked offline, **fire immediate high-priority alerts to all security owners on any login**, and mandate post-use review plus credential rotation within 24 hours.

## 3.5 Authorization: Models, Atomic Predicates, and Negative Matrices

Once authentication establishes *who* is calling and for *which* service, authorization answers *whether this action is permitted*.

### Choosing RBAC / ABAC / ReBAC and Separating PDP / PEP

Pick the simplest **[[term:rbac-abac-rebac]]** model matching your domain. Simple internal apps fit **RBAC** (admin/editor/viewer). Contextual rules—business hours, department, [[term:tlp]] label, or [[term:device-posture]]—call for **ABAC**. Nested folder sharing and team hierarchies fit **ReBAC**. As services grow, scattershot `if` blocks drift apart; centralizing rules inside a **PDP (Policy Decision Point, e.g., [[term:authzen]])** while keeping API handlers focused as **PEPs (Policy Enforcement Points)** keeps decisions consistent via **[[term:pdp-pep]]** separation.

### Why Check-then-Act Creates IDOR and TOCTOU Bugs

One of the most frequent vulnerabilities—and a favorite AI mistake—is separating authorization checks from data mutations:

```ts title="bad/update-doc.ts"
// BAD: check and mutation are split across two separate queries
async function updateDocument(db: D1Database, userId: string, docId: string, body: string) {
  const row = await db
    .prepare("SELECT owner_id FROM docs WHERE id = ?")
    .bind(docId)
    .first<{ owner_id: string }>();

  if (!row || row.owner_id !== userId) {
    throw new Error("forbidden");
  }
  // Copy-pasting this handler without the `if` block creates instant IDOR.
  // Ownership changing between SELECT and UPDATE creates a TOCTOU race.
  await db
    .prepare("UPDATE docs SET body = ? WHERE id = ?")
    .bind(body, docId)
    .run();
}
```

Use an **atomic authorization predicate** instead—folding tenant and ownership directly into the mutating `WHERE` clause:

```ts title="good/update-doc.ts"
// GOOD: authorization binds atomically into the SQL WHERE clause; != 1 fails closed
export async function updateDocument(
  db: D1Database,
  actor: VerifiedActor, // Compiler prevents skipping verifyAccessToken
  docId: string,
  body: string,
): Promise<{ updated: true }> {
  const result = await db
    .prepare(
      `UPDATE docs
          SET body = ?, updated_at = unixepoch()
        WHERE id = ?
          AND tenant_id = ?
          AND owner_id = ?`,
    )
    .bind(body, docId, actor.tenantId, actor.userId)
    .run();

  if (result.meta.changes !== 1) {
    // Do not distinguish "missing" from "not authorized" (prevents ID enumeration)
    throw new ForbiddenOrNotFoundError();
  }
  return { updated: true };
}
```

Three invariants lock together here: (1) zero gap between check and update eliminates [[term:toctou]]; (2) requiring `VerifiedActor` instead of raw `userId: string` makes the compiler reject handlers that forgot token verification; and (3) returning the exact same `404`-class error when zero rows update stops ID enumeration. Layered on top of Chapter 2's **[[term:rls]]**, even a future forgotten `WHERE tenant_id = ?` is caught by the database engine.

### The Deterministic Verifier: A Negative Authorization Matrix

A hundred passing happy-path tests ("owner updates own document") catch zero authorization bypasses. Run a table-driven **negative authorization matrix** in CI on every PR:

| Test Case (Negative + Positive) | Expected Result | Defect Caught Automatically |
| --- | --- | --- |
| Unauthenticated / malformed token | `401` reject | Missing auth middleware |
| Tampered signature / `alg: none` / expired | `401` reject | `decodeJwt()` misuse or missing alg check |
| Wrong `aud` / replayed ID token | `401` reject | Missing `aud` or `typ: "at+jwt"` check |
| Missing `scope` / missing or mismatched DPoP `ath` | `401` / `403` reject | Missing sender constraint or scope check |
| Cross-tenant user supplying real `docId` | `404` reject | Tenant leak, [[term:idor]], missing RLS |
| Same-tenant non-owner | `404` reject | Missing `owner_id` predicate |
| Admin account (not JIT-elevated) | `404` reject | [[term:zsp-jit]] violation / standing privilege |
| Legitimate owner (valid `aud`, `scope`, DPoP) | `200` allow | Positive regression guard |

The moment an AI refactor or new feature deletes one verification line or `WHERE` condition, CI turns red within seconds.

## 3.6 Design Review & Vendor Acceptance Checklist

- [ ] Are admin consoles, privileged ops, and high-risk changes protected by **phishing-resistant authentication** (Passkeys / WebAuthn) and risk-tiered **[[term:ial-aal-fal]]** step-up auth?
- [ ] Have **omnipotent [[term:bearer-token]] designs** (broad scope, unchecked `aud`, long TTL, ID-token reuse) been eliminated—using **[[term:bff]] + hardened cookies (`HttpOnly`, `Secure`, `SameSite`, `__Host-`) + CSRF checks** for browsers and **[[term:dpop]] / [[term:mtls]]** for non-browser or Tier 1 APIs?
- [ ] Does [[term:jwt]] validation fail closed on **`algorithms` allowlist, `iss`, `aud`, `exp`, `nbf`, `typ: "at+jwt"`, and required `scope`**, with zero secrets or PII inside JWS payloads?
- [ ] Do service-to-service calls avoid forwarding raw user tokens—using **[[term:token-exchange]]** (RFC 8693), gateway-minted narrow internal tokens, or mTLS + signed internal assertions?
- [ ] Are **[[term:zsp-jit]]** (including phased cloud-native temporary role elevation), monitored **[[term:break-glass]]** accounts, **[[term:pkce]]**, and exact `redirect_uri` matching (no Implicit/ROPC) active?
- [ ] Do all mutations use **atomic authorization predicates** taking a typed `VerifiedActor`, verified in CI by a **negative authorization matrix** covering token flaws and cross-tenant/non-owner access?

:::{tip} Design Exercise 3.1: Overhaul an Omnipotent Bearer + IDOR Architecture
A team submitted this design: "(1) On login, return a 30-day JWT with `scope: all` and no `aud` (carrying address and phone number in the payload), saved in `localStorage`. (2) The API gateway forwards the raw JWT to Users, Billing, and PDF-Conversion services. (3) Services extract `sub` via `decodeJwt()`, run `SELECT owner_id`, then run `UPDATE` separately. (4) Every ops engineer holds permanent production admin roles." **(a)** Describe three concrete attack chains that succeed here. **(b)** Redesign it using [[term:bff]], [[term:dpop]], [[term:token-exchange]], strict JWT checks, [[term:zsp-jit]], and atomic predicates. **(c)** List five negative tests locking the fix in CI.
:::

## 3.7 References & Primary Standards

- W3C WebAuthn Level 2 / Level 3 (Passkeys / Phishing-Resistant Authentication)
- NIST SP 800-63-4 (Digital Identity Guidelines: IAL / AAL / FAL)
- IETF RFC 6750 (Bearer Token), RFC 7636 ([PKCE]{.index term="PKCE" sort="pkce"}), RFC 8693 ([Token Exchange]{.index term="Token Exchange (RFC 8693)" sort="token exchange"}), RFC 8705 (mTLS), RFC 9068 (JWT Profile for OAuth 2.0 Access Tokens), RFC 9449 (DPoP)
- IETF OAuth 2.0 for Browser-Based Applications (BFF Pattern) & OAuth 2.1 Draft
- OpenID Foundation [AuthZEN]{.index term="AuthZEN" sort="authzen"} (PDP/PEP Authorization Protocol) & Appendix D.1 (Recommended TTL & Session Baselines)
