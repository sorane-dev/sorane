#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Cross-repository cargo-deny v2 policy & ADR-0001 AGPL backflow validator."""

from __future__ import annotations

import argparse
import datetime
import pathlib
import re
import sys
import tarfile
import tempfile
import tomllib

LAYER_0_2_REPOS = [
    "trust", "pdf", "xml", "mark", "typeset", "font", "okfc",
    "send", "mikaki", "moji", "sorane",
]
ALL_RUST_REPOS = [*LAYER_0_2_REPOS, "docs"]

ADR0001_DENIED_CRATES = {
    "ibis-office-app",
    "ibis-office-shell",
    "ibis-formats",
    "ibis-ooxml",
    "ibis-pdf",
    "sorane-pki",
    "sorane-egov-filing",
    "sorane-egov-law",
    "sorane-etax",
}

COPYLEFT_PREFIXES = ("AGPL-", "GPL-", "LGPL-")
EXPIRY_RE = re.compile(r"\(expires:\s*(\d{4}-\d{2}-\d{2})\)")


def tokenize_spdx(expr: str) -> list[str]:
    expr = expr.replace("(", " ( ").replace(")", " ) ")
    raw = expr.split()
    tokens: list[str] = []
    i = 0
    while i < len(raw):
        tok = raw[i]
        if tok == "/":
            tokens.append("OR")
            i += 1
            continue
        # Handle legacy slash separator like MIT/Apache-2.0 or BSD-3-Clause/MIT
        if tok not in ("(", ")", "AND", "OR", "WITH") and "/" in tok:
            parts = [p.strip() for p in tok.split("/") if p.strip()]
            tokens.append("(")
            for idx, part in enumerate(parts):
                if idx > 0:
                    tokens.append("OR")
                tokens.append(part)
            tokens.append(")")
            i += 1
            continue
        if i + 2 < len(raw) and raw[i + 1] == "WITH":
            tokens.append(f"{tok} WITH {raw[i + 2]}")
            i += 3
            continue
        tokens.append(tok)
        i += 1
    return tokens


def eval_spdx(expr: str, allowed: set[str]) -> bool:
    tokens = tokenize_spdx(expr)
    pos = 0

    def parse_or() -> bool:
        nonlocal pos
        val = parse_and()
        while pos < len(tokens) and tokens[pos] == "OR":
            pos += 1
            rhs = parse_and()
            val = val or rhs
        return val

    def parse_and() -> bool:
        nonlocal pos
        val = parse_atom()
        while pos < len(tokens) and tokens[pos] == "AND":
            pos += 1
            rhs = parse_atom()
            val = val and rhs
        return val

    def parse_atom() -> bool:
        nonlocal pos
        if pos >= len(tokens):
            return False
        tok = tokens[pos]
        if tok == "(":
            pos += 1
            val = parse_or()
            if pos < len(tokens) and tokens[pos] == ")":
                pos += 1
            return val
        pos += 1
        return tok in allowed

    result = parse_or()
    return result and pos == len(tokens)


def validate_deny_toml(
    repo: str,
    deny_path: pathlib.Path,
    today: datetime.date,
    is_layer_0_2: bool,
) -> tuple[list[str], dict]:
    errors: list[str] = []
    if not deny_path.is_file():
        return [f"{repo}: missing {deny_path}"], {}
    data = tomllib.loads(deny_path.read_text(encoding="utf-8"))

    adv = data.get("advisories", {})
    if adv.get("version") != 2:
        errors.append(f"{repo}: [advisories].version must be 2")
    if adv.get("yanked") != "deny":
        errors.append(f"{repo}: [advisories].yanked must be 'deny'")

    max_exp = today + datetime.timedelta(days=90)
    for entry in adv.get("ignore", []):
        if not isinstance(entry, dict):
            errors.append(f"{repo}: advisory ignore entry must be inline table: {entry!r}")
            continue
        extra_keys = set(entry.keys()) - {"id", "reason"}
        if extra_keys:
            errors.append(f"{repo}: advisory ignore entry {entry.get('id')} has disallowed keys {sorted(extra_keys)}")
        reason = entry.get("reason", "")
        m = EXPIRY_RE.search(reason)
        if not m:
            errors.append(f"{repo}: advisory ignore {entry.get('id')} missing (expires: YYYY-MM-DD) in reason")
        else:
            exp = datetime.date.fromisoformat(m.group(1))
            if exp < today:
                errors.append(f"{repo}: advisory ignore {entry.get('id')} expired on {exp}")
            elif exp > max_exp:
                errors.append(f"{repo}: advisory ignore {entry.get('id')} expiry {exp} exceeds 90 days ({max_exp})")

    lic = data.get("licenses", {})
    if lic.get("version") != 2:
        errors.append(f"{repo}: [licenses].version must be 2")
    allowed = set(lic.get("allow", []))
    if not allowed:
        errors.append(f"{repo}: [licenses].allow is empty")

    if is_layer_0_2:
        for lic_id in allowed:
            if lic_id.startswith(COPYLEFT_PREFIXES):
                errors.append(f"{repo}: copyleft license {lic_id!r} forbidden in Layer 0-2 allowlist")

    bans = data.get("bans", {})
    if bans.get("wildcards") != "deny":
        errors.append(f"{repo}: [bans].wildcards must be 'deny'")
    if is_layer_0_2:
        denied_crates = {
            item["crate"] if isinstance(item, dict) else item
            for item in bans.get("deny", [])
        }
        missing = sorted(ADR0001_DENIED_CRATES - denied_crates)
        if missing:
            errors.append(f"{repo}: [bans].deny missing ADR-0001 downstream crates: {missing}")

    sources = data.get("sources", {})
    if sources.get("unknown-registry") != "deny":
        errors.append(f"{repo}: [sources].unknown-registry must be 'deny'")
    if sources.get("unknown-git") != "deny":
        errors.append(f"{repo}: [sources].unknown-git must be 'deny'")

    return errors, data


def build_crate_cache_index() -> dict[str, pathlib.Path]:
    index: dict[str, pathlib.Path] = {}
    for cache_dir in pathlib.Path.home().glob(".cargo/registry/cache/*"):
        for crate_file in cache_dir.glob("*.crate"):
            index[crate_file.name] = crate_file
    return index


def check_lock_licenses(
    repo: str,
    lock_path: pathlib.Path,
    deny_data: dict,
    cache_index: dict[str, pathlib.Path],
) -> tuple[list[str], int, int]:
    if not lock_path.is_file():
        return [], 0, 0
    lic_cfg = deny_data.get("licenses", {})
    base_allow = set(lic_cfg.get("allow", []))
    exceptions: dict[str, set[str]] = {}
    for exc in lic_cfg.get("exceptions", []):
        name = exc.get("name")
        if name:
            exceptions.setdefault(name, set()).update(exc.get("allow", []))

    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    errors: list[str] = []
    checked = 0
    missing = 0
    for pkg in lock.get("package", []):
        if "source" not in pkg:
            continue
        name = pkg["name"]
        ver = pkg["version"]
        if repo == "docs" and name.startswith("ibis-"):
            continue
        crate_path = cache_index.get(f"{name}-{ver}.crate")
        if not crate_path:
            missing += 1
            continue
        try:
            with tarfile.open(crate_path, "r:gz") as tf:
                member = tf.getmember(f"{name}-{ver}/Cargo.toml")
                meta = tomllib.loads(tf.extractfile(member).read().decode("utf-8"))
        except Exception:
            missing += 1
            continue
        spdx = meta.get("package", {}).get("license")
        if not spdx:
            continue
        checked += 1
        effective_allow = base_allow | exceptions.get(name, set())
        if not eval_spdx(spdx, effective_allow):
            errors.append(f"{repo}: crate {name}@{ver} license {spdx!r} denied by deny.toml")
    return errors, checked, missing


def run_self_test(today: datetime.date) -> None:
    base_toml = """
[advisories]
version = 2
yanked = "deny"
ignore = []

[licenses]
version = 2
allow = ["MIT", "Apache-2.0"]

[bans]
wildcards = "deny"
deny = [
  { crate = "ibis-office-app" },
  { crate = "ibis-office-shell" },
  { crate = "ibis-formats" },
  { crate = "ibis-ooxml" },
  { crate = "ibis-pdf" },
  { crate = "sorane-pki" },
  { crate = "sorane-egov-filing" },
  { crate = "sorane-egov-law" },
  { crate = "sorane-etax" },
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
"""
    assert eval_spdx("MIT OR Apache-2.0", {"MIT"})
    assert not eval_spdx("AGPL-3.0-only", {"MIT", "Apache-2.0"})
    assert not eval_spdx("GPL-3.0-only", {"MIT", "Apache-2.0"})
    assert not eval_spdx("MIT AND GPL-2.0-only", {"MIT", "Apache-2.0"})
    assert eval_spdx("MIT OR LGPL-2.1-or-later", {"MIT"})
    assert eval_spdx("Apache-2.0 WITH LLVM-exception OR MIT", {"Apache-2.0 WITH LLVM-exception"})
    assert eval_spdx("BSD-3-Clause/MIT", {"MIT"})

    with tempfile.TemporaryDirectory() as tmp:
        p = pathlib.Path(tmp) / "deny.toml"
        p.write_text(base_toml, encoding="utf-8")
        errs, _ = validate_deny_toml("test", p, today, True)
        assert not errs, f"expected clean base_toml, got {errs}"

        # AGPL in allowlist must fail
        p.write_text(base_toml.replace('["MIT", "Apache-2.0"]', '["MIT", "AGPL-3.0-only"]'), encoding="utf-8")
        errs, _ = validate_deny_toml("test", p, today, True)
        assert any("copyleft" in e for e in errs), f"expected AGPL error, got {errs}"

        # Expired ignore must fail
        yesterday = (today - datetime.timedelta(days=1)).isoformat()
        p.write_text(
            base_toml.replace("ignore = []", f'ignore = [{{ id = "RUSTSEC-0000-0001", reason = "old (expires: {yesterday})" }}]'),
            encoding="utf-8",
        )
        errs, _ = validate_deny_toml("test", p, today, True)
        assert any("expired" in e for e in errs), f"expected expired error, got {errs}"

        # >90 day ignore must fail
        too_far = (today + datetime.timedelta(days=91)).isoformat()
        p.write_text(
            base_toml.replace("ignore = []", f'ignore = [{{ id = "RUSTSEC-0000-0002", reason = "long (expires: {too_far})" }}]'),
            encoding="utf-8",
        )
        errs, _ = validate_deny_toml("test", p, today, True)
        assert any("90 days" in e for e in errs), f"expected 90-day error, got {errs}"

        # Missing ADR-0001 crate ban must fail
        p.write_text(base_toml.replace('{ crate = "sorane-etax" },', ""), encoding="utf-8")
        errs, _ = validate_deny_toml("test", p, today, True)
        assert any("sorane-etax" in e for e in errs), f"expected missing crate ban, got {errs}"

    print("check-deny-policy.py --self-test passed (AGPL/GPL/expiry/ADR-0001 fail-closed).")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace-root", type=pathlib.Path, default=pathlib.Path.cwd())
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    today = datetime.date.today()
    if args.self_test:
        run_self_test(today)

    cache_index = build_crate_cache_index()
    all_errors: list[str] = []
    for repo in ALL_RUST_REPOS:
        repo_dir = args.workspace_root / repo
        is_l02 = repo in LAYER_0_2_REPOS
        errs, data = validate_deny_toml(repo, repo_dir / "deny.toml", today, is_l02)
        all_errors.extend(errs)
        if data:
            lic_errs, checked, missing = check_lock_licenses(repo, repo_dir / "Cargo.lock", data, cache_index)
            all_errors.extend(lic_errs)
            print(f"[{repo}] policy={'OK' if not errs else 'FAIL'} lock_checked={checked} uncached={missing} lic_errs={len(lic_errs)}")

    if all_errors:
        print("\nErrors:", file=sys.stderr)
        for err in all_errors:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print("\nAll 12 Rust repositories passed cargo-deny v2 policy & cached license validation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
