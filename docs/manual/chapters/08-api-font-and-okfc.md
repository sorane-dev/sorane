---
title: Chapter 8. Page-Specific WOFF2 Font Subsetting and OKFC Knowledge Containers (sorane-font & sorane-okfc)
description: Developer reference for sorane-font v0.1.0 ruby and IVS WOFF2 font subsetting and sorane-okfc v0.1.0 read-only SQLite FTS5 OKFC knowledge container reader and CLI.
lang: en
author: sorane-dev
date: "2026-12-30"
status: living
---

# Chapter 8. Page-Specific WOFF2 Font Subsetting and OKFC Knowledge Containers (`sorane-font` & `sorane-okfc`)

:::lead
`sorane-font` (`v{{font_version}}`) minimizes CJK webfont payload sizes while preserving ruby annotations and Unicode [[term:ivs]] sequences; `sorane-okfc` (`v{{okfc_version}}`) opens, inspects, and searches portable SQLite + FTS5 [[term:okfc]] knowledge bundles safely in read-only defensive mode.
:::

## 8.1 `sorane-font` (`v{{font_version}}`): Ruby & IVS WOFF2 Subsetting

- **Repository**: [sorane-dev/font]({{org_url}}/font)
- **Rust API Documentation**: [sorane-font on docs.rs](https://docs.rs/sorane-font)
- **License**: `MIT OR Apache-2.0` · **Engines**: Fontations `skera` subsetter + `ttf2woff2` encoder

`sorane-font` extracts every visible character and Unicode variation sequence (`U+180B..=U+180D`, `U+180F`, `U+FE00..=U+FE0F`, `U+E0100..=U+E01EF`) from rendered HTML (including `<title>` and `<ruby>`/`<rt>` text while skipping `<script>`, `<style>`, `<template>`, `<noscript>`, and `[hidden]` elements), verifies that the OpenType subset preserved every mapped character and Format 14 variation sequence prior to compression, and encodes a compact WOFF2 file with a matching `@font-face` rule.

### `sorane-font` CLI Quick Reference

```sh
cargo install sorane-font --locked

# Generate a page-specific WOFF2 subset and print @font-face CSS to stdout
sorane-font \
  --font NotoSansCJKjp-Regular.otf \
  --html dist/index.html \
  --family "Page Sans" \
  --url "/assets/fonts/index.woff2" \
  --output dist/assets/fonts/index.woff2 > dist/assets/fonts/index.css

# Declare a variable font weight range (e.g., Bunsen Mincho 300..=700)
sorane-font \
  --font BunsenMincho-VF.ttf \
  --html dist/notice.html \
  --family "Bunsen Page" \
  --weight 300 --max-weight 700 \
  --output notice.woff2 > notice-font.css
```

### `sorane-font` Rust Library Cookbook

Add `sorane-font` with default features for HTML parsing (`Coverage::from_html`), or `default-features = false` for a lightweight plain-text build (`Coverage::add_text`):

```rust
use sorane_font::{Coverage, FontFace, subset_woff2};

fn subset_for_page(
    font_bytes: &[u8],
    rendered_html: &str,
    dynamic_ui_labels: &str,
) -> Result<(Vec<u8>, String), sorane_font::Error> {
    let mut coverage = Coverage::from_html(rendered_html);
    coverage.add_text(dynamic_ui_labels);

    let webfont = subset_woff2(font_bytes, &coverage)?;
    if !webfont.missing_variation_sequences.is_empty() {
        eprintln!(
            "Fallback needed for {} IVS pair(s)",
            webfont.missing_variation_sequences.len()
        );
    }

    let css = FontFace {
        family: "Page Sans",
        url: "/fonts/page.woff2",
        weight: 400..=400,
    }
    .to_css()?;

    Ok((webfont.woff2, css))
}
```

`subset_woff2` returns `Error::LostCharacter` or `Error::LostVariation` if subsetting ever drops a mapped codepoint or IVS variant, and reports unmapped codepoints in `WebFont::missing_characters` and `WebFont::missing_variation_sequences` so applications can configure explicit fallback chains.

## 8.2 `sorane-okfc` (`v{{okfc_version}}`): OKFC Container Reader & CLI

- **Repository**: [sorane-dev/okfc]({{org_url}}/okfc)
- **Rust API Documentation**: [sorane-okfc on docs.rs](https://docs.rs/sorane-okfc)
- **License**: `MIT OR Apache-2.0` · **Supported Schemas**: Schema 1 (`sorane-sites`) and Schema 2 (`Bunko`)

An `.okfc` file is a self-contained SQLite database packaging structured knowledge concepts, chunk records, source citations, verification attestations, and a pre-built FTS5 trigram full-text index. `Bundle::open` enforces three hardening invariants on untrusted `.okfc` files:

1. Opens exclusively with `SQLITE_OPEN_READ_ONLY` (never creates or mutates files).
2. Enables `SQLITE_DBCONFIG_DEFENSIVE = true` and disables `SQLITE_DBCONFIG_TRUSTED_SCHEMA = false`.
3. Validates the required schema tables (`okfc_meta`, `concepts`, `chunks`, `sources`, `verified`, virtual `concepts_fts`, and `struct_fields` for schema 2) before running queries.

### `sorane-okfc` CLI Quick Reference

All CLI commands emit JSON to standard output and exclude `deprecated` concepts unless `--include-deprecated` is passed:

```sh
cargo install sorane-okfc --locked

# Inspect container metadata and table counts
sorane-okfc inspect site.okfc

# Fetch one concept by exact identifier
sorane-okfc inspect site.okfc --concept faq/faq-sites

# Full-text FTS5 trigram search (queries require >= 3 Unicode characters per term)
sorane-okfc search site.okfc "PAdES" --limit 5
sorane-okfc search site.okfc "archive" --include-deprecated --limit 10
```

### `sorane-okfc` Rust Library Cookbook

Use `default-features = false` to embed the reader library without CLI dependencies (SQLite + FTS5 is bundled for native macOS, Linux, and Windows targets):

```rust
use sorane_okfc::{Bundle, SearchOptions};

fn query_knowledge_pack(path: &str, query: &str) -> Result<(), sorane_okfc::Error> {
    let bundle = Bundle::open(path)?;
    let info = bundle.inspect()?;
    println!(
        "OKFC schema v{}: {} concepts, {} sources, {} verifications",
        info.schema_version, info.concepts, info.sources, info.verifications
    );

    let hits = bundle.search(
        query,
        &SearchOptions {
            limit: 5,
            kind: Some("faq"),
            tag: None,
            include_deprecated: false,
        },
    )?;

    for hit in hits {
        println!("[{:.2}] {} — {}", hit.score, hit.id, hit.title.as_deref().unwrap_or("-"));
        if let Some(concept) = bundle.concept(&hit.id)? {
            println!("  source_hash={}", concept.source_hash);
        }
    }
    Ok(())
}
```

Note that `SearchOptions::limit` is strictly bounded to `1..=100` (`Error::InvalidLimit` otherwise), and lower BM25 `SearchHit::score` values indicate stronger relevance matches. To produce `.okfc` containers from Markdown/OKF repositories, use `npx @sorane/cli okfc pack` from `sorane-dev/sites` (Chapter 10).
