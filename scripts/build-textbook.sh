#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/textbook}"
BOOK_ROOT="${REPO_ROOT}/docs/textbook"
ASSETS_DIR="${BOOK_ROOT}/assets"
DADS_THEME="${REPO_ROOT}/../mark/assets/themes/dads.yaml"
DADS_TOKENS="${REPO_ROOT}/docs/security/dads-tokens.css"

DOC_LANG="${DOC_LANG:-all}"
DOC_STATUS="${DOC_STATUS:-PUBLISHED}"
DOC_REVISION="${DOC_REVISION:-1.0}"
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
mkdir -p "${OUT_DIR}"

build_edition() {
  local lang="$1"
  local target_out="$2"
  local book_dir manifest chapters_dir vars_file glossary_file print_css
  local lint_options_file build_vars_file build_config_file
  local doc_title doc_version site_title site_summary footer_text feel_chapter

  if [[ "${lang}" == "en" ]]; then
    book_dir="${BOOK_ROOT}"
    doc_title="AI-Driven Secure-by-Design Architecture & Engineering"
    doc_version="${DOC_VERSION_EN:-${DOC_VERSION:-First Edition}}"
    site_title="AI-Driven Secure-by-Design Architecture & Engineering (SORANE-SEC-BOOK)"
    site_summary="Practical A5 technical book on AI-driven secure-by-design software engineering: bridging vibe-coded prototypes to operated production systems through conventions and deterministic verifiers."
  elif [[ "${lang}" == "ja" ]]; then
    book_dir="${BOOK_ROOT}/ja"
    doc_title="AI駆動型セキュア設計・開発"
    doc_version="${DOC_VERSION_JA:-${DOC_VERSION:-第1版}}"
    site_title="AI駆動型セキュア設計・開発 (SORANE-SEC-BOOK)"
    site_summary="AI駆動型セキュア設計・開発の実践書（確率的生成×決定的検証で PoC から本番運用へつなぐ技術書）。"
  else
    echo "error: unsupported edition language: ${lang}" >&2
    exit 1
  fi

  manifest="${book_dir}/spec-suite.toml"
  chapters_dir="${book_dir}/chapters"
  vars_file="${book_dir}/vars.yaml"
  glossary_file="${book_dir}/glossary.yaml"
  print_css="${book_dir}/textbook-print.css"
  lint_options_file="${target_out}/lint-options.json"
  build_vars_file="${target_out}/build-vars.yaml"
  build_config_file="${target_out}/build-config.toml"
  footer_text="SORANE-SEC-BOOK | ${doc_version} (${BUILD_DATE_JST})"

  mkdir -p "${target_out}" "${target_out}/ai-markdown"

  cat > "${build_vars_file}" <<YAML
doc_version: "${doc_version}"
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
    echo "header = \"SORANE-SEC-BOOK\""
    echo "footer = \"${footer_text}\""
    if [[ -n "${DOC_WATERMARK}" ]]; then
      echo "watermark = \"${DOC_WATERMARK}\""
    fi
  } > "${build_config_file}"

  echo "[1/7] (${lang}) Building multi-chapter WebPub HTML + spec-ir.json (${DOC_STATUS}, built ${BUILD_TS_JST}, rev ${BUILD_COMMIT})..."
  "${RENDER_CMD[@]}" --config "${build_config_file}" --spec-suite "${manifest}" \
    --highlight \
    --vars "${build_vars_file}" \
    "${THEME_ARGS[@]}" \
    --no-print-link-urls \
    --out-dir "${target_out}"

  if [[ -d "${ASSETS_DIR}" ]]; then
    mkdir -p "${target_out}/assets" "${target_out}/front-matter/chapters/assets"
    cp -f "${ASSETS_DIR}/"* "${target_out}/assets/"
    cp -f "${ASSETS_DIR}/"* "${target_out}/front-matter/chapters/assets/"
  fi

  echo "[2/7] (${lang}) Generating glossary lint options..."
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

  echo "[3/7] (${lang}) Exporting AI-ready Markdown and llms-full.txt..."
  "${RENDER_CMD[@]}" --no-config --ai-markdown --options "${lint_options_file}" --vars "${vars_file}" --vars "${build_vars_file}" --out-dir "${target_out}/ai-markdown" "${chapters_dir}"
  "${RENDER_CMD[@]}" --no-config --llms-full-txt \
    --site-title "${site_title}" \
    --site-summary "${site_summary}" \
    --options "${lint_options_file}" --vars "${vars_file}" --vars "${build_vars_file}" "${chapters_dir}" > "${target_out}/llms-full.txt"

  feel_chapter="${chapters_dir}/10-observability-detection-remediation-and-resilience.md"
  if [[ -f "${feel_chapter}" ]]; then
    echo "[4/7] (${lang}) Verifying FEEL decision table in chapter 10..."
    "${RENDER_CMD[@]}" --no-config --verify-decisions-json "${feel_chapter}" > "${target_out}/decisions-verification.json"
  else
    echo "[4/7] (${lang}) Skipping FEEL check (chapter 10 not yet present)"
  fi

  echo "[5/7] (${lang}) Running gov-accessible lint and generating SARIF 2.1.0 report..."
  "${RENDER_CMD[@]}" --no-config --lint-sarif --lint-profile gov-accessible --deny-warnings --options "${lint_options_file}" --vars "${vars_file}" --vars "${build_vars_file}" "${chapters_dir}" > "${target_out}/lint.sarif"

  echo "[6/7] (${lang}) Building deterministic PDF/A-3b + PDF/UA-1 (Noto Sans + CJK JP + DADS + ${DOC_STATUS}) via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    "${FONT_ARGS[@]}" \
    --page-size A5 \
    --page-margin "16mm 13mm 17mm 13mm" \
    --spread \
    --extra-css "${print_css}" \
    --highlight \
    --audit-glyphs \
    --title "${doc_title}" \
    --author "Sorane Security Architecture Working Group" \
    --lang "${lang}" \
    --pdf-standard pdf-a3b-ua1 \
    --attach "${target_out}/spec-ir.json:application/json:Security Textbook Specification IR" \
    -o "${target_out}/sorane-security-textbook.pdf" \
    "${target_out}"

  local epub_cover_args=()
  if command -v pdftoppm >/dev/null 2>&1; then
    if pdftoppm -png -r 200 -f 1 -l 1 -singlefile "${target_out}/sorane-security-textbook.pdf" "${target_out}/cover-epub" >/dev/null 2>&1 && [[ -f "${target_out}/cover-epub.png" ]]; then
      epub_cover_args=(--cover "${target_out}/cover-epub.png")
    fi
  elif [[ -f "${ASSETS_DIR}/cover-owl.png" ]]; then
    epub_cover_args=(--cover "${ASSETS_DIR}/cover-owl.png")
  fi

  echo "[7/7] (${lang}) Building deterministic EPUB 3.3 via sorane-typeset..."
  "${TYPESET_CMD[@]}" \
    --webpub \
    --extra-css "${print_css}" \
    --highlight \
    --title "${doc_title}" \
    --author "Sorane Security Architecture Working Group" \
    --publisher "SORANE BOOKS" \
    --lang "${lang}" \
    "${epub_cover_args[@]}" \
    -o "${target_out}/sorane-security-textbook.epub" \
    "${target_out}"

  echo "Textbook (${lang}) built successfully in ${target_out}:"
  ls -lh \
    "${target_out}/toc.html" \
    "${target_out}/spec-ir.json" \
    "${target_out}/llms.txt" \
    "${target_out}/llms-full.txt" \
    "${target_out}/lint.sarif" \
    "${target_out}/sorane-security-textbook.pdf" \
    "${target_out}/sorane-security-textbook.epub"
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
