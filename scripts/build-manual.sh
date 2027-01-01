#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/manual}"
DOC_LANG="${DOC_LANG:-all}"
MANUAL_ROOT="${REPO_ROOT}/docs/manual"
VARS_FILE="${MANUAL_ROOT}/vars.yaml"
DADS_THEME="${REPO_ROOT}/../mark/assets/themes/dads.yaml"
DADS_TOKENS="${REPO_ROOT}/docs/security/dads-tokens.css"
DADS_PRINT_CSS="${REPO_ROOT}/docs/security/dads-print.css"

if [[ -n "${SORANE_RENDER_BIN:-}" ]]; then
  RENDER_CMD=("${SORANE_RENDER_BIN}")
elif command -v sorane-render >/dev/null 2>&1; then
  RENDER_CMD=("$(command -v sorane-render)")
elif [[ -x "${REPO_ROOT}/../mark/target/debug/sorane-render" ]]; then
  RENDER_CMD=("${REPO_ROOT}/../mark/target/debug/sorane-render")
elif [[ -f "${REPO_ROOT}/../mark/Cargo.toml" ]]; then
  RENDER_CMD=(cargo run --locked --manifest-path "${REPO_ROOT}/../mark/Cargo.toml" --bin sorane-render --)
else
  echo "error: sorane-render not found (set SORANE_RENDER_BIN or install sorane-render)" >&2
  exit 1
fi

if [[ -n "${SORANE_TYPESET_BIN:-}" ]]; then
  TYPESET_CMD=("${SORANE_TYPESET_BIN}")
elif command -v sorane-typeset >/dev/null 2>&1; then
  TYPESET_CMD=("$(command -v sorane-typeset)")
elif [[ -x "${REPO_ROOT}/../typeset/target/debug/sorane-typeset" ]]; then
  TYPESET_CMD=("${REPO_ROOT}/../typeset/target/debug/sorane-typeset")
elif [[ -f "${REPO_ROOT}/../typeset/Cargo.toml" ]]; then
  TYPESET_CMD=(cargo run --locked --manifest-path "${REPO_ROOT}/../typeset/Cargo.toml" -p sorane-typeset --features cli --bin sorane-typeset --)
else
  echo "error: sorane-typeset not found (set SORANE_TYPESET_BIN or install sorane-typeset)" >&2
  exit 1
fi

THEME_ARGS=()
if [[ -f "${DADS_THEME}" && -f "${DADS_TOKENS}" ]]; then
  THEME_ARGS=(--theme "${DADS_THEME}" --theme-tokens-css "${DADS_TOKENS}")
fi

EXTRA_CSS_ARGS=()
if [[ -f "${DADS_PRINT_CSS}" ]]; then
  EXTRA_CSS_ARGS=(--extra-css "${DADS_PRINT_CSS}")
fi

FONT_ARGS=(--auto-fonts)
NOTO_DIR="/usr/share/fonts/truetype/noto"
LIBERATION_DIR="/usr/share/fonts/truetype/liberation"
NOTO_CJK="/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
if [[ -f "${NOTO_DIR}/NotoSans-Regular.ttf" && -f "${NOTO_DIR}/NotoSans-Bold.ttf" && -f "${NOTO_DIR}/NotoMono-Regular.ttf" && -f "${NOTO_CJK}" ]]; then
  FONT_ARGS=(
    --font-regular "${NOTO_DIR}/NotoSans-Regular.ttf"
    --font-bold "${NOTO_DIR}/NotoSans-Bold.ttf"
    --font-italic "${NOTO_DIR}/NotoSans-Italic.ttf"
    --font-bold-italic "${NOTO_DIR}/NotoSans-BoldItalic.ttf"
    --font-mono "${NOTO_DIR}/NotoMono-Regular.ttf"
    --font-cjk "${NOTO_CJK}:0"
  )
elif [[ -f "${LIBERATION_DIR}/LiberationSans-Regular.ttf" && -f "${LIBERATION_DIR}/LiberationSans-Bold.ttf" && -f "${LIBERATION_DIR}/LiberationMono-Regular.ttf" && -f "${NOTO_CJK}" ]]; then
  FONT_ARGS=(
    --font-regular "${LIBERATION_DIR}/LiberationSans-Regular.ttf"
    --font-bold "${LIBERATION_DIR}/LiberationSans-Bold.ttf"
    --font-italic "${LIBERATION_DIR}/LiberationSans-Italic.ttf"
    --font-bold-italic "${LIBERATION_DIR}/LiberationSans-BoldItalic.ttf"
    --font-mono "${LIBERATION_DIR}/LiberationMono-Regular.ttf"
    --font-cjk "${NOTO_CJK}:0"
  )
elif [[ -f "${NOTO_CJK}" ]]; then
  FONT_ARGS=(--auto-fonts --font-cjk "${NOTO_CJK}:0")
fi

build_edition() {
  local lang="$1"
  local target_out="$2"
  local edition_dir
  local site_title
  local site_summary
  local lint_extra_args=()

  if [[ "${lang}" == "ja" ]]; then
    edition_dir="${MANUAL_ROOT}/ja"
    site_title="Sorane Stack マニュアル & API リファレンス (SORANE-STACK-MANUAL)"
    site_summary="Sorane Stack 開発者マニュアルおよび API リファレンス（日本語版; 英語正本は docs/manual/）。"
    lint_extra_args=()
  else
    edition_dir="${MANUAL_ROOT}"
    site_title="Sorane Stack Developer Manual & API Reference (SORANE-STACK-MANUAL)"
    site_summary="Canonical English developer cookbook and API reference for sorane-trust, sorane-pdf, sorane-xml, sorane-gov, sorane-mark, sorane-typeset, sorane-font, sorane-okfc, unified sorane CLI/MCP/workspace, and Layer 1 services."
    lint_extra_args=(--lint-profile gov-accessible --deny-warnings)
  fi

  local manifest="${edition_dir}/spec-suite.toml"
  local chapters_dir="${edition_dir}/chapters"
  local glossary_file="${edition_dir}/glossary.yaml"
  local lint_options_file="${target_out}/lint-options.json"

  rm -rf "${target_out}"
  mkdir -p "${target_out}"

  echo "[1/5] (${lang}) Building multi-chapter WebPub HTML + spec-ir.json via sorane-render --spec-suite..."
  "${RENDER_CMD[@]}" --no-config --spec-suite "${manifest}" \
    --highlight \
    --vars "${VARS_FILE}" \
    "${THEME_ARGS[@]}" \
    --no-print-link-urls \
    --out-dir "${target_out}"

  python3 - "${glossary_file}" "${lint_options_file}" <<'PY'
import json, re, sys
glossary = {}
cur = None
with open(sys.argv[1], encoding="utf-8") as f:
    for line in f:
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        m_key = re.match(r"^([A-Za-z0-9_-]+):\s*$", line)
        if m_key:
            cur = m_key.group(1)
            glossary[cur] = {}
            continue
        m_field = re.match(r"^\s+([A-Za-z0-9_-]+):\s*(.+?)\s*$", line)
        if m_field and cur is not None:
            k, v = m_field.group(1), m_field.group(2)
            if len(v) >= 2 and v[0] == v[-1] and v[0] in ("'", '"'):
                v = v[1:-1]
            glossary[cur][k] = v
with open(sys.argv[2], "w", encoding="utf-8") as out:
    json.dump({"glossary": glossary}, out, ensure_ascii=False, indent=2)
PY

  echo "[2/5] (${lang}) Generating llms-full.txt..."
  "${RENDER_CMD[@]}" --no-config --llms-full-txt \
    --site-title "${site_title}" \
    --site-summary "${site_summary}" \
    --options "${lint_options_file}" \
    --vars "${VARS_FILE}" \
    "${chapters_dir}" > "${target_out}/llms-full.txt"

  echo "[3/5] (${lang}) Running lint and generating SARIF 2.1.0 report..."
  "${RENDER_CMD[@]}" --no-config --lint-sarif \
    "${lint_extra_args[@]}" \
    --options "${lint_options_file}" \
    --vars "${VARS_FILE}" \
    "${chapters_dir}" > "${target_out}/lint.sarif"

  echo "[4/5] (${lang}) Building deterministic PDF/A-3b + PDF/UA-1 via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    "${FONT_ARGS[@]}" \
    "${EXTRA_CSS_ARGS[@]}" \
    --highlight \
    --pdf-standard pdf-a3b-ua1 \
    --attach "${target_out}/spec-ir.json:application/json:Sorane Stack Specification IR" \
    -o "${target_out}/sorane-manual.pdf" \
    "${target_out}"

  echo "[5/5] (${lang}) Building deterministic EPUB 3.3 via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    "${EXTRA_CSS_ARGS[@]}" \
    --highlight \
    -o "${target_out}/sorane-manual.epub" \
    "${target_out}"

  # The web site can resolve /book/... links. An EPUB has no site root.
  python3 - "${target_out}/sorane-manual.epub" <<'PY'
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile

with ZipFile(sys.argv[1]) as book:
    for path in book.namelist():
        if not path.endswith(".xhtml"):
            continue
        for link in ET.fromstring(book.read(path)).iterfind(".//{*}a"):
            href = link.get("href", "").strip()
            if href.startswith("/"):
                sys.exit(f"{path} contains a site-relative EPUB link {href!r}. Use an absolute site URL.")
PY

  echo "Manual (${lang}) built successfully in ${target_out}:"
  ls -lh \
    "${target_out}/toc.html" \
    "${target_out}/spec-ir.json" \
    "${target_out}/llms-full.txt" \
    "${target_out}/lint.sarif" \
    "${target_out}/sorane-manual.pdf" \
    "${target_out}/sorane-manual.epub"
}

case "${DOC_LANG}" in
  en)
    build_edition en "${OUT_DIR}"
    ;;
  ja)
    build_edition ja "${OUT_DIR}"
    ;;
  all)
    build_edition en "${OUT_DIR}"
    build_edition ja "${OUT_DIR}/ja"
    ;;
  *)
    echo "error: unsupported DOC_LANG=${DOC_LANG} (expected: en, ja, or all)" >&2
    exit 1
    ;;
esac
