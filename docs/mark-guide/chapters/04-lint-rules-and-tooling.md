---
title: Chapter 4. CLI, Configuration, Schemas, LSP, Preview, Wasm & Lint Rules
description: Complete tooling reference for sorane-render CLI, sorane-mark.toml configuration, JSON Schemas, sorane-lsp, sorane-preview, VS Code and Zed extensions, themes and @sorane/mark WebAssembly Web Component, and the auto-generated lint rules matrix.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-31"
status: draft
---

# Chapter 4. CLI, Configuration, Schemas, LSP, Preview, Wasm & Lint Rules

:::lead
The `sorane-mark` toolchain provides a single deterministic core across native command-line batch builds (`sorane-render`), editor intelligence (`sorane-lsp`), live browser preview with PDF export (`sorane-preview`), IDE extensions (VS Code and Zed), and split WebAssembly / Web Components (`@sorane/mark`).
:::

## 4.1 `sorane-render` CLI Reference

Install or invoke `sorane-render` from the `sorane-dev/mark` repository (`cargo install --locked --git https://github.com/sorane-dev/mark --bin sorane-render`). Pass `-` or omit the input file to read Markdown from `stdin`.

| Command Mode | Key Flags | Primary Output |
| --- | --- | --- |
| Fragment / JSON render | `[--json] [--options FILE] [--highlight] [--source-lines] [--theme auto\|light\|dark\|FILE]` | Rendered HTML fragment or structured `Document` JSON with diagnostics and fence inventory |
| Standalone HTML | `--standalone [--page-size SIZE] [--page-margin M] [--writing-mode horizontal\|vertical] [--typesetting-profile NAME] [--spread] [--title-page] [--inline-footnotes] [--sectionize] [--no-json-ld] [--no-print-link-urls]` | Complete `<!DOCTYPE html>` page with `BASE_CSS`, Schema.org JSON-LD, Dublin Core meta tags, and `@page` print CSS |
| Multi-chapter WebPub | `--vivliostyle` / `--webpub --out-dir DIR` | Chapter HTMLs, shared `@layer sorane-base` `sorane-mark.css`, `toc.html`, `publication.json`, `vivliostyle.config.js` |
| Spec Suite | `--spec-suite spec-suite.toml --out-dir DIR [--vars FILE]...` | Full WebPub bundle plus `spec-ir.json` (`sorane-mark/specs/v1`) and `llms.txt` |
| AI & RAG exports | `--ai-markdown`, `--llms-txt`, `--llms-full-txt`, `--md-mirrors`, `--chunks-json`, `--chunks-jsonl`, `--resolved-markdown` | Edition-filtered plain Markdown, `llms.txt` / `llms-full.txt`, section-aware RAG chunks, token estimates |
| Typst & xml2rfc | `--typst [--typst-paper PAPER]`, `--xml2rfc` | Pure-Rust `.typ` source or RFC 7991 `xml2rfc` v3 XML |
| Linting & auto-fix | `--lint`, `--lint-json`, `--lint-sarif`, `--lint-profile NAME`, `--lint-config FILE`, `--deny-warnings`, `--fix` | Human-readable diagnostics, JSON, or [[term:sarif]] logs; non-destructive fixes |
| Semantic spec tooling | `--extract-specs-json`, `--spec-graph-json\|mermaid\|svg`, `--verify-decisions-json`, `--check-traceability TARGETS.json`, `--diff\|--diff-markdown [--fail-on-breaking]` | Specification IR, dependency graphs, FEEL decision verification, traceability checks, breaking-change diff |
| Legislative XML | `--export-law-xml egov\|akoma-ntoso`, `--law-amendment BEFORE AFTER` | DTD-safe e-Gov Law XML, Akoma Ntoso 3.0 XML, and auto-generated `amendment` YAML |
| Introspection & schemas | `--fences-markdown`, `--lint-rules-markdown`, `--fences-json`, `--schema config\|options\|lint\|spec-suite` | Live fence catalog, lint matrix, batch fence rendering, and Draft 2020-12 JSON Schemas |

Batch directory invocations (`--out-dir DIR`) execute across worker threads (`--jobs N`), skip unchanged file writes, preload directory includes once, and reuse rendered fences via `--cache-dir DIR` (`DiskFenceCache`) keyed by a deterministic 128-bit SHA-256 digest of crate version, features, theme fingerprint, fence info, and source.

## 4.2 Project Configuration (`sorane-mark.toml`) & JSON Schemas

`sorane-render`, `sorane-preview`, and `sorane-lsp` automatically discover the nearest `sorane-mark.toml` (or `.sorane-mark.toml`) in ancestor directories—stopping safely at `.git`, home, temp, or Unix UID boundaries—unless `--no-config` or `--config FILE` is specified. All relative paths inside `sorane-mark.toml` stay confined to the config directory.

```toml
theme = "auto"
cache_dir = ".sorane-cache"
include_dir = "includes"
vars_files = ["vars/common.yaml"]

[options]
heading_ids = "docs"
highlight_code = true

[chunks]
max_chars = 1200
overlap_chars = 120
expand_structured_fences = true

[llms]
title = "Documentation"
summary = "Machine-readable guides and specifications."

[lint]
profile = "gov-accessible"

[lint.rules]
"broken-relative-link" = "error"

[profiles.slides.options]
targets = ["slides"]
preserve_speaker_notes = true
```

Activate named profiles via `--profile NAME` (for example, `--profile slides`). CLI flags always take precedence over config file defaults.

### Published JSON Schemas

Draft 2020-12 JSON Schemas are published under `{{schema_base_url}}/` and can be regenerated locally with `sorane-render --schema ...` for editor autocompletion and CI validation:

| Schema File | Canonical URI | CLI Export Command |
| --- | --- | --- |
| `sorane-mark.toml.schema.json` | `{{schema_base_url}}/sorane-mark.toml.schema.json` | `sorane-render --schema config` |
| `spec-suite.toml.schema.json` | `{{schema_base_url}}/spec-suite.toml.schema.json` | `sorane-render --schema spec-suite` |
| `options.schema.json` | `{{schema_base_url}}/options.schema.json` | `sorane-render --schema options` |
| `lint.schema.json` | `{{schema_base_url}}/lint.schema.json` | `sorane-render --schema lint` |

## 4.3 Language Server (`sorane-lsp`), Live Preview & Editor Extensions

### Language Server (`sorane-lsp`)

Built with `--features lsp`, `sorane-lsp` implements LSP 3.17 (UTF-16 positions, incremental `didChange`, live workspace overlays) and accepts `--config`, `--profile`, `--target`, `--vars`, `--include-dir`, `--options`, `--lint-config`, and `--lint-profile`.

- **Diagnostics & Quick Fixes**: Workspace-wide `publishDiagnostics` plus `textDocument/codeAction` (`quickfix` and `source.fixAll.soraneMark`) for `heading-level-skip`, `duplicate-heading`, `broken-fragment-link`, `unused-footnote`, `missing-image-alt`, `missing-diagram-alt`, `empty-link-text`, `draft-marker`, `potential-secret`, `rfc2119-boilerplate`, `iso-directives-verb`, and `rfc8174-lowercase`.
- **Navigation, Completion & Refactoring**: Context-aware `completion` (`#` headings, `@` / `@policy:` refs, `[[prefix:id]]` typed entities, `[[term:` glossary terms, `:::include` paths, `:::` directives, `[@` citations, `{{` variables, and fence languages/attributes), `definition`, `references`, cross-file `prepareRename`/`rename`, `documentSymbol`, `workspace/symbol`, `documentLink`, `foldingRange`, and `hover`.
- **Rich Editor Intelligence**: `inlayHint` (resolved variable values, `@policy:ID` titles, include titles), `textDocument/formatting` (idempotent front matter, ATX headings, fence attributes, Unicode-aligned pipe tables), `semanticTokens/full` (dimming inactive edition blocks via `deprecated`), `codeLens` (workspace reference counts and FEEL decision-table status), `workspace/executeCommand` (`sorane.fixAll`, `sorane.setProfile`, `sorane.verifyDecisions`, `sorane.specGraph`), and custom requests (`sorane/renderPreview`, `sorane/setProfile`, `sorane/listProfiles`, `sorane/specGraph`).

### Live Browser Preview (`sorane-preview`)

Built with `--features preview-server`, `sorane-preview --watch FILE` starts a loopback-only HTTP server with a random token URL and watches both the active document and its `:::include` dependencies every 500 ms without exposing neighboring host files.

- **Interactive controls**: Header switchers for Audience (`Default` / `External` / `Internal`), Target profiles, and Surface background (`Auto` / `Light` / `Dark` / `Grid`).
- **Editor synchronization & content negotiation**: Pass `--editor-sync` (or `--workspace DIR`) to enable confined `POST /sync` overlays and `GET /events` Server-Sent Events with `data-source-line` scroll sync. Requests sending `Accept: text/markdown` receive edition-filtered AI Markdown (`X-Markdown-Tokens`, `Vary: Accept`).
- **One-click PDF & Checked Public PDF export**: `GET /<token>/export.pdf` pipes the active snapshot through `sorane-typeset` (`--typeset-bin`, `--pdf-page-size`, `--pdf-writing-mode`, `--pdf-standard`, `--pdf-attach`, `--pdf-font-*`). Passing `--publication-checker scripts/check-publication.py --publication-policy public-policy.json` enables **Export checked public PDF**, enforcing external-edition lint and PDF structure checks before delivering bytes.

### VS Code and Zed Extensions

- **VS Code (`editors/vscode/`)**: Ships as `sorane-mark-<version>.vsix` with scroll-synced live Webview preview, SHA-256-verified `sorane-lsp` binary download from GitHub Releases, status-bar profile switcher, and TextMate syntax injection.
- **Zed (`editors/zed/`)**: Native Zed extension with automatic release binary download for `sorane-lsp`, plus `.zed/tasks.json` integration for `sorane-preview --watch --zed-file`.

## 4.4 Themes, Design Tokens, Split WebAssembly & `<sorane-mark>`

### Themes and Design Tokens

`Theme::from_yaml` maps color palettes, typography, spacing, and diagram palettes across Mermaid, charts, BPMN, maps, canvases, grammars, PlantUML, and `arazzo preview layout=diagram`.

- **Built-in presets**: `--theme light`, `--theme dark`, and `--theme auto` (dual light/dark CSS with `@media (prefers-color-scheme: dark)`, `[data-theme="dark"]`, and automatic `<picture><source media="(prefers-color-scheme: dark)">` switching for themed diagrams).
- **External design systems**: Pass `--theme-tokens-css FILE` for [[term:dads]] (`@digital-go-jp/design-tokens`), IBM Carbon (`--cds-*`), GOV.UK, or USWDS `:root` CSS variables, or `--theme-tokens-json FILE` for W3C DTCG JSON `{group.token}` aliases.

### `@sorane/mark` Split WebAssembly and `<sorane-mark>` Web Component

Build the ES module package with `wasm/build.sh dist/markup-wasm`. The split loader initializes `core` first, inspects required fence modules, and lazily fetches only needed modules (`diagrams`, `maps`, `calendars`, `canvases`, `rdf`, `terminals`, `references`, `grammars`, `plantuml`, `specifications`, `browser-mockups`) under [[term:strict-csp]].

```js
import { renderJson, renderThemedJson, lintJson } from "@sorane/mark/loader";

const doc = await renderJson(markdown, JSON.stringify({ audience: "external" }));
const lintReport = await lintJson(
  markdown,
  JSON.stringify({ audience: "external" }),
  JSON.stringify({ profile: "gov-accessible" }),
);
```

Import `@sorane/mark/element` to embed the Shadow DOM `<sorane-mark>` Web Component (`adoptedStyleSheets`, zero `unsafe-inline` styles):

```html
<sorane-mark theme="auto" audience="external" highlight sectionize>
  <script type="text/markdown">
# Live Shadow DOM Preview
Rendered deterministically with `@sorane/mark`.
  </script>
</sorane-mark>
```

Supported attributes include `value`, `audience`, `manual-profile`, `heading-ids`, `critic-markup`, `targets`, `preserve-speaker-notes`, `theme="auto|light|dark"`, `theme-yaml`, `highlight`, `allow-safe-html`, `sectionize`, and `footnotes`.

## 4.5 Domain Lint Profiles & Safe Auto-Fix

`sorane-render --lint` supports four built-in domain profiles (`LintProfile`, auto-detectable via `LintProfile::detect`) on top of the default core ruleset. Explicit `[lint.rules]` overrides in `sorane-mark.toml` or `--lint-config FILE` always take precedence.

| Profile (Aliases) | Intended Domain | Primary Enforcements |
| --- | --- | --- |
| `gov-accessible` (`gov`) | Government & accessible technical documentation | Escalates alt-text, link-text, empty-header, heading-skip, and fragment-link rules to `error`; activates `missing-h1`, `multiple-h1`, `missing-document-lang`, `bare-url-link`, `unlabeled-code-block`, `redundant-image-alt`, `non-descriptive-heading`, and `normative-ambiguity`. |
| `agent-skill` (`skill`) | `SKILL.md` agent instruction files | Enforces front matter `name` and `description`, warns over 500 lines (`skill-excessive-length`) or missing headings, and checks `potential-secret` regardless of `audience`. |
| `madr` (`adr`) | Architecture Decision Records | Enforces H1 title, valid `status` (`proposed`, `accepted`, `rejected`, `deprecated`, `superseded`), Context, Decision, and Consequences sections. |
| `standards` (`sdo`, `rfc`, `iso`) | IETF RFC & ISO technical specifications | Enforces ABNF/CDDL rule definitions, ISO 10241 terminology definitions and cycle checks, RFC 2119/8174 compliance, `informative-normative-keyword`, and `open-spec-issue`. |

Running `sorane-render --lint --fix docs/` applies safe, non-destructive edits (`heading-level-skip`, `duplicate-heading`, `broken-fragment-link`, `missing-image-alt`, and `missing-diagram-alt`). Multi-file and directory invocations additionally run cross-file workspace validation (`broken-relative-link`, `duplicate-policy-id`, `unresolved-policy-ref`, `unresolved-include`, and `circular-include`).

<!-- BEGIN AUTO-GENERATED LINT RULES -->

## Lint Rules and Profile Severities

- Registered lint rules: **48**

| Rule ID | Default | `gov-accessible` | `agent-skill` | `madr` | `standards` |
| --- | --- | --- | --- | --- | --- |
| `invalid-typesetting` | `error` | `error` | `error` | `error` | `error` |
| `heading-level-skip` | `warning` | `error` | `warning` | `warning` | `warning` |
| `duplicate-heading` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `broken-fragment-link` | `error` | `error` | `error` | `error` | `error` |
| `unused-footnote` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `render-diagnostic` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `missing-image-alt` | `warning` | `error` | `warning` | `warning` | `warning` |
| `missing-diagram-alt` | `warning` | `error` | `warning` | `warning` | `warning` |
| `empty-link-text` | `error` | `error` | `error` | `error` | `error` |
| `generic-link-text` | `info` | `error` | `info` | `info` | `info` |
| `empty-table-header` | `warning` | `error` | `warning` | `warning` | `warning` |
| `draft-marker` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `potential-secret` | `error` | `error` | `error` | `error` | `error` |
| `duplicate-policy-id` | `error` | `error` | `error` | `error` | `error` |
| `unresolved-policy-ref` | `error` | `error` | `error` | `error` | `error` |
| `unresolved-include` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `unresolved-variable` | off | off | off | off | off |
| `unresolved-clause-ref` | off | off | off | off | off |
| `ui-spec-crossref` | `warning` | `warning` | `warning` | `warning` | `warning` |
| `missing-h1` | off | `error` | off | off | off |
| `multiple-h1` | off | `warning` | off | off | off |
| `missing-document-lang` | off | `warning` | off | off | off |
| `bare-url-link` | off | `warning` | off | off | off |
| `unlabeled-code-block` | off | `warning` | off | off | off |
| `redundant-image-alt` | off | `warning` | off | off | off |
| `non-descriptive-heading` | off | `warning` | off | off | off |
| `missing-table-caption` | off | off | off | off | off |
| `normative-ambiguity` | off | `warning` | off | off | `warning` |
| `skill-missing-front-matter` | off | off | `error` | off | off |
| `skill-missing-name` | off | off | `error` | off | off |
| `skill-missing-description` | off | off | `error` | off | off |
| `skill-excessive-length` | off | off | `warning` | off | off |
| `skill-missing-heading` | off | off | `warning` | off | off |
| `madr-missing-h1` | off | off | off | `error` | off |
| `madr-missing-status` | off | off | off | `error` | off |
| `madr-invalid-status` | off | off | off | `warning` | off |
| `madr-missing-context` | off | off | off | `error` | off |
| `madr-missing-decision` | off | off | off | `error` | off |
| `madr-missing-consequences` | off | off | off | `warning` | off |
| `rfc2119-boilerplate` | off | off | off | off | `warning` |
| `rfc8174-lowercase` | off | off | off | off | `info` |
| `iso-directives-verb` | off | off | off | off | `warning` |
| `iso10241-missing-definition` | off | off | off | off | `error` |
| `iso10241-circular-term` | off | off | off | off | `error` |
| `abnf-undefined-rule` | off | off | off | off | `error` |
| `cddl-undefined-rule` | off | off | off | off | `error` |
| `informative-normative-keyword` | off | off | off | off | `warning` |
| `open-spec-issue` | off | off | off | off | `warning` |

<!-- END AUTO-GENERATED LINT RULES -->
