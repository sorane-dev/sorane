---
type: faq
profile: sorane-okf/0.3
title: Sorane Project 参加登録と本人確認
id: faq-sorane-onboarding
category: onboarding
keywords: ["参加", "オンボーディング", "マイナンバー", "個人番号", "GitHub", "OAuth", "PKCE", "本人確認"]
related_procedure_ids: ["sorane-contributor-onboarding-v1"]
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

## Sorane Project への参加登録の流れは？ {#flow}

`soraneSend` の案内窓口（`/app/guide/`）から、本人確認（最小属性のみ）と GitHub アカウント連携の確認を行い、E2EE 暗号化封筒で参加申請（`sorane-contributor-onboarding-v1`）を提出します。承認後、Contributor 証明書（VC）が発行されます。

## マイナンバーカードの個人番号（12桁）は収集しますか？ {#mynumber}

いいえ。OSS 参加には番号法上の利用目的がないため、12桁の個人番号は一切要求・収集しません。氏名・生年月日の最小属性のみを本人確認担当（`membership_officer`）鍵で暗号化して受け付け、公開情報や VC には実名を含めません。

## GitHub アカウントの所有確認はどう行いますか？ {#github}

チャット内の GitHub OAuth PKCE フローで所有確認を実施します。リレーはコード交換後にアクセストークンを即座に破棄し、短命な所有証明（`sorane.github.ownership.v1` / `idp_verified`）のみを返すため、アクセストークンはブラウザや主催者に保存・送信されません。
