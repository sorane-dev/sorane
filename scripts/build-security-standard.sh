#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/security-standard}"
mkdir -p "${OUT_DIR}"
OUT_DIR="$(cd "${OUT_DIR}" && pwd)"
DOC_LANG="${DOC_LANG:-all}"
SEC_ROOT="${REPO_ROOT}/docs/security"
VARS_FILE="${SEC_ROOT}/vars.yaml"
DADS_THEME="${DADS_THEME:-${REPO_ROOT}/../mark/assets/themes/dads.yaml}"
DADS_TOKENS="${SEC_ROOT}/dads-tokens.css"
DADS_PRINT_CSS="${SEC_ROOT}/dads-print.css"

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
if [[ -z "${SOURCE_DATE_EPOCH:-}" ]] && git -C "${REPO_ROOT}" show -s --format=%ct HEAD >/dev/null 2>&1; then
  SOURCE_DATE_EPOCH="$(git -C "${REPO_ROOT}" show -s --format=%ct HEAD)"
  export SOURCE_DATE_EPOCH
fi
FOOTER_TEXT="v${DOC_REVISION} | ${BUILD_DATE_JST} (${BUILD_COMMIT})"

if [[ -n "${SORANE_RENDER_BIN:-}" ]]; then
  if [[ "${SORANE_RENDER_BIN}" == */* ]]; then
    RENDER_BIN_ABS="$(readlink -f "${SORANE_RENDER_BIN}")"
    RENDER_CMD=("${RENDER_BIN_ABS}")
  else
    RENDER_CMD=("${SORANE_RENDER_BIN}")
  fi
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

if [[ "${SKIP_PARITY_CHECK:-0}" != "1" && -f "${REPO_ROOT}/scripts/check-doc-parity.py" ]]; then
  echo "[0/7] Checking EN/JA parity and subordinate traceability..."
  python3 "${REPO_ROOT}/scripts/check-doc-parity.py"
fi

build_edition() {
  local lang="$1"
  local target_out="$2"
  local edition_dir
  local site_title
  local site_summary

  if [[ "${lang}" == "ja" ]]; then
    edition_dir="${SEC_ROOT}/ja"
    site_title="AI駆動型セキュア設計・開発ガイドライン (SORANE-SEC-GL)"
    site_summary="AI-Driven Secure-by-Design Architecture & Engineering Guidelines (Japanese synchronized edition; canonical English in docs/security/)."
  else
    edition_dir="${SEC_ROOT}"
    site_title="AI-Driven Secure-by-Design Architecture & Engineering Guidelines (SORANE-SEC-GL)"
    site_summary="Canonical English internal normative security guideline for the Sorane project referencing Japan's Digital Agency DS series and US/UK/EU standards (external reference: Informative)."
  fi

  local manifest="${edition_dir}/spec-suite.toml"
  local chapters_dir="${edition_dir}/chapters"
  local glossary_file="${edition_dir}/glossary.yaml"
  local lint_options_file="${target_out}/lint-options.json"
  local build_vars_file="${target_out}/build-vars.yaml"
  local build_config_file="${target_out}/build-config.toml"

  rm -rf "${target_out}"
  mkdir -p "${target_out}" "${target_out}/ai-markdown"

  cat > "${build_vars_file}" <<YAML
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
  } > "${build_config_file}"

  echo "[1/7] (${lang}) Building multi-chapter WebPub HTML + spec-ir.json (${DOC_STATUS}, rev ${BUILD_COMMIT})..."
  "${RENDER_CMD[@]}" --config "${build_config_file}" --spec-suite "${manifest}" \
    --highlight \
    --vars "${VARS_FILE}" \
    --vars "${build_vars_file}" \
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

  echo "[2/7] (${lang}) Generating semantic spec dependency graphs (Mermaid & SVG)..."
  "${RENDER_CMD[@]}" --no-config --spec-graph-mermaid --options "${lint_options_file}" --vars "${VARS_FILE}" --vars "${build_vars_file}" "${chapters_dir}" > "${target_out}/spec-graph.mmd"
  "${RENDER_CMD[@]}" --no-config --spec-graph-svg --options "${lint_options_file}" --vars "${VARS_FILE}" --vars "${build_vars_file}" "${chapters_dir}" > "${target_out}/spec-graph.svg"

  echo "[3/7] (${lang}) Exporting AI-ready Markdown and llms-full.txt..."
  "${RENDER_CMD[@]}" --no-config --ai-markdown --options "${lint_options_file}" --vars "${VARS_FILE}" --vars "${build_vars_file}" --out-dir "${target_out}/ai-markdown" "${chapters_dir}"
  "${RENDER_CMD[@]}" --no-config --llms-full-txt \
    --site-title "${site_title}" \
    --site-summary "${site_summary}" \
    --options "${lint_options_file}" --vars "${VARS_FILE}" --vars "${build_vars_file}" "${chapters_dir}" > "${target_out}/llms-full.txt"

  echo "[4/7] (${lang}) Verifying FEEL decision table in chapter 5..."
  "${RENDER_CMD[@]}" --no-config --verify-decisions-json "${chapters_dir}/05-ai-agile-remediation.md" > "${target_out}/decisions-verification.json"

  echo "[5/7] (${lang}) Running gov-accessible lint and generating SARIF 2.1.0 report..."
  rel_chapters="${chapters_dir#${REPO_ROOT}/}"
  (cd "${REPO_ROOT}" && "${RENDER_CMD[@]}" --no-config --lint-sarif --lint-profile gov-accessible --deny-warnings --options "${lint_options_file}" --vars "${VARS_FILE}" --vars "${build_vars_file}" "${rel_chapters}") > "${target_out}/lint.sarif"

  echo "[6/7] (${lang}) Building deterministic PDF/A-3b + PDF/UA-1 via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    "${FONT_ARGS[@]}" \
    --extra-css "${DADS_PRINT_CSS}" \
    --highlight \
    --pdf-standard pdf-a3b-ua1 \
    --attach "${target_out}/spec-ir.json:application/json:Security Standard Specification IR" \
    -o "${target_out}/sorane-security-standard.pdf" \
    "${target_out}"

  echo "[7/7] (${lang}) Building deterministic EPUB 3.3 via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    --extra-css "${DADS_PRINT_CSS}" \
    --highlight \
    -o "${target_out}/sorane-security-standard.epub" \
    "${target_out}"

  echo "[+] (${lang}) Building 25-slide visual deck..."
  DOC_LANG="${lang}" DOC_STATUS="${DOC_STATUS}" DOC_REVISION="${DOC_REVISION}" DOC_CLASSIFICATION="${DOC_CLASSIFICATION}" TLP_BANNER="${TLP_BANNER}" \
    "${REPO_ROOT}/scripts/build-security-slides.sh" "${target_out}"

  echo "Security standard (${lang}) built successfully in ${target_out}:"
  ls -lh \
    "${target_out}/toc.html" \
    "${target_out}/spec-ir.json" \
    "${target_out}/llms-full.txt" \
    "${target_out}/decisions-verification.json" \
    "${target_out}/lint.sarif" \
    "${target_out}/sorane-security-standard.pdf" \
    "${target_out}/sorane-security-standard.epub" \
    "${target_out}/slides/index.html" \
    "${target_out}/slides/sorane-security-slides.pdf"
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
