#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SEC_OUT_DIR="${1:-${REPO_ROOT}/dist/security-standard}"
SLIDES_SRC_DIR="${REPO_ROOT}/docs/security/slides"
SLIDES_OUT_DIR="${SEC_OUT_DIR}/slides"
DADS_TOKENS="${REPO_ROOT}/docs/security/dads-tokens.css"

DOC_ID="${DOC_ID:-SORANE-SEC-GL}"
DOC_STATUS="${DOC_STATUS:-DRAFT}"
DOC_REVISION="${DOC_REVISION:-0.1.0-draft}"
DOC_CLASSIFICATION="${DOC_CLASSIFICATION:-TLP:CLEAR / PUBLIC}"
TLP_BANNER="${TLP_BANNER:-TLP:CLEAR}"
BUILD_TS_JST="$(TZ=Asia/Tokyo date '+%Y-%m-%d %H:%M:%S JST')"
BUILD_DATE_JST="$(TZ=Asia/Tokyo date '+%Y-%m-%d')"
if git -C "${REPO_ROOT}" rev-parse --short HEAD >/dev/null 2>&1; then
  BUILD_COMMIT="$(git -C "${REPO_ROOT}" rev-parse --short HEAD)"
  if [[ -n "$(git -C "${REPO_ROOT}" status --porcelain)" ]]; then
    BUILD_COMMIT="${BUILD_COMMIT}-dirty"
  fi
else
  BUILD_COMMIT="nogit"
fi

if [[ ! -f "${SEC_OUT_DIR}/toc.html" ]]; then
  echo "error: prebuilt guideline not found in ${SEC_OUT_DIR} (run ./scripts/build-security-standard.sh first)" >&2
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
  echo "error: sorane-typeset not found" >&2
  exit 1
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

rm -rf "${SLIDES_OUT_DIR}"
mkdir -p "${SLIDES_OUT_DIR}"
cp "${DADS_TOKENS}" "${SLIDES_OUT_DIR}/dads-tokens.css"
cp "${SLIDES_SRC_DIR}/slides.css" "${SLIDES_OUT_DIR}/slides.css"
cp "${SLIDES_SRC_DIR}/slides.js" "${SLIDES_OUT_DIR}/slides.js"
cp "${SLIDES_SRC_DIR}/slides-print.css" "${SLIDES_OUT_DIR}/slides-print.css"

echo "[1/3] Extracting rendered DADS SVG figures and generating Strict-CSP Web Deck + Print HTML + Marp Markdown..."
python3 - "${SEC_OUT_DIR}" "${SLIDES_SRC_DIR}/deck.yaml" "${SLIDES_OUT_DIR}" \
  "${DOC_ID}" "${DOC_STATUS}" "${DOC_REVISION}" "${DOC_CLASSIFICATION}" "${TLP_BANNER}" \
  "${BUILD_TS_JST}" "${BUILD_DATE_JST}" "${BUILD_COMMIT}" <<'PY'
import glob, html, os, re, sys, urllib.parse, yaml

sec_out, deck_yaml_path, slides_out = sys.argv[1], sys.argv[2], sys.argv[3]
doc_id, doc_status, doc_rev, doc_class, tlp_banner = sys.argv[4:9]
build_ts_jst, build_date_jst, build_commit = sys.argv[9:12]

figures = {}
for path in sorted(glob.glob(os.path.join(sec_out, "**", "*.html"), recursive=True)):
    if os.path.abspath(path).startswith(os.path.abspath(slides_out)):
        continue
    text = open(path, encoding="utf-8").read()
    for m in re.finditer(r"<figure\b[^>]*>(.*?)</figure>", text, re.S):
        block = m.group(1)
        cap_m = re.search(r"<figcaption[^>]*>(.*?)</figcaption>", block, re.S)
        img_m = re.search(r'<img\b[^>]*src="(data:image/svg\+xml;base64,[^"]+)"[^>]*>', block)
        if not (cap_m and img_m):
            continue
        caption = html.unescape(re.sub(r"<[^>]+>", "", cap_m.group(1))).strip()
        alt_m = re.search(r'alt="([^"]*)"', img_m.group(0))
        alt = html.unescape(alt_m.group(1)) if alt_m else caption
        id_m = re.match(r"^(図\s+[0-9A-B]+\.[0-9]+)", caption)
        if id_m:
            key = re.sub(r"\s+", " ", id_m.group(1))
            figures[key] = {
                "src": img_m.group(1),
                "caption": caption,
                "alt": alt,
            }

deck = yaml.safe_load(open(deck_yaml_path, encoding="utf-8"))
slides = deck["slides"]
total = len(slides)

def inline_code(s: str) -> str:
    parts = re.split(r"(`[^`]+`)", s)
    out = []
    for p in parts:
        if p.startswith("`") and p.endswith("`") and len(p) >= 2:
            out.append(f"<code>{html.escape(p[1:-1])}</code>")
        else:
            out.append(html.escape(p))
    return "".join(out)

is_draft = doc_status.upper() == "DRAFT"
body_cls = ' class="is-draft"' if is_draft else ""

web_slides = []
print_slides = []
marp_slides = [
    "---",
    "marp: true",
    "theme: dads",
    "size: 16:9",
    "paginate: true",
    f'header: "{doc_id} | {tlp_banner}"',
    f'footer: "{deck["title"]} v{doc_rev} ({build_date_jst})"',
    "---",
    "",
]

for idx, s in enumerate(slides, 1):
    kind = s.get("kind", "figure")
    if kind == "cover":
        pts_html = "".join(f"<li>{inline_code(p)}</li>" for p in s.get("points", []))
        web_slides.append(f"""<section class="slide slide-cover" id="slide-{idx}" aria-label="スライド {idx}: 表紙">
  <div>
    <div class="slide-cover-meta">
      <span class="cover-pill cover-pill-id">{html.escape(doc_id)}</span>
      <span class="cover-pill cover-pill-status">{html.escape(doc_status)} v{html.escape(doc_rev)}</span>
      <span class="cover-pill cover-pill-tlp">{html.escape(tlp_banner)}</span>
    </div>
    <h1>{html.escape(s["title"])}</h1>
    <p class="slide-cover-en">{html.escape(s["subtitle"])}</p>
    <p class="slide-cover-lead">{inline_code(s["lead"])}</p>
    <ul class="slide-cover-points">{pts_html}</ul>
  </div>
  <div class="slide-cover-meta-grid">
    <div><strong>文書識別子 / 版数</strong>{html.escape(doc_id)} v{html.escape(doc_rev)}</div>
    <div><strong>規範性の位置づけ</strong>Sorane 内部規範 (Normative) / 外部参考 (Informative)</div>
    <div><strong>ビルド日時 (JST)</strong>{html.escape(build_ts_jst)}</div>
    <div><strong>ソースリビジョン</strong>{html.escape(build_commit)} / {html.escape(deck["owner"])}</div>
  </div>
</section>""")
        print_slides.append(f"""<section class="slide slide-cover" id="slide-{idx}">
  <p class="cover-meta">{html.escape(doc_id)} ｜ {html.escape(doc_status)} v{html.escape(doc_rev)} ｜ {html.escape(tlp_banner)}</p>
  <h1>{html.escape(s["title"])}</h1>
  <p class="cover-en">{html.escape(s["subtitle"])}</p>
  <p class="cover-lead">{inline_code(s["lead"])}</p>
  <ul class="cover-points">{pts_html}</ul>
  <table class="cover-table">
    <tr><th>規範性の位置づけ</th><td>{html.escape(deck["positioning"])}</td><th>版数 / ステータス</th><td>v{html.escape(doc_rev)} ({html.escape(doc_status)})</td></tr>
    <tr><th>情報分類・共有範囲</th><td>{html.escape(doc_class)}</td><th>ビルド日時 / SHA</th><td>{html.escape(build_ts_jst)} ({html.escape(build_commit)})</td></tr>
  </table>
</section>""")
        marp_slides.extend([
            f"# {s['title']}",
            f"## {s['subtitle']}",
            "",
            f"> {s['lead']}",
            "",
            *[f"- {p}" for p in s.get("points", [])],
            "",
            f"**{doc_id}** | v{doc_rev} ({doc_status}) | {tlp_banner} | {build_ts_jst} (`{build_commit}`)",
        ])
    else:
        fig_key = s["figure"]
        if fig_key not in figures:
            raise SystemExit(f"error: figure {fig_key!r} not found in built HTML (available: {sorted(figures)})")
        fig = figures[fig_key]
        pts_html = "".join(f"<li>{inline_code(p)}</li>" for p in s.get("points", []))
        web_slides.append(f"""<section class="slide" id="slide-{idx}" aria-label="スライド {idx}: {html.escape(s['title'])}">
  <header class="slide-header">
    <span class="slide-kicker">{html.escape(s["section"])}</span>
    <h2 class="slide-title">{html.escape(s["title"])}</h2>
    <p class="slide-takeaway">{inline_code(s["takeaway"])}</p>
  </header>
  <figure class="slide-figure">
    <img src="{fig['src']}" alt="{html.escape(fig['alt'])}">
    <figcaption class="slide-figcaption">{html.escape(fig['caption'])}</figcaption>
  </figure>
  <ul class="slide-points">{pts_html}</ul>
  <footer class="slide-footer">
    <span>{html.escape(doc_id)} v{html.escape(doc_rev)} ({html.escape(build_date_jst)})</span>
    <span class="slide-footer-tlp">{html.escape(tlp_banner)}</span>
    <span class="slide-footer-num">{idx} / {total}</span>
  </footer>
</section>""")
        print_slides.append(f"""<section class="slide" id="slide-{idx}">
  <p class="slide-kicker">{html.escape(s["section"])}</p>
  <h2>{html.escape(s["title"])}</h2>
  <p class="slide-takeaway">{inline_code(s["takeaway"])}</p>
  <figure class="slide-figure">
    <img src="{fig['src']}" alt="{html.escape(fig['alt'])}">
    <figcaption class="slide-figcaption">{html.escape(fig['caption'])}</figcaption>
  </figure>
  <ul class="slide-points">{pts_html}</ul>
</section>""")
        marp_slides.extend([
            "",
            "---",
            "",
            f"<!-- {s['section']} -->",
            f"## {s['title']}",
            "",
            f"> {s['takeaway']}",
            "",
            f"![{fig['alt']}]({fig['src']})",
            f"*{fig['caption']}*",
            "",
            *[f"- {p}" for p in s.get("points", [])],
        ])

web_html = f"""<!DOCTYPE html>
<html lang="ja">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{html.escape(deck['tagline'])}">
<meta name="author" content="{html.escape(deck['owner'])}">
<title>{html.escape(deck['title'])}｜スライドデッキ ({html.escape(doc_id)})</title>
<link rel="stylesheet" href="./dads-tokens.css">
<link rel="stylesheet" href="./slides.css">
</head>
<body{body_cls}>
<nav class="deck-toolbar" aria-label="スライド操作">
  <div class="deck-brand">
    <span class="deck-doc-id">{html.escape(doc_id)}</span>
    <span class="deck-tlp">{html.escape(tlp_banner)}</span>
    {'<span class="deck-status">' + html.escape(doc_status) + '</span>' if is_draft else ''}
    <span class="deck-title-short">{html.escape(deck['title'])}</span>
  </div>
  <div class="deck-controls">
    <button type="button" class="deck-btn" id="btn-prev" aria-label="前のスライド">← 前へ</button>
    <span class="deck-counter" id="deck-counter" aria-live="polite">1 / {total}</span>
    <button type="button" class="deck-btn" id="btn-next" aria-label="次のスライド">次へ →</button>
    <button type="button" class="deck-btn" id="btn-overview" aria-pressed="false">一覧 (G)</button>
    <button type="button" class="deck-btn deck-link-secondary" id="btn-fullscreen">全画面 (F)</button>
    <a class="deck-link" href="{html.escape(deck['slides_pdf_url'])}">16:9 PDF</a>
    <a class="deck-link deck-link-secondary" href="{html.escape(deck['full_guideline_url'])}">本文 HTML</a>
    <a class="deck-link deck-link-secondary" href="{html.escape(deck['full_pdf_url'])}">本文 PDF</a>
  </div>
</nav>
<main class="deck-stage" id="deck-stage">
{''.join(web_slides)}
</main>
<progress class="deck-progress" id="deck-progress" value="1" max="{total}" aria-label="スライド進行状況"></progress>
<script src="./slides.js" defer></script>
</body>
</html>
"""
open(os.path.join(slides_out, "index.html"), "w", encoding="utf-8").write(web_html)

if is_draft:
    wm_svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" width="600" height="340" viewBox="0 0 600 340">'
        '<text x="300" y="195" text-anchor="middle" font-family="Noto Sans, sans-serif" '
        'font-size="96" font-weight="700" fill="rgba(0,23,193,0.055)" transform="rotate(-24 300 170)">DRAFT</text>'
        '</svg>'
    )
    wm_uri = "data:image/svg+xml," + urllib.parse.quote(wm_svg)
    with open(os.path.join(slides_out, "slides-print.css"), "a", encoding="utf-8") as f:
        f.write(f'\n@page {{ background-image: url("{wm_uri}"); background-repeat: no-repeat; background-position: center; }}\n')

print_html = f"""<!DOCTYPE html>
<html lang="ja">
<head>
<meta charset="utf-8">
<title>{html.escape(deck['title'])}｜スライドデッキ ({html.escape(doc_id)})</title>
<link rel="stylesheet" href="./slides-print.css">
</head>
<body>
{''.join(print_slides)}
</body>
</html>
"""
open(os.path.join(slides_out, "deck-print.html"), "w", encoding="utf-8").write(print_html)

open(os.path.join(slides_out, "sorane-security-slides.md"), "w", encoding="utf-8").write("\n".join(marp_slides) + "\n")
print(f"Generated {total} slides using {len(figures)} indexed SVG figures.")
PY

echo "[2/3] Building 16:9 widescreen PDF/A-3b + PDF/UA-1 via sorane-typeset..."
"${TYPESET_CMD[@]}" \
  "${FONT_ARGS[@]}" \
  --extra-css "${SLIDES_OUT_DIR}/slides-print.css" \
  --pdf-standard pdf-a3b-ua1 \
  -o "${SLIDES_OUT_DIR}/sorane-security-slides.pdf" \
  "${SLIDES_OUT_DIR}/deck-print.html"

echo "[3/3] Verifying Strict-CSP compliance of slides/index.html..."
if grep -nE '<style|style=|onclick=|<script[^>]*>[^<]' "${SLIDES_OUT_DIR}/index.html"; then
  echo "error: Strict-CSP violation found in slides/index.html" >&2
  exit 1
fi
rm -f "${SLIDES_OUT_DIR}/deck-print.html" "${SLIDES_OUT_DIR}/slides-print.css"

echo "Slide deck built successfully in ${SLIDES_OUT_DIR}:"
ls -lh "${SLIDES_OUT_DIR}"
