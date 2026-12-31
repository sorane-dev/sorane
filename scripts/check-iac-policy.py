#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Static IaC policy checker for Dockerfiles, Wrangler configs, and AWS SAM templates.

Emits SARIF 2.1.0 when --sarif is specified.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import sys
import tempfile

SKIP_DIRS = {".git", "node_modules", "target", "dist", "forks", ".wrangler"}
SECRET_KEY_RE = re.compile(r"(TOKEN|SECRET|PASSWORD|PRIVATE_KEY|API_KEY)", re.IGNORECASE)
NON_SECRET_SUFFIX_RE = re.compile(r"(_CLIENT_ID|_AUDIENCE|_ISSUER|_URL|_ORIGIN|_HEADER|_NAME|_ENABLED)$", re.IGNORECASE)
LAMBDA_BASE_RE = re.compile(r"^public\.ecr\.aws/lambda/", re.IGNORECASE)
PLACEHOLDER_RE = re.compile(r"^\s*(|\$\{.*\}|<.*>|CHANGE_ME|TODO|EXAMPLE|REPLACE.*|your_.*)\s*$", re.IGNORECASE)
DIGEST_RE = re.compile(r"@sha256:[0-9a-f]{64}$", re.IGNORECASE)
ENV_ARG_RE = re.compile(r"^\s*(?:ENV|ARG)\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:=|\s+)\s*(.*)$", re.IGNORECASE)
ADD_URL_RE = re.compile(r"^\s*ADD\s+(?:--[^\s]+\s+)*https?://", re.IGNORECASE)


def should_skip(path: pathlib.Path, root: pathlib.Path) -> bool:
    return any(part in SKIP_DIRS for part in path.relative_to(root).parts)


def make_finding(
    rule_id: str,
    level: str,
    message: str,
    rel_path: str,
    line: int = 1,
) -> dict:
    return {
        "ruleId": rule_id,
        "level": level,
        "message": {"text": message},
        "locations": [
            {
                "physicalLocation": {
                    "artifactLocation": {"uri": rel_path},
                    "region": {"startLine": max(1, line)},
                }
            }
        ],
    }


def check_dockerfile(path: pathlib.Path, rel: str, strict: bool) -> list[dict]:
    level = "error" if strict else "warning"
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    findings: list[dict] = []
    from_stages: list[tuple[int, str, str | None]] = []
    last_user: str | None = None
    has_healthcheck = False

    for idx, raw in enumerate(lines, start=1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        upper = stripped.upper()
        if upper.startswith("FROM "):
            parts = stripped.split()
            img = None
            alias = None
            i = 1
            while i < len(parts):
                if parts[i].startswith("--"):
                    i += 1
                    continue
                img = parts[i]
                if i + 2 < len(parts) and parts[i + 1].upper() == "AS":
                    alias = parts[i + 2]
                break
            if img:
                from_stages.append((idx, img, alias))
        elif upper.startswith("USER "):
            last_user = stripped.split(None, 1)[1].strip()
        elif upper.startswith("HEALTHCHECK ") and "NONE" not in upper.split()[1:2]:
            has_healthcheck = True
        elif ADD_URL_RE.match(stripped):
            findings.append(make_finding(
                "IAC-DOCKER-ADD-URL", level,
                "Avoid ADD with remote HTTP(S) URLs; use curl/fetch with SHA-256 verification.",
                rel, idx,
            ))
        else:
            m = ENV_ARG_RE.match(stripped)
            if m and SECRET_KEY_RE.search(m.group(1)):
                val = m.group(2).strip().strip('"').strip("'")
                if val and not PLACEHOLDER_RE.match(val):
                    findings.append(make_finding(
                        "IAC-DOCKER-SECRET-DEFAULT", "error",
                        f"Possible hardcoded secret default in Dockerfile for {m.group(1)}.",
                        rel, idx,
                    ))

    stage_aliases = {alias.lower() for _, _, alias in from_stages if alias}
    for idx, img, _ in from_stages:
        if img.lower() == "scratch" or img.lower() in stage_aliases:
            continue
        if not DIGEST_RE.search(img):
            findings.append(make_finding(
                "IAC-DOCKER-UNPINNED-FROM", level,
                f"Base image '{img}' is not pinned by @sha256 digest.",
                rel, idx,
            ))

    final_img = from_stages[-1][1] if from_stages else ""
    is_lambda_runtime = bool(LAMBDA_BASE_RE.match(final_img))
    if last_user is None or last_user.lower() in {"root", "0", "0:0", "root:root"}:
        findings.append(make_finding(
            "IAC-DOCKER-ROOT-USER", level,
            f"Final container stage runs as root (USER={last_user or 'unset'}).",
            rel, 1,
        ))
    if not has_healthcheck and not is_lambda_runtime:
        findings.append(make_finding(
            "IAC-DOCKER-NO-HEALTHCHECK", level,
            "Dockerfile is missing a HEALTHCHECK instruction.",
            rel, 1,
        ))
    return findings


def strip_jsonc(text: str) -> str:
    """Strip // and /* */ comments and trailing commas without corrupting URLs inside strings."""
    out: list[str] = []
    i = 0
    n = len(text)
    in_str = False
    while i < n:
        ch = text[i]
        if in_str:
            out.append(ch)
            if ch == "\\" and i + 1 < n:
                out.append(text[i + 1])
                i += 2
                continue
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == '"':
            in_str = True
            out.append(ch)
            i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
            continue
        out.append(ch)
        i += 1
    return re.sub(r",\s*([}\]])", r"\1", "".join(out))


def check_wrangler(path: pathlib.Path, rel: str) -> list[dict]:
    findings: list[dict] = []
    text = path.read_text(encoding="utf-8", errors="replace")
    if path.suffix == ".toml":
        if re.search(r"^\s*send_metrics\s*=\s*true\b", text, re.MULTILINE):
            findings.append(make_finding(
                "IAC-WRANGLER-METRICS", "error",
                "Wrangler send_metrics must not be enabled.", rel, 1,
            ))
        if not re.search(r"^\s*compatibility_date\s*=", text, re.MULTILINE):
            findings.append(make_finding(
                "IAC-WRANGLER-NO-COMPAT-DATE", "warning",
                "Wrangler config is missing compatibility_date.", rel, 1,
            ))
        in_vars = False
        for idx, line in enumerate(text.splitlines(), start=1):
            s = line.strip()
            if s.startswith("["):
                in_vars = s == "[vars]" or s.endswith(".vars]")
                continue
            if in_vars and "=" in s and not s.startswith("#"):
                k, v = s.split("=", 1)
                key = k.strip()
                val = v.strip().strip('"').strip("'")
                if SECRET_KEY_RE.search(key) and not NON_SECRET_SUFFIX_RE.search(key) and val and not PLACEHOLDER_RE.match(val):
                    findings.append(make_finding(
                        "IAC-WRANGLER-SECRET-VAR", "error",
                        f"Possible hardcoded secret in [vars]: {key}.", rel, idx,
                    ))
    else:
        try:
            data = json.loads(strip_jsonc(text))
        except json.JSONDecodeError:
            findings.append(make_finding(
                "IAC-WRANGLER-PARSE", "warning",
                "Could not parse Wrangler JSON/JSONC configuration.", rel, 1,
            ))
            return findings
        if data.get("send_metrics") is True:
            findings.append(make_finding(
                "IAC-WRANGLER-METRICS", "error",
                "Wrangler send_metrics must not be enabled.", rel, 1,
            ))
        if "compatibility_date" not in data:
            findings.append(make_finding(
                "IAC-WRANGLER-NO-COMPAT-DATE", "warning",
                "Wrangler config is missing compatibility_date.", rel, 1,
            ))
        def scan_vars(vars_obj: object, scope: str) -> None:
            if not isinstance(vars_obj, dict):
                return
            for k, v in vars_obj.items():
                key = str(k)
                if SECRET_KEY_RE.search(key) and not NON_SECRET_SUFFIX_RE.search(key) and isinstance(v, str) and v and not PLACEHOLDER_RE.match(v):
                    findings.append(make_finding(
                        "IAC-WRANGLER-SECRET-VAR", "error",
                        f"Possible hardcoded secret in {scope}vars: {key}.", rel, 1,
                    ))
        scan_vars(data.get("vars"), "")
        for env_name, env_cfg in (data.get("env") or {}).items():
            if isinstance(env_cfg, dict):
                scan_vars(env_cfg.get("vars"), f"env.{env_name}.")
    return findings


def check_sam_template(path: pathlib.Path, rel: str) -> list[dict]:
    findings: list[dict] = []
    text = path.read_text(encoding="utf-8", errors="replace")
    if re.search(r"RequireNoInvocationLogging\s*:\s*['\"]?false['\"]?", text, re.IGNORECASE):
        findings.append(make_finding(
            "IAC-SAM-LOGGING-DISABLED", "error",
            "RequireNoInvocationLogging must not be set to false (ZDR fail-closed).", rel, 1,
        ))
    if re.search(r"Action\s*:\s*['\"]?\*['\"]?[\s\S]{0,120}?Resource\s*:\s*['\"]?\*['\"]?", text):
        findings.append(make_finding(
            "IAC-SAM-WILDCARD-IAM", "error",
            "IAM statement grants wildcard Action '*' on wildcard Resource '*'.", rel, 1,
        ))
    return findings


def scan_repo(root: pathlib.Path, strict_dockerfile: bool) -> list[dict]:
    findings: list[dict] = []
    for path in sorted(root.rglob("*")):
        if not path.is_file() or should_skip(path, root):
            continue
        rel = path.relative_to(root).as_posix()
        name = path.name
        if (name == "Dockerfile" or name.startswith("Dockerfile.")) and not name.endswith(".dockerignore"):
            findings.extend(check_dockerfile(path, rel, strict_dockerfile))
        elif name.startswith("wrangler") and path.suffix in {".jsonc", ".json", ".toml"}:
            findings.extend(check_wrangler(path, rel))
        elif rel == "aws/template.yaml" or name == "template.yaml":
            text = path.read_text(encoding="utf-8", errors="replace")
            if "AWS::Serverless" in text or "AWSTemplateFormatVersion" in text:
                findings.extend(check_sam_template(path, rel))
    return findings


def to_sarif(findings: list[dict]) -> dict:
    rules_seen: dict[str, dict] = {}
    for f in findings:
        rid = f["ruleId"]
        if rid not in rules_seen:
            rules_seen[rid] = {
                "id": rid,
                "shortDescription": {"text": f["message"]["text"]},
                "defaultConfiguration": {"level": f["level"]},
            }
    return {
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [
            {
                "tool": {
                    "driver": {
                        "name": "sorane-iac-policy",
                        "version": "1.0.0",
                        "rules": [rules_seen[k] for k in sorted(rules_seen)],
                    }
                },
                "results": findings,
            }
        ],
    }


def run_self_test() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "Dockerfile").write_text(
            "FROM node:22\nADD https://example.com/a.tar.gz /tmp/\nENV API_TOKEN=supersecret123\n",
            encoding="utf-8",
        )
        bad_df = scan_repo(root, True)
        ids = {f["ruleId"] for f in bad_df}
        assert "IAC-DOCKER-UNPINNED-FROM" in ids
        assert "IAC-DOCKER-ROOT-USER" in ids
        assert "IAC-DOCKER-NO-HEALTHCHECK" in ids
        assert "IAC-DOCKER-ADD-URL" in ids
        assert "IAC-DOCKER-SECRET-DEFAULT" in ids

        (root / "Dockerfile").write_text(
            "FROM node:22@sha256:" + "a" * 64 + "\nUSER 10001:10001\nHEALTHCHECK CMD true\n",
            encoding="utf-8",
        )
        assert scan_repo(root, True) == []

        (root / "wrangler.jsonc").write_text(
            '{\n // comment\n "vars": { "ADMIN_TOKEN": "hardcoded" },\n "send_metrics": true\n}\n',
            encoding="utf-8",
        )
        w_ids = {f["ruleId"] for f in scan_repo(root, True)}
        assert "IAC-WRANGLER-SECRET-VAR" in w_ids
        assert "IAC-WRANGLER-METRICS" in w_ids
        assert "IAC-WRANGLER-NO-COMPAT-DATE" in w_ids
        (root / "wrangler.jsonc").unlink()

        (root / "aws").mkdir()
        (root / "aws/template.yaml").write_text(
            "AWSTemplateFormatVersion: '2010-09-09'\nRequireNoInvocationLogging: 'false'\nAction: '*'\nResource: '*'\n",
            encoding="utf-8",
        )
        s_ids = {f["ruleId"] for f in scan_repo(root, True)}
        assert "IAC-SAM-LOGGING-DISABLED" in s_ids
        assert "IAC-SAM-WILDCARD-IAM" in s_ids
        sarif = to_sarif(scan_repo(root, True))
        assert sarif["version"] == "2.1.0"
        assert sarif["runs"][0]["results"]
    print("check-iac-policy.py --self-test passed.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", nargs="?", type=pathlib.Path, default=pathlib.Path.cwd())
    parser.add_argument("--sarif", type=pathlib.Path)
    parser.add_argument("--strict-dockerfile", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        run_self_test()
        if args.sarif is None and args.target == pathlib.Path.cwd():
            return 0

    findings = scan_repo(args.target.resolve(), args.strict_dockerfile)
    if args.sarif:
        args.sarif.parent.mkdir(parents=True, exist_ok=True)
        args.sarif.write_text(json.dumps(to_sarif(findings), indent=2) + "\n", encoding="utf-8")

    errors = [f for f in findings if f["level"] == "error"]
    for f in findings:
        loc = f["locations"][0]["physicalLocation"]
        uri = loc["artifactLocation"]["uri"]
        line = loc["region"]["startLine"]
        print(f"[{f['level']}] {f['ruleId']} {uri}:{line}: {f['message']['text']}")
    print(f"Scanned {args.target}: {len(errors)} error(s), {len(findings) - len(errors)} warning(s).")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
