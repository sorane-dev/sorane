#!/usr/bin/env python3
"""Verify EN/JA parity for SORANE-SEC-GL and parent traceability for SORANE-ARCH / SORANE-CODE.

Uses Python standard library only (zero third-party dependencies).
"""

from __future__ import annotations

import pathlib
import re
import sys

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
SEC_EN_DIR = REPO_ROOT / "docs" / "security"
SEC_JA_DIR = SEC_EN_DIR / "ja"
ARCH_DIR = REPO_ROOT / "docs" / "architecture"
CODE_DIR = REPO_ROOT / "docs" / "coding-practice"

REQ_RE = re.compile(r":::requirement\{([^}]+)\}")
ISSUE_RE = re.compile(r":::issue\{([^}]+)\}")
ALGO_RE = re.compile(r":::algorithm\{([^}]+)\}")
ATTR_RE = re.compile(r'(\w+)=(?:"([^"]*)"|([^\s}]+))')
POL_RE = re.compile(r"^\s*-\s*id:\s*(POL-[A-Z0-9-]+)\s*$", re.M)
DLV_RE = re.compile(r"`(DLV-\d{2})`")
TERM_RE = re.compile(r"\[\[term:([a-z0-9-]+)\]\]")
VAR_RE = re.compile(r"\{\{([a-z0-9_]+)\}\}")
FIG_NUM_RE = re.compile(r"(?:Figure|図)\s+([0-9A-B]+\.[0-9]+)")
TOP_KEY_RE = re.compile(r"^([A-Za-z0-9_-]+):\s*(?:#.*)?$")
KV_KEY_RE = re.compile(r"^([A-Za-z0-9_-]+):\s*")

BUILD_VARS = {
    "doc_version",
    "doc_revision",
    "doc_status",
    "doc_classification",
    "build_timestamp_jst",
    "build_timestamp_utc",
    "build_date_jst",
    "build_commit",
    "arch_version",
    "practice_version",
}


def parse_attrs(raw: str) -> dict[str, str]:
    out: dict[str, str] = {}
    for m in ATTR_RE.finditer(raw):
        out[m.group(1)] = m.group(2) if m.group(2) is not None else m.group(3)
    return out


def load_top_level_yaml_keys(path: pathlib.Path) -> set[str]:
    keys: set[str] = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#") or line[0].isspace():
            continue
        m = KV_KEY_RE.match(line)
        if m:
            keys.add(m.group(1))
    return keys


def parse_deck_slides(path: pathlib.Path) -> list[dict[str, str | None]]:
    slides: list[dict[str, str | None]] = []
    in_slides = False
    cur: dict[str, str | None] | None = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if re.match(r"^slides:\s*$", line):
            in_slides = True
            continue
        if not in_slides:
            continue
        if re.match(r"^\s{2}-\s+", line):
            if cur is not None:
                slides.append(cur)
            cur = {"kind": None, "figure": None}
            m_kv = re.match(r"^\s{2}-\s+([a-z_]+):\s*(.+?)\s*$", line)
            if m_kv and m_kv.group(1) in ("kind", "figure"):
                cur[m_kv.group(1)] = m_kv.group(2).strip().strip('"').strip("'")
            continue
        if cur is not None:
            m_kv = re.match(r"^\s{4}([a-z_]+):\s*(.+?)\s*$", line)
            if m_kv and m_kv.group(1) in ("kind", "figure"):
                cur[m_kv.group(1)] = m_kv.group(2).strip().strip('"').strip("'")
    if cur is not None:
        slides.append(cur)
    return slides


def scan_chapters(chapters_dir: pathlib.Path) -> dict:
    files = sorted(p.name for p in chapters_dir.glob("*.md"))
    reqs: dict[str, dict[str, str]] = {}
    dup_reqs: list[str] = []
    issues: dict[str, dict[str, str]] = {}
    algos: set[str] = set()
    pols: set[str] = set()
    dlvs: set[str] = set()
    terms: set[str] = set()
    vars_used: set[str] = set()
    fig_nums: set[str] = set()

    for fname in files:
        text = (chapters_dir / fname).read_text(encoding="utf-8")
        for m in REQ_RE.finditer(text):
            attrs = parse_attrs(m.group(1))
            rid = attrs.get("id", "")
            if rid in reqs:
                dup_reqs.append(f"{fname}:{rid}")
            reqs[rid] = {k: attrs.get(k, "") for k in ("level", "status", "basis", "since", "component", "profile")}
            reqs[rid]["_file"] = fname
        for m in ISSUE_RE.finditer(text):
            attrs = parse_attrs(m.group(1))
            iid = attrs.get("id", "")
            issues[iid] = {k: attrs.get(k, "") for k in ("status", "owner")}
            issues[iid]["_file"] = fname
        for m in ALGO_RE.finditer(text):
            attrs = parse_attrs(m.group(1))
            if "id" in attrs:
                algos.add(attrs["id"])
        pols.update(POL_RE.findall(text))
        dlvs.update(DLV_RE.findall(text))
        terms.update(TERM_RE.findall(text))
        vars_used.update(VAR_RE.findall(text))
        for cap_m in re.finditer(r'caption="([^"]+)"', text):
            fm = FIG_NUM_RE.search(cap_m.group(1))
            if fm:
                fig_nums.add(fm.group(1))

    return {
        "files": files,
        "reqs": reqs,
        "dup_reqs": dup_reqs,
        "issues": issues,
        "algos": algos,
        "pols": pols,
        "dlvs": dlvs,
        "terms": terms,
        "vars": vars_used,
        "fig_nums": fig_nums,
    }


def check_set_equal(errors: list[str], label: str, left: set[str], right: set[str]) -> None:
    only_left = sorted(left - right)
    only_right = sorted(right - left)
    if only_left:
        errors.append(f"{label}: only in EN: {only_left}")
    if only_right:
        errors.append(f"{label}: only in JA: {only_right}")


def main() -> int:
    errors: list[str] = []

    en_sec = scan_chapters(SEC_EN_DIR / "chapters")
    ja_sec = scan_chapters(SEC_JA_DIR / "chapters")

    if en_sec["files"] != ja_sec["files"]:
        errors.append(f"SORANE-SEC-GL chapter file list mismatch: EN={en_sec['files']} JA={ja_sec['files']}")

    for tag, data in (("SORANE-SEC-GL(EN)", en_sec), ("SORANE-SEC-GL(JA)", ja_sec)):
        if data["dup_reqs"]:
            errors.append(f"{tag}: duplicate requirement IDs: {data['dup_reqs']}")

    check_set_equal(errors, "SORANE-SEC-GL requirement IDs", set(en_sec["reqs"]), set(ja_sec["reqs"]))
    for rid in sorted(set(en_sec["reqs"]) & set(ja_sec["reqs"])):
        if en_sec["reqs"][rid] != ja_sec["reqs"][rid]:
            errors.append(
                f"SORANE-SEC-GL requirement metadata mismatch for {rid}: "
                f"EN={en_sec['reqs'][rid]} JA={ja_sec['reqs'][rid]}"
            )

    check_set_equal(errors, "SORANE-SEC-GL issue IDs", set(en_sec["issues"]), set(ja_sec["issues"]))
    for iid in sorted(set(en_sec["issues"]) & set(ja_sec["issues"])):
        if en_sec["issues"][iid] != ja_sec["issues"][iid]:
            errors.append(
                f"SORANE-SEC-GL issue metadata mismatch for {iid}: "
                f"EN={en_sec['issues'][iid]} JA={ja_sec['issues'][iid]}"
            )

    check_set_equal(errors, "SORANE-SEC-GL algorithm IDs", en_sec["algos"], ja_sec["algos"])
    check_set_equal(errors, "SORANE-SEC-GL policy IDs", en_sec["pols"], ja_sec["pols"])
    check_set_equal(errors, "SORANE-SEC-GL deliverable IDs", en_sec["dlvs"], ja_sec["dlvs"])
    check_set_equal(errors, "SORANE-SEC-GL template variables", en_sec["vars"], ja_sec["vars"])
    check_set_equal(errors, "SORANE-SEC-GL figure numbers", en_sec["fig_nums"], ja_sec["fig_nums"])

    en_gloss = load_top_level_yaml_keys(SEC_EN_DIR / "glossary.yaml")
    ja_gloss = load_top_level_yaml_keys(SEC_JA_DIR / "glossary.yaml")
    check_set_equal(errors, "SORANE-SEC-GL glossary keys", en_gloss, ja_gloss)
    if en_sec["terms"] - en_gloss:
        errors.append(f"SORANE-SEC-GL(EN) undefined terms: {sorted(en_sec['terms'] - en_gloss)}")
    if ja_sec["terms"] - ja_gloss:
        errors.append(f"SORANE-SEC-GL(JA) undefined terms: {sorted(ja_sec['terms'] - ja_gloss)}")

    shared_vars = load_top_level_yaml_keys(SEC_EN_DIR / "vars.yaml") | BUILD_VARS
    if en_sec["vars"] - shared_vars:
        errors.append(f"SORANE-SEC-GL(EN) undefined vars: {sorted(en_sec['vars'] - shared_vars)}")

    # Slide deck parity
    en_slides = parse_deck_slides(SEC_EN_DIR / "slides" / "deck.yaml")
    ja_slides = parse_deck_slides(SEC_JA_DIR / "slides" / "deck.yaml")
    if len(en_slides) != len(ja_slides):
        errors.append(f"Slide count mismatch: EN={len(en_slides)} JA={len(ja_slides)}")
    else:
        for idx, (s_en, s_ja) in enumerate(zip(en_slides, ja_slides), start=1):
            f_en = s_en.get("figure")
            f_ja = s_ja.get("figure")
            n_en = FIG_NUM_RE.search(f_en).group(1) if f_en and FIG_NUM_RE.search(f_en) else None
            n_ja = FIG_NUM_RE.search(f_ja).group(1) if f_ja and FIG_NUM_RE.search(f_ja) else None
            if n_en != n_ja:
                errors.append(f"Slide {idx} figure mismatch: EN={f_en!r} JA={f_ja!r}")
            if n_en and n_en not in en_sec["fig_nums"]:
                errors.append(f"Slide {idx} references unknown EN figure number {n_en!r}")
            if n_ja and n_ja not in ja_sec["fig_nums"]:
                errors.append(f"Slide {idx} references unknown JA figure number {n_ja!r}")

    # Subordinate specifications traceability
    valid_parents = set(en_sec["reqs"]) | en_sec["pols"]
    subordinate_suites = [
        ("SORANE-ARCH", ARCH_DIR),
        ("SORANE-CODE", CODE_DIR),
        ("SORANE-OPS", REPO_ROOT / "docs" / "operations"),
        ("SORANE-INTEGRATION", REPO_ROOT / "docs" / "integration"),
    ]
    sub_counts: dict[str, int] = {}
    for name, sdir in subordinate_suites:
        sub = scan_chapters(sdir / "chapters")
        sub_counts[name] = len(sub["reqs"])
        if sub["dup_reqs"]:
            errors.append(f"{name}: duplicate requirement IDs: {sub['dup_reqs']}")
        if not sub["reqs"]:
            errors.append(f"{name}: expected at least one :::requirement block")
        for rid, meta in sorted(sub["reqs"].items()):
            basis = meta.get("basis", "")
            if basis not in valid_parents:
                errors.append(f"{name}: requirement {rid} references unknown parent basis {basis!r}")
        sub_gloss = load_top_level_yaml_keys(sdir / "glossary.yaml")
        if sub["terms"] - sub_gloss:
            errors.append(f"{name}: undefined glossary terms: {sorted(sub['terms'] - sub_gloss)}")
        sub_vars = shared_vars | load_top_level_yaml_keys(sdir / "vars.yaml")
        if sub["vars"] - sub_vars:
            errors.append(f"{name}: undefined template vars: {sorted(sub['vars'] - sub_vars)}")

    if errors:
        print("DOCUMENT PARITY & TRACEABILITY CHECK FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    counts_summary = ", ".join(f"{k}={v}" for k, v in sub_counts.items())
    print(
        f"OK: SORANE-SEC-GL EN/JA parity verified "
        f"({len(en_sec['reqs'])} requirements, {len(en_sec['pols'])} policies, "
        f"{len(en_sec['dlvs'])} deliverables, {len(en_sec['fig_nums'])} figures, "
        f"{len(en_slides)} slides); "
        f"subordinate traceability verified ({counts_summary})."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
