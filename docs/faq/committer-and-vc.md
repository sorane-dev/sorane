---
type: faq
profile: sorane-okf/0.3
title: Contributor VC とコミッタ署名鍵登録
id: faq-sorane-committer
category: committer
keywords: ["Contributor", "VC", "コミッタ", "committer", "SSH", "署名鍵", "公開鍵", "ML-DSA-87"]
related_procedure_ids: ["sorane-committer-key-v1"]
updated: "2026-12-30"
stale_after: "2027-06-30"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T00:00:00Z"
sources:
  - resource: docs/adr/0003-okfc-procedure-portal-and-ai-faq-pipeline.md
    title: ADR-0003 OKFC 手続きポータル連携・AI FAQ 調製パイプライン
  - resource: docs/architecture.md
    title: 横断アーキテクチャ設計書
---

## Contributor 証明書（VC）にはどんな情報が含まれますか？ {#vc}

発行される `sorane-contributor-v1` VC には GitHub ハンドルと承認ロール等の最小クレームのみが含まれます。本人確認で提出した実名・生年月日は `membership_officer` 専用鍵で隔離され、VC には転記されません。

## コミッタ権限やリリース署名鍵を登録するには？ {#keys}

取得済みの Contributor 証明書（VC）をウォレットから添付し、`sorane-committer-key-v1` 手続きで SSH / ML-DSA-87 / `did:jwk` の公開鍵登録を申請します。秘密鍵を送信する必要はありません。
