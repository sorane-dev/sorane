---
type: faq
profile: sorane-okf/0.3
title: OKFC パイプラインと AI FAQ 調製
id: faq-sorane-okfc
category: pipeline
keywords: ["OKFC", "SQLite", "FTS5", "再ビルド", "Cron", "AI", "faq_lint", "faq_eval", "faq_propose", "faq_diff_sources"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md
    title: ADR-0003 OKFC 手続きポータル連携・AI FAQ 調製パイプライン
---

## OKFC コンテナと定期再ビルドの責任分界は？ {#pipeline}

`sorane-dev/sites` が OKF 正本（`faq` / `procedure` / `portal`）から未署名 OKFC Schema 1（`sorane.content_sha256` 付与）と `data/faq.json` を生成し、`sorane-dev/send` が独立ステップで主催者 `did:jwk` による `COSE_Sign1` 署名を付与します。`sorane-dev/okfc` は Schema 1 の読取と FTS5 検索を担います。

## AI による FAQ 調製はどのように安全に行いますか？ {#curation}

`sorane faq` CLI / `sorane-mcp` が `faq_diff_sources`（陳腐化・未カバー検知）・`faq_lint`（出典・リンク・PII・AI 開示・長さ検証）・`faq_eval`（検索命中率と範囲外フォールバック評価）・`faq_propose`（`verified: null` のまま隔離提案を作成）の 4 ツールを提供します。人間が `verified` を付与しない限り本番へは公開されません。
