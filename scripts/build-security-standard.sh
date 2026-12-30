#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/security-standard}"
SEC_DIR="${REPO_ROOT}/docs/security"
MANIFEST="${SEC_DIR}/spec-suite.toml"
CHAPTERS_DIR="${SEC_DIR}/chapters"
VARS_FILE="${SEC_DIR}/vars.yaml"
GLOSSARY_FILE="${SEC_DIR}/glossary.yaml"
LINT_OPTIONS_FILE="${OUT_DIR}/lint-options.json"
BUILD_VARS_FILE="${OUT_DIR}/build-vars.yaml"
BUILD_CONFIG_FILE="${OUT_DIR}/build-config.toml"
DADS_THEME="${REPO_ROOT}/../mark/assets/themes/dads.yaml"
DADS_TOKENS="${SEC_DIR}/dads-tokens.css"
DADS_PRINT_CSS="${SEC_DIR}/dads-print.css"

DOC_STATUS="${DOC_STATUS:-DRAFT}"
DOC_REVISION="${DOC_REVISION:-0.1.0-draft}"
DOC_VERSION="${DOC_VERSION:-${DOC_REVISION}}"
DOC_CLASSIFICATION="${DOC_CLASSIFICATION:-TLP:CLEAR / PUBLIC}"
TLP_BANNER="${TLP_BANNER:-TLP:CLEAR}"
if [[ -z "${DOC_WATERMARK+x}" ]]; then
  if [[ "${DOC_STATUS^^}" == "DRAFT" ]]; then
    DOC_WATERMARK="DRAFT"
  else
    DOC_WATERMARK=""
  fi
fi

BUILD_TS_JST="$(TZ=Asia/Tokyo date '+%Y-%m-%d %H:%M:%S JST')"
BUILD_TS_UTC="$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
BUILD_DATE_JST="$(TZ=Asia/Tokyo date '+%Y-%m-%d')"
if git -C "${REPO_ROOT}" rev-parse --short HEAD >/dev/null 2>&1; then
  BUILD_COMMIT="$(git -C "${REPO_ROOT}" rev-parse --short HEAD)"
  if [[ -n "$(git -C "${REPO_ROOT}" status --porcelain)" ]]; then
    BUILD_COMMIT="${BUILD_COMMIT}-dirty"
  fi
else
  BUILD_COMMIT="nogit"
fi
FOOTER_TEXT="v${DOC_REVISION} | ${BUILD_DATE_JST} (${BUILD_COMMIT})"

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

FONT_ARGS=(--auto-fonts)
NOTO_DIR="/usr/share/fonts/truetype/noto"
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
fi

rm -rf "${OUT_DIR}"
mkdir -p "${OUT_DIR}" "${OUT_DIR}/ai-markdown"

cat > "${BUILD_VARS_FILE}" <<YAML
doc_version: "${DOC_VERSION}"
doc_revision: "${DOC_REVISION}"
doc_status: "${DOC_STATUS}"
doc_classification: "${DOC_CLASSIFICATION}"
build_timestamp_jst: "${BUILD_TS_JST}"
build_timestamp_utc: "${BUILD_TS_UTC}"
build_date_jst: "${BUILD_DATE_JST}"
build_commit: "${BUILD_COMMIT}"
YAML

{
  echo "[standalone]"
  echo "cover_page = false"
  echo "classification = \"${TLP_BANNER}\""
  echo "header = \"SORANE-SEC-GL\""
  echo "footer = \"${FOOTER_TEXT}\""
  if [[ -n "${DOC_WATERMARK}" ]]; then
    echo "watermark = \"${DOC_WATERMARK}\""
  fi
} > "${BUILD_CONFIG_FILE}"

echo "[1/7] Building multi-chapter WebPub HTML + spec-ir.json (${DOC_STATUS}, built ${BUILD_TS_JST}, rev ${BUILD_COMMIT})..."
"${RENDER_CMD[@]}" --config "${BUILD_CONFIG_FILE}" --spec-suite "${MANIFEST}" \
  --highlight \
  --vars "${BUILD_VARS_FILE}" \
  "${THEME_ARGS[@]}" \
  --no-print-link-urls \
  --out-dir "${OUT_DIR}"

python3 - "${GLOSSARY_FILE}" "${LINT_OPTIONS_FILE}" <<'PY'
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

echo "[2/7] Generating semantic spec dependency graphs (Mermaid & SVG)..."
"${RENDER_CMD[@]}" --no-config --spec-graph-mermaid --options "${LINT_OPTIONS_FILE}" --vars "${VARS_FILE}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/spec-graph.mmd"
"${RENDER_CMD[@]}" --no-config --spec-graph-svg --options "${LINT_OPTIONS_FILE}" --vars "${VARS_FILE}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/spec-graph.svg"

echo "[3/7] Exporting AI-ready Markdown and llms-full.txt..."
"${RENDER_CMD[@]}" --no-config --ai-markdown --options "${LINT_OPTIONS_FILE}" --vars "${VARS_FILE}" --vars "${BUILD_VARS_FILE}" --out-dir "${OUT_DIR}/ai-markdown" "${CHAPTERS_DIR}"
"${RENDER_CMD[@]}" --no-config --llms-full-txt \
  --site-title "AI駆動型セキュア設計・開発ガイドライン (SORANE-SEC-GL)" \
  --site-summary "AI-Driven Secure-by-Design Architecture & Engineering Guidelines (Sorane project internal normative guideline referencing Digital Agency DS series and international standards; external reference: Informative)." \
  --options "${LINT_OPTIONS_FILE}" --vars "${VARS_FILE}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/llms-full.txt"

echo "[4/7] Verifying FEEL decision table in chapter 5..."
"${RENDER_CMD[@]}" --no-config --verify-decisions-json "${CHAPTERS_DIR}/05-ai-agile-remediation.md" > "${OUT_DIR}/decisions-verification.json"

echo "[5/7] Running gov-accessible lint and generating SARIF 2.1.0 report..."
"${RENDER_CMD[@]}" --no-config --lint-sarif --lint-profile gov-accessible --deny-warnings --options "${LINT_OPTIONS_FILE}" --vars "${VARS_FILE}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/lint.sarif"

echo "[6/7] Building deterministic PDF/A-3b + PDF/UA-1 (Noto Sans CJK JP + DADS + ${DOC_STATUS} watermark + ${TLP_BANNER}) via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  "${FONT_ARGS[@]}" \
  --extra-css "${DADS_PRINT_CSS}" \
  --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach "${OUT_DIR}/spec-ir.json:application/json:Security Standard Specification IR" \
  -o "${OUT_DIR}/sorane-security-standard.pdf" \
  "${OUT_DIR}"

echo "[7/7] Building deterministic EPUB 3.3 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  --extra-css "${DADS_PRINT_CSS}" \
  --highlight \
  -o "${OUT_DIR}/sorane-security-standard.epub" \
  "${OUT_DIR}"

echo "[+] Building 25-slide visual deck (Strict-CSP Web Deck + 16:9 PDF + Marp Markdown)..."
DOC_STATUS="${DOC_STATUS}" DOC_REVISION="${DOC_REVISION}" DOC_CLASSIFICATION="${DOC_CLASSIFICATION}" TLP_BANNER="${TLP_BANNER}" \
  "${REPO_ROOT}/scripts/build-security-slides.sh" "${OUT_DIR}"

echo "Security standard built successfully in ${OUT_DIR}:"
ls -lh \
  "${OUT_DIR}/toc.html" \
  "${OUT_DIR}/spec-ir.json" \
  "${OUT_DIR}/spec-graph.mmd" \
  "${OUT_DIR}/spec-graph.svg" \
  "${OUT_DIR}/llms.txt" \
  "${OUT_DIR}/llms-full.txt" \
  "${OUT_DIR}/decisions-verification.json" \
  "${OUT_DIR}/lint.sarif" \
  "${OUT_DIR}/sorane-security-standard.pdf" \
  "${OUT_DIR}/sorane-security-standard.epub" \
  "${OUT_DIR}/slides/index.html" \
  "${OUT_DIR}/slides/sorane-security-slides.pdf"
