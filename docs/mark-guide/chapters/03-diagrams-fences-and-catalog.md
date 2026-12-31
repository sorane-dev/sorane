---
title: Chapter 3. Diagrams, Charts, Specification Fences & Complete Catalog
description: Practical authoring guide to bare direct fences versus opt-in preview and diagram fences, shared fence attributes, live D2, Mermaid, Chart, and specification fence examples, and the complete auto-generated fence catalog.
lang: en
author: Sorane Engineering Working Group
date: "2026-12-31"
status: draft
---

# Chapter 3. Diagrams, Charts, Specification Fences & Complete Catalog

:::lead
`sorane-mark` ships 169 canonical fenced-block renderers (239 recognized language names and aliases) compiled directly in pure Rust—covering diagrams, statistical charts, maps, grammars, security/compliance artifacts, infrastructure configs, legal provisions, and structured data previews without external browser runtimes or network calls.
:::

## 3.1 Bare (Direct) vs. Opt-In `preview` / `diagram` Fences

Fenced code blocks follow two activation rules so ordinary documentation code listings never unexpectedly transform into visual previews:

- **Bare (direct) fences** render immediately from their language tag alone because the language itself uniquely implies a visual diagram, chart, or structured specification block (for example, `d2`, `mermaid`, `chart`, `geojson`, `openapi`, `decision-table`, `traceability`, `bilingual`, `policy`, `vpat`).
- **Opt-in `preview` (or `diagram`) fences** remain ordinary syntax-highlighted code blocks unless the fence info string includes `preview` (or `diagram` where a graphical view is explicitly requested). For example:
  - ```` ```yaml ```` renders as syntax-highlighted YAML code, whereas ```` ```yaml preview ```` renders an interactive/tabular structured data preview.
  - ```` ```regex ```` stays a literal regular expression snippet, whereas ```` ```regex preview ```` renders a theme-styled railroad SVG diagram.
  - ```` ```k8s preview ```` renders a Kubernetes manifest audit table, and ```` ```k8s preview layout=diagram ```` renders a pure-Rust SVG topology diagram.
  - ```` ```openapi diagram ````, ```` ```sql-ddl diagram ````, ```` ```json-schema diagram ````, ```` ```json diagram ````, and ```` ```markdown diagram ```` opt into SVG ER/class/mindmap views instead of HTML tables or code.

### Determinism, Safety & Secret Masking Defaults

- **Pure-Rust, offline execution**: Built-in renderers make zero network requests and read zero external files. XML-based renderers (`akoma-ntoso`, `egov-law`, `bpmn`, `gpx`, `rss`, `atom`, `sitemap`, `xml`) disable DTD processing and XXE expansion.
- **Bounded budgets**: Structured previews enforce size and structural ceilings (for example, 1 MiB source / 2 MiB rendered HTML / 32 nesting levels / 1,000 table cells; 256 KiB / 6,000 lines for SBOM/SARIF; 2 MiB / 20,000 positions for GeoJSON/TopoJSON). Malformed inputs degrade safely to escaped source code with an `invalid_fence` or `invalid_structured_preview` diagnostic.
- **Transparent canvases**: Diagrams, charts, maps, and unauthored browser mockups default to transparent canvases so they adapt seamlessly to light, dark, and print themes (`qr` keeps an opaque white quiet zone unless `transparent=light|dark` is set).
- **Automatic secret masking**: Infrastructure, telemetry, credential, and configuration previews (`tfplan`, `k8s`, `har`, `http-exchange`, `dotenv`, `ini`, `properties`, `dockerfile`, `systemd`, `wireguard`, `github-actions`, `gitlab-ci`, `docker-compose`, `x509`) automatically mask detected secrets and private keys unless `mask=false` is explicitly supplied.

## 3.2 Shared Fence Attributes

Place space-separated key-value attributes on the opening fence info line after the language name (and `preview`/`diagram` token when required). Quote values containing spaces.

| Attribute | Supported Values | Purpose |
| --- | --- | --- |
| `alt="..."` | Descriptive plain text | Accessible `<img alt>` / SVG description (mandatory under `gov-accessible` for visual fences) |
| `caption="..."` | Plain text | Visible `<figcaption>` rendered below diagrams, charts, maps, and figures |
| `title="..."` | Plain text | Custom heading or table caption for specification, config, and structured data previews |
| `layout=` | `table`, `tree`, `source`, `json`, `diagram`, `svg`, `provision`, `parallel` | Selects presentation layout (exact supported values vary per fence; most specs default to `table`) |
| `source=` | `full`, `none` | `source=full` appends a collapsible original source `<details>` disclosure; `source=none` hides default grammar source |
| `mask=` | `true` (default), `false` | Controls automatic redaction of detected secrets/tokens/private keys in config and telemetry previews |
| Domain filters | `operation=`, `tag=`, `table=`, `rule=`, `service=`, `kind=`, `namespace=`, `status=`, `article=`, `host=`, `agent=`, `from=`/`to=`, `timezone=` | Narrows large specifications, schemas, schedules, and infrastructure manifests to specific items |

## 3.3 Practical Live Examples

The blocks below are rendered live during the build of `{{guide_id}}` using `sorane-render` with the active [[term:dads]] theme.

### D2 Architecture Diagram

```d2 alt="Layered Sorane publishing flow from Markdown source through sorane-mark and sorane-typeset to WebPub HTML, PDF/A-3b+UA-1, EPUB 3.3, SARIF, and llms.txt" caption="Figure 3.1 Single-Source Multi-Output Pipeline (D2)"
direction: right

src: "Markdown Source\n(spec-suite.toml +\nchapters/*.md)"
mark: "sorane-mark\nParser, Linter,\n169 Fences, IR"
html: "WebPub HTML +\nspec-ir.json +\nllms-full.txt"
sarif: "SARIF 2.1.0\n(gov-accessible)"
typeset: "sorane-typeset\nCSS Paged Media"
pdf: "PDF/A-3b + UA-1\n& EPUB 3.3"

src -> mark
mark -> html
mark -> sarif
html -> typeset
typeset -> pdf
```

### Mermaid Workflow Diagram

```mermaid alt="Flowchart showing Markdown fence classification into bare direct fences, opt-in preview fences, and standard syntax-highlighted code blocks" caption="Figure 3.2 Fence Activation Decision Flow (Mermaid)"
flowchart LR
  A["Fenced Code Block"] --> B{"Bare Spec/Diagram?"}
  B -->|Yes| C["Render Directly"]
  B -->|No| D{"Has preview/diagram?"}
  D -->|Yes| E["Render Opt-In Preview"]
  D -->|No| F["Syntax-Highlighted Code"]
```

### Statistical Chart (`chart`)

`chart` supports 25+ visualization families (`column`, `bar`, `line`, `area`, `pie`, `doughnut`, `radar`, `scatter`, `histogram`, `heatmap`, `boxplot`, `waterfall`, `funnel`, `sankey`, `treemap`, `sunburst`, `gauge`, `bullet`, `candlestick`, `gantt`, `timeline`, `calendar`, `stat`, `chord`, `tree`, `graph`, `polar`, `parallel`, `theme-river`, and `wordcloud`) from compact YAML or CSV payloads.

```chart alt="Horizontal bar chart comparing approximate canonical fence counts across major sorane-mark renderer modules: specifications, diagrams, core, terminals, maps, grammars, rdf, references, calendars, canvases, plantuml, and browser-mockups" caption="Figure 3.3 Illustrative Fence Distribution Across Split Wasm Modules"
type: bar
title: Representative Canonical Fences by Functional Area
unit: " fences"
categories:
  - Specifications & Security
  - Diagrams & Charts
  - Core & Structured Data
  - Grammars, Maps & RDF
series:
  - Canonical entries: [108, 30, 17, 14]
```

### Security & API Specification Fences (`csp preview`, `json-schema`)

Opt-in security previews perform deterministic static audits alongside structured tables, while bare specification fences such as `json-schema`, `openapi`, `sql-ddl`, and `vpat` render schema documentation directly:

```csp preview title="Recommended Strict-CSP Header Audit"
Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'
```

```json-schema title="Publication Options Schema Excerpt"
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "required": ["audience", "manual_profile"],
  "properties": {
    "audience": {
      "type": "string",
      "enum": ["external", "internal"],
      "description": "Pinned publication visibility edition."
    },
    "manual_profile": {
      "type": "string",
      "enum": ["student", "instructor"],
      "description": "Pinned training manual profile."
    },
    "heading_ids": {
      "type": "string",
      "enum": ["sites", "docs"],
      "description": "Heading slug algorithm profile."
    }
  }
}
```

For Japanese official XML formats (e-Gov, e-Tax, eLTAX, MynaPortal/FHIR, JP PINT, ISO 20022/ZEDI, JMA/L-Alert, JPO, CALS/EC) and pure-Rust XSLT 1.0 rendering, register the companion `XmlFenceRenderer` from the [Sorane XML Repository](https://github.com/sorane-dev/xml).

<!-- BEGIN AUTO-GENERATED FENCES -->

## Supported Fenced Blocks

- Canonical fence entries: **169**
- Total recognized language names (including aliases): **239**

| Canonical | Aliases | Activation | Module |
| --- | --- | --- | --- |
| `a2a-card` | `agent-card` | `preview` required | `specifications` |
| `abnf` | — | `preview` required | `grammars` |
| `adr` | — | direct | `specifications` |
| `aibom` | `ml-bom` | `preview` required | `specifications` |
| `akoma-ntoso` | `akn` | `preview` required | `specifications` |
| `algorithm` | — | direct | `specifications` |
| `amendment` | `law-diff` | direct | `specifications` |
| `annotated-image` | `callout-image` | direct | `core` |
| `ansi` | — | `preview` required | `terminals` |
| `api` | `http` | direct | `specifications` |
| `arazzo` | — | `preview` required | `specifications` |
| `arch` | — | direct | `specifications` |
| `ascii-art` | `aasvg` | direct | `diagrams` |
| `asciicast` | — | `preview` required | `terminals` |
| `asyncapi` | — | direct | `specifications` |
| `atom` | — | `preview` required | `specifications` |
| `aws-iam` | `iam-policy` | `preview` required | `specifications` |
| `bibtex` | — | `preview` required | `references` |
| `bilingual` | `parallel-text` | direct | `specifications` |
| `bitfield` | — | direct | `diagrams` |
| `bpmn` | `bpmn-yaml` | direct | `diagrams` |
| `browser` | `window` | direct | `browser-mockups` |
| `c4` | — | direct | `diagrams` |
| `cargo-metadata` | — | direct | `diagrams` |
| `cddl` | — | `preview` required | `specifications` |
| `cedar` | — | `preview` required | `specifications` |
| `chart` | — | direct | `diagrams` |
| `cloudevents` | `cloudevent` | `preview` required | `specifications` |
| `compat-matrix` | `feature-matrix` | direct | `specifications` |
| `conformance` | `ics`, `pics` | direct | `specifications` |
| `cose` | `cwt` | `preview` required | `specifications` |
| `cron` | `crontab` | `preview` required | `specifications` |
| `csaf` | `csaf-vex` | `preview` required | `specifications` |
| `csl-json` | — | `preview` required | `references` |
| `csp` | — | `preview` required | `specifications` |
| `csv` | — | direct | `core` |
| `csvw` | — | `preview` required | `specifications` |
| `cyclonedx` | — | `preview` required | `specifications` |
| `d2` | — | direct | `diagrams` |
| `dbml` | — | direct | `diagrams` |
| `dcat` | `dcat-ap` | direct | `specifications` |
| `decision-table` | — | direct | `specifications` |
| `did` | `did-doc` | `preview` required | `specifications` |
| `diff` | `patch` | `preview` required | `core` |
| `ditaa` | — | direct | `diagrams` |
| `dmn` | — | direct | `specifications` |
| `dns` | `zonefile` | `preview` required | `specifications` |
| `docker-compose` | — | `preview` required | `specifications` |
| `dockerfile` | `containerfile` | `preview` required | `specifications` |
| `dot` | `graphviz` | direct | `diagrams` |
| `dotenv` | `env` | `preview` required | `specifications` |
| `dpia` | `pia` | direct | `specifications` |
| `ebnf` | — | `preview` required | `grammars` |
| `egov-law` | — | `preview` required | `specifications` |
| `era-timeline` | `policy-timeline` | direct | `core` |
| `error-codes` | `diagnostics` | direct | `specifications` |
| `filetree` | — | direct | `diagrams` |
| `finding` | `vuln` | direct | `specifications` |
| `form-spec` | `application-form` | direct | `specifications` |
| `fw-rule` | `network-matrix` | direct | `specifications` |
| `geojson` | — | direct | `maps` |
| `gherkin` | — | direct | `specifications` |
| `github-actions` | — | `preview` required | `specifications` |
| `gitlab-ci` | — | `preview` required | `specifications` |
| `glyph-table` | `ivs-map` | direct | `specifications` |
| `go-mod-graph` | — | direct | `diagrams` |
| `gpx` | — | `preview` required | `maps` |
| `graphql` | — | direct / `preview` | `diagrams` |
| `har` | — | `preview` required | `specifications` |
| `http-exchange` | — | `preview` required | `specifications` |
| `iam-matrix` | — | direct | `specifications` |
| `iana` | — | direct | `specifications` |
| `icalendar` | — | `preview` required | `calendars` |
| `incident` | `postmortem` | direct | `specifications` |
| `ini` | — | `preview` required | `specifications` |
| `itu-header` | — | direct | `specifications` |
| `json` | — | `preview` / `diagram` | `core / diagrams` |
| `json-ld` | `jsonld` | `preview` required | `specifications` |
| `json-merge-patch` | — | `preview` required | `specifications` |
| `json-mindmap` | — | direct | `diagrams` |
| `json-patch` | — | `preview` required | `specifications` |
| `json-schema` | — | direct / `diagram` | `specifications` |
| `jsoncanvas` | — | direct | `canvases` |
| `jsonl` | `ndjson` | `preview` required | `core` |
| `jwks` | — | `preview` required | `specifications` |
| `jwt` | — | `preview` required | `specifications` |
| `k8s` | `kubernetes` | `preview` required | `specifications` |
| `law-provision` | — | `preview` required | `specifications` |
| `limits` | `security-budgets` | direct | `specifications` |
| `link` | `url` | direct | `core` |
| `markdown` | `md` | `diagram` required | `diagrams` |
| `markdown-outline` | — | direct | `diagrams` |
| `mcp-tools` | `mcp` | `preview` required | `specifications` |
| `mermaid` | — | direct | `diagrams` |
| `nginx` | — | `preview` required | `specifications` |
| `ntriples` | — | `preview` required | `rdf` |
| `ocds` | `open-contracting` | direct | `specifications` |
| `openapi` | — | direct / `diagram` | `specifications` |
| `openapi-overlay` | — | `preview` required | `specifications` |
| `openmetrics` | — | `preview` required | `specifications` |
| `openrpc` | — | `preview` required | `specifications` |
| `openslo` | — | `preview` required | `specifications` |
| `oscal` | — | `preview` required | `specifications` |
| `osv` | — | `preview` required | `specifications` |
| `otel-collector` | — | `preview` required | `specifications` |
| `otel-trace` | — | `preview` required | `diagrams` |
| `package-lock` | — | direct | `diagrams` |
| `packet` | — | direct | `diagrams` |
| `plantuml` | `puml` | direct | `plantuml` |
| `policy` | — | direct | `core` |
| `policy-list` | — | direct | `core` |
| `policy-refs` | — | direct | `core` |
| `prom-rules` | `prometheus-rules` | `preview` required | `specifications` |
| `prometheus` | — | `preview` required | `specifications` |
| `prompt` | — | direct | `core` |
| `properties` | — | `preview` required | `specifications` |
| `protobuf` | `proto` | direct | `diagrams` |
| `qr` | `qrcode` | direct | `core` |
| `raci` | — | direct | `specifications` |
| `references` | `normative-refs` | direct | `specifications` |
| `regex` | — | `preview` required | `grammars` |
| `rego` | `opa` | `preview` required | `specifications` |
| `rev-history` | `revision-history` | direct | `specifications` |
| `rfc-diagram` | — | direct | `diagrams` |
| `roadmap` | `gantt` | direct | `specifications` |
| `robots` | `robots-txt` | `preview` required | `specifications` |
| `rss` | — | `preview` required | `specifications` |
| `sarif` | — | `preview` required | `specifications` |
| `sd-jwt` | — | `preview` required | `specifications` |
| `security-txt` | `security.txt` | `preview` required | `specifications` |
| `sheet` | `overview-sheet`, `policy-sheet` | direct | `core` |
| `sigma` | — | `preview` required | `specifications` |
| `sitemap` | — | `preview` required | `specifications` |
| `slo` | `sla` | direct | `specifications` |
| `slsa` | `in-toto`, `intoto` | `preview` required | `specifications` |
| `spdx` | — | `preview` required | `specifications` |
| `sql-ddl` | — | direct / `diagram` | `specifications` |
| `srt` | — | `preview` required | `core` |
| `ssh-config` | — | `preview` required | `specifications` |
| `state-table` | — | direct | `specifications` |
| `stix` | — | `preview` required | `specifications` |
| `stride` | `threat-model` | direct | `specifications` |
| `structurizr` | — | direct | `diagrams` |
| `svg` | — | direct | `core` |
| `svgbob` | — | direct | `diagrams` |
| `systemd` | `systemd-unit` | `preview` required | `specifications` |
| `table-schema` | — | `preview` required | `specifications` |
| `terms` | `glossary` | direct | `specifications` |
| `test-vectors` | — | direct | `specifications` |
| `tfplan` | `terraform-plan` | `preview` required | `specifications` |
| `toml` | — | `preview` required | `core` |
| `topojson` | — | direct | `maps` |
| `trace-waterfall` | — | direct | `diagrams` |
| `traceability` | — | direct | `specifications` |
| `tree` | — | direct | `diagrams` |
| `tsv` | `tab` | direct | `core` |
| `turtle` | `ttl` | `preview` required | `rdf` |
| `typst` | — | `preview` required | `core` |
| `ui-spec` | `screen-spec` | direct | `specifications` |
| `vc` | `verifiable-credential` | `preview` required | `specifications` |
| `vex` | — | `preview` required | `specifications` |
| `vpat` | `acr` | direct | `specifications` |
| `vtt` | `webvtt` | `preview` required | `core` |
| `wavedrom` | — | direct | `diagrams` |
| `wireguard` | `wg` | `preview` required | `specifications` |
| `word-bibliography` | — | direct | `core` |
| `x509` | `pem`, `csr` | `preview` required | `specifications` |
| `xml` | — | `preview` required | `core` |
| `yaml` | `yml` | `preview` required | `core` |

<!-- END AUTO-GENERATED FENCES -->
