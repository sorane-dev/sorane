---
type: faq
profile: sorane-okf/0.3
title: セキュリティガイドライン：脆弱性対応・サプライチェーン・ガバナンス・付録A/B
id: faq-sorane-sec-gl-ops
category: security-guideline
keywords: ["SORANE-SEC-GL", "脆弱性修正", "MTTR", "FEEL", "Sigma", "SLSA", "SBOM", "CSAF", "VEX", "security.txt", "RACI", "Waiver", "例外承認", "EU CRA", "OSCAL", "付録B", "パラメータシート", "X-Wing", "ML-KEM", "ML-DSA", "SLH-DSA", "TLS 1.3"]
updated: "2026-12-31"
stale_after: "2027-06-30"
generated:
  by: ai:sorane-faq-curator
  at: "2026-12-31T05:30:00Z"
verified:
  by: human:sorane-maintainers
  at: "2026-12-31T05:30:00Z"
digitalSourceType: "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"
aiDisclosureNote: "SORANE-SEC-GL（docs/security/chapters/05, 07, 09, appendix-a, appendix-b）を一次根拠として AI が作成したドラフトです。メンテナによる内容確認と verified 付与の後に公開します。"
sources:
  - resource: docs/security/chapters/05-ai-agile-remediation.md
    title: SORANE-SEC-GL 第5章 AI 駆動の俊敏な脆弱性修正とマシン速度インシデント対応
  - resource: docs/security/chapters/07-supply-chain-security.md
    title: SORANE-SEC-GL 第7章 ソフトウェアサプライチェーン保全
  - resource: docs/security/chapters/09-governance-conformance-and-references.md
    title: SORANE-SEC-GL 第9章 ガバナンス・納品成果物・守るべき基準一覧・参考文献
  - resource: docs/security/chapters/appendix-a-standards-and-comparison.md
    title: SORANE-SEC-GL 付録 A 国内外標準・類似ガイドライン比較および適合マトリクス
  - resource: docs/security/chapters/appendix-b-parameter-sheet.md
    title: SORANE-SEC-GL 付録 B 技術パラメータシート（現行推奨プロファイル 2026.12）
---

## AI 駆動の俊敏な脆弱性修正ランブック（6 ステップ・4 重検証ゲート・MTTR 目標）とは？ {#remediation}

3 時間未満で完了し得る自律型攻撃に対抗するため、6 ステップの防御ループを運用します。①Sigma ルール・OSV・ファジングによる振る舞い検知、②FEEL 決定表（`DT-VULN-TRIAGE`）での自動トリアージと暫定封じ込め（WAF 遮断・トークン即時失効）、③隔離 Git ワークスペース（TTL 1800 秒）上での最小差分パッチと回帰テスト生成、④4 重自動検証ゲート（再現 PoC・回帰テスト＋ファズ全通過／静的解析・ビルド確認／依存脆弱性監査＋SBOM・CBOM ドリフト検査／文書・XML 監査）、⑤人間メンテナによる Passkey 承認とトークン即時破棄、⑥SLSA Build L3 リリース・CSAF 2.0 VEX 公開・30 分間監視と逸脱時即時ロールバック、です。MTTR 目標は Critical **60 分**・High **24 時間**とし、DS-221 に整合した定期・リリース前脆弱性診断と再診断も必須とします。

## ソフトウェアサプライチェーン保全（SLSA v1.1 Build L3・SBOM/VEX・Viewer 検証）の要件は？ {#supply-chain}

ビルドジョブの信頼境界外にある独立 Observer ワークフロー（`slsa-attester`）から **SLSA v1.1 Build Level 3**（in-toto Statement v1）のビルド来歴へ署名し、あわせて ML-DSA-87 耐量子リリース署名と SHA-384 チェックサムを付与します。CI 依存アクションは 40 桁コミット SHA で固定し最小権限で実行、`--locked` ビルドとライセンス境界遮断を強制します。リリースには CycloneDX 1.6 の SBOM / CBOM を添付し、脆弱性判明時は 72 時間以内に OSV 1.6.0 および OASIS CSAF 2.0 VEX を発行します。Web ビューア配布時は Viewer Attestation と SHA-384 SRI の事前検証ゲートを通過させ、DS-202 に整合して IaC 静的検査・CI Egress 制限・本番 PII のテスト持ち込み禁止を実施し、脆弱性受付窓口は RFC 9116 `security.txt` で公開します。

## セキュリティガバナンス（RACI・4 周期監査/訓練・例外承認 Waiver）の運用ルールは？ {#governance}

責任分掌は RACI（Security Lead / Maintainer / Release Approver / Service Owner / Downstream Consumer / AI Remediation Agent）で明文化し、AI は隔離フォークでのパッチ生成のみを担い本流マージと Passkey 承認は人間が行います。運用は 4 周期サイクルで回し、①**全 PR / リリース**（SARIF・IaC・Fuzz・SBOM/CBOM・SLSA L3）、②**四半期点検**（情報資産棚卸し・全権限再認証・Dead API 7 暦日以内撤去・CA/LOTL 照合）、③**半期訓練**（42 分 AI 修正訓練・暗号学的消去訓練・緊急暗号切替訓練）、④**年次監査・改訂**（クリーン復旧 RTO 訓練・脆弱性診断・付録 A/B 改訂）を実施します。例外承認（Waiver）は代替統制と MFA 署名を必須とし最長 **90 暦日**に制限します。DS-200 / DS-201 に整合した工程ゲートを通じ、設計図書・BOM 証跡を保全します。

## 国内外標準（DS シリーズ・NIST・OSCAL）との対応と EU CRA の報告期限は？ {#standards}

付録 A では、デジタル庁 DS シリーズ（DS-200/201/202/210/211/220/221/222/310/511/512/920）、NIST（SP 800-218/218A/63-4/53 Rev.5/207・CSF 2.0・FIPS 203/204/205）、CISA / UK NCSC Secure by Design、OWASP ASVS / Agentic Top 10、BSI TR-02102-1、SLSA v1.1、CRYPTREC を横断マッピングし、統制カタログを NIST **OSCAL 1.1.2** で機械可読化しています。**EU Cyber Resilience Act（CRA: Reg. 2024/2847）** は ENISA SRP での義務報告が **2026-09-11** に稼働開始しており、全製品全面適用・CE 適合必須は **2027-12-11** です。Art. 14 の報告期限は①早期警戒（認知から **24 時間以内**）、②脆弱性通知（認知から **72 時間以内**）、③最終報告（パッチ提供から **14 日以内**）の 3 段階です。

## 付録 B（技術パラメータシート 2026.12）の推奨暗号・証明書・トークン TTL 基準値は？ {#parameters}

現行プロファイル `pqc-hybrid-2026.12` の推奨値は次の通りです。通信は **TLS 1.3** 必須（`X25519MLKEM768` / `SecP256r1MLKEM768` 優先）と HSTS `preload`、E2EE・鍵交換 KEM は **`X-Wing`**（`ML-KEM-768 + X25519 + SHA3-256`）または **`ML-KEM-1024`**（古典単独 KEM 廃止期限 **2031-12-31**）、電子・リリース署名は **`ML-DSA-65` / `ML-DSA-87`**（バックアップ **`SLH-DSA-SHAKE-256f`**、古典単独署名廃止期限 **2035-12-31**）、共通鍵 AEAD は `AES-256-GCM` / `ChaCha20-Poly1305` / `Camellia-256-GCM`、ハッシュ / SRI は **`SHA-384` 以上**です。公開サーバ証明書は 47 日以下指向（現行上限 90 日、CT/CAA 必須）、トークン TTL はアクセストークン **15 分**・CI OIDC **30 分**・AI 隔離フォーク **1800 秒**・JIT 特権昇格最大 **4 時間**（アイドル **15 分**）、監査ログは WORM で **3 年**保存します。
