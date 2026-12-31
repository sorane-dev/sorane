---
title: Chapter 7. Markdown Authoring and CSS Paged Media Typesetting (sorane-mark & sorane-typeset)
description: Developer reference for sorane-mark v1.2.0 Rust API, @sorane/mark Wasm loader, <sorane-mark> Web Component, and sorane-typeset v1.3.0 deterministic PDF/A, PDF/X-4, PDF/UA-1, and EPUB 3.3 typesetting.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 7. Markdown Authoring and CSS Paged Media Typesetting (`sorane-mark` & `sorane-typeset`)

:::lead
`sorane-mark` (`v{{mark_version}}`) compiles extended technical and legal Markdown into sanitized HTML, [[term:webpub]] bundles, `spec-ir.json`, and AI-ready Markdown; `sorane-typeset` (`v{{typeset_version}}`) converts HTML5, CSS Paged Media, Presentation MathML, and WebPub manifests directly into byte-identical **PDF/A**, **PDF/X-4**, **PDF/UA-1**, and **EPUB 3.3** outputs with zero browser dependencies.
:::

- **`sorane-mark`**: [sorane-dev/mark]({{org_url}}/mark) · [sorane-mark on docs.rs](https://docs.rs/sorane-mark) · Complete authoring syntax in [SORANE-MARK-GUIDE]({{site_url}}/mark.html)
- **`sorane-typeset`**: [sorane-dev/typeset]({{org_url}}/typeset) · [sorane-typeset on docs.rs](https://docs.rs/sorane-typeset)

## 7.1 `sorane-mark` (`v{{mark_version}}`) Rust API and CLI Binaries

`sorane-mark` is a `#![forbid(unsafe_code)]`, [[term:sans-io]] renderer that transforms UTF-8 Markdown into sanitized HTML without touching the network or running external processes.

### Key Cargo Features and Binaries

| Feature / Binary | Default | Capabilities |
| --- | --- | --- |
| `default` (`standard-fences`, `browser-mockups`) | Yes | Diagrams (`oxmaid` Mermaid, `charts-rs`, `dbml-rs`, PlantUML, Structurizr, WaveDrom, Graphviz, D2), maps (`gpx`), calendars (`ical-rs`), RDF/Turtle, terminals (`vt100`), Hayagriva bibliography, ABNF/railroad grammars, specifications (requirements, FEEL decision tables, SQL, Gherkin), and browser UI mockups. |
| `sorane-render` (binary) | Yes | Batch CLI supporting `--spec-suite`, `--webpub`, `--standalone`, `--lint-sarif` (`gov-accessible`, `agent-skill`, `madr`, `standards`), `--extract-specs-json`, `--spec-graph-svg`, `--verify-decisions-json`, `--ai-markdown`, `--llms-full-txt`, `--typst`, `--xml2rfc`, and `--export-law-xml`. |
| `preview-server` (`sorane-preview`) | No | Local live-reload preview server with `--editor-sync` and optional `sorane-typeset` PDF export (`GET /<token>/export.pdf`). |
| `lsp` (`sorane-lsp`) | No | Language Server Protocol binary providing diagnostics, requirement/policy references, and quick-fixes. |
| `typst-preview` | No | Native I/O-disabled Typst SVG compilation (explicit font list via `SORANE_TYPST_FONTS`). |
| `wasm` (`wasm-fences`) | No | Compiles the `@sorane/mark` WebAssembly bridge for browser and edge runtimes. |

### Rust Library Quick Example

```rust
use sorane_mark::{LintOptions, LintProfile, RenderOptions, lint, render, sarif_log};

fn render_and_lint(source: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let render_opts = RenderOptions::default();
    let rendered = render(source, &render_opts)?;

    let mut lint_opts = LintOptions::default();
    lint_opts.profile = Some(LintProfile::GovAccessible);
    let report = lint(source, &render_opts, &lint_opts)?;
    let sarif = serde_json::to_string_pretty(&sarif_log(&report, "chapter.md"))?;
    Ok((rendered.html, sarif))
}
```

## 7.2 `@sorane/mark` WebAssembly Loader and `<sorane-mark>` Web Component

### ESM Wasm Loader (`loader.d.mts`)

`@sorane/mark` exposes full rendering, theming, specification extraction, legal export, and JSON Schema helpers in JavaScript and TypeScript:

| Function Group | Exported Functions (`loader.d.mts`) |
| --- | --- |
| **Rendering & Themes** | `renderJson`, `renderThemedJson`, `renderStandaloneHtml`, `fenceHtml`, `builtinThemeYaml`, `previewJson`, `fenceCapabilitiesJson`, `fenceCacheKey` |
| **Custom Fence Extensions** | `RenderExtensions` (`customFence?: (req: CustomFenceRequest) => string \| Promise<string>`, `cache?: FenceCache`) |
| **Analysis & Linting** | `analyzeJson`, `lintJson`, `detectLintProfile`, `sourceMapJson`, `selectBodyJson`, `resolveMarkdown`, `extractCriticMarkupJson` |
| **Specification & Law** | `extractSpecsJson`, `buildSpecGraphJson`, `verifyDecisionTablesJson`, `diffSpecsJson`, `checkTraceabilityJson`, `exportLawXml`, `diffLawsToAmendmentYaml` |
| **AI & Publishing Exports** | `chunksJson`, `exportAiMarkdownJson`, `generateLlmsTxt`, `generateWebpubManifestJson`, `exportTypst`, `exportXml2rfcV3`, `splitSlidesJson`, `parseSlideDeckJson` |
| **Schemas & Catalogs** | `jsonSchemaJson("config" \| "options" \| "lint" \| "spec-suite")`, `fenceCatalogMarkdown`, `lintRulesMarkdown` |

### `<sorane-mark>` Web Component (`element.d.mts`)

Register the custom element with `defineSoraneMarkElement` to render themed Sorane Markdown declaratively in any HTML application:

```ts
import { defineSoraneMarkElement } from "@sorane/mark/element";

defineSoraneMarkElement("sorane-mark");

const el = document.querySelector("sorane-mark");
if (el) {
  el.theme = "auto"; // "auto" | "light" | "dark"
  el.highlight = true;
  el.sectionize = true;
  el.footnotes = "endnotes"; // or "inline-paged"
  el.markdown = "# Live Preview\n\nRendered via `@sorane/mark` WebAssembly.";
  await el.render();
}
```

`SoraneMarkElement` exposes typed properties `markdown`, `options`, `theme`, `themeYaml`, `themeTokens` (`{ format: "css" | "dtcg", source: string }`), `highlight`, `allowSafeHtml`, `sectionize`, `footnotes`, `targets`, `preserveSpeakerNotes`, `extensions`, and read-only `document`.

## 7.3 `sorane-typeset` (`v{{typeset_version}}`) Deterministic PDF and EPUB 3.3

`sorane-typeset` parses HTML5, CSS Paged Media / GCPM, Presentation MathML, and W3C / Vivliostyle [[term:webpub]] bundles directly into deterministic PDF or EPUB 3.3 bytes—with zero implicit system font scanning in library builds and byte-identical output across native and `wasm32-unknown-unknown`.

### Supported Print, Archival, and Ebook Standards

- **PDF Standards (`--pdf-standard`)**: `pdf-a2b`, `pdf-a3b` (with `--attach` `/AF` associated files), `pdf-a4` (PDF 2.0), `pdf-x4` (commercial prepress CMYK `GTS_PDFX` output intents, `/TrimBox`/`/BleedBox`, crop & registration marks), `pdf-ua1` (Tagged PDF `/StructTreeRoot`, monotonic headings, `/Lang`, `Artifact` tagging), `pdf-a2b-ua1`, and `pdf-a3b-ua1`.
- **CSS Paged Media & Japanese Typography**: `@page` (`:first`, `:left`, `:right`, `:blank`, named pages), 16 margin boxes, `string-set`/`string()`, `position: running()`, `@counter-style`, `target-counter()`, `target-text()`, `leader()`, multi-pass convergence, `float: footnote` & outer-margin `float: sidenote`, vertical writing (`vertical-rl` / `vertical-lr`), JLREQ kinsoku & yakumono compression, OpenType `vert`/`ruby`/Format 14 [[term:ivs]], 2-tier `<rtc>` ruby, and pure-Rust 2D OpenType `MATH`.
- **EPUB 3.3**: Deterministic OCF ZIP writer, XHTML5 serialization, deduplicated binary image extraction, OPF 3.3 + `nav.xhtml` + EPUB 2 `toc.ncx`, popup footnotes, and Japanese vertical-rl styling (requires no font files and audited against W3C `EPUBCheck`).

### Rust Library Cookbook (PDF + EPUB 3.3)

```rust
use sorane_typeset::{
    epub::{EpubOptions, EpubWritingMode, render_html_to_epub},
    font::{FontBundle, FontRole},
    pdf::PdfOptions,
    render_html_to_pdf,
};

fn build_pdf_and_epub(
    html: &str,
    latin_ttf: Vec<u8>,
    cjk_ttc: Vec<u8>,
) -> Result<(Vec<u8>, Vec<u8>), Box<dyn std::error::Error>> {
    let mut fonts = FontBundle::new();
    fonts.add_font(FontRole::Regular, latin_ttf, 0)?;
    fonts.add_font(FontRole::CjkFallback, cjk_ttc, 0)?;

    let (_fragment_tree, pdf_bytes) = render_html_to_pdf(html, &[], &fonts, &PdfOptions::default())?;

    let mut epub_opts = EpubOptions::default();
    epub_opts.writing_mode = EpubWritingMode::VerticalRl;
    let epub_bytes = render_html_to_epub(html, &[], &epub_opts)?;
    Ok((pdf_bytes, epub_bytes))
}
```

### CLI Quick Reference (`--features cli`)

```sh
# Deterministic PDF/A-3b + PDF/UA-1 from a WebPub directory with explicit fonts and glyph audit
sorane-typeset --webpub \
  --font-regular /path/to/NotoSans-Regular.ttf \
  --font-cjk /path/to/NotoSansCJK-Regular.ttc:0 \
  --highlight \
  --strict-layout \
  --fail-on-missing-glyphs \
  --pdf-standard pdf-a3b-ua1 \
  --attach dist/spec-ir.json:application/json:"Specification IR" \
  -o dist/book.pdf dist/webpub

# Commercial prepress PDF/X-4 with explicit CMYK ICC output intent
sorane-typeset --auto-fonts --pdf-standard pdf-x4 \
  --cmyk-profile FOGRA39.icc --output-intent-name "FOGRA39" \
  -o prepress.pdf document.html

# Reflowable Japanese vertical-rl EPUB 3.3 (no fonts required)
sorane-typeset novel.md --writing-mode vertical-rl --lang ja --cover cover.png -o novel.epub
```

For browser and edge runtimes, `@sorane/typeset` ships both `full` (`svg` + `hyphenation`) and `compact` (`--no-default-features --features wasm`) Wasm bundles exposing `addFont`, `addNamedFont`, `renderHtmlToPdf`, `renderWebPubToPdf`, `renderHtmlToEpub`, and `renderWebPubToEpub`.
