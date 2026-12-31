---
title: Chapter 1. Markdown Syntax, Inline Markup, Layout & Editions
description: Comprehensive reference for YAML and TOML front matter, CommonMark 0.31.2 and GFM extensions, Japanese typesetting markup, math, cross-references, citations, CriticMarkup, callouts, layout containers, and edition filtering in sorane-mark.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-31"
status: draft
---

# Chapter 1. Markdown Syntax, Inline Markup, Layout & Editions

:::lead
**Sorane Markdown & Spec-Suite Reference (`{{guide_id}}` v{{guide_version}})** is the English-canonical authoring guide for `sorane-mark` (v{{mark_version}}) and `sorane-typeset` (v{{typeset_version}}). This chapter specifies the core Markdown grammar, front matter metadata, Japanese typesetting notation, cross-references, citations, editorial revisions, callouts, layout containers, and edition controls.
:::

## 1.1 Front Matter Metadata (YAML and TOML)

Every Sorane Markdown document MAY start with a single structured metadata mapping delimited by either YAML (`---` … `---` or `---` … `...`) or TOML (`+++` … `+++`). Both UTF-8 BOM and CRLF line endings are supported.

- **YAML profile**: Strict indentation and YAML 1.2 Core boolean spellings (`off` and `yes` remain strings). Single mapping root only; aliases, merge keys (`<<`), duplicate keys, and custom tags are rejected.
- **TOML profile**: Single table root; non-finite floats (`inf`, `nan`) are rejected, and dates/times normalize to strings. A delimiter-looking line inside a TOML multiline string stays part of the value until an actual closing `+++` appears outside the string.
- **Fail-closed parsing**: Malformed delimited front matter returns a parse error; an opening delimiter without a matching closing delimiter remains literal Markdown body text.

| Key | Purpose | Example |
| --- | --- | --- |
| `title` | Standalone HTML `<title>`, title page heading, and `llms.txt` entry title | `title: Developer Guide` |
| `subtitle` | Optional subtitle on standalone HTML title page and Typst title block | `subtitle: Edition 2026` |
| `author` | Author metadata (`<meta name="author">`, title page, Typst, PDF/EPUB) | `author: Sorane Engineering Working Group` |
| `date` | Issued date (`dcterms.issued`, title page, Typst; alias `issued`) | `date: "2026-12-31"` |
| `description` | Document summary for `AiMarkdownDocument` and `llms.txt` | `description: Authoritative syntax guide` |
| `lang` | BCP 47 language tag (`en`, `ja`) for `<html lang>` and cross-reference labels | `lang: en` |
| `audience` | Default visibility edition (`external` default, or `internal`) | `audience: internal` |
| `manual_profile` | Default manual edition (`student` default, or `instructor`) | `manual_profile: instructor` |
| `targets` | Default output targets for `:::only` / `:::exclude` filtering | `targets: [doc, pdf]` |
| `vars` | Reusable single-line strings, numbers, and booleans expanded via `{{vars.k}}` or `{{k}}` | `vars: { release: "1.2.0" }` |
| `vars_file` / `vars_files` | Relative paths to external YAML/JSON/TOML variable files (confined to project root) | `vars_files: ["vars.yaml"]` |
| `citation_style` | Inline citation format (`ieee` default, `apa`, or `sist02`) | `citation_style: apa` |
| `bibliography` | External host bibliography key (`.bib`, `.bibtex`, `.json`) resolved from host options | `bibliography: refs.bib` |
| `tlp` / `tlp_restrictions` | [[term:tlp]] banner label and single-line restriction stamped in print headers/footers | `tlp: "TLP:CLEAR"` |
| `size` / `margin` / `writing_mode` | Paged-media geometry (`A4`, `B5`, `18mm 16mm`, `horizontal` or `vertical`) | `size: A4` |
| `section` / `llms_optional` | Explicit `llms.txt` section heading and `## Optional` placement flag | `section: Reference` |
| `status` | Maturity or MADR decision status (`draft`, `proposed`, `accepted`, `deprecated`, `superseded`) | `status: accepted` |
| `x-ibis-blocks` | Tone and title overrides for GitHub-style callout blocks | `x-ibis-blocks: ...` |

```yaml
---
title: API Gateway Specification
subtitle: Public Edition
author: Sorane Engineering Working Group
date: "2026-12-31"
lang: en
audience: external
citation_style: ieee
vars:
  release:
    version: "2.1.0"
---
```

### Front Matter Variables

Variables defined under `vars` (or loaded via `--vars FILE` / `shared_vars`) expand both `{{vars.release.version}}` and the shorthand `{{release.version}}` throughout the Markdown body and inside code fences.

- Only single-line strings, numbers, and booleans expand. Unknown keys and escaped placeholders remain literal.
- Expansion happens once prior to Markdown parsing, is capped at 1 MiB of inserted bytes, and triggers a second pass of public-edition safety checks so variables cannot smuggle hidden blocks.
- When running `--resolved-markdown --keep-front-matter`, Rust callers can set `ResolveOptions::expand_front_matter_vars = true` to expand placeholders inside front matter scalar fields (such as `title`) while preserving the `vars:` definition block intact.

## 1.2 CommonMark, GFM, Tables, Definition Lists & Footnotes

`sorane-mark` implements [[term:commonmark]] {{commonmark_version}} (verified against all 652 upstream corpus cases) plus [[term:gfm]] extensions and publication-grade tables, definition lists, and footnote streams.

- **Core GFM**: Pipe tables with column alignment, task lists (`- [x] Done`), strikethrough (`~~removed~~`), and autolinks. Relative `.md` links automatically rewrite to `.html` in rendered HTML output.
- **Safe HTML boundary**: Raw HTML is escaped as literal text by default (preventing XSS under [[term:strict-csp]]). Inline `<kbd>Key</kbd>` pairs and `<br>` inside table cells are safely transformed. Unsafe URL schemes (such as `javascript:`) are stripped while keeping visible link text.
- **Merged and nested tables**: Append trailing HTML comment markers inside pipe table cells for complex layouts compatible with `soraneDocs` and [[term:pdf-ua1]] table structure:
  - `<!-- colspan:2 -->` spans horizontally across empty trailing cells.
  - `<!-- vmerge:start -->` and `<!-- vmerge:continue -->` span vertically within the same HTML row group (`<thead>` or `<tbody>`).
  - `<!-- nested-table -->` embeds an inner pipe table (separate inner rows with `<br>` and escape inner pipes as `\|`, up to 8 nesting levels).
- **Definition lists**: Write a term line followed by `:   Definition` (1–4 spaces or tab after `:`) to emit `<dl class="sorane-dl"><dt>...</dt><dd>...</dd></dl>`. Multiple terms, multiple definitions, and indented continuation blocks are supported; `:::` container markers are never misparsed as definition items.
- **Footnotes, endnotes, and named streams**:
  - Standard footnotes `[^fn-1]` render as end-of-document lists by default or inline `<span class="footnote" role="doc-footnote">` with `--inline-footnotes` for CSS Paged Media `float: footnote`.
  - Endnotes prefixed `[^en-...]` stay separated into `<section class="sorane-endnotes" role="doc-endnotes">` even when `--inline-footnotes` is enabled.
  - Named footnote streams (`[^sn-1]`, `[^norm-1]`, `[^ed-1]`) emit `data-footnote-stream` attributes for multi-stream scholarly and legislative typesetting.

## 1.3 Japanese Typesetting & Inline Decorations

To support [[term:jlreq]]-grade bilingual and vertical Japanese publications natively from plain Markdown, `sorane-mark` provides dedicated inline syntax that maps directly to semantic HTML and CSS Paged Media properties in `sorane-typeset`.

| Feature | Syntax | Rendered Output & CSS Contract |
| --- | --- | --- |
| Ruby (furigana) | `{漢字\|かんじ}`, `漢字《かんじ》`, `｜親文字《よみ》` | `<ruby>漢字<rt>かんじ</rt></ruby>` (escape `\|` inside pipe tables) |
| Emphasis dots (bouten) | `《《傍点》》`, `[傍点]{.em}`, `[傍点]{.emphasis}` | `<span class="sorane-emphasis">` (`text-emphasis: filled dot`) |
| Warichu (inline split note) | `（[電磁的記録を含む]{.warichu}）` | `<span class="sorane-warichu">` (two half-size columns in vertical `sorane-typeset`) |
| Tate-chu-yoko (upright digits) | `[25]{.tcy}` | `<span class="sorane-tcy">` (`text-combine-upright: all`) |
| IVS ideographic variants | Raw UTF-8 (`U+E0100`–`U+E01EF`, e.g. `葛󠄀飾区`) | Preserved losslessly through Markdown, HTML, and OpenType cmap Format 14 PDF glyphs |
| Highlight / Underline | `==highlight==`, `++underline++` | `<mark>` and `<u>` |
| Super / Subscript | `^sup^`, `~sub~` | `<sup>` and `<sub>` (`~~strike~~` stays `<del>`) |
| Keyboard keycaps | `<kbd>Ctrl</kbd>+<kbd>S</kbd>` | Escaped `<kbd>` keycaps rendered in body, headings, and TOC |
| Index entry & sidenote | `[term]{.index sub="detail" sort="term"}`, `[note]{.sidenote}` | Inline `data-index*` markers for `:::index` and `float: sidenote` margin notes |

```markdown
Japanese inline markup supports {電子文書|でんしぶんしょ}, 行政《ぎょうせい》,
and ｜公文書管理《こうぶんしょかんり》 alongside 《《重要事項》》,
vertical upright numerals such as [25]{.tcy}日,
and warichu notes（[電磁的記録を含む]{.warichu}）.
```

## 1.4 Mathematics (MathML)

Inline math (`$E = mc^2$`), display math (`$$...$$`), MyST `:::{math}` blocks, and fenced ```` ```math ```` / ```` ```latex ```` / ```` ```tex ```` blocks compile directly in pure Rust to native MathML without external JavaScript libraries (such as MathJax or KaTeX).

- Invalid LaTeX expressions fail safely by emitting escaped source text and an inline diagnostic.
- `sorane-typeset` renders MathML natively in 2D using OpenType `MATH` v1.0 tables (`MathConstants`, `MathVariants`, `MathKern`) with automatic line wrapping on long display equations and [[term:pdf-ua1]] `/Formula` tagging.

```markdown
Inline energy relation: $E = mc^2$.

$$
\text{Throughput} = \frac{N_{\text{pages}}}{T_{\text{layout}} + T_{\text{pdf}}}
$$ {#eq:throughput}
```

## 1.5 Cross-References, Heading IDs, Typed Entities & Citations

### Heading IDs and Explicit Targets

Explicit IDs (`## Overview {#sec:overview}`) and MyST labels (`(overview)=` immediately above a heading) always take precedence over generated slugs. Two slug profiles exist via `RenderOptions::heading_ids`:

| Heading Sequence | `sites` (default) | `docs` (Docs-compatible) |
| --- | --- | --- |
| Three headings named `受付` | `受付`, `受付-2`, `受付-3` | `受付`, `受付-1`, `受付-2` |
| `A - B` | `a-b` | `a---b` |
| `Über Cafe` | `ber-cafe` | `über-cafe` |

Pin the same `heading_ids` profile across preview, publication, and indexing builds, and prefer explicit `{#sec:...}` anchors for permanent external URLs.

### Cross-References and Typed Entity References

Attach a target label (`{#prefix:id}`) to a heading, paragraph caption, or display equation, then cite it anywhere (including forward references) with `@prefix:id`:

- **Standard reference prefixes**: `fig:` (figures), `tbl:` (tables), `eq:` (equations), `sec:` (sections), `lst:` (code listings), `algo:` (algorithms), `def:` (definitions), `ex:` (examples), plus workspace-wide `@policy:ID` policy catalog citations.
- **Typed specification entity links**: `[[req:REQ-01]]`, `[[law:art-1]]`, `[[ctrl:C-1]]`, `[[op:createUser]]`, `[[wf:approval]]`, `[[rule:R-1]]`, `[[decision:DT-1]]`, `[[screen:SCR-1]]`, `[[dataset:DS-1]]`, `[[threat:THR-1]]`, `[[err:E-400]]`, `[[algo:ALGO-1]]`, `[[issue:ISS-1]]`, `[[ref:RFC-9116]]`, and `[[event:ev-01|Label]]` resolve deterministically to anchors emitted by specification directives and fences.
- **Glossary terms**: `[[term:id]]` and `[[term:id|custom label]]` resolve against `glossary.yaml` / `RenderOptions.glossary` (for example, [[term:sans-io]]). Unresolved terms remain visible and emit a diagnostic.
- **Obsidian wiki links**: `[[#Heading|Display]]`, `[[Note#Heading|Display]]`, and `![[images/chart.png|120x80]]` resolve against host-supplied `note_links` and `image_links` maps without reading arbitrary disk paths.

### Citations and Bibliographies

Cite entries inline with Pandoc-style `[@knuth1984, p. 99; @guide]` or legacy numeric `{{cite:Tanaka:1041#12–15}}`.

| Front Matter `citation_style` | Inline Format Example |
| --- | --- |
| `ieee` (default) | `[1, p. 99]` |
| `apa` | `(Knuth, 1984, p. 99)` |
| `sist02` | `1), p. 99` |

Citations activate inline `bib`, `bibtex`, or `csl-json` fences anywhere in the selected edition, or resolve external keys declared in `bibliography: library.bib` from host-supplied `RenderOptions.bibliographies`. Cited entries appear in first-use order at `::: bibliography` (or automatically at the end of the document). A leading `bibtex preview` or `csl-json preview` block renders the complete source-order bibliography including uncited entries.

## 1.6 Editorial Revisions (CriticMarkup)

[[term:critic-markup]] enables inline change tracking and reviewer comments controlled exclusively by host options (`RenderOptions::critic_markup` or JSON `options.json`). Front matter keys cannot switch a public build into review mode.

| Markup | `accept` (default) | `reject` | `review` |
| --- | --- | --- | --- |
| `{++Alice: added text++}` | `added text` | Omitted | Highlighted insertion with author |
| `{--old text--}` | Omitted | `old text` | Struck deletion |
| `{~~old~>new~~}` | `new` | `old` | Deletion followed by insertion |
| `{>>Bob: verify limit<<}` | Omitted | Omitted | Inline reviewer comment |
| `{==key phrase==}` | `key phrase` | `key phrase` | Highlighted passage |

Audience filtering executes before CriticMarkup selection, and the resulting Markdown is re-checked for newly exposed restricted blocks. In `review` mode, if an edit lands inside a structural construct (such as a link destination), `sorane-mark` switches the preview to annotated source (`review_source`) and skips fence renderers. Hosts can inspect structured `CriticChange` records programmatically via `extract_critic_markup` (Wasm `extract_critic_markup_json`).

## 1.7 Callouts, Disclosure Blocks & Layout Containers

### Callouts and Disclosures

Both Docusaurus/Zenn colon containers and GitHub/Obsidian blockquote callouts are supported natively:

| Colon Container | GitHub / Obsidian Callout | Default Tone Label |
| --- | --- | --- |
| `:::info`, `:::note`, `:::message` | `> [!NOTE] Title` | `NOTE` |
| `:::tip[Title]` / `:::tip Title` | `> [!TIP]+ Title` (`+` open, `-` closed) | `TIP` |
| `:::warning`, `:::caution` | `> [!WARNING] Title` | `WARNING` |
| `:::danger`, `:::message alert` | `> [!CAUTION] Title` | `CAUTION` |
| `:::details Summary Title` | `> [!NOTE]- Collapsed` | Collapsible `<details>` |

Use longer colon fences (`::::`) when nesting containers:

```markdown
::::details Keyboard Shortcuts
:::tip[Quick Save]
Press <kbd>Ctrl</kbd>+<kbd>S</kbd> to save and trigger live preview updates.
:::
::::
```

### Zero-JavaScript Layout Containers and Enhanced Code Fences

All layout containers emit semantic CSS classes without inline `style=` attributes, maintaining full [[term:strict-csp]] compatibility and clean print fallbacks:

- **Tabs (`:::tabs` / `:::tab[Label]`)**: Pure CSS radio-button tabs with zero JavaScript (`active` or `default` selects the initial tab). Under `@media print` and `sorane-typeset`, all tab panels expand sequentially with visible headings.
- **Steps (`:::steps [Title]`)**: Styles top-level ordered lists (`1. ...`) or headings with numbered timeline rails.
- **Columns (`:::columns [2|3|4] [ratio=] [align=]`)**: Responsive CSS Grid using `:::column` child containers or `:::columnbreak` dividers. Allowed ratios: `2:1`, `1:2`, `3:2`, `2:3`, `3:1`, `1:3`, `1:2:1`.
- **Cards (`:::cards [2|3|4]` + `:::card[Title]`)**: Responsive card grids with optional titles.
- **Typography & alignment**: `:::lead` for introductory decks, `:::center` and `:::align left|center|right` for CSP-safe alignment.
- **Paged media controls**:
  - `:::pagebreak` (plus `right`/`recto` or `left`/`verso` for spread alignment) and standalone `:::columnbreak`.
  - `:::page landscape|portrait|wide|cover|colophon` switches CSS named `@page` templates (`cover` and `colophon` add `role="doc-cover"` / `role="doc-colophon"`).
  - `:::section next-page|odd-page|even-page|continuous|next-column [...]` emits dynamic `@page` sections with optional column count or page counter resets.
- **Enhanced code blocks**: Standard language fences accept `title="src/main.rs"` (or `filename=`), highlighted lines (`hl="2,4-6"` or shorthand ```` ```rust{2,4-6} ````), and copy-safe line numbers (`linenos`, `showLineNumbers`, `linenos=10`, `start=10`).
- **Auto-generated navigation**: `[TOC]` or `::: toc` inserts an in-page table of contents linked to heading IDs; `:::index [Title]`, `:::list-of-figures`, `:::list-of-tables`, `:::list-of-requirements`, and `:::list-of-issues` insert generated catalogs.

~~~~markdown
::::tabs
:::tab[Rust] active
```rust title="src/lib.rs" hl="2" linenos
pub fn greet(name: &str) -> String {
    format!("Hello, {name}")
}
```
:::
:::tab[CLI]
```sh
sorane-render --highlight --standalone guide.md > guide.html
```
:::
::::
~~~~

## 1.8 Edition Filtering, Target Selection & Includes

Edition controls execute **before** TOC construction, heading extraction, cross-reference resolution, fence rendering, and chunking—guaranteeing that omitted private material never leaks into indexes, diagrams, search chunks, or split Wasm module requests.

| Container / Inline Syntax | External / Student Edition (Default) | Internal / Instructor Edition |
| --- | --- | --- |
| `:::internal-only` … `:::` | Omitted completely | Body included |
| `:::redacted` … `:::` or `[redacted: text]` | Replaced with `[REDACTED]` | Body or text included |
| `:::answer` … `:::` | Replaced with `[ 解答欄 ]` | Answer body included |
| `:::instructor-only` … `:::` | Omitted completely | Body included |

### Host Pinning, Target Filtering & Reusable Includes

1. **Always pin public editions at the host**: Pass `{"audience": "external", "manual_profile": "student"}` via `--options public.json` (or `RenderOptions`) on public builds so author-supplied front matter cannot elevate visibility.
2. **Target filtering (`:::only` / `:::exclude`)**: Filter content across outputs (`doc`, `slides`, `summary`, `full`, `rag`) using `:::only doc,slides`, `:::exclude rag`, or shorthands `:::slide-only`, `:::summary-only`, `:::rag-only`. Activate targets via `--target T`, `RenderOptions.targets`, or front matter `targets:`.
3. **Handout and presenter notes**: `:::handout` and `:::doc-only` are kept in handouts, while `:::notes` and `:::speaker-notes` are omitted unless `preserve_speaker_notes = true`.
4. **Includes (`:::include PATH` and `{{include:PATH}}`)**: Embed reusable Markdown fragments (stripping included front matter) from `--include-dir DIR` or `include_dir` in `sorane-mark.toml`. Path traversal (`..`) and symlinks escaping the include root are rejected, and workspace linting detects cycles (`circular-include`).
5. **Preserving containers for editors**: Set `edition_containers = "preserve-authoring"` (`EditionContainerMode::PreserveAuthoring`) when downstream tools such as `soraneDocs` need to retain visible edition markers while still redacting or removing hidden blocks.
6. **Checked public exports**: For sensitive incident reports stamped with [[term:tlp]] front matter (`tlp: "TLP:CLEAR"`), combine `--options public.json` with `sorane-mark`'s `scripts/publish-document.py` and `scripts/check-publication.py --deny-file ... --strict-pdf --expected-tlp ... --require-tagged` to scan HTML, embedded SVG data URLs, PDF text, bookmarks, annotations, and PDF/UA-1 tag trees before release.
