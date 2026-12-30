---
type: faq
profile: sorane-okf/0.3
title: セキュリティ設計と PQC
id: faq-sorane-security
category: security
keywords: ["セキュリティ", "CSP", "unsafe", "PQC", "ML-DSA", "暗号", "supply-chain"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/architecture.md
    title: 横断アーキテクチャ設計書
  - resource: docs/adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md
    title: ADR-0003 OKFC 手続きポータル連携・AI FAQ 調製パイプライン
  - resource: .github/workflows/ci.yml
    title: sorane workspace CI
---

## セキュアコーディングと Strict CSP の原則は？ {#csp}

Rust ワークスペースでは `#![forbid(unsafe_code)]` と `unwrap` / `expect` 禁止（テスト除外）、`cargo clippy -D warnings`・`cargo doc -D warnings`・`--locked` を CI で必須としています。Web UI は Strict CSP・インラインスタイル禁止・`innerHTML` 禁止・鍵隔離（SSG 側に秘密鍵を渡さない）を不変条件とします。

## PQC ハイブリッド暗号とサプライチェーン検証はどう扱いますか？ {#pqc}

署名・暗号配送層は耐量子暗号（ML-DSA-87 など）および `COSE_Sign1`・`did:jwk` を前提に設計されています。外部配布物や `.okfc`・`data/faq.json` は SHA-256 ダイジェストを署名内にピン留めし、1 バイトでも不一致があれば fail-closed で読み込みを拒否します。
