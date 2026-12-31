#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/mark-guide}"
DOC_DIR="${REPO_ROOT}/docs/mark-guide"
STAGE_DIR="${OUT_DIR}/src"
MANIFEST="${STAGE_DIR}/spec-suite.toml"
CHAPTERS_DIR="${STAGE_DIR}/chapters"
SHARED_VARS="${REPO_ROOT}/docs/security/vars.yaml"
LOCAL_VARS="${STAGE_DIR}/vars.yaml"
GLOSSARY_FILE="${STAGE_DIR}/glossary.yaml"
LINT_OPTIONS_FILE="${OUT_DIR}/lint-options.json"
BUILD_VARS_FILE="${OUT_DIR}/build-vars.yaml"
BUILD_CONFIG_FILE="${OUT_DIR}/build-config.toml"
DADS_THEME="${REPO_ROOT}/../mark/assets/themes/dads.yaml"
DADS_TOKENS="${REPO_ROOT}/docs/security/dads-tokens.css"
DADS_PRINT_CSS="${REPO_ROOT}/docs/security/dads-print.css"

DOC_STATUS="${DOC_STATUS:-DRAFT}"
DOC_REVISION="${DOC_REVISION:-0.1.0-draft}"
TLP_BANNER="${TLP_BANNER:-TLP:CLEAR}"
if [[ -z "${DOC_WATERMARK+x}" ]]; then
  if [[ "${DOC_STATUS^^}" == "DRAFT" ]]; then
    DOC_WATERMARK="DRAFT"
  else
    DOC_WATERMARK=""
  fi
fi

BUILD_DATE_UTC="$(date -u '+%Y-%m-%d')"
if git -C "${REPO_ROOT}" rev-parse --short HEAD >/dev/null 2>&1; then
  BUILD_COMMIT="$(git -C "${REPO_ROOT}" rev-parse --short HEAD)"
  if [[ -n "$(git -C "${REPO_ROOT}" status --porcelain)" ]]; then
    BUILD_COMMIT="${BUILD_COMMIT}-dirty"
  fi
else
  BUILD_COMMIT="nogit"
fi
FOOTER_TEXT="v${DOC_REVISION} | ${BUILD_DATE_UTC} (${BUILD_COMMIT})"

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

SHARED_VARS_ARGS=()
if [[ -f "${SHARED_VARS}" ]]; then
  SHARED_VARS_ARGS=(--vars "${SHARED_VARS}")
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
mkdir -p "${OUT_DIR}" "${OUT_DIR}/ai-markdown" "${STAGE_DIR}/chapters"

echo "[0/6] Staging sources and refreshing auto-generated fence & lint catalogs..."
cp "${DOC_DIR}/spec-suite.toml" "${DOC_DIR}/vars.yaml" "${DOC_DIR}/glossary.yaml" "${STAGE_DIR}/"
cp "${DOC_DIR}/chapters/"*.md "${CHAPTERS_DIR}/"

FENCES_MD_FILE="${STAGE_DIR}/.fences.md"
LINT_RULES_MD_FILE="${STAGE_DIR}/.lint-rules.md"
"${RENDER_CMD[@]}" --fences-markdown > "${FENCES_MD_FILE}"
"${RENDER_CMD[@]}" --lint-rules-markdown > "${LINT_RULES_MD_FILE}"

python3 - "${CHAPTERS_DIR}/03-diagrams-fences-and-catalog.md" "${FENCES_MD_FILE}" "<!-- BEGIN AUTO-GENERATED FENCES -->" "<!-- END AUTO-GENERATED FENCES -->" <<'PY'
import pathlib, sys
target, snippet, start_marker, end_marker = sys.argv[1:5]
text = pathlib.Path(target).read_text(encoding="utf-8")
body = pathlib.Path(snippet).read_text(encoding="utf-8").strip()
start = text.find(start_marker)
end = text.find(end_marker)
if start == -1 or end == -1 or end < start:
    raise SystemExit(f"error: markers {start_marker!r} / {end_marker!r} missing in {target}")
updated = text[:start + len(start_marker)] + "\n\n" + body + "\n\n" + text[end:]
pathlib.Path(target).write_text(updated, encoding="utf-8")
PY

python3 - "${CHAPTERS_DIR}/04-lint-rules-and-tooling.md" "${LINT_RULES_MD_FILE}" "<!-- BEGIN AUTO-GENERATED LINT RULES -->" "<!-- END AUTO-GENERATED LINT RULES -->" <<'PY'
import pathlib, sys
target, snippet, start_marker, end_marker = sys.argv[1:5]
text = pathlib.Path(target).read_text(encoding="utf-8")
body = pathlib.Path(snippet).read_text(encoding="utf-8").strip()
start = text.find(start_marker)
end = text.find(end_marker)
if start == -1 or end == -1 or end < start:
    raise SystemExit(f"error: markers {start_marker!r} / {end_marker!r} missing in {target}")
updated = text[:start + len(start_marker)] + "\n\n" + body + "\n\n" + text[end:]
pathlib.Path(target).write_text(updated, encoding="utf-8")
PY

rm -f "${FENCES_MD_FILE}" "${LINT_RULES_MD_FILE}"

cat > "${BUILD_VARS_FILE}" <<YAML
guide_version: "${DOC_REVISION}"
doc_status: "${DOC_STATUS}"
build_commit: "${BUILD_COMMIT}"
YAML

{
  echo "[standalone]"
  echo "cover_page = false"
  echo "classification = \"${TLP_BANNER}\""
  echo "header = \"SORANE-MARK-GUIDE\""
  echo "footer = \"${FOOTER_TEXT}\""
  if [[ -n "${DOC_WATERMARK}" ]]; then
    echo "watermark = \"${DOC_WATERMARK}\""
  fi
} > "${BUILD_CONFIG_FILE}"

echo "[1/6] Building SORANE-MARK-GUIDE multi-chapter WebPub HTML + spec-ir.json..."
"${RENDER_CMD[@]}" --config "${BUILD_CONFIG_FILE}" --spec-suite "${MANIFEST}" \
  --highlight \
  "${SHARED_VARS_ARGS[@]}" \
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

echo "[2/6] Generating specification dependency graphs (Mermaid & SVG)..."
"${RENDER_CMD[@]}" --no-config --spec-graph-mermaid --options "${LINT_OPTIONS_FILE}" "${SHARED_VARS_ARGS[@]}" --vars "${LOCAL_VARS}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/spec-graph.mmd"
"${RENDER_CMD[@]}" --no-config --spec-graph-svg --options "${LINT_OPTIONS_FILE}" "${SHARED_VARS_ARGS[@]}" --vars "${LOCAL_VARS}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/spec-graph.svg"

echo "[3/6] Exporting AI-ready Markdown and llms-full.txt..."
"${RENDER_CMD[@]}" --no-config --ai-markdown --options "${LINT_OPTIONS_FILE}" "${SHARED_VARS_ARGS[@]}" --vars "${LOCAL_VARS}" --vars "${BUILD_VARS_FILE}" --out-dir "${OUT_DIR}/ai-markdown" "${CHAPTERS_DIR}"
"${RENDER_CMD[@]}" --no-config --llms-full-txt \
  --site-title "Sorane Markdown & Spec-Suite Reference (SORANE-MARK-GUIDE)" \
  --site-summary "English-canonical reference for sorane-mark syntax, [spec-suite] authoring, 169 fenced renderers, CLI/LSP/preview/Wasm tooling, lint rules, and sorane-typeset PDF/A-3b+UA-1 and EPUB 3.3 compilation." \
  --options "${LINT_OPTIONS_FILE}" "${SHARED_VARS_ARGS[@]}" --vars "${LOCAL_VARS}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/llms-full.txt"

echo "[4/6] Running gov-accessible lint and generating SARIF 2.1.0 report..."
"${RENDER_CMD[@]}" --no-config --lint-sarif --lint-profile gov-accessible --deny-warnings --options "${LINT_OPTIONS_FILE}" "${SHARED_VARS_ARGS[@]}" --vars "${LOCAL_VARS}" --vars "${BUILD_VARS_FILE}" "${CHAPTERS_DIR}" > "${OUT_DIR}/lint.sarif"

echo "[5/6] Building deterministic PDF/A-3b + PDF/UA-1 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  "${FONT_ARGS[@]}" \
  "${EXTRA_CSS_ARGS[@]}" \
  --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach "${OUT_DIR}/spec-ir.json:application/json:Sorane Markdown & Spec-Suite Reference Specification IR" \
  -o "${OUT_DIR}/sorane-mark-guide.pdf" \
  "${OUT_DIR}"

echo "[6/6] Building deterministic EPUB 3.3 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  "${EXTRA_CSS_ARGS[@]}" \
  --highlight \
  -o "${OUT_DIR}/sorane-mark-guide.epub" \
  "${OUT_DIR}"

echo "SORANE-MARK-GUIDE built successfully in ${OUT_DIR}:"
ls -lh \
  "${OUT_DIR}/toc.html" \
  "${OUT_DIR}/spec-ir.json" \
  "${OUT_DIR}/spec-graph.mmd" \
  "${OUT_DIR}/spec-graph.svg" \
  "${OUT_DIR}/llms.txt" \
  "${OUT_DIR}/llms-full.txt" \
  "${OUT_DIR}/lint.sarif" \
  "${OUT_DIR}/sorane-mark-guide.pdf" \
  "${OUT_DIR}/sorane-mark-guide.epub"
