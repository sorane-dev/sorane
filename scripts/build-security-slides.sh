#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SEC_OUT_DIR="${1:-${REPO_ROOT}/dist/security-standard}"
DOC_LANG="${DOC_LANG:-en}"
SLIDES_ASSETS_DIR="${REPO_ROOT}/docs/security/slides"
if [[ "${DOC_LANG}" == "ja" ]]; then
  DECK_YAML="${REPO_ROOT}/docs/security/ja/slides/deck.yaml"
else
  DECK_YAML="${REPO_ROOT}/docs/security/slides/deck.yaml"
fi
SLIDES_OUT_DIR="${SEC_OUT_DIR}/slides"
DADS_TOKENS="${REPO_ROOT}/docs/security/dads-tokens.css"

DOC_ID="${DOC_ID:-SORANE-SEC-GL}"
DOC_STATUS="${DOC_STATUS:-DRAFT}"
DOC_REVISION="${DOC_REVISION:-0.1.0-draft}"
DOC_CLASSIFICATION="${DOC_CLASSIFICATION:-TLP:CLEAR / PUBLIC}"
TLP_BANNER="${TLP_BANNER:-TLP:CLEAR}"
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
cp "${SLIDES_ASSETS_DIR}/slides.css" "${SLIDES_OUT_DIR}/slides.css"
cp "${SLIDES_ASSETS_DIR}/slides.js" "${SLIDES_OUT_DIR}/slides.js"
cp "${SLIDES_ASSETS_DIR}/slides-print.css" "${SLIDES_OUT_DIR}/slides-print.css"

echo "[1/3] Extracting rendered DADS SVG figures (${DOC_LANG}) and generating Strict-CSP Web Deck + Print HTML + Marp Markdown..."
python3 - "${SEC_OUT_DIR}" "${DECK_YAML}" "${SLIDES_OUT_DIR}" \
  "${DOC_ID}" "${DOC_STATUS}" "${DOC_REVISION}" "${DOC_CLASSIFICATION}" "${TLP_BANNER}" \
  "${BUILD_TS_JST}" "${BUILD_TS_UTC}" "${BUILD_DATE_JST}" "${BUILD_COMMIT}" "${DOC_LANG}" <<'PY'
import glob, html, os, re, sys, urllib.parse

def load_deck_yaml(path: str) -> dict:
    try:
        import yaml  # type: ignore
        return yaml.safe_load(open(path, encoding="utf-8"))
    except ImportError:
        pass
    deck: dict = {"slides": []}
    in_slides = False
    cur_slide: dict | None = None
    in_points = False
    def unquote(v: str) -> str:
        v = v.strip()
        if len(v) >= 2 and v[0] == v[-1] and v[0] in ('"', "'"):
            return v[1:-1].replace('\\"', '"')
        return v
    for raw in open(path, encoding="utf-8"):
        line = raw.rstrip("\r\n")
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if re.match(r"^slides:\s*$", line):
            in_slides = True
            continue
        if not in_slides:
            m = re.match(r"^([A-Za-z0-9_]+):\s*(.+?)\s*$", line)
            if m:
                deck[m.group(1)] = unquote(m.group(2))
            continue
        m_item = re.match(r"^\s{2}-\s+([A-Za-z0-9_]+):\s*(.+?)\s*$", line)
        if m_item:
            if cur_slide is not None:
                deck["slides"].append(cur_slide)
            cur_slide = {m_item.group(1): unquote(m_item.group(2)), "points": []}
            in_points = False
            continue
        if cur_slide is None:
            continue
        if re.match(r"^\s{4}points:\s*$", line):
            in_points = True
            continue
        if in_points:
            m_pt = re.match(r"^\s{6}-\s+(.+?)\s*$", line)
            if m_pt:
                cur_slide["points"].append(unquote(m_pt.group(1)))
                continue
            in_points = False
        m_field = re.match(r"^\s{4}([A-Za-z0-9_]+):\s*(.+?)\s*$", line)
        if m_field:
            cur_slide[m_field.group(1)] = unquote(m_field.group(2))
    if cur_slide is not None:
        deck["slides"].append(cur_slide)
    return deck

sec_out, deck_yaml_path, slides_out = sys.argv[1], sys.argv[2], sys.argv[3]
doc_id, doc_status, doc_rev, doc_class, tlp_banner = sys.argv[4:9]
build_ts_jst, build_ts_utc, build_date_jst, build_commit, doc_lang = sys.argv[9:14]

is_ja = doc_lang == "ja"
build_ts = build_ts_jst if is_ja else build_ts_utc

figures = {}
figures_by_num = {}
for path in sorted(glob.glob(os.path.join(sec_out, "**", "*.html"), recursive=True)):
    abs_p = os.path.abspath(path)
    if abs_p.startswith(os.path.abspath(slides_out)):
        continue
    if not is_ja and abs_p.startswith(os.path.abspath(os.path.join(sec_out, "ja")) + os.sep):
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
        id_m = re.match(r"^((?:Figure|図)\s+([0-9A-B]+\.[0-9]+))", caption)
        if id_m:
            key = re.sub(r"\s+", " ", id_m.group(1))
            num = id_m.group(2)
            entry = {
                "src": img_m.group(1),
                "caption": caption,
                "alt": alt,
            }
            figures[key] = entry
            figures_by_num[num] = entry

deck = load_deck_yaml(deck_yaml_path)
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

labels = {
    "slide_word": "スライド" if is_ja else "Slide",
    "cover_word": "表紙" if is_ja else "Cover",
    "id_ver": "文書識別子 / 版数" if is_ja else "Document ID / Version",
    "positioning_lbl": "規範性の位置づけ" if is_ja else "Normative Status",
    "positioning_val": "Sorane 内部規範 (Normative) / 外部参考 (Informative)" if is_ja else "Sorane Internal Normative / External Informative Reference",
    "build_time": "ビルド日時 (JST)" if is_ja else "Build Timestamp (UTC)",
    "source_rev": "ソースリビジョン" if is_ja else "Source Revision",
    "ver_status": "版数 / ステータス" if is_ja else "Version / Status",
    "classification": "情報分類・共有範囲" if is_ja else "Classification / TLP",
    "build_sha": "ビルド日時 / SHA" if is_ja else "Build Time / SHA",
    "deck_suffix": "スライドデッキ" if is_ja else "Slide Deck",
    "nav_label": "スライド操作" if is_ja else "Slide controls",
    "prev_aria": "前のスライド" if is_ja else "Previous slide",
    "prev_txt": "← 前へ" if is_ja else "← Prev",
    "next_aria": "次のスライド" if is_ja else "Next slide",
    "next_txt": "次へ →" if is_ja else "Next →",
    "overview": "一覧 (G)" if is_ja else "Overview (G)",
    "fullscreen": "全画面 (F)" if is_ja else "Fullscreen (F)",
    "full_html": "本文 HTML" if is_ja else "Full HTML",
    "full_pdf": "本文 PDF" if is_ja else "Full PDF",
    "progress": "スライド進行状況" if is_ja else "Slide progress",
}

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
        web_slides.append(f"""<section class="slide slide-cover" id="slide-{idx}" aria-label="{labels['slide_word']} {idx}: {labels['cover_word']}">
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
    <div><strong>{labels['id_ver']}</strong>{html.escape(doc_id)} v{html.escape(doc_rev)}</div>
    <div><strong>{labels['positioning_lbl']}</strong>{labels['positioning_val']}</div>
    <div><strong>{labels['build_time']}</strong>{html.escape(build_ts)}</div>
    <div><strong>{labels['source_rev']}</strong>{html.escape(build_commit)} / {html.escape(deck["owner"])}</div>
  </div>
</section>""")
        print_slides.append(f"""<section class="slide slide-cover" id="slide-{idx}">
  <p class="cover-meta">{html.escape(doc_id)} | {html.escape(doc_status)} v{html.escape(doc_rev)} | {html.escape(tlp_banner)}</p>
  <h1>{html.escape(s["title"])}</h1>
  <p class="cover-en">{html.escape(s["subtitle"])}</p>
  <p class="cover-lead">{inline_code(s["lead"])}</p>
  <ul class="cover-points">{pts_html}</ul>
  <table class="cover-table">
    <tr><th>{labels['positioning_lbl']}</th><td>{html.escape(deck["positioning"])}</td><th>{labels['ver_status']}</th><td>v{html.escape(doc_rev)} ({html.escape(doc_status)})</td></tr>
    <tr><th>{labels['classification']}</th><td>{html.escape(doc_class)}</td><th>{labels['build_sha']}</th><td>{html.escape(build_ts)} ({html.escape(build_commit)})</td></tr>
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
            f"**{doc_id}** | v{doc_rev} ({doc_status}) | {tlp_banner} | {build_ts} (`{build_commit}`)",
        ])
    else:
        fig_key = s["figure"]
        fig = figures.get(fig_key)
        if fig is None:
            m_num = re.search(r"([0-9A-B]+\.[0-9]+)", fig_key)
            if m_num and m_num.group(1) in figures_by_num:
                fig = figures_by_num[m_num.group(1)]
        if fig is None:
            raise SystemExit(f"error: figure {fig_key!r} not found in built HTML (available: {sorted(figures)})")
        pts_html = "".join(f"<li>{inline_code(p)}</li>" for p in s.get("points", []))
        web_slides.append(f"""<section class="slide" id="slide-{idx}" aria-label="{labels['slide_word']} {idx}: {html.escape(s['title'])}">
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

html_lang = "ja" if is_ja else "en"
web_html = f"""<!DOCTYPE html>
<html lang="{html_lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{html.escape(deck['tagline'])}">
<meta name="author" content="{html.escape(deck['owner'])}">
<title>{html.escape(deck['title'])} | {labels['deck_suffix']} ({html.escape(doc_id)})</title>
<link rel="stylesheet" href="./dads-tokens.css">
<link rel="stylesheet" href="./slides.css">
</head>
<body{body_cls}>
<nav class="deck-toolbar" aria-label="{labels['nav_label']}">
  <div class="deck-brand">
    <span class="deck-doc-id">{html.escape(doc_id)}</span>
    <span class="deck-tlp">{html.escape(tlp_banner)}</span>
    {'<span class="deck-status">' + html.escape(doc_status) + '</span>' if is_draft else ''}
    <span class="deck-title-short">{html.escape(deck['title'])}</span>
  </div>
  <div class="deck-controls">
    <button type="button" class="deck-btn" id="btn-prev" aria-label="{labels['prev_aria']}">{labels['prev_txt']}</button>
    <span class="deck-counter" id="deck-counter" aria-live="polite">1 / {total}</span>
    <button type="button" class="deck-btn" id="btn-next" aria-label="{labels['next_aria']}">{labels['next_txt']}</button>
    <button type="button" class="deck-btn" id="btn-overview" aria-pressed="false">{labels['overview']}</button>
    <button type="button" class="deck-btn deck-link-secondary" id="btn-fullscreen">{labels['fullscreen']}</button>
    <a class="deck-link" href="{html.escape(deck['slides_pdf_url'])}">16:9 PDF</a>
    <a class="deck-link deck-link-secondary" href="{html.escape(deck['full_guideline_url'])}">{labels['full_html']}</a>
    <a class="deck-link deck-link-secondary" href="{html.escape(deck['full_pdf_url'])}">{labels['full_pdf']}</a>
  </div>
</nav>
<main class="deck-stage" id="deck-stage">
{''.join(web_slides)}
</main>
<progress class="deck-progress" id="deck-progress" value="1" max="{total}" aria-label="{labels['progress']}"></progress>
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
<html lang="{html_lang}">
<head>
<meta charset="utf-8">
<title>{html.escape(deck['title'])} | {labels['deck_suffix']} ({html.escape(doc_id)})</title>
<link rel="stylesheet" href="./slides-print.css">
</head>
<body>
{''.join(print_slides)}
</body>
</html>
"""
open(os.path.join(slides_out, "deck-print.html"), "w", encoding="utf-8").write(print_html)

open(os.path.join(slides_out, "sorane-security-slides.md"), "w", encoding="utf-8").write("\n".join(marp_slides) + "\n")
print(f"Generated {total} {html_lang.upper()} slides using {len(figures)} indexed SVG figures.")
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

echo "Slide deck (${DOC_LANG}) built successfully in ${SLIDES_OUT_DIR}:"
ls -lh "${SLIDES_OUT_DIR}"
