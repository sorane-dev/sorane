---
type: faq
profile: sorane-okf/0.3
title: ライセンス方針とガバナンス
id: faq-sorane-governance
category: governance
keywords: ["ライセンス", "MIT", "Apache", "ADR", "Phase 1B", "ガバナンス"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: README.md
    title: sorane README
  - resource: docs/adr/0001-ecosystem-boundaries-and-docs-separation.md
    title: ADR-0001 エコシステム境界と docs 分離方針
  - resource: docs/adr/0002-phase1b-gov-and-trust-migration.md
    title: ADR-0002 Phase 1B 移管設計
---

## ライセンス方針と docs 分離ルールは？ {#license}

`sorane-dev/sorane` をはじめ中核リポジトリは `MIT OR Apache-2.0` のデュアルライセンスです。上流 `ibis-office` 由来の `docs` とは ADR-0001 でライセンス境界と依存境界を明確に分離しており、コア機能は `docs` 非依存で動作します。

## ADR と Phase 1B 移行方針を教えてください {#adr}

横断的な設計決定は `docs/adr/` の ADR（Architecture Decision Record）を正本として管理します。Phase 1B（ADR-0002）では公的文書・トラスト処理を `crates/sorane-gov` および `sorane-trust` 側へ集約し、`docs` 側を薄いアダプタへ移行します。
