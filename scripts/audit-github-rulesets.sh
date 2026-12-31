#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Read-only audit of GitHub branch/tag rulesets across the Sorane Stack repositories.
set -euo pipefail

ORG="${SORANE_GH_ORG:-sorane-dev}"
REPOS=(
  trust pdf xml mark typeset font okfc
  send mikaki sites moji sorane.dev faq pp2026 pqc
  sorane
)

if ! command -v gh >/dev/null 2>&1; then
  echo "error: gh CLI not found in PATH" >&2
  exit 2
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "error: jq not found in PATH" >&2
  exit 2
fi

failures=0

audit_repo() {
  local full_repo="$1"
  local default_branch="$2"
  echo "=== $full_repo (default=$default_branch) ==="

  local rulesets_json
  if ! rulesets_json="$(gh api "repos/${full_repo}/rulesets" --paginate 2>/dev/null)"; then
    echo "  [WARN] unable to read rulesets (check gh auth / repo visibility)"
    failures=$((failures + 1))
    return
  fi

  local count
  count="$(jq 'length' <<<"$rulesets_json")"
  if [[ "$count" -eq 0 ]]; then
    echo "  [FAIL] no repository rulesets configured"
    failures=$((failures + 1))
    return
  fi

  local has_deletion=0
  local has_non_ff=0
  local has_pr=0
  local has_checks=0
  local has_sig=0

  while IFS= read -r id; do
    local detail
    if ! detail="$(gh api "repos/${full_repo}/rulesets/${id}" 2>/dev/null)"; then
      echo "  [WARN] failed to fetch ruleset ${id}"
      continue
    fi
    local name enforcement
    name="$(jq -r '.name' <<<"$detail")"
    enforcement="$(jq -r '.enforcement' <<<"$detail")"
    echo "  ruleset: ${name} (id=${id}, enforcement=${enforcement})"
    if [[ "$enforcement" != "active" ]]; then
      echo "    [WARN] ruleset is not active"
      continue
    fi
    jq -e '.rules[]? | select(.type == "deletion")' <<<"$detail" >/dev/null && has_deletion=1 || true
    jq -e '.rules[]? | select(.type == "non_fast_forward")' <<<"$detail" >/dev/null && has_non_ff=1 || true
    jq -e '.rules[]? | select(.type == "pull_request")' <<<"$detail" >/dev/null && has_pr=1 || true
    jq -e '.rules[]? | select(.type == "required_status_checks")' <<<"$detail" >/dev/null && has_checks=1 || true
    jq -e '.rules[]? | select(.type == "required_signatures")' <<<"$detail" >/dev/null && has_sig=1 || true
  done < <(jq -r '.[].id' <<<"$rulesets_json")

  for check in \
    "deletion:${has_deletion}" \
    "non_fast_forward:${has_non_ff}" \
    "pull_request:${has_pr}" \
    "required_status_checks:${has_checks}" \
    "required_signatures:${has_sig}"; do
    local label="${check%%:*}"
    local val="${check##*:}"
    if [[ "$val" -eq 1 ]]; then
      echo "  [OK]   ${label}"
    else
      echo "  [FAIL] missing active rule: ${label}"
      failures=$((failures + 1))
    fi
  done
}

for r in "${REPOS[@]}"; do
  audit_repo "${ORG}/${r}" "main"
done

if [[ -n "${SORANE_DOCS_GH_REPO:-}" ]]; then
  audit_repo "${SORANE_DOCS_GH_REPO}" "sorane"
else
  echo "=== docs (skipped; set SORANE_DOCS_GH_REPO=owner/repo to audit) ==="
fi

if [[ "$failures" -gt 0 ]]; then
  echo "Ruleset audit completed with ${failures} finding(s)." >&2
  exit 1
fi
echo "Ruleset audit passed for all checked repositories."
