# GitHub Rulesets & Release Signing Key Governance Checklist

This baseline applies to all 17 Sorane Stack repositories (`sorane-dev/*`, plus `docs` on default branch `sorane`).

## 1. Branch & Tag Rulesets (Required on All 17 Repositories)

### Default branch (`main`; `sorane` on `docs`)
- **Deletion protection**: Enabled (`deletion`).
- **Force-push protection**: Enabled (`non_fast_forward`).
- **Linear history**: Recommended (`required_linear_history`).
- **Pull request required**: Enabled (`pull_request`) with:
  - Minimum approving reviews: `1` (`2` for Tier 1 repositories: `mikaki`, `send`, `sorane`, `sites`, `moji`, `faq`).
  - `dismiss_stale_reviews_on_push: true`.
  - `require_code_owner_review: true` (once `.github/CODEOWNERS` is populated).
  - `require_last_push_approval: true` for Tier 1 repositories.
- **Required status checks** (`required_status_checks`):
  - `strict_required_status_checks_policy: true`.
  - Primary repository CI job(s) plus `Sorane Security Checks` (`sorane-security.yml`).
- **Signed commits**: Enabled (`required_signatures`).
- **Bypass list**: Empty by default; break-glass limited to organization owners with documented incident ticket.

### Release tags (`refs/tags/v*` and `refs/tags/bunsen-v*` / `refs/tags/sorane-trust-artifacts-v*`)
- **Deletion protection**: Enabled (`deletion`).
- **Force-push / update protection**: Enabled (`non_fast_forward` and `update`).
- **Creation restricted**: Limited to release maintainers or GitHub Actions release automation (if configured).

## 2. GitHub Environments for Publishing
- Protect `crates-io`, `npm`, `vscode`, and `production` environments with:
  - **Deployment branch/tag policy**: Restricted to `main` or `v*` tags only.
  - **Required reviewers**: Enabled for production / Tier 1 release secrets.
  - **OIDC Trusted Publishing**: Preferred over long-lived tokens (`NPM_TOKEN`, `CARGO_REGISTRY_TOKEN`).

## 3. Organization-Wide PQC Release Signing Key Hierarchy

Two-tier signing model (FIPS 204 primary + FIPS 205 SHA-2-free hash-based backup):

| Tier | Repositories | Primary Algorithm | Backup Algorithm | Key Rotation |
| --- | --- | --- | --- | --- |
| `org-root` | Offline root ceremony (revocation / keyring updates only) | `ML-DSA-87` | `SLH-DSA-SHAKE-256f` | 36 months (offline HSM / air-gapped) |
| `l0-core` | `trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc` | `ML-DSA-87` | `SLH-DSA-SHAKE-256f` | 12 months |
| `l1-service` | `send`, `mikaki`, `sites`, `moji`, `sorane.dev`, `faq`, `pp2026`, `pqc`, `sorane` | `ML-DSA-87` | `SLH-DSA-SHAKE-256f` | 12 months |

### Operational Rules
1. Never commit private key files (`*.priv.json`, `*.pem`, `*.key`) to any repository.
2. Generate keys offline with `scripts/release-pqc-sign.mjs keygen` using `--tier` and `--role`.
3. Store private keys only in GitHub Environment/Organization Secrets (`RELEASE_PQC_SIGNING_KEY_JSON`, `RELEASE_PQC_BACKUP_KEY_JSON`) scoped to protected release environments.
4. Pin the public keyring (`sorane.release.pqc-keyring.v1`) in the caller repository and pass it via `pqc_pubkey_file`.
5. Dual-sign all production releases and verify with `--require-alg ML-DSA-87,SLH-DSA-SHAKE-256f --min-signatures 2 --require-tier <tier>`.
6. For emergency revocation, remove the compromised `key_id` from the keyring, publish a signed revocation notice, and rotate immediately.

## 4. Audit Verification

Run the read-only audit script with an authenticated `gh` CLI (requires `repo` / `admin:org` read scope):

```bash
./scripts/audit-github-rulesets.sh
```
