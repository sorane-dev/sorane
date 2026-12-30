---
type: faq
profile: sorane-okf/0.3
title: Sorane Project 概要とリポジトリ構成
id: faq-sorane-overview
category: overview
keywords: ["sorane", "概要", "アーキテクチャ", "リポジトリ", "docs", "4層"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: README.md
    title: sorane README
  - resource: docs/architecture.md
    title: 横断アーキテクチャ設計書
  - resource: docs/adr/0001-ecosystem-boundaries-and-docs-separation.md
    title: ADR-0001 エコシステム境界と docs 分離方針
---

## Sorane Project とは何ですか？ {#project}

`docs`（soraneDocs）に依存せず単独で完結する AI ネイティブ文書・トラスト環境を構築するオープンソースプロジェクトです。Git 管理の Markdown・OKF・Lawtext・構造化フォームを一次ソースに、決定的な PDF/A・EPUB 3.3・Strict-CSP Web・署名検証・E2E 暗号化配送までを一貫統合します。

## リポジトリ構成（4 層・17 リポジトリ）はどうなっていますか？ {#repos}

L0（`okfc`・`mark`・`pdf`・`trust`・`xml` などのコアライブラリ）、L1（`sites`・`send` などの実行サービスと UI）、L2（横断 ADR・統一 Rust CLI・Sans-IO MCP サーバを収める `sorane`）および周辺ツール群の 4 層で責務を明確に分離しています。`sorane-dev/docs` からは ADR-0001 に基づき境界を分離しています。
