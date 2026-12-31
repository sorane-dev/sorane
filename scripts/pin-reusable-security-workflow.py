#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Update pinned commit SHA for sorane reusable workflow callers across sibling repos."""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

CALLER_REPOS = [
    "trust", "pdf", "xml", "mark", "typeset", "font", "okfc",
    "send", "mikaki", "sites", "moji", "sorane.dev", "faq",
    "pp2026", "pqc", "docs",
]
TARGET_WORKFLOWS = [
    ".github/workflows/sorane-security.yml",
    ".github/workflows/release.yml",
]
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
USES_RE = re.compile(
    r"(sorane-dev/sorane/\.github/workflows/(?:reusable-security-checks|reusable-slsa-pqc-release)\.yml@)[0-9a-f]{40}"
)
TOOLING_RE = re.compile(r"(tooling_ref:\s*['\"]?)[0-9a-f]{40}(['\"]?)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sha", help="40-character commit SHA of sorane-dev/sorane")
    parser.add_argument("--workspace-root", type=pathlib.Path, default=pathlib.Path(__file__).resolve().parents[2])
    args = parser.parse_args()

    if not SHA_RE.match(args.sha):
        print(f"Invalid 40-char commit SHA: {args.sha}", file=sys.stderr)
        return 2

    updated = 0
    for repo in CALLER_REPOS:
        for rel in TARGET_WORKFLOWS:
            wf = args.workspace_root / repo / rel
            if not wf.is_file():
                continue
            src = wf.read_text(encoding="utf-8")
            new_src = USES_RE.sub(rf"\g<1>{args.sha}", src)
            new_src = TOOLING_RE.sub(rf"\g<1>{args.sha}\g<2>", new_src)
            if new_src != src:
                wf.write_text(new_src, encoding="utf-8")
                updated += 1
                print(f"Updated {wf}")
    print(f"Pinned {updated} workflow(s) to {args.sha}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
