---
type: faq
profile: sorane-okf/0.3
title: セキュリティガイドライン（SORANE-SEC-GL）
id: faq-sorane-sec-gl
category: security-guideline
keywords: ["SORANE-SEC-GL", "データ最小化", "TLP", "暗号シュレッディング", "暗号学的消去", "Agentic AI", "OWASP", "ASI01", "ASI10", "MCP", "HNDL", "TNFL", "Crypto-Agility", "暗号アジリティー", "ハイブリッド暗号", "CBOM"]
updated: "2026-12-30"
stale_after: "2027-06-30"
generated:
  by: ai:sorane-faq-curator
  at: "2026-12-30T05:30:00Z"
verified:
  by: human:sorane-maintainers
  at: "2026-12-30T05:30:00Z"
digitalSourceType: "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"
aiDisclosureNote: "SORANE-SEC-GL（docs/security/chapters/）を一次根拠として AI が作成したドラフトです。メンテナによる内容確認と verified 付与の後に公開します。"
sources:
  - resource: docs/security/chapters/02-data-management-and-minimization.md
    title: SORANE-SEC-GL 第2章 データ管理・最小化・分類・保存期限
  - resource: docs/security/chapters/06-agentic-ai-security.md
    title: SORANE-SEC-GL 第6章 AI セキュリティと自律エージェント統治
  - resource: docs/security/chapters/08-pqc-and-crypto-agility.md
    title: SORANE-SEC-GL 第8章 暗号アジリティーと耐量子移行原則
---

## SORANE-SEC-GL のデータ最小化・分類（TLP 2.0）・暗号学的消去の方針は？ {#minimization}

データ最小化は、①非収集優先（端末内 Wasm 等で完結）、②目的限定・スキーマ厳格化、③既定での揮発・短命化（TTL 設定）、④識別子分離・仮名化、⑤非信頼基盤上の平文ゼロ、の 5 原則を適用します。機密区分は `PUBLIC`（`TLP:CLEAR`）・`INTERNAL`（`TLP:GREEN`）・`CONFIDENTIAL`（`TLP:AMBER` / `AMBER+STRICT`）・`RESTRICTED`（`TLP:RED`）の 4 段階で機械可読ラベルを付与し、本番・AI/RAG 投入ゲートでは未分類を既定で `CONFIDENTIAL` 相当とします。保存期限到来や削除要求時には、データ単位の DEK を破棄する暗号学的消去（Crypto-Shredding）と非 PII の消去証跡記録で復元不能性を担保します。

## Agentic AI（OWASP ASI01〜ASI10）や MCP ツールのセキュリティ統治はどう設計しますか？ {#agentic}

OWASP Top 10 for Agentic Applications（`ASI01`〜`ASI10`）、NIST SP 800-218A（AI SSDF）、デジタル庁 DS-920 に準拠し、非信頼文書は非実行 IR として命令チャネルから分離します。すべての MCP ツールには `readOnlyHint`・`destructiveHint` と厳格な JSON Schema を定義し、破壊的・外部送信ツールは AuthZEN / Rego の明示的認可を必須とします。AI モデル・エージェント・評価データセットは CycloneDX 1.6 AI BOM へ登録し、短命トークン・隔離フォーク・異常時即時失効（Kill-on-Anomaly）を併用した上で、AI による自己承認を禁止し人間承認者（Passkey 必須）による確認を要求します。

## PQC（耐量子暗号）における HNDL・TNFL 対策と暗号アジリティーの原則は？ {#crypto-agility}

現在傍受した暗号文を将来復号する HNDL（機密性・鍵交換）はハイブリッド耐量子方式への移行を最優先とし、署名偽造の TNFL（真正性・署名）は長期署名タイムスタンプ・鍵ローテーション・多数学基盤バックアップで段階移行します。設計は①プロファイル ID 抽象化（アルゴリズム名・OID のハードコード禁止）、②ハイブリッド優先・ダウングレード拒否・同一エンベロープ内での古典単独 KEM との併存ラップ禁止、③多数学基盤（Algorithmic Diversity）、④署名整合性検証と PKI 信頼検証の分離、の 4 原則に従い、具体パラメータは付録 B と CycloneDX 1.6 CBOM の 3 段階サンセット運用で管理します。
