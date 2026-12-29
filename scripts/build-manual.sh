#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${1:-${REPO_ROOT}/dist/manual}"
MANIFEST="${REPO_ROOT}/docs/manual/spec-suite.toml"

if [[ -n "${SORANE_RENDER_BIN:-}" ]]; then
  RENDER_CMD=("${SORANE_RENDER_BIN}")
elif command -v sorane-render >/dev/null 2>&1; then
  RENDER_CMD=("$(command -v sorane-render)")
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
elif [[ -f "${REPO_ROOT}/../typeset/Cargo.toml" ]]; then
  TYPESET_CMD=(cargo run --locked --manifest-path "${REPO_ROOT}/../typeset/Cargo.toml" -p sorane-typeset --features cli --bin sorane-typeset --)
else
  echo "error: sorane-typeset not found (set SORANE_TYPESET_BIN or install sorane-typeset)" >&2
  exit 1
fi

rm -rf "${OUT_DIR}"
mkdir -p "${OUT_DIR}"

echo "[1/3] Building multi-chapter WebPub HTML via sorane-render --spec-suite..."
"${RENDER_CMD[@]}" --no-config --spec-suite "${MANIFEST}" --out-dir "${OUT_DIR}"

echo "[2/3] Building deterministic PDF/A-3b + PDF/UA-1 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  --auto-fonts \
  --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach "${OUT_DIR}/spec-ir.json:application/json:Sorane Stack Specification IR" \
  -o "${OUT_DIR}/sorane-manual.pdf" \
  "${OUT_DIR}"

echo "[3/3] Building deterministic EPUB 3.3 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  --webpub \
  --highlight \
  -o "${OUT_DIR}/sorane-manual.epub" \
  "${OUT_DIR}"

echo "Manual built successfully in ${OUT_DIR}:"
ls -lh "${OUT_DIR}/toc.html" "${OUT_DIR}/spec-ir.json" "${OUT_DIR}/sorane-manual.pdf" "${OUT_DIR}/sorane-manual.epub"
