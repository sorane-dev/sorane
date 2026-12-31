---
title: Chapter 2. Spec-Suite Authoring, Normative Constructs & PDF/EPUB Typesetting
description: Guide to multi-chapter [spec-suite] publications, vars.yaml and glossary.yaml confinement rules, normative requirements, issues, algorithms, policies, traceability, bilingual blocks, FEEL decision tables, gov-accessible linting, and sorane-typeset PDF/A-3b+UA-1 and EPUB 3.3 workflows.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-31"
status: draft
---

# Chapter 2. Spec-Suite Authoring, Normative Constructs & PDF/EPUB Typesetting

:::lead
Technical specifications, security guidelines, and architecture handbooks in `sorane-dev` are authored as versioned [[term:spec-suite]] publications. This chapter covers `spec-suite.toml` structure, machine-readable normative blocks, FEEL verification, `gov-accessible` authoring discipline, and deterministic `sorane-typeset` PDF and EPUB compilation.
:::

## 2.1 Multi-Chapter Specification Suites (`spec-suite.toml`)

A specification suite coordinates one or more ordered component chapter sets, shared variables, a shared glossary, unified navigation (`toc.html`), a W3C [[term:webpub]] (`publication.json`), a machine-readable [[term:spec-ir]] (`spec-ir.json`), and AI-ready `llms.txt` exports from a single TOML manifest validated against `https://sorane.dev/schemas/spec-suite.toml.schema.json`.

```toml
[spec-suite]
id = "SORANE-EXAMPLE-SPEC"
title = "Example Technical Specification"
version = "0.1.0-draft"
status = "draft"
lang = "en"
author = "Sorane Engineering Working Group"
size = "A4"
margin = "20mm 16mm"
writing_mode = "horizontal"
spread = false
toc = true
toc_title = "Table of Contents"
pdf_standard = "pdf-a3b-ua1"
watermark = "DRAFT"
classification = "TLP:CLEAR"
cover_page = false
shared_vars = ["vars.yaml"]
shared_glossary = ["glossary.yaml"]
attachments = ["spec-ir.json:application/json:Specification IR"]

[[spec-suite.components]]
id = "core"
title = "Part 1: Core Protocol"
root = "."
chapters = [
  "chapters/01-overview.md",
  "chapters/02-wire-format.md",
]
schemas = ["schemas/wire.schema.json"]
```

### Manifest Fields and Confinement Rules

| Field | Required | Semantics |
| --- | --- | --- |
| `id`, `title` | Yes | Stable ASCII suite identifier and human-readable publication title |
| `version`, `status` | Optional | Release string (`0.1.0-draft`, `1.0.0`) and maturity status (`draft`, `cr`, `stable`) |
| `lang`, `author` | Optional | BCP 47 language tag (`en`, `ja`) and issuing working group or author |
| `size`, `margin`, `writing_mode`, `spread` | Optional | CSS `@page` geometry (`A4`, `B5`, `20mm 16mm`), `horizontal`/`vertical`, and `:left`/`:right` spread headers |
| `toc`, `toc_title`, `cover_page` | Optional | Controls `toc.html` generation (default `true`), heading title, and `@page cover` rules |
| `pdf_standard`, `attachments` | Optional | Target PDF profile (default `pdf-a3b-ua1`) and PDF/A-3 associated files (`PATH[:MIME[:DESC]]`) |
| `watermark`, `classification`, `header`, `footer` | Optional | Diagonal draft watermark, [[term:tlp]] banner, and running header/footer templates (`{page}` / `{pages}`) |
| `shared_vars`, `shared_glossary` | Optional | Relative paths to YAML/JSON/TOML variable and glossary files **inside the manifest directory** |
| `[[spec-suite.components]]` | Yes (≥1) | Ordered components with `id` (`^[A-Za-z0-9_-]+$`), optional `title`, `root` (default `.`), `chapters`, and optional `schemas` |

:::warning[Never Use Parent Directory Traversal (`../`) in `shared_vars` or `shared_glossary`]
`sorane-mark` strictly confines `shared_vars`, `shared_glossary`, `include_dir`, and `vars_files` inside the manifest or configuration directory to prevent path-traversal escapes (`is_safe_relative_asset_path`). Writing `shared_vars = ["../security/vars.yaml"]` fails validation. Keep suite-local `vars.yaml` and `glossary.yaml` beside `spec-suite.toml`, and pass cross-suite variable files explicitly on the CLI with repeatable `--vars PATH` flags:

```sh
sorane-render --spec-suite docs/mark-guide/spec-suite.toml \
  --vars docs/security/vars.yaml \
  --vars dist/mark-guide/build-vars.yaml \
  --out-dir dist/mark-guide
```
:::

### `vars.yaml` and `glossary.yaml` Structure

`vars.yaml` stores flat or nested scalar mappings (`string`, `number`, `boolean`), while `glossary.yaml` defines keyed terms resolved by `[[term:id]]`:

```yaml
# glossary.yaml
spec-ir:
  title: "Specification IR"
  description: "Machine-readable JSON intermediate representation (sorane-mark/specs/v1)"
  href: "https://github.com/sorane-dev/mark"
```

When invoking single-directory CLI commands outside `--spec-suite` (such as `--lint-sarif`, `--spec-graph-svg`, or `--ai-markdown`), convert `glossary.yaml` into a JSON `{"glossary": {...}}` file and pass `--options lint-options.json` alongside `--vars` so `[[term:...]]` references resolve identically across all stages.

## 2.2 Normative & Semantic Specification Blocks

`sorane-mark` extracts structured entities from normative directives and specification fences into `spec-ir.json` (`sorane-mark/specs/v1`), builds cross-document dependency graphs (`--spec-graph-json` / `--spec-graph-mermaid` / `--spec-graph-svg`), and computes semantic diffs (`--diff --fail-on-breaking`).

### Normative Requirements (`:::requirement`)

Every requirement block carries structured attributes that populate the specification graph, requirement catalogs (`:::list-of-requirements`), and `normative-ambiguity` linting:

```markdown
:::requirement{id=GUIDE-AUTH-01 title="Explicit Manifest Confinement" level=MUST status=active basis=POL-SAFE-SPEC since=1.0 component=spec-suite profile=all}
Every `spec-suite.toml` manifest MUST reference `shared_vars` and `shared_glossary` solely via confined relative paths within the manifest directory and MUST NOT contain `..` path segments.
:::
```

- Supported `level` keywords follow RFC 2119 / RFC 8174: `MUST`, `MUST NOT`, `SHALL`, `SHALL NOT`, `SHOULD`, `SHOULD NOT`, `MAY`.
- Optional attributes include `title`, `status` (`active`, `draft`, `deprecated`), `basis` (parent policy, requirement, or legal ID), `since`, `component`, and `profile`.
- Surround non-normative explanations with `:::informative` or `:::non-normative` (linted by `informative-normative-keyword` under the `standards` profile so RFC 2119 verbs do not accidentally enter informative prose), and mark normative examples with `:::example`.

### Tracking Issues (`:::issue`) and Algorithms (`:::algorithm`)

Use `:::issue` for open specification tracking items (flagged by `open-spec-issue` in the `standards` profile) and `:::algorithm` for deterministic step-by-step procedures linked via `[[algo:ID]]` or `@algo:ID`:

:::algorithm{id=ALGO-SPEC-SUITE-BUILD}
**Inputs**: Confined suite directory containing `spec-suite.toml`, `vars.yaml`, `glossary.yaml`, and ordered chapter files under `chapters/`, plus optional external `--vars` overrides.

1. Stage or read the confined suite manifest and refresh any auto-generated reference sections (fence catalog and lint rules matrix) from the active `sorane-render` binary.
2. Execute `sorane-render --spec-suite` with `--highlight`, DADS theme tokens, and external `--vars` files to emit chapter HTMLs, `toc.html`, `publication.json`, `sorane-mark.css`, `spec-ir.json`, and `llms.txt`.
3. Generate dependency graphs (`--spec-graph-mermaid`, `--spec-graph-svg`) and AI-ready exports (`--ai-markdown`, `--llms-full-txt`) with the same glossary and variable bindings.
4. Execute `sorane-render --lint-sarif --lint-profile gov-accessible --deny-warnings` and fail the build on any warning or error.
5. Invoke `sorane-typeset --webpub` with explicit fonts and `--pdf-standard pdf-a3b-ua1 --attach spec-ir.json:...` to produce the archival accessible PDF, and again without fonts to produce the EPUB 3.3 package.
:::

:::issue{id=ISS-GUIDE-01 title="Track Upcoming PDF/A-4 + PDF/UA-2 Dual-Profile Support" status=open owner=typeset-wg}
When `sorane-typeset` adds combined PDF/A-4 and PDF/UA-2 verification profiles, document the corresponding `--pdf-standard` flags and `veraPDF` validation commands in Section 2.4.
:::

### Single-Source Policy Catalogs (`policy`, `policy-refs`)

Define policies once in a `policy` or `policy-list` fence, then cite them across chapters or repositories with `@policy:ID` or a `policy-refs` fence. Workspace linting enforces uniqueness (`duplicate-policy-id`) and referential integrity (`unresolved-policy-ref`).

```policy
- id: POL-SINGLE-SOURCE
  title: Single Source of Truth for Specifications
  summary: Author normative requirements, policies, decision tables, and diagrams once in Markdown and generate HTML, PDF, EPUB, SARIF, and AI Markdown automatically.
- id: POL-DETERMINISTIC-BUILD
  title: Byte-Identical Deterministic Publications
  summary: Pin fonts, themes, and tool versions so identical Markdown sources produce byte-identical WebPub HTML, PDF/A-3b+UA-1, and EPUB 3.3 outputs.
```

See @policy:POL-SINGLE-SOURCE and @policy:POL-DETERMINISTIC-BUILD for the governing authoring principles behind this reference.

### Bilingual Parallel Blocks (`bilingual`)

Use `bilingual` (alias `parallel-text`) when publishing synchronized normative prose in two or more languages side by side:

```bilingual
title: Deterministic Rendering Contract / 決定論的レンダリング契約
languages:
  - code: en
    label: English (Canonical)
  - code: ja
    label: 日本語 (参考訳)
segments:
  - id: seg-no-network
    heading: Zero Network Access / ネットワーク非依存
    en: Core Markdown parsing, diagram rendering, and CSS typesetting MUST NOT perform outbound network requests.
    ja: コアの Markdown 解析・図表描画・CSS 組版は外部へのネットワーク通信を行ってはならない。
    status: verified
```

### Executable FEEL Decision Tables (`decision-table` / `dmn`)

Embed OMG DMN [[term:feel]] decision tables directly in specifications and verify them in CI with `sorane-render --verify-decisions-json FILE`. The verifier statically checks rule overlaps, coverage gaps, and every embedded `test_cases` entry.

```decision-table id=DT-PUBLICATION-GATE
title: Spec-Suite Publication Release Gate
hit_policy: UNIQUE
inputs: [lint_warnings, decision_failures, edition]
outputs: [publish_action]
rules:
  - id: R-FAIL-LINT
    when: ["> 0", "-", "-"]
    then: [block_ci]
    note: Any gov-accessible warning or error blocks publication
  - id: R-FAIL-FEEL
    when: ["0", "> 0", "-"]
    then: [block_ci]
    note: Any FEEL overlap, gap, or failing test case blocks publication
  - id: R-PUBLISH-PUBLIC
    when: ["0", "0", "\"external\""]
    then: [publish_public_pdf_epub]
    note: Clean external edition ships public WebPub, PDF/A-3b+UA-1, and EPUB 3.3
  - id: R-PUBLISH-INTERNAL
    when: ["0", "0", "\"internal\""]
    then: [publish_internal_artifact]
    note: Clean internal edition ships restricted review artifact only
test_cases:
  - id: TC-LINT-WARN
    inputs: [1, 0, "external"]
    expected: [block_ci]
  - id: TC-FEEL-ERR
    inputs: [0, 2, "external"]
    expected: [block_ci]
  - id: TC-CLEAN-PUBLIC
    inputs: [0, 0, "external"]
    expected: [publish_public_pdf_epub]
  - id: TC-CLEAN-INTERNAL
    inputs: [0, 0, "internal"]
    expected: [publish_internal_artifact]
```

### Traceability Matrices (`traceability`)

Declare requirement-to-design and requirement-to-test links in a `traceability` fence, and validate targets against Markdown headings and Gherkin tags with `sorane-render --check-traceability TARGETS.json FILE`:

```traceability
title: Spec-Suite Build Traceability Example
requirements:
  - id: GUIDE-TRACE-01
    title: Confined spec-suite build and accessible PDF/EPUB pipeline
    status: verified
    owner: docs-wg
    decisions: ["02-spec-suite-and-normative-authoring.md#21-multi-chapter-specification-suites-spec-suitetoml"]
    tests: ["scripts/build-mark-guide.sh"]
```

## 2.3 Authoring for `gov-accessible --deny-warnings`

All official Sorane publications run `sorane-render --lint-sarif --lint-profile gov-accessible --deny-warnings` in CI. Satisfy these authoring rules while writing every chapter:

1. **Single H1 and monotonic headings**: Include exactly one `# Title` per chapter (`missing-h1`, `multiple-h1`), never skip levels such as `##` to `####` (`heading-level-skip`), avoid duplicate heading text (`duplicate-heading`), and avoid placeholder headings like `Untitled` (`non-descriptive-heading`).
2. **Explicit document language**: Set `lang: en` or `lang: ja` in every chapter's front matter (`missing-document-lang`).
3. **Accessible diagrams and images**: Provide a meaningful, descriptive `alt="..."` on every image, MyST `{figure}`, and visual diagram/chart/map/SVG fence (`missing-image-alt`, `missing-diagram-alt`). Avoid filename-only or placeholder alt text (`redundant-image-alt`).
4. **Labeled code blocks**: Always declare a language identifier on triple-backtick fences (such as `sh`, `yaml`, `toml`, `markdown`, or `text`) to satisfy `unlabeled-code-block`.
5. **Descriptive links, never bare URLs**: Use descriptive link labels (`[Sorane Mark Repository](https://github.com/sorane-dev/mark)`) or code spans for literal schema URIs rather than bare URLs (`bare-url-link`), empty link text (`empty-link-text`), or generic labels such as "click here" (`generic-link-text`).
6. **Non-empty table headers**: Populate every column header cell in Markdown pipe tables (`empty-table-header`).
7. **Unambiguous normative language**: Inside `:::requirement` blocks, use concrete, testable criteria rather than vague qualifiers such as "appropriately", "reasonable", "as needed", or "sufficient" (`normative-ambiguity`).
8. **Clean external editions**: Remove draft markers (`draft-marker`) and sensitive tokens/private keys (`potential-secret`) from external-audience text.

:::requirement{id=GUIDE-LINT-01 title="Zero-Warning Accessible Lint Gate" level=MUST status=active basis=POL-SINGLE-SOURCE since=2026.12 component=spec-suite profile=gov-accessible}
Every chapter in a `sorane-dev` specification suite MUST pass `sorane-render --lint-sarif --lint-profile gov-accessible --deny-warnings` with zero warnings and zero errors prior to merge.
:::

## 2.4 CSS Paged Media to PDF/A-3b+UA-1 & EPUB 3.3 (`sorane-typeset`)

`sorane-typeset` (v{{typeset_version}}) is a clean-room, browser-free, `#![forbid(unsafe_code)]` Rust CSS Paged Media engine that compiles `sorane-mark` WebPub bundles or standalone Markdown/HTML directly into archival accessible PDFs and EPUB 3.3 ebooks.

```d2 alt="Five-stage sorane-typeset pipeline converting sorane-mark WebPub HTML and CSS through Parse and Cascade, Logical Box Tree, Text and Inline Engine, Multi-pass Fragmentation, and Krilla PDF or EPUB 3.3 outputs" caption="Figure 2.1 sorane-typeset Pure-Rust Publication Pipeline"
direction: right

mark: "sorane-mark\nWebPub HTML, CSS,\npublication.json,\nspec-ir.json"
parse: "1. Parse & Cascade\nhtml5ever + cssparser\nSelectorIndex + @page"
box: "2. Logical Box Tree\ninline / block axes\nwriting-mode agnostic"
text: "3. Text & Inline\nskrifa + rustybuzz\nUAX #9 BiDi, JLREQ,\nMathML 2D, Knuth-Plass"
frag: "4. Multi-Pass Pages\nFragment Tree + taffy\nfootnotes, sidenotes,\ntarget-counter()"
out: "5. Output Backends\nPDF/A-3b + PDF/UA-1\nPDF/X-4 (CMYK)\nEPUB 3.3"

mark -> parse -> box -> text -> frag -> out
```

### Design Pillars and Supported CSS Subset

- **Logical coordinates first**: Layout operates in `inline`/`block` logical coordinates and projects to `horizontal-tb`, `vertical-rl`, or `vertical-lr` at emission time.
- **Fragmentation-first with multi-pass convergence**: Resolves circular dependencies among `counter(pages)`, `target-counter()`, `target-counters()`, `target-text()`, `leader()`, back-of-book indexes (`role="doc-index"`), and `float: footnote` / `float: sidenote` within a bounded convergence loop.
- **Byte-identical determinism**: Identical HTML, CSS, font files, and assets yield byte-for-byte identical PDF and EPUB outputs across hosts.
- **Supported CSS at-rules**: `@media print`, `@layer`, `@page` (`:first`, `:left`, `:right`, `:blank`, named pages, 16 margin boxes), `@footnote`, `@font-face` (`TTF`/`OTF`/`TTC`/`WOFF`/`WOFF2` + `unicode-range`), and `@counter-style`.
- **Japanese & scholarly typography**: OpenType `fvar` Variable Fonts, `font-feature-settings`, `text-spacing-trim`, `text-autospace`, Knuth-Plass line breaking (`text-wrap: pretty | balance`), Liang hyphenation (`hyphens: auto`), ruby (mono/group/jukugo/both-sided `<rtc>`), `warichu`, `text-combine-upright`, `hanging-punctuation`, and UAX #9 BiDi.

### Production Build Commands (PDF/A-3b+UA-1 and EPUB 3.3)

Pin explicit font paths (`--font-regular`, `--font-bold`, `--font-italic`, `--font-bold-italic`, `--font-mono`, `--font-cjk`) in CI for reproducible builds (or use `--auto-fonts` locally):

```sh
# 1. Build WebPub HTML + spec-ir.json from spec-suite.toml
sorane-render --spec-suite docs/mark-guide/spec-suite.toml \
  --highlight \
  --theme ../mark/assets/themes/dads.yaml \
  --theme-tokens-css docs/security/dads-tokens.css \
  --no-print-link-urls \
  --out-dir dist/mark-guide

# 2. Compile deterministic PDF/A-3b + PDF/UA-1 with embedded spec-ir.json
sorane-typeset --webpub \
  --font-regular /usr/share/fonts/truetype/noto/NotoSans-Regular.ttf \
  --font-bold /usr/share/fonts/truetype/noto/NotoSans-Bold.ttf \
  --font-italic /usr/share/fonts/truetype/noto/NotoSans-Italic.ttf \
  --font-bold-italic /usr/share/fonts/truetype/noto/NotoSans-BoldItalic.ttf \
  --font-mono /usr/share/fonts/truetype/noto/NotoMono-Regular.ttf \
  --font-cjk /usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc:0 \
  --extra-css docs/security/dads-print.css \
  --highlight \
  --pdf-standard pdf-a3b-ua1 \
  --attach "dist/mark-guide/spec-ir.json:application/json:Specification IR" \
  -o dist/mark-guide/sorane-mark-guide.pdf \
  dist/mark-guide

# 3. Compile deterministic EPUB 3.3 from the same WebPub directory
sorane-typeset --webpub \
  --extra-css docs/security/dads-print.css \
  --highlight \
  -o dist/mark-guide/sorane-mark-guide.epub \
  dist/mark-guide
```

### Diagnostics, Japanese Profiles & Commercial Prepress

- **Layout verification**: Run `sorane-typeset check --profile jp-book --font-regular FONT doc.md` for a JSON diagnostics check, or pass `--strict-layout --layout-report layout.json --fail-on-missing-glyphs` to catch nonconvergence, unresolved internal links, and `.notdef` glyphs in CI.
- **Built-in Japanese profiles**: `jp-general`, `jp-government`, `jp-diet-bill`, `jp-amendment`, `jp-gazette`, `jp-book`, and `jp-report` (also selectable via `sorane-render --standalone --typesetting-profile NAME`).
- **PDF standards and commercial offset prepress**: Supports `pdf-a2b`, `pdf-a3b`, `pdf-a4`, `pdf-ua1`, `pdf-a2b-ua1`, `pdf-a3b-ua1`, and `pdf-x4` (ISO 15930-7 CMYK with `--cmyk-profile`, `--marks-style japanese`, `--color-bars`, `--imposition booklet|spread`, and `--strict-preflight`).

:::requirement{id=GUIDE-TYPESET-01 title="Dual-Standard Archival Accessible PDF and Embedded Spec IR" level=MUST status=active basis=POL-DETERMINISTIC-BUILD since=2026.12 component=spec-suite profile=all}
Every specification suite release build MUST emit a `pdf-a3b-ua1` PDF embedding `spec-ir.json` as an associated file alongside a reflowable EPUB 3.3 package generated from the same WebPub directory.
:::
