#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Verify built SORANE-SEC-GL artifacts (SEC-REM-05, SEC-GOV-01, SEC-STD-03).

Usage:
  verify-security-standard.py <out_dir> [--summary-md <path>]
  verify-security-standard.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import sys
import tempfile
import zipfile

REQUIRED_FILES = (
    "toc.html",
    "spec-ir.json",
    "spec-graph.mmd",
    "spec-graph.svg",
    "llms.txt",
    "llms-full.txt",
    "decisions-verification.json",
    "lint.sarif",
    "sorane-security-standard.pdf",
    "sorane-security-standard.epub",
    "slides/index.html",
    "slides/sorane-security-slides.pdf",
    "slides/sorane-security-slides.md",
)

REQUIRED_REQ_PREFIXES = (
    "SEC-ARCH-",
    "SEC-DATA-",
    "SEC-SYS-",
    "SEC-CODE-",
    "SEC-REM-",
    "SEC-AI-",
    "SEC-SC-",
    "SEC-PQC-",
    "SEC-GOV-",
    "SEC-STD-",
)

STRICT_CSP_FORBIDDEN_RE = re.compile(r"<style\b|\bstyle\s*=|\bonclick\s*=|<script\b[^>]*>[^<]", re.IGNORECASE)
OPF_VERSION_RE = re.compile(r'<package\b[^>]*\bversion="([0-9.]+)"', re.IGNORECASE)

PDFA_PART_RE = re.compile(rb'<pdfaid:part>3</pdfaid:part>|pdfaid:part=["\']3["\']')
PDFA_CONF_RE = re.compile(rb'<pdfaid:conformance>B</pdfaid:conformance>|pdfaid:conformance=["\']B["\']')
PDFUA_PART_RE = re.compile(rb'<pdfuaid:part>1</pdfuaid:part>|pdfuaid:part=["\']1["\']')


def _fail(errors: list[str], msg: str) -> None:
    errors.append(msg)


def verify_output_dir(out_dir: pathlib.Path) -> tuple[list[str], dict[str, object]]:
    errors: list[str] = []
    stats: dict[str, object] = {}

    if not out_dir.is_dir():
        return [f"Output directory does not exist: {out_dir}"], stats

    # 1. Required files present and non-empty
    for rel in REQUIRED_FILES:
        path = out_dir / rel
        if not path.is_file():
            _fail(errors, f"Missing required artifact: {rel}")
        elif path.stat().st_size == 0:
            _fail(errors, f"Empty required artifact: {rel}")

    # 2. FEEL DT-VULN-TRIAGE decision table verification (SEC-REM-05)
    dec_path = out_dir / "decisions-verification.json"
    if dec_path.is_file() and dec_path.stat().st_size > 0:
        try:
            dec = json.loads(dec_path.read_text(encoding="utf-8"))
        except Exception as exc:
            _fail(errors, f"Invalid JSON in decisions-verification.json: {exc}")
            dec = None
        if isinstance(dec, dict):
            if dec.get("schema_version") != "sorane-mark/decision-verify/v1":
                _fail(errors, f"Unexpected decisions schema_version: {dec.get('schema_version')!r}")
            if dec.get("ok") is not True:
                _fail(errors, "decisions-verification.json reported ok != true")
            for field in ("error_count", "warning_count", "tests_failed"):
                if dec.get(field) != 0:
                    _fail(errors, f"decisions-verification.json {field} = {dec.get(field)!r} (expected 0)")
            total_tables = dec.get("total_tables", 0)
            total_tests = dec.get("total_tests", 0)
            tests_passed = dec.get("tests_passed", 0)
            if not isinstance(total_tables, int) or total_tables < 1:
                _fail(errors, f"Expected total_tables >= 1, got {total_tables!r}")
            if not isinstance(total_tests, int) or total_tests < 7:
                _fail(errors, f"Expected total_tests >= 7, got {total_tests!r}")
            if tests_passed != total_tests:
                _fail(errors, f"FEEL tests passed ({tests_passed}) != total ({total_tests})")
            tables = dec.get("tables")
            if not isinstance(tables, list) or not tables:
                _fail(errors, "decisions-verification.json tables must be a non-empty list")
            else:
                has_triage = False
                for t in tables:
                    if not isinstance(t, dict):
                        _fail(errors, "Invalid table entry in decisions-verification.json")
                        continue
                    if t.get("ok") is not True or t.get("findings") != [] or t.get("tests_failed") != 0:
                        _fail(errors, f"Decision table check failed: {t.get('title')!r}")
                    if t.get("hit_policy") == "UNIQUE" and isinstance(t.get("rule_count"), int) and t["rule_count"] >= 7:
                        has_triage = True
                if not has_triage:
                    _fail(errors, "No UNIQUE decision table with rule_count >= 7 found (expected DT-VULN-TRIAGE)")
            stats["feel_tables"] = total_tables
            stats["feel_tests"] = f"{tests_passed}/{total_tests}"

    # 3. SARIF 2.1.0 gov-accessible lint verification (SEC-STD-03)
    sarif_path = out_dir / "lint.sarif"
    if sarif_path.is_file() and sarif_path.stat().st_size > 0:
        try:
            sarif = json.loads(sarif_path.read_text(encoding="utf-8"))
        except Exception as exc:
            _fail(errors, f"Invalid JSON in lint.sarif: {exc}")
            sarif = None
        if isinstance(sarif, dict):
            if sarif.get("version") != "2.1.0":
                _fail(errors, f"Expected SARIF version 2.1.0, got {sarif.get('version')!r}")
            runs = sarif.get("runs")
            if not isinstance(runs, list) or len(runs) < 1:
                _fail(errors, "SARIF runs must be a non-empty list")
            else:
                total_results = 0
                samples: list[str] = []
                for run in runs:
                    results = run.get("results", []) if isinstance(run, dict) else []
                    if not isinstance(results, list):
                        _fail(errors, "SARIF run.results must be a list")
                        continue
                    total_results += len(results)
                    for r in results:
                        uri = (
                            r.get("locations", [{}])[0]
                            .get("physicalLocation", {})
                            .get("artifactLocation", {})
                            .get("uri", "")
                            if isinstance(r, dict) and r.get("locations")
                            else ""
                        )
                        if isinstance(uri, str) and uri.startswith("/"):
                            _fail(errors, f"SARIF result contains absolute filesystem URI: {uri}")
                        if len(samples) < 5 and isinstance(r, dict):
                            msg = r.get("message", {}).get("text", "")
                            samples.append(f"{r.get('ruleId', '?')} ({uri}): {msg}")
                if total_results > 0:
                    _fail(errors, f"gov-accessible lint reported {total_results} findings: {'; '.join(samples)}")
                stats["sarif_findings"] = total_results

    # 4. spec-ir.json semantic completeness (SEC-STD-03)
    ir_path = out_dir / "spec-ir.json"
    if ir_path.is_file() and ir_path.stat().st_size > 0:
        try:
            ir = json.loads(ir_path.read_text(encoding="utf-8"))
        except Exception as exc:
            _fail(errors, f"Invalid JSON in spec-ir.json: {exc}")
            ir = None
        if isinstance(ir, dict):
            if ir.get("schema_version") != "sorane-mark/spec-ir/v1":
                _fail(errors, f"Unexpected spec-ir.json schema_version: {ir.get('schema_version')!r}")
            if ir.get("suite_id") != "SORANE-SEC-GL":
                _fail(errors, f"Unexpected spec-ir.json suite_id: {ir.get('suite_id')!r}")
            files = ir.get("files")
            if not isinstance(files, list) or not files:
                _fail(errors, "spec-ir.json files must be a non-empty list")
            else:
                req_ids: list[str] = []
                for entry in files:
                    if not isinstance(entry, dict):
                        continue
                    for spec in entry.get("specs", []) or []:
                        if not isinstance(spec, dict) or spec.get("kind") != "requirement":
                            continue
                        rid = None
                        data = spec.get("data")
                        if isinstance(data, dict) and isinstance(data.get("id"), str) and data["id"].strip():
                            rid = data["id"].strip()
                        else:
                            for ent in spec.get("entities", []) or []:
                                if isinstance(ent, dict) and isinstance(ent.get("id"), str) and ent["id"].strip():
                                    rid = ent["id"].strip()
                                    break
                        if not rid:
                            _fail(errors, f"Requirement entry missing id in {entry.get('path')!r}")
                        else:
                            req_ids.append(rid)
                unique_ids = set(req_ids)
                if len(req_ids) != len(unique_ids):
                    dupes = sorted({rid for rid in req_ids if req_ids.count(rid) > 1})
                    _fail(errors, f"Duplicate requirement IDs in spec-ir.json: {dupes}")
                if len(unique_ids) < 50:
                    _fail(errors, f"Expected >= 50 normative requirements in spec-ir.json, found {len(unique_ids)}")
                missing_prefixes = [p for p in REQUIRED_REQ_PREFIXES if not any(rid.startswith(p) for rid in unique_ids)]
                if missing_prefixes:
                    _fail(errors, f"Missing required requirement ID prefixes in spec-ir.json: {missing_prefixes}")
                stats["spec_ir_files"] = len(files)
                stats["spec_ir_requirements"] = len(unique_ids)

    # 5. PDF/A-3b + PDF/UA-1 and embedded spec-ir.json (SEC-GOV-01, SEC-STD-03)
    for rel, require_embedded_ir in (
        ("sorane-security-standard.pdf", True),
        ("slides/sorane-security-slides.pdf", False),
    ):
        pdf_path = out_dir / rel
        if pdf_path.is_file() and pdf_path.stat().st_size > 0:
            raw = pdf_path.read_bytes()
            if not raw.startswith(b"%PDF-"):
                _fail(errors, f"{rel} does not start with %PDF-")
            if not PDFA_PART_RE.search(raw):
                _fail(errors, f"{rel} missing XMP pdfaid:part=3 (PDF/A-3)")
            if not PDFA_CONF_RE.search(raw):
                _fail(errors, f"{rel} missing XMP pdfaid:conformance=B (PDF/A-3b)")
            if not PDFUA_PART_RE.search(raw):
                _fail(errors, f"{rel} missing XMP pdfuaid:part=1 (PDF/UA-1)")
            if require_embedded_ir:
                if b"spec-ir.json" not in raw or b"/EmbeddedFile" not in raw:
                    _fail(errors, f"{rel} missing embedded spec-ir.json attachment")
            key = "main_pdf_bytes" if require_embedded_ir else "slides_pdf_bytes"
            stats[key] = len(raw)

    # 6. EPUB 3.3 verification (SEC-GOV-01)
    epub_path = out_dir / "sorane-security-standard.epub"
    if epub_path.is_file() and epub_path.stat().st_size > 0:
        try:
            with zipfile.ZipFile(epub_path, "r") as zf:
                bad = zf.testzip()
                if bad is not None:
                    _fail(errors, f"EPUB ZIP integrity failure at entry: {bad}")
                infos = zf.infolist()
                if not infos:
                    _fail(errors, "EPUB archive is empty")
                else:
                    first = infos[0]
                    if first.filename != "mimetype":
                        _fail(errors, f"EPUB first ZIP entry must be 'mimetype', got {first.filename!r}")
                    if first.compress_type != zipfile.ZIP_STORED:
                        _fail(errors, "EPUB 'mimetype' entry must be stored uncompressed (ZIP_STORED)")
                    mime = zf.read(first)
                    if mime != b"application/epub+zip":
                        _fail(errors, f"EPUB 'mimetype' content mismatch: {mime!r}")
                names = set(zf.namelist())
                if "META-INF/container.xml" not in names:
                    _fail(errors, "EPUB missing META-INF/container.xml")
                opfs = sorted(n for n in names if n.endswith(".opf"))
                if not opfs:
                    _fail(errors, "EPUB missing package .opf file")
                else:
                    opf_text = zf.read(opfs[0]).decode("utf-8", errors="replace")
                    m = OPF_VERSION_RE.search(opf_text)
                    if not m or not m.group(1).startswith("3."):
                        _fail(errors, f"EPUB OPF version must be 3.x, got {m.group(1) if m else None!r}")
                    else:
                        stats["epub_version"] = m.group(1)
            stats["epub_bytes"] = epub_path.stat().st_size
        except zipfile.BadZipFile as exc:
            _fail(errors, f"Invalid EPUB ZIP archive: {exc}")

    # 7. Governance stamps & Strict-CSP (SEC-GOV-01, SEC-SYS-01)
    cover_candidates = [out_dir / "front-matter/chapters/00-cover.html", out_dir / "toc.html"]
    cover_found = False
    for cand in cover_candidates:
        if cand.is_file():
            text = cand.read_text(encoding="utf-8", errors="replace")
            if "SORANE-SEC-GL" in text and "TLP:CLEAR" in text:
                cover_found = True
                break
    if not cover_found:
        _fail(errors, "Neither front-matter/chapters/00-cover.html nor toc.html contains SORANE-SEC-GL and TLP:CLEAR")

    slides_html = out_dir / "slides/index.html"
    if slides_html.is_file() and slides_html.stat().st_size > 0:
        html_text = slides_html.read_text(encoding="utf-8", errors="replace")
        if "SORANE-SEC-GL" not in html_text or "TLP:CLEAR" not in html_text:
            _fail(errors, "slides/index.html missing SORANE-SEC-GL or TLP:CLEAR governance stamp")
        match = STRICT_CSP_FORBIDDEN_RE.search(html_text)
        if match:
            _fail(errors, f"Strict-CSP violation in slides/index.html near: {match.group(0)!r}")
        stats["slides_strict_csp"] = "PASS" if not match else "FAIL"

    return errors, stats


def write_summary_md(path: pathlib.Path, errors: list[str], stats: dict[str, object]) -> None:
    lines = [
        "## SORANE-SEC-GL Verification Summary",
        "",
        "| Check | Value |",
        "| --- | --- |",
        f"| Status | {'PASS' if not errors else 'FAIL'} |",
        f"| FEEL decision tables | {stats.get('feel_tables', 'n/a')} ({stats.get('feel_tests', 'n/a')} tests) |",
        f"| SARIF (`gov-accessible`) findings | {stats.get('sarif_findings', 'n/a')} |",
        f"| `spec-ir.json` requirements | {stats.get('spec_ir_requirements', 'n/a')} ({stats.get('spec_ir_files', 'n/a')} files) |",
        f"| Main PDF/A-3b+UA-1 size | {stats.get('main_pdf_bytes', 'n/a')} bytes |",
        f"| Slides PDF/A-3b+UA-1 size | {stats.get('slides_pdf_bytes', 'n/a')} bytes |",
        f"| EPUB version / size | {stats.get('epub_version', 'n/a')} / {stats.get('epub_bytes', 'n/a')} bytes |",
        f"| Slides Strict-CSP | {stats.get('slides_strict_csp', 'n/a')} |",
        "",
    ]
    if errors:
        lines.append("### Errors")
        for err in errors:
            lines.append(f"- {err}")
        lines.append("")
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a", encoding="utf-8") as fh:
        fh.write("\n".join(lines))


def _write_synthetic_fixture(root: pathlib.Path) -> None:
    (root / "slides").mkdir(parents=True, exist_ok=True)
    (root / "front-matter/chapters").mkdir(parents=True, exist_ok=True)
    (root / "toc.html").write_text("<html><body>TOC</body></html>", encoding="utf-8")
    (root / "front-matter/chapters/00-cover.html").write_text(
        "<html><body>SORANE-SEC-GL TLP:CLEAR</body></html>", encoding="utf-8"
    )
    (root / "spec-graph.mmd").write_text("graph LR\n  A-->B\n", encoding="utf-8")
    (root / "spec-graph.svg").write_text("<svg xmlns='http://www.w3.org/2000/svg'></svg>", encoding="utf-8")
    (root / "llms.txt").write_text("# SORANE-SEC-GL\n", encoding="utf-8")
    (root / "llms-full.txt").write_text("# SORANE-SEC-GL Full\n", encoding="utf-8")
    (root / "slides/sorane-security-slides.md").write_text("---\nmarp: true\n---\n# Slide\n", encoding="utf-8")
    (root / "slides/index.html").write_text(
        "<html><head><link rel='stylesheet' href='./slides.css'></head>"
        "<body>SORANE-SEC-GL TLP:CLEAR<script src='./slides.js' defer></script></body></html>",
        encoding="utf-8",
    )

    specs = []
    idx = 1
    for prefix in REQUIRED_REQ_PREFIXES:
        for _ in range(5):
            rid = f"{prefix}{idx:02d}"
            idx += 1
            specs.append({
                "kind": "requirement",
                "entities": [{"kind": "requirement", "id": rid}],
                "data": {"id": rid},
            })
    (root / "spec-ir.json").write_text(
        json.dumps({
            "schema_version": "sorane-mark/spec-ir/v1",
            "suite_id": "SORANE-SEC-GL",
            "title": "Test",
            "version": "0.1.0-draft",
            "files": [{"path": "ch1.html", "specs": specs}],
        }),
        encoding="utf-8",
    )
    (root / "decisions-verification.json").write_text(
        json.dumps({
            "schema_version": "sorane-mark/decision-verify/v1",
            "tables": [{
                "title": "DT-VULN-TRIAGE",
                "hit_policy": "UNIQUE",
                "rule_count": 7,
                "findings": [],
                "tests_failed": 0,
                "ok": True,
            }],
            "total_tables": 1,
            "total_tests": 7,
            "tests_passed": 7,
            "tests_failed": 0,
            "error_count": 0,
            "warning_count": 0,
            "ok": True,
        }),
        encoding="utf-8",
    )
    (root / "lint.sarif").write_text(
        json.dumps({"version": "2.1.0", "runs": [{"tool": {"driver": {"name": "sorane-mark"}}, "results": []}]}),
        encoding="utf-8",
    )
    pdf_xmp = b"%PDF-1.7\n<pdfaid:part>3</pdfaid:part><pdfaid:conformance>B</pdfaid:conformance><pdfuaid:part>1</pdfuaid:part>\n"
    (root / "sorane-security-standard.pdf").write_bytes(pdf_xmp + b"/EmbeddedFile (spec-ir.json)\n%%EOF\n")
    (root / "slides/sorane-security-slides.pdf").write_bytes(pdf_xmp + b"%%EOF\n")
    _write_epub(root / "sorane-security-standard.epub", zipfile.ZIP_STORED)


def _write_epub(path: pathlib.Path, mime_compress: int) -> None:
    with zipfile.ZipFile(path, "w") as zf:
        zi = zipfile.ZipInfo("mimetype")
        zi.compress_type = mime_compress
        zf.writestr(zi, b"application/epub+zip")
        zf.writestr("META-INF/container.xml", "<container/>")
        zf.writestr(
            "OEBPS/package.opf",
            '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"></package>',
        )


def run_self_test() -> int:
    cases: list[tuple[str, object, str | None]] = []

    def check(name: str, mutator, expected_substr: str | None) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = pathlib.Path(td)
            _write_synthetic_fixture(root)
            if mutator is not None:
                mutator(root)
            errs, _ = verify_output_dir(root)
            if expected_substr is None:
                if errs:
                    raise AssertionError(f"self-test '{name}' expected pass, got: {errs}")
            else:
                if not any(expected_substr in e for e in errs):
                    raise AssertionError(f"self-test '{name}' expected error containing {expected_substr!r}, got: {errs}")
        cases.append((name, mutator, expected_substr))

    check("valid_fixture", None, None)
    check(
        "failed_feel_test",
        lambda r: (r / "decisions-verification.json").write_text(
            json.dumps({
                "schema_version": "sorane-mark/decision-verify/v1",
                "tables": [],
                "total_tables": 1,
                "total_tests": 7,
                "tests_passed": 6,
                "tests_failed": 1,
                "error_count": 0,
                "warning_count": 0,
                "ok": False,
            }),
            encoding="utf-8",
        ),
        "tests_failed",
    )
    check(
        "non_empty_sarif",
        lambda r: (r / "lint.sarif").write_text(
            json.dumps({
                "version": "2.1.0",
                "runs": [{"results": [{"ruleId": "r1", "message": {"text": "bad"}, "locations": [{"physicalLocation": {"artifactLocation": {"uri": "docs/a.md"}}}]}]}],
            }),
            encoding="utf-8",
        ),
        "1 findings",
    )
    check(
        "missing_pdfa_xmp",
        lambda r: (r / "sorane-security-standard.pdf").write_bytes(b"%PDF-1.7\n/EmbeddedFile spec-ir.json\n%%EOF\n"),
        "pdfaid:part=3",
    )
    check(
        "compressed_epub_mimetype",
        lambda r: _write_epub(r / "sorane-security-standard.epub", zipfile.ZIP_DEFLATED),
        "ZIP_STORED",
    )
    check(
        "inline_style_in_slides",
        lambda r: (r / "slides/index.html").write_text(
            "<html><head><style>body{}</style></head><body>SORANE-SEC-GL TLP:CLEAR</body></html>",
            encoding="utf-8",
        ),
        "Strict-CSP violation",
    )

    print(f"ALL SELF-TESTS PASSED ({len(cases)}/{len(cases)})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Verify built SORANE-SEC-GL artifacts.")
    parser.add_argument("out_dir", nargs="?", help="Build output directory to verify")
    parser.add_argument("--summary-md", help="Append Markdown verification summary to this file")
    parser.add_argument("--self-test", action="store_true", help="Run built-in negative and positive self-tests")
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()
    if not args.out_dir:
        parser.error("out_dir is required unless --self-test is given")

    out_dir = pathlib.Path(args.out_dir)
    errors, stats = verify_output_dir(out_dir)
    if args.summary_md:
        write_summary_md(pathlib.Path(args.summary_md), errors, stats)

    if errors:
        print("VERIFICATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        "VERIFICATION PASSED: "
        f"FEEL={stats.get('feel_tests')} ({stats.get('feel_tables')} table), "
        f"SARIF={stats.get('sarif_findings')}, "
        f"spec-ir={stats.get('spec_ir_requirements')} reqs/{stats.get('spec_ir_files')} files, "
        f"PDF/A-3b+UA-1=OK ({stats.get('main_pdf_bytes')}B, slides {stats.get('slides_pdf_bytes')}B), "
        f"EPUB={stats.get('epub_version')} ({stats.get('epub_bytes')}B), "
        f"Strict-CSP={stats.get('slides_strict_csp')}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
