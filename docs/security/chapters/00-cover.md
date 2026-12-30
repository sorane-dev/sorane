---
title: 表紙・文書管理
lang: ja
toc: false
---

:::page cover

`{{doc_id}}` ｜ **`{{doc_status}}`** ｜ **`{{doc_classification}}`**

# AI駆動型セキュア設計・開発ガイドライン

**AI-Driven Secure-by-Design Architecture & Engineering Guidelines**

:::lead
クラウド・エッジ・クライアント完結型システムを対象に、データ最小化・ゼロトラスト・セキュア開発・AI 活用による俊敏な脆弱性対応・サプライチェーン保全・暗号アジリティーを体系化した設計・開発ガイドライン
:::

## 文書管理情報（Document Control）

| 項目 | 内容 |
| --- | --- |
| 文書識別子 | `{{doc_id}}` |
| 版数 | **{{doc_version}}** |
| ステータス | **{{doc_status}}**（正式承認前は全ページに `DRAFT` 透かしを表示） |
| 規範性の位置づけ | Sorane プロジェクト内部規範: **Normative（規範基準）** ／ 外部公開・参考利用: **Informative（参考ガイドライン）** |
| 情報分類・共有範囲ラベル | **{{doc_classification}}**（FIRST TLP 2.0 準拠） |
| ビルド日時（JST） | `{{build_timestamp_jst}}` |
| ビルド日時（UTC） | `{{build_timestamp_utc}}` |
| ソースリビジョン | `{{build_commit}}` |
| 所管・策定 | {{doc_owner}} |
| 適用範囲 | Web・クラウド・エッジおよびクライアント完結型ソフトウェア基盤全般の企画・調達・設計・実装・運用・廃棄 |

## 改訂履歴・版数管理（Revision History）

| 版 | 日付 | 状態 | 主な改訂内容 |
| --- | --- | --- | --- |
| `{{doc_revision}}` | {{build_date_jst}} | {{doc_status}} | 初版ドラフト（公表前レビュー版） |

:::informative[版数管理・取扱い区分（{{doc_classification}}）]
- **版数管理ポリシー**: 初期公表版を `0.1.0` とし、以降はセマンティックバージョニング（`MAJOR.MINOR.PATCH`）で管理する。ビルドごとに日時（JST/UTC）と Git 短縮コミット SHA を表紙・フッターへ自動刻印し、`DRAFT` 版は審査・意見募集用の暫定版として全ページに透かしを表示する。
- **取扱い区分**: 本公開ドラフトは制限なく共有・再配布できる（FIRST `TLP:CLEAR`）。各組織へ導入する際は、自組織の情報資産台帳・機密区分ラベル・保存期限規定へマッピングした上で参照すること。
:::

:::
