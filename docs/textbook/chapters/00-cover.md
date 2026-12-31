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
生成 AI を使えば、動く PoC を数時間で作れる時代になりました。しかし、**Vibe Coding で作ったデモを「本番で安全に運用し続けられるシステム」へ引き上げるまでには、深い溝があります。** 本書は `SORANE-SEC-GL` の思想をベースに、LLM 任せにせず「規約と決定的検証器の閉ループ」という**プロセス**で堅牢なシステムをつくる設計・実装・運用の教科書です。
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
| `{{doc_revision}}` | {{build_date_jst}} | {{doc_status}} | 表紙・第 0 章の導入を「PoC / Vibe Coding から本番運用へ越える閉ループプロセス」へ改訂 |
| `1.0.0` | 2026-12-31 | LIVING | 完全版（全 8 章＋付録 A〜C、FEEL 決定表形式検証、組版最適化） |
| `0.1–0.3` | 2026-12-31 | LIVING | Wave 1–3 段階公開 |

:::informative[Living Textbook について（{{doc_classification}}）]
- **継続更新ポリシー**: 本書は全章の完成を待たず、実務で即座に必要な章から順次公開・改訂する Living Textbook として運用します。改訂のたびに `sorane-typeset` により WebPub HTML・PDF/A-3b + PDF/UA-1・EPUB 3.3・`llms-full.txt` を決定論的にビルドし、表紙およびフッターにビルド日時と Git コミット SHA を自動刻印します。
- **規範文書との棲み分け**: 具体的な暗号アルゴリズム・鍵長・TLS プロファイル・トークン TTL などの変化の速いパラメータは [`SORANE-SEC-GL` 付録 B（技術パラメータシート）]({{sec_gl_url}}) を正本とし、本書では陳腐化しにくい設計原理・トレードオフ・検証パターンに集中します。
:::

:::
