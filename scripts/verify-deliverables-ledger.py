#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Verify DLV-01..23 deliverables ledger, DFD/STRIDE, DPIA, non-PII operational templates,
and required Wave 4.4 governance/assessment/operations documentation.

Usage:
  verify-deliverables-ledger.py [--sorane-root <dir>]
  verify-deliverables-ledger.py --self-test
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys
import tempfile

try:
    import yaml
except ImportError as exc:
    raise SystemExit(f"error: PyYAML is required: {exc}")

EXPECTED_DLV_IDS = [f"DLV-{i:02d}" for i in range(1, 24)]
REQUIRED_STRIDE = {
    "Spoofing",
    "Tampering",
    "Repudiation",
    "Information Disclosure",
    "Denial of Service",
    "Elevation of Privilege",
}
FORBIDDEN_PII_KEYS = {
    "email",
    "full_name",
    "raw_ip",
    "ip_address",
    "password",
    "plaintext",
    "secret",
}
REQUIRED_DOCS = (
    ("docs/security/governance/risk-analysis-ds201.md", ("DLV-01", "SEC-GOV-05")),
    ("docs/security/governance/ai-zdr-review-ds920.md", ("DLV-03", "SEC-AI-06")),
    ("docs/security/assessments/vulnerability-assessment-plan.md", ("DLV-13", "SEC-REM-06")),
    ("docs/security/operations/iam-governance-checklist.md", ("DLV-21", "SEC-SYS-08")),
    ("docs/security/operations/dr-backup-restore-runbook.md", ("DLV-20", "SEC-SYS-14")),
    ("docs/security/operations/semiannual-drills-runbook.md", ("DLV-22", "DLV-23", "SEC-GOV-04", "SEC-PQC-08")),
)
EXPECTED_TEMPLATES = (
    "docs/security/operations/templates/quarterly-iam-recert.json",
    "docs/security/operations/templates/drill-record.json",
    "docs/security/operations/templates/crypto-shred-evidence.json",
)


def _walk_keys(obj: object, out: set[str]) -> None:
    if isinstance(obj, dict):
        for k, v in obj.items():
            if isinstance(k, str):
                out.add(k.lower())
            _walk_keys(v, out)
    elif isinstance(obj, list):
        for item in obj:
            _walk_keys(item, out)


def verify_deliverables(sorane_root: pathlib.Path) -> tuple[list[str], dict[str, object]]:
    errors: list[str] = []
    stats: dict[str, object] = {}

    # 1. deliverables-ledger.yaml (DLV-01..23)
    ledger_path = sorane_root / "docs/security/governance/deliverables-ledger.yaml"
    if not ledger_path.is_file():
        errors.append("Missing docs/security/governance/deliverables-ledger.yaml")
    else:
        ledger = yaml.safe_load(ledger_path.read_text(encoding="utf-8"))
        if not isinstance(ledger, dict) or ledger.get("schema_version") != "sorane.deliverables-ledger.v1":
            errors.append("deliverables-ledger.yaml invalid schema_version")
        else:
            items = ledger.get("deliverables") or []
            seen_ids: list[str] = []
            for entry in items:
                if not isinstance(entry, dict):
                    errors.append("Invalid deliverable entry")
                    continue
                did = entry.get("id", "<unknown>")
                seen_ids.append(did)
                ret = entry.get("retention_years")
                if not isinstance(ret, int) or ret < 1:
                    errors.append(f"{did} invalid retention_years: {ret!r}")
                cpaths = entry.get("canonical_paths")
                if not isinstance(cpaths, list) or not cpaths:
                    errors.append(f"{did} missing canonical_paths")
                else:
                    for rel in cpaths:
                        if not (sorane_root / rel).is_file():
                            errors.append(f"{did} canonical_path does not exist: {rel}")
            if sorted(seen_ids) != EXPECTED_DLV_IDS or len(seen_ids) != len(set(seen_ids)):
                missing = sorted(set(EXPECTED_DLV_IDS) - set(seen_ids))
                extra = sorted(set(seen_ids) - set(EXPECTED_DLV_IDS))
                errors.append(f"deliverables-ledger.yaml ID mismatch (missing={missing}, extra={extra}, count={len(seen_ids)})")
            stats["dlv_count"] = len(set(seen_ids))

    # 2. dfd-and-stride-model.yaml (DLV-04, DLV-05)
    dfd_path = sorane_root / "docs/security/governance/dfd-and-stride-model.yaml"
    if not dfd_path.is_file():
        errors.append("Missing docs/security/governance/dfd-and-stride-model.yaml")
    else:
        dfd = yaml.safe_load(dfd_path.read_text(encoding="utf-8"))
        if not isinstance(dfd, dict) or dfd.get("schema_version") != "sorane.dfd-stride.v1":
            errors.append("dfd-and-stride-model.yaml invalid schema_version")
        else:
            tbs = dfd.get("trust_boundaries") or []
            dfs = dfd.get("data_flows") or []
            threats = dfd.get("stride_threats") or []
            if len(tbs) < 4:
                errors.append(f"Expected >= 4 trust_boundaries, got {len(tbs)}")
            if len(dfs) < 4:
                errors.append(f"Expected >= 4 data_flows, got {len(dfs)}")
            cats = {t.get("category") for t in threats if isinstance(t, dict)}
            missing_cats = sorted(REQUIRED_STRIDE - cats)
            if missing_cats:
                errors.append(f"dfd-and-stride-model.yaml missing STRIDE categories: {missing_cats}")
            stats["stride_categories"] = len(cats & REQUIRED_STRIDE)

    # 3. dpia-assessment.yaml (DLV-06)
    dpia_path = sorane_root / "docs/security/governance/dpia-assessment.yaml"
    if not dpia_path.is_file():
        errors.append("Missing docs/security/governance/dpia-assessment.yaml")
    else:
        dpia = yaml.safe_load(dpia_path.read_text(encoding="utf-8"))
        if not isinstance(dpia, dict) or dpia.get("schema_version") != "sorane.dpia.v1":
            errors.append("dpia-assessment.yaml invalid schema_version")
        else:
            rp = dpia.get("retention_policy") or {}
            checks = [
                ("session_hours", lambda v: isinstance(v, int) and 0 < v <= 24),
                ("fork_hours", lambda v: isinstance(v, int) and 0 < v <= 24),
                ("relay_days", lambda v: isinstance(v, int) and 0 < v <= 7),
                ("app_log_days", lambda v: v == 90),
                ("audit_log_years", lambda v: isinstance(v, int) and v >= 3),
            ]
            for fld, pred in checks:
                if not pred(rp.get(fld)):
                    errors.append(f"dpia-assessment.yaml invalid retention_policy.{fld}: {rp.get(fld)!r}")
            erasure = dpia.get("erasure_and_legal_hold") or {}
            if erasure.get("crypto_shredding_enabled") is not True:
                errors.append("dpia-assessment.yaml erasure_and_legal_hold.crypto_shredding_enabled must be true")
            stats["dpia"] = "OK"

    # 4. Non-PII operational JSON templates (DLV-21..23)
    ok_templates = 0
    for rel in EXPECTED_TEMPLATES:
        tp = sorane_root / rel
        if not tp.is_file():
            errors.append(f"Missing template: {rel}")
            continue
        try:
            data = json.loads(tp.read_text(encoding="utf-8"))
        except Exception as exc:
            errors.append(f"Invalid JSON template {rel}: {exc}")
            continue
        keys: set[str] = set()
        _walk_keys(data, keys)
        leaked = sorted(FORBIDDEN_PII_KEYS.intersection(keys))
        if leaked:
            errors.append(f"Template {rel} contains forbidden PII key(s): {leaked}")
        else:
            ok_templates += 1
    stats["templates_non_pii"] = ok_templates

    # 5. Required Markdown docs
    for rel, markers in REQUIRED_DOCS:
        dp = sorane_root / rel
        if not dp.is_file() or dp.stat().st_size == 0:
            errors.append(f"Missing or empty doc: {rel}")
            continue
        txt = dp.read_text(encoding="utf-8")
        for m in markers:
            if m not in txt:
                errors.append(f"{rel} missing required reference: {m}")

    return errors, stats


def _write_fixture(root: pathlib.Path) -> None:
    dummy_file = root / "docs/dummy.md"
    dummy_file.parent.mkdir(parents=True, exist_ok=True)
    dummy_file.write_text("# dummy\n", encoding="utf-8")

    for rel, markers in REQUIRED_DOCS:
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(" ".join(markers) + "\n", encoding="utf-8")

    for rel in EXPECTED_TEMPLATES:
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps({"schema": "test", "outcome": "template"}), encoding="utf-8")

    ledger = {
        "schema_version": "sorane.deliverables-ledger.v1",
        "deliverables": [
            {"id": did, "retention_years": 3, "canonical_paths": ["docs/dummy.md"]}
            for did in EXPECTED_DLV_IDS
        ],
    }
    (root / "docs/security/governance/deliverables-ledger.yaml").write_text(yaml.safe_dump(ledger), encoding="utf-8")

    dfd = {
        "schema_version": "sorane.dfd-stride.v1",
        "trust_boundaries": [{"id": f"TB-{i}"} for i in range(4)],
        "data_flows": [{"id": f"DF-{i}"} for i in range(4)],
        "stride_threats": [{"id": f"T-{i}", "category": c} for i, c in enumerate(sorted(REQUIRED_STRIDE))],
    }
    (root / "docs/security/governance/dfd-and-stride-model.yaml").write_text(yaml.safe_dump(dfd), encoding="utf-8")

    dpia = {
        "schema_version": "sorane.dpia.v1",
        "retention_policy": {
            "session_hours": 24, "fork_hours": 24, "relay_days": 7, "app_log_days": 90, "audit_log_years": 3,
        },
        "erasure_and_legal_hold": {"crypto_shredding_enabled": True},
    }
    (root / "docs/security/governance/dpia-assessment.yaml").write_text(yaml.safe_dump(dpia), encoding="utf-8")


def run_self_test() -> int:
    count = 0

    def check(name: str, mutator, expect_substr: str | None) -> None:
        nonlocal count
        with tempfile.TemporaryDirectory() as td:
            root = pathlib.Path(td)
            _write_fixture(root)
            if mutator:
                mutator(root)
            errs, _ = verify_deliverables(root)
            if expect_substr is None:
                assert not errs, f"{name} expected pass, got {errs}"
            else:
                assert any(expect_substr in e for e in errs), f"{name} expected {expect_substr!r}, got {errs}"
        count += 1

    check("valid_fixture", None, None)
    check(
        "missing_dlv23",
        lambda r: (r / "docs/security/governance/deliverables-ledger.yaml").write_text(
            yaml.safe_dump({
                "schema_version": "sorane.deliverables-ledger.v1",
                "deliverables": [{"id": d, "retention_years": 3, "canonical_paths": ["docs/dummy.md"]} for d in EXPECTED_DLV_IDS[:-1]],
            })
        ),
        "DLV-23",
    )
    check(
        "broken_canonical_path",
        lambda r: (r / "docs/security/governance/deliverables-ledger.yaml").write_text(
            (r / "docs/security/governance/deliverables-ledger.yaml").read_text().replace("docs/dummy.md", "docs/missing.md", 1)
        ),
        "does not exist",
    )
    check(
        "missing_stride_category",
        lambda r: (r / "docs/security/governance/dfd-and-stride-model.yaml").write_text(
            yaml.safe_dump({
                "schema_version": "sorane.dfd-stride.v1",
                "trust_boundaries": [{"id": f"TB-{i}"} for i in range(4)],
                "data_flows": [{"id": f"DF-{i}"} for i in range(4)],
                "stride_threats": [{"id": "T-1", "category": "Spoofing"}],
            })
        ),
        "missing STRIDE categories",
    )
    check(
        "excessive_dpia_retention",
        lambda r: (r / "docs/security/governance/dpia-assessment.yaml").write_text(
            (r / "docs/security/governance/dpia-assessment.yaml").read_text().replace("session_hours: 24", "session_hours: 72")
        ),
        "session_hours",
    )
    check(
        "pii_key_in_template",
        lambda r: (r / EXPECTED_TEMPLATES[0]).write_text(json.dumps({"email": "a@example.com"})),
        "forbidden PII",
    )

    print(f"ALL SELF-TESTS PASSED ({count}/{count})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Verify DLV-01..23 deliverables ledger and Wave 4.4 artifacts.")
    parser.add_argument("--sorane-root", default=".", help="Path to sorane repository root")
    parser.add_argument("--self-test", action="store_true", help="Run built-in positive and negative self-tests")
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    errors, stats = verify_deliverables(pathlib.Path(args.sorane_root).resolve())
    if errors:
        print("DELIVERABLES LEDGER VERIFICATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        "VERIFICATION PASSED: "
        f"DLV={stats.get('dlv_count')}/23, "
        f"STRIDE={stats.get('stride_categories')}/6, "
        f"DPIA={stats.get('dpia')}, "
        f"templates_non_pii={stats.get('templates_non_pii')}/3"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
