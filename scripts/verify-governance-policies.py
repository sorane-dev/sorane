#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Verify machine-readable governance ledgers (asset/API/waivers), OPA Rego / Cedar / Sigma
policy bundles, VEX/CRA templates, and cross-repo SECURITY.md & IaC drift coverage.

Usage:
  verify-governance-policies.py [--sorane-root <dir>] [--workspace-root <dir>] [--as-of YYYY-MM-DD]
  verify-governance-policies.py --self-test
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

try:
    import yaml
except ImportError as exc:
    raise SystemExit(f"error: PyYAML is required: {exc}")

EXPECTED_REPOS = {
    "trust", "pdf", "xml", "mark", "typeset", "font", "okfc",
    "send", "mikaki", "sites", "moji", "sorane.dev", "faq", "pp2026", "pqc",
    "sorane", "docs",
}

EXPECTED_AIBOM_REPOS = {"sorane", "send", "faq", "moji", "pp2026", "docs"}
UUID_V4_RE = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.IGNORECASE)
SKIP_DIRS = {".git", "node_modules", "target", "dist", "forks", ".wrangler"}


def _parse_date(val: object, label: str, errors: list[str]) -> dt.date | None:
    if not isinstance(val, str):
        errors.append(f"{label} must be YYYY-MM-DD string, got {val!r}")
        return None
    try:
        return dt.date.fromisoformat(val)
    except ValueError:
        errors.append(f"{label} invalid ISO date: {val!r}")
        return None


def _eval_cedar_case(case: dict) -> str:
    principal = case.get("principal", {})
    action = case.get("action")
    ctx = case.get("context", {})
    # POL-FORBID-AI-PROD-MUTATION
    if principal.get("kind") == "ai_agent" and action in {
        "MergeMain", "PublishRelease", "RotateKey", "DeleteAuditLog"
    }:
        return "Deny"
    # POL-MAIN-RELEASE-GATE
    if (
        action in {"MergeMain", "PublishRelease", "RotateKey"}
        and principal.get("kind") == "human"
        and ctx.get("passkey_verified") is True
        and ctx.get("ci_all_gates_passed") is True
        and ctx.get("slsa_attestation_verified") is True
    ):
        return "Allow"
    return "Deny"


def _eval_rego_equivalent(inp: dict) -> bool:
    action = inp.get("action")
    principal = inp.get("principal", {})
    target = inp.get("target", {})
    token = inp.get("token", {})
    approval = inp.get("approval", {})
    if action == "repo:read":
        return (
            inp.get("authenticated") is True
            and inp.get("mfa_phishing_resistant") is True
            and inp.get("repo") in principal.get("allowed_repos", [])
        )
    if action == "fork:push":
        return (
            principal.get("kind") == "ai_agent"
            and target.get("is_isolated_fork") is True
            and target.get("is_default_branch") is False
            and isinstance(token.get("ttl_seconds"), int)
            and token["ttl_seconds"] <= 1800
        )
    if action in {"main:merge", "release:publish", "key:rotate"}:
        return (
            principal.get("kind") == "human"
            and inp.get("mfa_phishing_resistant") is True
            and approval.get("webauthn_verified") is True
        )
    if action == "mcp:destructive_call":
        return (
            approval.get("webauthn_verified") is True
            and inp.get("classification") != "RESTRICTED"
        )
    return False


def _discover_cloud_configs(workspace_root: pathlib.Path) -> set[str]:
    found: set[str] = set()
    for repo in sorted(EXPECTED_REPOS):
        repo_dir = workspace_root / repo
        if not repo_dir.is_dir():
            continue
        for p in repo_dir.rglob("*"):
            if not p.is_file():
                continue
            rel_parts = p.relative_to(repo_dir).parts
            if any(part in SKIP_DIRS for part in rel_parts):
                continue
            name = p.name
            if (
                (name.startswith("wrangler") and (name.endswith(".jsonc") or name.endswith(".toml")))
                or (name == "template.yaml" and "aws" in rel_parts)
            ):
                found.add(f"{repo}/{'/'.join(rel_parts)}")
    return found


def verify_all(
    sorane_root: pathlib.Path,
    workspace_root: pathlib.Path | None,
    as_of: dt.date,
) -> tuple[list[str], dict[str, object]]:
    errors: list[str] = []
    stats: dict[str, object] = {}
    gov_dir = sorane_root / "docs/security/governance"
    pol_dir = sorane_root / "docs/security/policies"

    # 1. asset-inventory.yaml (DLV-07, SEC-DATA-06)
    asset_path = gov_dir / "asset-inventory.yaml"
    if not asset_path.is_file():
        errors.append("Missing docs/security/governance/asset-inventory.yaml")
    else:
        asset = yaml.safe_load(asset_path.read_text(encoding="utf-8"))
        if not isinstance(asset, dict) or asset.get("schema_version") != "sorane.asset-inventory.v1":
            errors.append("asset-inventory.yaml invalid schema_version")
        else:
            repos = asset.get("repositories") or []
            repo_names = {r.get("name") for r in repos if isinstance(r, dict)}
            missing_repos = sorted(EXPECTED_REPOS - repo_names)
            if missing_repos:
                errors.append(f"asset-inventory.yaml missing repositories: {missing_repos}")
            for r in repos:
                if not isinstance(r, dict):
                    continue
                for fld in ("name", "layer", "tier", "license", "default_branch", "owner", "security_md"):
                    if not r.get(fld):
                        errors.append(f"asset-inventory.yaml repo {r.get('name')!r} missing {fld}")
            ai_repos = {a.get("repo") for a in (asset.get("ai_assets") or []) if isinstance(a, dict)}
            missing_ai = sorted(EXPECTED_AIBOM_REPOS - ai_repos)
            if missing_ai:
                errors.append(f"asset-inventory.yaml missing ai_assets entries: {missing_ai}")

            cloud_res = asset.get("cloud_resources") or []
            ignored = set(asset.get("ignored_non_prod_configs") or [])
            registered_configs: set[str] = set()
            for cr in cloud_res:
                if not isinstance(cr, dict):
                    continue
                if cr.get("repo") and cr.get("config_path"):
                    registered_configs.add(f"{cr['repo']}/{cr['config_path']}")

            stats["repos"] = len(repo_names)
            stats["cloud_resources"] = len(cloud_res)
            stats["ai_assets"] = len(ai_repos)

            if workspace_root is not None:
                for r in repos:
                    if not isinstance(r, dict) or not r.get("name"):
                        continue
                    rdir = workspace_root / r["name"]
                    if not rdir.is_dir():
                        errors.append(f"Missing repository directory in workspace: {r['name']}")
                        continue
                    for path_key in ("security_md", "cbom_path", "aibom_path"):
                        val = r.get(path_key)
                        if val and not (rdir / val).is_file():
                            errors.append(f"Missing {path_key} file: {r['name']}/{val}")
                for cr in cloud_res:
                    if not isinstance(cr, dict):
                        continue
                    target = workspace_root / cr.get("repo", "") / cr.get("config_path", "")
                    if not target.is_file():
                        errors.append(f"Missing cloud resource config: {cr.get('repo')}/{cr.get('config_path')}")
                discovered = _discover_cloud_configs(workspace_root)
                unregistered = sorted(discovered - registered_configs - ignored)
                if unregistered:
                    errors.append(f"Unregistered cloud config(s) found (drift): {unregistered}")
                stats["discovered_configs"] = len(discovered)

    # 2. api-inventory.yaml (SEC-ARCH-04)
    api_path = gov_dir / "api-inventory.yaml"
    if not api_path.is_file():
        errors.append("Missing docs/security/governance/api-inventory.yaml")
    else:
        api = yaml.safe_load(api_path.read_text(encoding="utf-8"))
        if not isinstance(api, dict) or api.get("schema_version") != "sorane.api-inventory.v1":
            errors.append("api-inventory.yaml invalid schema_version")
        else:
            if api.get("dead_api_inactivity_days") != 90:
                errors.append("api-inventory.yaml dead_api_inactivity_days must be 90")
            if api.get("dead_api_removal_sla_days") != 7:
                errors.append("api-inventory.yaml dead_api_removal_sla_days must be 7")
            apis = api.get("apis") or []
            if not apis:
                errors.append("api-inventory.yaml apis list must be non-empty")
            for entry in apis:
                if not isinstance(entry, dict):
                    continue
                aid = entry.get("id", "<unknown>")
                for fld in ("id", "repo", "service", "base_path", "exposure", "auth_mechanism", "classification", "owner", "status"):
                    if not entry.get(fld):
                        errors.append(f"api-inventory.yaml entry {aid} missing {fld}")
                if entry.get("status") == "deprecated":
                    sd = _parse_date(entry.get("sunset_date"), f"api {aid}.sunset_date", errors)
                    if sd is not None and sd < as_of:
                        errors.append(f"Deprecated Dead API {aid} past sunset_date {sd} (as_of={as_of})")
            stats["apis"] = len(apis)

    # 3. waivers.yaml (SEC-GOV-03)
    waivers_path = gov_dir / "waivers.yaml"
    if not waivers_path.is_file():
        errors.append("Missing docs/security/governance/waivers.yaml")
    else:
        wd = yaml.safe_load(waivers_path.read_text(encoding="utf-8"))
        if not isinstance(wd, dict) or wd.get("schema_version") != "sorane.waivers.v1":
            errors.append("waivers.yaml invalid schema_version")
        else:
            max_days = wd.get("max_duration_days")
            if not isinstance(max_days, int) or max_days > 90 or max_days <= 0:
                errors.append(f"waivers.yaml max_duration_days must be 1..90, got {max_days!r}")
            waivers = wd.get("waivers") or []
            for w in waivers:
                if not isinstance(w, dict):
                    continue
                wid = w.get("id", "<unknown>")
                approved = _parse_date(w.get("approved_on"), f"waiver {wid}.approved_on", errors)
                expires = _parse_date(w.get("expires_on"), f"waiver {wid}.expires_on", errors)
                if approved and expires:
                    if expires < approved:
                        errors.append(f"Waiver {wid} expires_on ({expires}) precedes approved_on ({approved})")
                    if (expires - approved).days > 90:
                        errors.append(f"Waiver {wid} duration {(expires - approved).days}d exceeds 90d maximum")
                    if w.get("status") == "active" and expires < as_of:
                        errors.append(f"Active waiver {wid} expired on {expires} (as_of={as_of})")
                if w.get("approver_aal") != "AAL3":
                    errors.append(f"Waiver {wid} approver_aal must be AAL3 (got {w.get('approver_aal')!r})")
                if w.get("passkey_verified") is not True:
                    errors.append(f"Waiver {wid} must have passkey_verified: true")
                if not w.get("compensating_controls"):
                    errors.append(f"Waiver {wid} must list compensating_controls")
            stats["waivers"] = len(waivers)

    # 4. OPA Rego (DLV-08)
    rego_file = pol_dir / "opa/workspace_authz.rego"
    rego_test = pol_dir / "opa/workspace_authz_test.rego"
    if not rego_file.is_file() or not rego_test.is_file():
        errors.append("Missing OPA Rego policy or test file under docs/security/policies/opa/")
    else:
        rt = rego_file.read_text(encoding="utf-8")
        for req in ("package secstd.authz.workspace", "default allow := false", "ttl_seconds <= 1800", "webauthn_verified"):
            if req not in rt:
                errors.append(f"workspace_authz.rego missing required clause: {req}")
        rtt = rego_test.read_text(encoding="utf-8")
        test_names = re.findall(r"^test_[a-z0-9_]+\b", rtt, re.M)
        if len(test_names) < 8:
            errors.append(f"workspace_authz_test.rego expected >= 8 tests, found {len(test_names)}")
        if shutil.which("opa"):
            proc = subprocess.run(["opa", "test", str(pol_dir / "opa")], capture_output=True, text=True)
            if proc.returncode != 0:
                errors.append(f"opa test failed: {proc.stderr or proc.stdout}")
        # Always run deterministic Python equivalence checks matching the Rego rules
        eq_cases = [
            ({"action": "repo:read", "authenticated": True, "mfa_phishing_resistant": True, "repo": "r", "principal": {"allowed_repos": ["r"]}}, True),
            ({"action": "fork:push", "principal": {"kind": "ai_agent"}, "target": {"is_isolated_fork": True, "is_default_branch": False}, "token": {"ttl_seconds": 1800}}, True),
            ({"action": "fork:push", "principal": {"kind": "ai_agent"}, "target": {"is_isolated_fork": True, "is_default_branch": False}, "token": {"ttl_seconds": 1801}}, False),
            ({"action": "release:publish", "principal": {"kind": "ai_agent"}, "mfa_phishing_resistant": True, "approval": {"webauthn_verified": True}}, False),
            ({"action": "mcp:destructive_call", "approval": {"webauthn_verified": True}, "classification": "RESTRICTED"}, False),
        ]
        for inp, exp in eq_cases:
            if _eval_rego_equivalent(inp) != exp:
                errors.append(f"Rego equivalence check failed for {inp}")
        stats["rego_tests"] = len(test_names)

    # 5. Cedar (DLV-08)
    cedar_file = pol_dir / "cedar/release_gate.cedar"
    cedar_schema = pol_dir / "cedar/schema.cedarschema.json"
    cedar_tests = pol_dir / "cedar/test_cases.json"
    if not (cedar_file.is_file() and cedar_schema.is_file() and cedar_tests.is_file()):
        errors.append("Missing Cedar policy, schema, or test_cases.json under docs/security/policies/cedar/")
    else:
        ct = cedar_file.read_text(encoding="utf-8")
        for req in ('@id("POL-MAIN-RELEASE-GATE")', '@id("POL-FORBID-AI-PROD-MUTATION")', "DeleteAuditLog"):
            if req not in ct:
                errors.append(f"release_gate.cedar missing {req}")
        try:
            cs = json.loads(cedar_schema.read_text(encoding="utf-8"))
            actions = cs.get("", {}).get("actions", {})
            for act in ("MergeMain", "PublishRelease", "RotateKey", "DeleteAuditLog"):
                if act not in actions:
                    errors.append(f"schema.cedarschema.json missing action {act}")
        except Exception as exc:
            errors.append(f"Invalid Cedar schema JSON: {exc}")
        try:
            tc_doc = json.loads(cedar_tests.read_text(encoding="utf-8"))
            cases = tc_doc.get("cases") or []
            if len(cases) < 6:
                errors.append(f"Cedar test_cases.json expected >= 6 cases, found {len(cases)}")
            for case in cases:
                got = _eval_cedar_case(case)
                if got != case.get("expected"):
                    errors.append(f"Cedar test {case.get('id')!r} expected {case.get('expected')}, got {got}")
            stats["cedar_cases"] = len(cases)
        except Exception as exc:
            errors.append(f"Invalid Cedar test_cases.json: {exc}")
        if shutil.which("cedar"):
            proc = subprocess.run(
                ["cedar", "validate", "--policies", str(cedar_file), "--schema", str(cedar_schema)],
                capture_output=True, text=True,
            )
            if proc.returncode != 0:
                errors.append(f"cedar validate failed: {proc.stderr or proc.stdout}")

    # 6. Sigma rules (SEC-REM-01)
    sigma_dir = pol_dir / "sigma"
    if not sigma_dir.is_dir():
        errors.append("Missing docs/security/policies/sigma/")
    else:
        sigma_files = sorted(sigma_dir.glob("*.yml"))
        if len(sigma_files) < 3:
            errors.append(f"Expected >= 3 Sigma *.yml rules, found {len(sigma_files)}")
        seen_ids: set[str] = set()
        for sf in sigma_files:
            rule = yaml.safe_load(sf.read_text(encoding="utf-8"))
            if not isinstance(rule, dict):
                errors.append(f"Sigma rule {sf.name} is not a YAML mapping")
                continue
            rid = rule.get("id")
            if not isinstance(rid, str) or not UUID_V4_RE.match(rid):
                errors.append(f"Sigma rule {sf.name} has invalid UUID id: {rid!r}")
            elif rid in seen_ids:
                errors.append(f"Duplicate Sigma rule id {rid} in {sf.name}")
            else:
                seen_ids.add(rid)
            for req in ("title", "status", "level", "logsource", "detection", "tags", "falsepositives"):
                if not rule.get(req):
                    errors.append(f"Sigma rule {sf.name} missing required field {req}")
            det = rule.get("detection")
            if isinstance(det, dict) and not det.get("condition"):
                errors.append(f"Sigma rule {sf.name} missing detection.condition")
        mapping_path = sigma_dir / "cloudflare-field-mapping.yaml"
        if not mapping_path.is_file():
            errors.append("Missing sigma/cloudflare-field-mapping.yaml")
        else:
            mp = yaml.safe_load(mapping_path.read_text(encoding="utf-8"))
            cf_map = mp.get("sources", {}).get("cloudflare_logpush_http", {}) if isinstance(mp, dict) else {}
            if "EdgeResponseStatus" not in cf_map or cf_map.get("ClientIP") != "ip_hmac_sha256":
                errors.append("cloudflare-field-mapping.yaml must map EdgeResponseStatus and HMAC-hash ClientIP")
        stats["sigma_rules"] = len(sigma_files)

    # 7. VEX & EU CRA runbook + templates (DLV-19, SEC-REM-04, SEC-SC-05)
    vex_doc = gov_dir / "vex-and-cra-runbook.md"
    csaf_tpl = gov_dir / "templates/csaf-vex-template.json"
    ovex_tpl = gov_dir / "templates/openvex-template.json"
    if not vex_doc.is_file():
        errors.append("Missing docs/security/governance/vex-and-cra-runbook.md")
    else:
        vt = vex_doc.read_text(encoding="utf-8")
        for req in ("24 時間", "72 時間", "14 日", "CSAF 2.0", "OpenVEX", "DT-VULN-TRIAGE"):
            if req not in vt:
                errors.append(f"vex-and-cra-runbook.md missing required marker: {req}")
    if not csaf_tpl.is_file():
        errors.append("Missing templates/csaf-vex-template.json")
    else:
        csaf = json.loads(csaf_tpl.read_text(encoding="utf-8"))
        doc = csaf.get("document", {})
        if doc.get("csaf_version") != "2.0" or doc.get("category") != "csaf_vex":
            errors.append("csaf-vex-template.json must declare csaf_version='2.0' and category='csaf_vex'")
    if not ovex_tpl.is_file():
        errors.append("Missing templates/openvex-template.json")
    else:
        ovex = json.loads(ovex_tpl.read_text(encoding="utf-8"))
        if "openvex.dev/ns/v0.2.0" not in str(ovex.get("@context", "")):
            errors.append("openvex-template.json must reference openvex.dev/ns/v0.2.0")

    return errors, stats


def _write_fixture(root: pathlib.Path, ws: pathlib.Path) -> None:
    gov = root / "docs/security/governance"
    tpl = gov / "templates"
    opa = root / "docs/security/policies/opa"
    cedar = root / "docs/security/policies/cedar"
    sigma = root / "docs/security/policies/sigma"
    for d in (gov, tpl, opa, cedar, sigma):
        d.mkdir(parents=True, exist_ok=True)
    repos = []
    for name in sorted(EXPECTED_REPOS):
        rdir = ws / name
        rdir.mkdir(parents=True, exist_ok=True)
        (rdir / "SECURITY.md").write_text("# Security\n", encoding="utf-8")
        entry = {
            "name": name, "layer": "L0", "tier": "Tier 2",
            "license": "MIT OR Apache-2.0", "default_branch": "main",
            "owner": "wg", "security_md": "SECURITY.md",
        }
        if name in EXPECTED_AIBOM_REPOS:
            (rdir / "docs/security").mkdir(parents=True, exist_ok=True)
            (rdir / "docs/security/aibom.cdx.json").write_text("{}", encoding="utf-8")
            entry["aibom_path"] = "docs/security/aibom.cdx.json"
        repos.append(entry)
    (ws / "faq/wrangler.jsonc").write_text("{}\n", encoding="utf-8")
    (gov / "asset-inventory.yaml").write_text(yaml.safe_dump({
        "schema_version": "sorane.asset-inventory.v1",
        "repositories": repos,
        "cloud_resources": [{"id": "faq", "repo": "faq", "config_path": "wrangler.jsonc"}],
        "ignored_non_prod_configs": [],
        "ai_assets": [{"repo": n, "aibom_path": "docs/security/aibom.cdx.json"} for n in sorted(EXPECTED_AIBOM_REPOS)],
    }), encoding="utf-8")
    (gov / "api-inventory.yaml").write_text(yaml.safe_dump({
        "schema_version": "sorane.api-inventory.v1",
        "dead_api_inactivity_days": 90,
        "dead_api_removal_sla_days": 7,
        "apis": [{
            "id": "a1", "repo": "faq", "service": "faq", "base_path": "/api",
            "exposure": "public", "auth_mechanism": "none", "classification": "PUBLIC",
            "owner": "wg", "status": "active",
        }],
    }), encoding="utf-8")
    (gov / "waivers.yaml").write_text(yaml.safe_dump({
        "schema_version": "sorane.waivers.v1",
        "max_duration_days": 90,
        "waivers": [{
            "id": "W1", "approved_on": "2026-12-31", "expires_on": "2027-03-31",
            "approver_aal": "AAL3", "passkey_verified": True, "status": "active",
            "compensating_controls": ["ctrl"],
        }],
    }), encoding="utf-8")
    (opa / "workspace_authz.rego").write_text(
        "package secstd.authz.workspace\ndefault allow := false\nttl_seconds <= 1800\nwebauthn_verified\n", encoding="utf-8"
    )
    (opa / "workspace_authz_test.rego").write_text(
        "\n".join(f"test_c{i} if {{ true }}" for i in range(8)) + "\n", encoding="utf-8"
    )
    (cedar / "release_gate.cedar").write_text(
        '@id("POL-MAIN-RELEASE-GATE")\n@id("POL-FORBID-AI-PROD-MUTATION")\nDeleteAuditLog\n', encoding="utf-8"
    )
    (cedar / "schema.cedarschema.json").write_text(json.dumps({
        "": {"actions": {"MergeMain": {}, "PublishRelease": {}, "RotateKey": {}, "DeleteAuditLog": {}}}
    }), encoding="utf-8")
    (cedar / "test_cases.json").write_text(json.dumps({
        "cases": [
            {"id": "1", "principal": {"kind": "human"}, "action": "PublishRelease", "context": {"passkey_verified": True, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Allow"},
            {"id": "2", "principal": {"kind": "human"}, "action": "MergeMain", "context": {"passkey_verified": False, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Deny"},
            {"id": "3", "principal": {"kind": "human"}, "action": "RotateKey", "context": {"passkey_verified": True, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Allow"},
            {"id": "4", "principal": {"kind": "ai_agent"}, "action": "MergeMain", "context": {"passkey_verified": True, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Deny"},
            {"id": "5", "principal": {"kind": "ai_agent"}, "action": "DeleteAuditLog", "context": {"passkey_verified": True, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Deny"},
            {"id": "6", "principal": {"kind": "human"}, "action": "DeleteAuditLog", "context": {"passkey_verified": True, "ci_all_gates_passed": True, "slsa_attestation_verified": True}, "expected": "Deny"},
        ]
    }), encoding="utf-8")
    for idx in range(3):
        (sigma / f"rule-{idx}.yml").write_text(yaml.safe_dump({
            "id": f"00000000-0000-4000-8000-00000000000{idx}",
            "title": f"Rule {idx}", "status": "stable", "level": "high",
            "logsource": {"category": "webserver"},
            "detection": {"sel": {"a": 1}, "condition": "sel"},
            "tags": ["attack.discovery"], "falsepositives": ["none"],
        }), encoding="utf-8")
    (sigma / "cloudflare-field-mapping.yaml").write_text(yaml.safe_dump({
        "sources": {"cloudflare_logpush_http": {"EdgeResponseStatus": "http_status", "ClientIP": "ip_hmac_sha256"}}
    }), encoding="utf-8")
    (gov / "vex-and-cra-runbook.md").write_text("24 時間 72 時間 14 日 CSAF 2.0 OpenVEX DT-VULN-TRIAGE\n", encoding="utf-8")
    (tpl / "csaf-vex-template.json").write_text(json.dumps({"document": {"csaf_version": "2.0", "category": "csaf_vex"}}), encoding="utf-8")
    (tpl / "openvex-template.json").write_text(json.dumps({"@context": "https://openvex.dev/ns/v0.2.0"}), encoding="utf-8")


def run_self_test() -> int:
    as_of = dt.date(2027, 1, 1)
    count = 0

    def check(name: str, mutator, expect_substr: str | None) -> None:
        nonlocal count
        with tempfile.TemporaryDirectory() as td:
            base = pathlib.Path(td)
            root = base / "sorane"
            ws = base / "ws"
            _write_fixture(root, ws)
            if mutator:
                mutator(root, ws)
            errs, _ = verify_all(root, ws, as_of)
            if expect_substr is None:
                assert not errs, f"{name} expected pass, got {errs}"
            else:
                assert any(expect_substr in e for e in errs), f"{name} expected {expect_substr!r}, got {errs}"
        count += 1

    check("valid_fixture", None, None)
    check(
        "expired_waiver",
        lambda r, w: (r / "docs/security/governance/waivers.yaml").write_text(yaml.safe_dump({
            "schema_version": "sorane.waivers.v1", "max_duration_days": 90,
            "waivers": [{"id": "W1", "approved_on": "2026-09-01", "expires_on": "2026-11-30", "approver_aal": "AAL3", "passkey_verified": True, "status": "active", "compensating_controls": ["c"]}],
        })),
        "expired on",
    )
    check(
        "over_90d_waiver",
        lambda r, w: (r / "docs/security/governance/waivers.yaml").write_text(yaml.safe_dump({
            "schema_version": "sorane.waivers.v1", "max_duration_days": 90,
            "waivers": [{"id": "W1", "approved_on": "2026-12-31", "expires_on": "2027-04-01", "approver_aal": "AAL3", "passkey_verified": True, "status": "active", "compensating_controls": ["c"]}],
        })),
        "exceeds 90d",
    )
    check(
        "non_aal3_waiver",
        lambda r, w: (r / "docs/security/governance/waivers.yaml").write_text(yaml.safe_dump({
            "schema_version": "sorane.waivers.v1", "max_duration_days": 90,
            "waivers": [{"id": "W1", "approved_on": "2026-12-31", "expires_on": "2027-03-31", "approver_aal": "AAL2", "passkey_verified": True, "status": "active", "compensating_controls": ["c"]}],
        })),
        "approver_aal must be AAL3",
    )
    check(
        "overdue_dead_api",
        lambda r, w: (r / "docs/security/governance/api-inventory.yaml").write_text(yaml.safe_dump({
            "schema_version": "sorane.api-inventory.v1", "dead_api_inactivity_days": 90, "dead_api_removal_sla_days": 7,
            "apis": [{"id": "old", "repo": "faq", "service": "faq", "base_path": "/old", "exposure": "public", "auth_mechanism": "none", "classification": "PUBLIC", "owner": "wg", "status": "deprecated", "sunset_date": "2026-12-01"}],
        })),
        "past sunset_date",
    )
    check(
        "invalid_sigma_uuid",
        lambda r, w: (r / "docs/security/policies/sigma/rule-0.yml").write_text(yaml.safe_dump({
            "id": "not-a-uuid", "title": "Bad", "status": "stable", "level": "high",
            "logsource": {"category": "webserver"}, "detection": {"s": {"a": 1}, "condition": "s"},
            "tags": ["attack.discovery"], "falsepositives": ["none"],
        })),
        "invalid UUID",
    )
    check(
        "unregistered_wrangler_drift",
        lambda r, w: (w / "pqc/wrangler.new.jsonc").write_text("{}\n", encoding="utf-8"),
        "Unregistered cloud config",
    )
    check(
        "missing_repo_entry",
        lambda r, w: (r / "docs/security/governance/asset-inventory.yaml").write_text(
            (r / "docs/security/governance/asset-inventory.yaml").read_text().replace("name: font", "name: other")
        ),
        "missing repositories",
    )

    print(f"ALL SELF-TESTS PASSED ({count}/{count})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Verify Sorane governance ledgers, OPA/Cedar/Sigma, and VEX/CRA assets.")
    parser.add_argument("--sorane-root", default=".", help="Path to sorane repository root")
    parser.add_argument("--workspace-root", help="Optional path to parent workspace containing all 17 repos")
    parser.add_argument("--as-of", help="Reference date (YYYY-MM-DD) for waiver/sunset expiry checks")
    parser.add_argument("--self-test", action="store_true", help="Run built-in positive and negative self-tests")
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    as_of = dt.date.fromisoformat(args.as_of) if args.as_of else dt.date.today()
    ws = pathlib.Path(args.workspace_root).resolve() if args.workspace_root else None
    errors, stats = verify_all(pathlib.Path(args.sorane_root).resolve(), ws, as_of)
    if errors:
        print("GOVERNANCE & POLICY VERIFICATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    extra = f", configs={stats.get('discovered_configs')}" if ws else ""
    print(
        "VERIFICATION PASSED: "
        f"repos={stats.get('repos')}, cloud={stats.get('cloud_resources')}{extra}, "
        f"ai={stats.get('ai_assets')}, apis={stats.get('apis')}, waivers={stats.get('waivers')}, "
        f"rego={stats.get('rego_tests')}, cedar={stats.get('cedar_cases')}, sigma={stats.get('sigma_rules')}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
