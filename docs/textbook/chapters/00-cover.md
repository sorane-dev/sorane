---
title: 表紙・書誌情報
lang: ja
toc: false
---

:::page cover

`{{doc_id}}` ｜ **`{{doc_status}}`** ｜ **`{{doc_classification}}`**

# AI駆動型セキュア設計・開発の教科書

**AI-Driven Secure-by-Design Architecture & Engineering Textbook**

:::lead
AI は間違える。それでも、適切な規約と決定的検証器による「答え合わせ」を組み合わせれば、従来以上に堅牢なシステムを設計・実装できる。本書は `SORANE-SEC-GL` の思想をベースに、現代のセキュアシステム開発における「なぜそう設計するのか」「どう実装し検証するのか」を解説する Living Textbook です。
:::

## 書誌・版管理情報（Document Control）

| 項目 | 内容 |
| --- | --- |
| 文書識別子 | `{{doc_id}}` |
| 版数 | **{{doc_version}}**（全8章＋付録A〜C：チェックリスト・演習解答・即戦力テンプレート） |
| ステータス | **{{doc_status}}**（Living Textbook：章単位で継続公開・改訂・PDF ビルド） |
| 位置づけ | **Informative（教育・設計参考書）** — 規範要件の正本は [`SORANE-SEC-GL`]({{sec_gl_url}}) / [`SORANE-ARCH`]({{arch_url}}) / [`SORANE-CODE`]({{code_url}}) |
| 情報分類・共有範囲 | **{{doc_classification}}**（FIRST TLP 2.0 準拠） |
| 主対象読者 | 開発事業者のアーキテクト・テックリード（基礎補足コラムにより学生・初学者の通読にも対応） |
| ビルド日時（JST） | `{{build_timestamp_jst}}` |
| ビルド日時（UTC） | `{{build_timestamp_utc}}` |
| ソースリビジョン | `{{build_commit}}` |
| 編纂 | {{doc_owner}} |

## 改訂履歴（Revision History）

| 版 | 日付 | 状態 | 主な改訂内容 |
| --- | --- | --- | --- |
| `{{doc_revision}}` | {{build_date_jst}} | {{doc_status}} | v1.0.0 完全版（付録 B 全章演習解答、付録 C 即戦力テンプレート、表紙・バッジ組版最適化） |
| `0.1–0.3` | 2026-12-31 | LIVING | Wave 1–3 段階公開（第 0〜8 章、FEEL 決定表形式検証、付録 A 30 項目チェックリスト） |

:::informative[Living Textbook について（{{doc_classification}}）]
- **継続更新ポリシー**: 本書は全章の完成を待たず、実務で即座に必要な章から順次公開・改訂する Living Textbook として運用します。改訂のたびに `sorane-typeset` により WebPub HTML・PDF/A-3b + PDF/UA-1・EPUB 3.3・`llms-full.txt` を決定論的にビルドし、表紙およびフッターにビルド日時と Git コミット SHA を自動刻印します。
- **規範文書との棲み分け**: 具体的な暗号アルゴリズム・鍵長・TLS プロファイル・トークン TTL などの変化の速いパラメータは [`SORANE-SEC-GL` 付録 B（技術パラメータシート）]({{sec_gl_url}}) を正本とし、本書では陳腐化しにくい設計原理・トレードオフ・検証パターンに集中します。
:::

:::
