---
title: 奥付・書誌情報
lang: ja
toc: false
---

# 奥付・書誌情報

## 書誌・版管理情報（Document Control）

| 項目 | 内容 |
| --- | --- |
| 文書識別子 | `{{doc_id}}` |
| 版数 | **{{doc_version}}**（全 4 部・序章＋11 章＋付録 A〜C：v2.0.0 全章 O'Reilly 準拠書き下し完全版） |
| 判型 | **A5 判（148mm × 210mm）** |
| ステータス | **{{doc_status}}**（Living Textbook） |
| 位置づけ | **Informative（教育・設計参考書）** — 規範要件の正本は [`SORANE-SEC-GL`]({{sec_gl_url}}) / [`SORANE-ARCH`]({{arch_url}}) / [`SORANE-CODE`]({{code_url}}) |
| 情報分類・共有範囲 | **{{doc_classification}}**（FIRST TLP 2.0 準拠） |
| 主対象読者 | 開発事業者のアーキテクト・テックリード（学生・初学者の通読にも対応） |
| ビルド日時（JST） | `{{build_timestamp_jst}}` |
| ビルド日時（UTC） | `{{build_timestamp_utc}}` |
| ソースリビジョン | `{{build_commit}}` |
| 編纂 | {{doc_owner}} |
| 公開 URL | https://sorane.dev/books/security/ |

## 改訂履歴（Revision History）

| 版 | 日付 | 状態 | 主な改訂内容 |
| --- | --- | --- | --- |
| `{{doc_revision}}` | {{build_date_jst}} | {{doc_status}} | **v2.0.0 全面改訂 完全版（Batch 4）**：第 IV 部（第 10 章 観測性・WORM 監査ログ・Sigma 検知・自動ロールバック・マシン速度修復・FEEL・Kill Switch・不変バックアップ・CRA/VEX、第 11 章 総合ケーススタディ・ADR 実例・国内外基準対応マップ）、付録 A（8 フェーズ 40 項目マスターチェックリスト）、付録 B（B.11 演習 10.1 解答追加）を完成 |
| `2.0.0-beta.4` | 2027-01-01 | LIVING | **v2.0 全面改訂（Batch 3）**：第 III 部（第 8 章 ソフトウェアサプライチェーン防衛・再現可能ビルド・SLSA L3・SBOM/CBOM/VEX・耐量子署名、第 9 章 AI 駆動開発統治とプロダクト Agentic AI 防御の明確分離・Prompt Injection/RAG・OWASP ASI01–10・最小権限 MCP/ツールポイズニング・A2A）を全面書き下し |
| `2.0.0-beta.3` | 2027-01-01 | LIVING | **v2.0 全面改訂（Batch 2）**：第 II 部（第 5 章 Web/API/インジェクション・CORS/CSRF/XSS・Rust 型安全、第 6 章 現代暗号 AEAD/KDF/CSPRNG と PQC アジリティ、第 7 章 検証ピラミッド・ファジング・プロパティテスト・契約テスト・ゼロバイパス DI・AI テスト弱体化検出）を全面書き下し |
| `2.0.0-beta.2` | 2027-01-01 | LIVING | 第 I 部（第 1〜4 章、特に第 3 章 3.1 節「万能 Bearer トークンに化けるまで」）の冒頭事故シナリオを、現場で起きがちな段階的判断の積み重ねとして自然に追体験できる物語へ推敲 |
| `2.0.0-beta.1` | 2027-01-01 | LIVING | **v2.0 全面改訂（Batch 1）**：全 4 部・序章＋11 章構成へ再編。序章・第 1〜4 章（特に第 3 章「トークンハンドリングと万能 Bearer トークンの罠」・新設第 4 章「クラウド・ネットワーク境界・実行隔離・シークレット管理」）を O'Reilly 準拠の書き下し本文へ大幅拡充 |
| `1.1.0` | 2026-12-31 | LIVING | **A5 判書籍レイアウト（O'Reilly スタイル）へ刷新**。表紙と奥付を分離、各ページ黒帯を削除し可読性を向上 |
| `1.0.1` | 2026-12-31 | LIVING | 表紙・第 0 章の導入を「PoC / Vibe Coding から本番運用へ越える閉ループプロセス」へ改訂 |
| `1.0.0` | 2026-12-31 | LIVING | 完全版（全 8 章＋付録 A〜C、FEEL 決定表形式検証、組版最適化） |
| `0.1–0.3` | 2026-12-31 | LIVING | Wave 1–3 段階公開 |

:::informative[Living Textbook について（{{doc_classification}}）]
- **継続更新ポリシー**: 本書は実務や教育現場のフィードバックに合わせて継続改訂する Living Textbook として運用します。改訂のたびに `sorane-typeset` により WebPub HTML・PDF/A-3b + PDF/UA-1・EPUB 3.3・`llms-full.txt` を決定論的にビルドし、奥付およびフッターにビルド日時と Git コミット SHA を自動刻印します。
- **規範文書との棲み分け**: 具体的な暗号アルゴリズム・鍵長・TLS プロファイル・トークン TTL などの変化の速いパラメータは [`SORANE-SEC-GL` 付録 B（技術パラメータシート）]({{sec_gl_url}}) を正本とし、本書では陳腐化しにくい設計原理・トレードオフ・検証パターンに集中します。
:::
