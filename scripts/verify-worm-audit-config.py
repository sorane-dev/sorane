#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Static verifier for GCP WORM audit log IaC (DLV-09 / SEC-SYS-13),
DS-310 cloud assessment (DLV-02 / SEC-SYS-12), and send Confidential Space profile (SEC-SYS-07).

Usage:
  verify-worm-audit-config.py [--sorane-root <dir>] [--send-root <dir>]
  verify-worm-audit-config.py --self-test
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import sys
import tempfile

FORBIDDEN_IAM_ROLES = (
    "roles/storage.objectAdmin",
    "roles/storage.admin",
    "roles/owner",
    "roles/editor",
)

FORBIDDEN_PII_PROPERTIES = {
    "email",
    "ip_address",
    "plaintext",
    "password",
    "authorization",
    "cookie",
}


def _fail(errors: list[str], msg: str) -> None:
    errors.append(msg)


def verify_sorane_worm(sorane_root: pathlib.Path) -> list[str]:
    errors: list[str] = []
    infra_dir = sorane_root / "docs/security/infra/gcp-worm-audit"
    gov_dir = sorane_root / "docs/security/governance"

    vars_tf = infra_dir / "variables.tf"
    main_tf = infra_dir / "main.tf"
    schema_file = infra_dir / "audit-event.schema.json"

    for p in (vars_tf, main_tf, schema_file, infra_dir / "versions.tf", infra_dir / "outputs.tf"):
        if not p.is_file() or p.stat().st_size == 0:
            _fail(errors, f"Missing or empty file: {p.relative_to(sorane_root) if p.is_absolute() and sorane_root in p.parents else p}")

    # 1. variables.tf invariants
    if vars_tf.is_file():
        vt = vars_tf.read_text(encoding="utf-8")
        if "asia-northeast1" not in vt or "asia-northeast2" not in vt:
            _fail(errors, "variables.tf must restrict regions to Japan ISMAP regions (asia-northeast1, asia-northeast2)")
        m_audit = re.search(r'variable\s+"audit_retention_days"\s*\{[^}]*default\s*=\s*(\d+)', vt, re.S)
        if not m_audit or int(m_audit.group(1)) < 1095:
            _fail(errors, f"variables.tf audit_retention_days default must be >= 1095 (got: {m_audit.group(1) if m_audit else None})")
        m_app = re.search(r'variable\s+"app_log_retention_days"\s*\{[^}]*default\s*=\s*(\d+)', vt, re.S)
        if not m_app or int(m_app.group(1)) != 90:
            _fail(errors, f"variables.tf app_log_retention_days default must be 90 (got: {m_app.group(1) if m_app else None})")

    # 2. main.tf invariants
    if main_tf.is_file():
        mt = main_tf.read_text(encoding="utf-8")
        if "var.audit_retention_days * 86400" not in mt:
            _fail(errors, "main.tf retention_policy must compute var.audit_retention_days * 86400")
        if "is_locked" not in mt:
            _fail(errors, "main.tf retention_policy must specify is_locked")
        if re.search(r'versioning\s*\{[^}]*enabled\s*=\s*true', mt, re.S):
            _fail(errors, "main.tf must not enable object versioning on a Bucket Lock WORM bucket")
        for req in (
            "uniform_bucket_level_access = true",
            'public_access_prevention    = "enforced"',
            "force_destroy               = false",
            "default_kms_key_name",
            "prevent_destroy = true",
            "roles/storage.objectCreator",
            "roles/storage.objectViewer",
            "storage.googleapis.com",
            "cloudkms.googleapis.com",
            '"DATA_WRITE"',
        ):
            if req not in mt:
                if req == "uniform_bucket_level_access = true" and re.search(r"uniform_bucket_level_access\s*=\s*true", mt):
                    continue
                if req == 'public_access_prevention    = "enforced"' and re.search(r'public_access_prevention\s*=\s*"enforced"', mt):
                    continue
                if req == "force_destroy               = false" and re.search(r"force_destroy\s*=\s*false", mt):
                    continue
                _fail(errors, f"main.tf missing required control: {req}")
        for bad_role in FORBIDDEN_IAM_ROLES:
            if bad_role in mt:
                _fail(errors, f"main.tf grants forbidden overly-broad IAM role: {bad_role}")
        if not re.search(r'type\s*=\s*"Delete"', mt):
            _fail(errors, "main.tf missing lifecycle Delete rule for edge/app telemetry logs")

    # 3. audit-event.schema.json invariants
    if schema_file.is_file():
        try:
            schema = json.loads(schema_file.read_text(encoding="utf-8"))
        except Exception as exc:
            _fail(errors, f"Invalid JSON in audit-event.schema.json: {exc}")
            schema = None
        if isinstance(schema, dict):
            if schema.get("additionalProperties") is not False:
                _fail(errors, "audit-event.schema.json must set additionalProperties: false")
            props = schema.get("properties")
            if not isinstance(props, dict):
                _fail(errors, "audit-event.schema.json missing properties object")
            else:
                if props.get("schema", {}).get("const") != "sorane.audit.event.v1":
                    _fail(errors, "audit-event.schema.json schema.const must be 'sorane.audit.event.v1'")
                ts_pat = props.get("timestamp_utc", {}).get("pattern", "")
                if not isinstance(ts_pat, str) or "Z$" not in ts_pat:
                    _fail(errors, "audit-event.schema.json timestamp_utc pattern must enforce trailing UTC 'Z'")
                leaked = sorted(FORBIDDEN_PII_PROPERTIES.intersection(props.keys()))
                if leaked:
                    _fail(errors, f"audit-event.schema.json allows forbidden PII properties: {leaked}")

    # 4. Governance documents
    worm_doc = gov_dir / "worm-audit-log-design.md"
    if not worm_doc.is_file() or worm_doc.stat().st_size == 0:
        _fail(errors, "Missing or empty docs/security/governance/worm-audit-log-design.md")
    else:
        txt = worm_doc.read_text(encoding="utf-8")
        if "DLV-09" not in txt or "SEC-SYS-13" not in txt:
            _fail(errors, "worm-audit-log-design.md must reference DLV-09 and SEC-SYS-13")

    ds310_doc = gov_dir / "cloud-assessment-ds310.md"
    if not ds310_doc.is_file() or ds310_doc.stat().st_size == 0:
        _fail(errors, "Missing or empty docs/security/governance/cloud-assessment-ds310.md")
    else:
        txt = ds310_doc.read_text(encoding="utf-8")
        if "DLV-02" not in txt or "SEC-SYS-12" not in txt:
            _fail(errors, "cloud-assessment-ds310.md must reference DLV-02 and SEC-SYS-12")

    return errors


def verify_send_confidential_space(send_root: pathlib.Path) -> list[str]:
    errors: list[str] = []
    script = send_root / "deploy/gcp/deploy-confidential-space.sh"
    doc = send_root / "docs/operations/gcp-ismap-confidential-space-ja.md"

    if not script.is_file() or script.stat().st_size == 0:
        _fail(errors, "Missing or empty send deploy/gcp/deploy-confidential-space.sh")
    else:
        st = script.read_text(encoding="utf-8")
        for req in (
            "asia-northeast1|asia-northeast2",
            "@sha256:([0-9a-f]{64})$",
            "assertion.dbgstat == 'disabled-since-boot'",
            "assertion.swname == 'CONFIDENTIAL_SPACE'",
            'VM_IMAGE_FAMILY="confidential-space"',
            "TEE_ATTESTATION_MODE=confidential-space",
            "TEE_KEY_PROVIDER=gcp-kms",
            "RELAY_SIGNING_KEY_CIPHERTEXT_B64",
            "block-project-ssh-keys=TRUE",
        ):
            if req not in st:
                _fail(errors, f"deploy-confidential-space.sh missing required safeguard: {req}")
        if re.search(r"confidential-space-debug", st):
            _fail(errors, "deploy-confidential-space.sh must not use confidential-space-debug image")
        if re.search(r"tee-env-RELAY_SIGNING_KEY_JWK=", st):
            _fail(errors, "deploy-confidential-space.sh must never pass plaintext RELAY_SIGNING_KEY_JWK in metadata")

    if not doc.is_file() or doc.stat().st_size == 0:
        _fail(errors, "Missing or empty send docs/operations/gcp-ismap-confidential-space-ja.md")
    else:
        dt = doc.read_text(encoding="utf-8")
        for req in ("tee_gcp.rs", "SEC-SYS-07", "SEC-SYS-12"):
            if req not in dt:
                _fail(errors, f"gcp-ismap-confidential-space-ja.md must reference {req}")

    return errors


def _write_synthetic_sorane(root: pathlib.Path) -> None:
    infra = root / "docs/security/infra/gcp-worm-audit"
    gov = root / "docs/security/governance"
    infra.mkdir(parents=True, exist_ok=True)
    gov.mkdir(parents=True, exist_ok=True)
    (infra / "versions.tf").write_text("terraform {}\n", encoding="utf-8")
    (infra / "outputs.tf").write_text("output \"ok\" { value = true }\n", encoding="utf-8")
    (infra / "variables.tf").write_text(
        'variable "region" { default = "asia-northeast1" }\n'
        '# asia-northeast2\n'
        'variable "audit_retention_days" {\n  type = number\n  default = 1095\n}\n'
        'variable "app_log_retention_days" {\n  type = number\n  default = 90\n}\n',
        encoding="utf-8",
    )
    (infra / "main.tf").write_text(
        'resource "google_storage_bucket" "w" {\n'
        '  force_destroy = false\n'
        '  uniform_bucket_level_access = true\n'
        '  public_access_prevention = "enforced"\n'
        '  encryption { default_kms_key_name = "k" }\n'
        '  retention_policy { retention_period = var.audit_retention_days * 86400\n is_locked = false }\n'
        '  lifecycle_rule { action { type = "Delete" } condition { age = 90 } }\n'
        '}\n'
        'lifecycle { prevent_destroy = true }\n'
        'role = "roles/storage.objectCreator"\n'
        'role = "roles/storage.objectViewer"\n'
        'service = "storage.googleapis.com"\n'
        'service = "cloudkms.googleapis.com"\n'
        'log_type = "DATA_WRITE"\n',
        encoding="utf-8",
    )
    (infra / "audit-event.schema.json").write_text(
        json.dumps({
            "additionalProperties": False,
            "properties": {
                "schema": {"const": "sorane.audit.event.v1"},
                "timestamp_utc": {"pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$"},
            },
        }),
        encoding="utf-8",
    )
    (gov / "worm-audit-log-design.md").write_text("# DLV-09 SEC-SYS-13\n", encoding="utf-8")
    (gov / "cloud-assessment-ds310.md").write_text("# DLV-02 SEC-SYS-12\n", encoding="utf-8")


def _write_synthetic_send(root: pathlib.Path) -> None:
    gcp = root / "deploy/gcp"
    ops = root / "docs/operations"
    gcp.mkdir(parents=True, exist_ok=True)
    ops.mkdir(parents=True, exist_ok=True)
    (gcp / "deploy-confidential-space.sh").write_text(
        "asia-northeast1|asia-northeast2\n"
        "@sha256:([0-9a-f]{64})$\n"
        "assertion.dbgstat == 'disabled-since-boot'\n"
        "assertion.swname == 'CONFIDENTIAL_SPACE'\n"
        'VM_IMAGE_FAMILY="confidential-space"\n'
        "TEE_ATTESTATION_MODE=confidential-space\n"
        "TEE_KEY_PROVIDER=gcp-kms\n"
        "RELAY_SIGNING_KEY_CIPHERTEXT_B64\n"
        "block-project-ssh-keys=TRUE\n",
        encoding="utf-8",
    )
    (ops / "gcp-ismap-confidential-space-ja.md").write_text("tee_gcp.rs SEC-SYS-07 SEC-SYS-12\n", encoding="utf-8")


def run_self_test() -> int:
    count = 0

    def check_sorane(name: str, mutator, expect_substr: str | None) -> None:
        nonlocal count
        with tempfile.TemporaryDirectory() as td:
            root = pathlib.Path(td)
            _write_synthetic_sorane(root)
            if mutator:
                mutator(root)
            errs = verify_sorane_worm(root)
            if expect_substr is None:
                assert not errs, f"{name} expected pass, got {errs}"
            else:
                assert any(expect_substr in e for e in errs), f"{name} expected {expect_substr!r}, got {errs}"
        count += 1

    def check_send(name: str, mutator, expect_substr: str | None) -> None:
        nonlocal count
        with tempfile.TemporaryDirectory() as td:
            root = pathlib.Path(td)
            _write_synthetic_send(root)
            if mutator:
                mutator(root)
            errs = verify_send_confidential_space(root)
            if expect_substr is None:
                assert not errs, f"{name} expected pass, got {errs}"
            else:
                assert any(expect_substr in e for e in errs), f"{name} expected {expect_substr!r}, got {errs}"
        count += 1

    check_sorane("valid_sorane", None, None)
    check_sorane(
        "unsafe_writer_role",
        lambda r: (r / "docs/security/infra/gcp-worm-audit/main.tf").write_text(
            (r / "docs/security/infra/gcp-worm-audit/main.tf").read_text() + '\nrole = "roles/storage.objectAdmin"\n'
        ),
        "roles/storage.objectAdmin",
    )
    check_sorane(
        "short_audit_retention",
        lambda r: (r / "docs/security/infra/gcp-worm-audit/variables.tf").write_text(
            (r / "docs/security/infra/gcp-worm-audit/variables.tf").read_text().replace("1095", "365")
        ),
        ">= 1095",
    )
    check_sorane(
        "missing_pap",
        lambda r: (r / "docs/security/infra/gcp-worm-audit/main.tf").write_text(
            (r / "docs/security/infra/gcp-worm-audit/main.tf").read_text().replace('public_access_prevention = "enforced"', "")
        ),
        "public_access_prevention",
    )
    check_sorane(
        "pii_key_in_schema",
        lambda r: (r / "docs/security/infra/gcp-worm-audit/audit-event.schema.json").write_text(
            json.dumps({
                "additionalProperties": False,
                "properties": {
                    "schema": {"const": "sorane.audit.event.v1"},
                    "timestamp_utc": {"pattern": "^.*Z$"},
                    "email": {"type": "string"},
                },
            })
        ),
        "forbidden PII",
    )
    check_send("valid_send", None, None)
    check_send(
        "debug_image_rejected",
        lambda r: (r / "deploy/gcp/deploy-confidential-space.sh").write_text(
            (r / "deploy/gcp/deploy-confidential-space.sh").read_text().replace('"confidential-space"', '"confidential-space-debug"')
        ),
        "confidential-space-debug",
    )
    check_send(
        "plaintext_jwk_rejected",
        lambda r: (r / "deploy/gcp/deploy-confidential-space.sh").write_text(
            (r / "deploy/gcp/deploy-confidential-space.sh").read_text() + "\ntee-env-RELAY_SIGNING_KEY_JWK=bad\n"
        ),
        "RELAY_SIGNING_KEY_JWK",
    )

    print(f"ALL SELF-TESTS PASSED ({count}/{count})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Verify GCP WORM audit & Confidential Space configuration.")
    parser.add_argument("--sorane-root", default=".", help="Path to sorane repository root")
    parser.add_argument("--send-root", help="Optional path to send repository root")
    parser.add_argument("--self-test", action="store_true", help="Run built-in positive and negative self-tests")
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    errors = verify_sorane_worm(pathlib.Path(args.sorane_root).resolve())
    if args.send_root:
        errors.extend(verify_send_confidential_space(pathlib.Path(args.send_root).resolve()))

    if errors:
        print("WORM / CONFIDENTIAL SPACE VERIFICATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    scope = "sorane WORM/DS-310" + (" + send Confidential Space" if args.send_root else "")
    print(f"VERIFICATION PASSED: {scope}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
