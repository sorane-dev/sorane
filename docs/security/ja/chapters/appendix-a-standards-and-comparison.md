---
title: 付録 A 国内外標準・類似ガイドライン比較および適合マトリクス
description: 類似ガイドラインとの比較、国内外最高水準フレームワーク（DS シリーズ・NIST・CISA・UK NCSC・EU CRA・BSI・OWASP・SLSA・CRYPTREC）対応表、OSCAL 1.1.2 統制カタログおよび適合マトリクスを収録する。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 付録 A 国内外標準・類似ガイドライン比較および適合マトリクス

本付録は、本編をコンパクトに保つため、国内外の類似ガイドラインとの比較および規制・フレームワークとの対応関係をまとめて収録する。

## A.1 類似ガイドラインとの比較

既存の国内外ガイドラインはそれぞれ強力な領域を持つ。本書は既存標準を置き換えるのではなく、設計・実装・検証・サプライチェーン・暗号移行・納品成果物を横断的に接続して補完する。

| ガイドライン / 規格 | 主な対象・強み | 本ガイドラインとの関係・補完ポイント |
| --- | --- | --- |
| **デジタル庁 DS-200 / DS-210 / DS-511** | 政府情報システム向けの企画〜運用工程ゲート、ゼロトラスト適用方針、本人確認（IAL/AAL/FAL） | 工程ゲートと本人確認枠組みを継承しつつ、実装レベルのトークン TTL・DPoP・AI 修正ループ・暗号アジリティー・納品成果物スキーマまで具体化 |
| **IPA「安全なウェブサイトの作り方」等** | Web アプリケーション脆弱性（SQLi・XSS・CSRF 等）の実装時チェックリスト | 個別脆弱性対策に加え、クライアント完結（Zero-Upload）・CDR・メモリ安全・Strict-CSP・AI 駆動検証を統合 |
| **NIST SP 800-218 (SSDF) / 218A / CSF 2.0** | セキュア開発プロセス（PO/PS/PW/RV）・生成 AI 開発・6 機能のサイバーレジリエンス | 抽象フレームワークを具体的な CI ゲート、FEEL 決定表、Sigma ルール、WORM ログ、リストア訓練へ落とし込み |
| **CISA / UK NCSC Secure by Design** | 製品提供者責務、既定の安全、フィッシング耐性 MFA、メモリ安全言語移行 | 設計原則を Rust `#![forbid(unsafe_code)]`・Sans-IO・Confidential Computing・マルチ CSP 対応表として具体化 |
| **OWASP ASVS / Agentic Top 10** | Web/API の詳細検証基準および自律エージェント特有の脅威分類（`ASI01–ASI10`） | MCP 最小権限・隔離ワークスペース・エディション適用後 RAG・AI BOM（ML-BOM）・DS-920 ZDR を統合 |
| **EU CRA / BSI TR-02102-1** | 段階的脆弱性報告義務（24h/72h/14d）、SBOM/VEX、PQC ハイブリッドと古典廃止期限 | 法的報告要件を実運用（CycloneDX 1.6・CSAF 2.0 VEX・SLSA v1.1・CBOM・付録 B パラメータシート）と直結 |

## A.2 国内外フレームワークとの対応表

| 地域 / 組織 | フレームワーク / 規制 | 本書が採用する中核要求 | 対応章・付録 |
| --- | --- | --- | --- |
| 米国 (NIST) | SP 800-218 (SSDF v1.1) / CSF 2.0 | PO・PS・PW・RV および Govern / Identify / Protect / Detect / Respond / Recover | 第3・4・5・7章 |
| 米国 (NIST) | SP 800-218A (AI SSDF) | モデル重み・学習/評価データ・プロンプト・推論境界の保全 | 第6章 |
| 米国 (CISA / Five Eyes) | Secure by Design / Memory Safety | 既定の安全、フィッシング耐性 MFA、メモリ安全言語への移行 | 第3・4章 |
| 米国 (NIST / NSA) | FIPS 203/204/205・CNSA 2.0・SP 800-88 | 耐量子暗号移行、暗号学的消去 | 第2・8章、付録 B |
| 英国 (NCSC / DSIT) | Secure by Design / AI Code of Practice / PQC Roadmap | 設計時脅威分析、{{ncsc_discovery_year}} 棚卸し・{{ncsc_high_priority_year}} 優先移行・{{ncsc_full_pqc_year}} 完了 | 第1・6・8章、付録 B |
| 欧州 (EU / ENISA) | Cyber Resilience Act (Reg. 2024/2847) | Annex I 必須要件、Art. 14 報告（{{cra_early_warning_hours}}h / {{cra_vuln_report_hours}}h / {{cra_final_report_days}}d）、[[term:sbom]] / [[term:vex]] | 第5・7章 |
| 欧州 (EU / ISO) | GDPR Art.5 / ISO/IEC 27701 | [[term:data-minimization]]・目的限定・保存期限・削除権対応 | 第2章 |
| 欧州 (BSI / ETSI) | BSI TR-02102-1 / eIDAS 2.0 | {{bsi_kem_sunset}} 古典鍵交換廃止・{{bsi_sig_sunset}} 古典署名廃止、ハイブリッド必須 | 第8章、付録 B |
| 国際 (OpenSSF / OWASP / FIRST) | [[term:slsa]] v1.1 / OWASP Agentic / TLP 2.0 | Build L3 独立来歴、`ASI01–ASI10`、共有範囲ラベル | 第2・6・7章 |
| 日本 (CRYPTREC / 関係機関) | CRYPTREC 暗号リスト・PQC 指針 / 自律型攻撃対策 | 政府推奨暗号・構造多様性、振る舞い検知、公的 CA 固定 | 第5・8章、付録 B |
| 日本 (デジタル庁) | DS-511 / DS-512（デジタルアイデンティティ） | 身元確認・当人認証・フェデレーションの 3 要素分離、リスクベース選定、偽造対策 | 第3章（`SEC-SYS-08`） |
| 日本 (デジタル庁) | DS-200 / DS-201 / DS-202 | 工程ゲート、ベースライン×事業被害リスク分析、CI/CD・IaC 統制 | 第1・7・9章 |
| 日本 (デジタル庁) | DS-210 / DS-211 / DS-220 / DS-221 / DS-222 | 端末健全性、[[term:crsa]]・[[term:asm-cspm]]、復旧訓練、脆弱性診断・再診断、WORM ログ | 第3・5章 |
| 日本 (デジタル庁) | DS-310 / DS-920 | クラウド責任共有・[[term:ismap]]・出口戦略、生成 AI 高リスク判定・学習不使用 | 第3・6章 |
| 米国 (NIST) | SP 800-63-4 / SP 800-53 Rev. 5 / SP 800-207 | [[term:ial-aal-fal]]、最小特権（AC-6）、職務分離（AC-5）、アカウント管理（AC-2）、ゼロトラスト | 第3・9章 |
| 国際 (IETF) | RFC 9700 (BCP 240) / RFC 9449 / 8705 / 8693 | PKCE 必須、Implicit/ROPC 禁止、送信者制限（[[term:dpop]] / mTLS）、トークン交換 | 第3章、付録 B |

## A.3 EU Cyber Resilience Act（CRA）施行スケジュールと報告手順

```chart alt="2024年12月のEU CRA発効から2026年9月の積極悪用脆弱性・インシデント義務報告開始、2027年12月の全面適用・CE適合評価必須へ至る段階的施行スケジュール図" caption="図 A.1 EU Cyber Resilience Act（CRA）段階的施行スケジュール"
type: gantt
title: EU CRA 段階的施行スケジュール（2024–2028）
tasks:
  - name: "CRA 発効・準備期間"
    start: "2024-12-10"
    end: "2026-09-10"
    category: "準備"
    progress: 1.0
  - name: "義務報告稼働 (24h/72h/14d)"
    start: "2026-09-11"
    end: "2027-12-10"
    category: "報告義務"
    progress: 0.35
  - name: "全製品全面適用・CE 適合必須"
    start: "2027-12-11"
    end: "2028-12-31"
    category: "全面適用"
    progress: 0.0
```

:::informative[EU Cyber Resilience Act（CRA）報告手順]
ENISA Single Reporting Platform（SRP）を用いた積極悪用脆弱性・重大インシデントの義務報告は **{{cra_srp_date}}** に稼働を開始しており、全デジタル要素製品への完全適用および CE 適合要求は **{{cra_full_date}}** を期限とする。Art. 14 に基づく報告は 3 段階で管理する：
1. **早期警戒（Early Warning）**: 認知から **{{cra_early_warning_hours}} 時間以内** に悪用の有無・越境影響の見込みを提出する。
2. **脆弱性通知（Vulnerability Notification）**: 認知から **{{cra_vuln_report_hours}} 時間以内** に影響バージョン・CVSS 評価・暫定緩和策・VEX 草案を提出する。
3. **最終報告（Final Report）**: パッチ提供から **{{cra_final_report_days}} 日以内** に根本原因・是正措置・再発防止策を提出する。
:::

## A.4 統制ドメイン成熟度レーダーチャート

```chart alt="米英欧および AI・サプライチェーン・PQC 6 領域における現行設計カバー率と目標水準のレーダーチャート" caption="図 A.2 国際最高水準 6 領域に対する設計カバー率"
type: radar
title: 国際基準 6 領域カバー率（%）
categories: ["US SSDF/CISA", "UK NCSC", "EU CRA/GDPR", "AI/Agentic", "Supply Chain", "PQC/Agility"]
series:
  - 現行設計 (2026.12): [90, 88, 89, 85, 92, 90]
  - 目標水準 (2027.12): [98, 95, 97, 95, 98, 97]
```

## A.5 NIST OSCAL 1.1.2 統制カタログ

```oscal preview
{
  "catalog": {
    "uuid": "5e7c9f2a-1b4d-4c8e-9a2b-3c4d5e6f7a8b",
    "metadata": {
      "title": "SORANE-SEC-GL Integrated Security Control Catalog",
      "last-modified": "2026-12-30T00:00:00Z",
      "version": "0.1.0-draft",
      "oscal-version": "1.1.2"
    },
    "controls": [
      {
        "id": "sec-data-01",
        "title": "データ最小化・情報資産棚卸し・TLP ラベル・暗号学的消去",
        "params": [{ "id": "sec-data-01_p1", "label": "棚卸し周期: 四半期ごと" }]
      },
      {
        "id": "sec-sbd-01",
        "title": "メモリ安全言語と Sans-IO 分離",
        "params": [{ "id": "sec-sbd-01_p1", "label": "Rust 例: #![forbid(unsafe_code)]" }]
      },
      {
        "id": "sec-cra-01",
        "title": "積極悪用脆弱性の 24 時間早期警戒および 72 時間報告 (EU CRA SRP)",
        "params": [{ "id": "sec-cra-01_p1", "label": "目標報告時間: 24h / 72h / 14d" }]
      },
      {
        "id": "sec-ai-01",
        "title": "AI 生成パッチの隔離ワークスペース実行・検証ゲート・Passkey 人間承認",
        "params": [{ "id": "sec-ai-01_p1", "label": "トークン上限 TTL: 付録 B 参照" }]
      },
      {
        "id": "sec-slsa-01",
        "title": "SLSA v1.1 Build L3 独立 Observer 署名と CycloneDX 1.6 SBOM/CBOM",
        "params": [{ "id": "sec-slsa-01_p1", "label": "署名方式: 付録 B 参照" }]
      },
      {
        "id": "sec-pqc-01",
        "title": "ハイブリッド耐量子暗号アジリティーと CBOM ドリフト検査",
        "params": [{ "id": "sec-pqc-01_p1", "label": "移行期限・アルゴリズム: 付録 B 参照" }]
      },
      {
        "id": "sec-iam-01",
        "title": "DS-511/800-63-4 準拠の本人確認・RFC 9700/DPoP トークン統制・ZSP/JIT 最小特権",
        "params": [{ "id": "sec-iam-01_p1", "label": "TTL・水準: 付録 B 参照" }]
      },
      {
        "id": "sec-ops-01",
        "title": "DS-211/220/221/222 準拠の監査ログ WORM・脆弱性診断・CRSA・復旧訓練",
        "params": [{ "id": "sec-ops-01_p1", "label": "診断・復旧訓練: 年 1 回以上" }]
      }
    ]
  }
}
```

## A.6 国内外基準適合マトリクス（ICS/PICS）

```conformance
title: 国内外基準適合マトリクス（2026.12 評価）
items:
  - id: ICS-NIST-SSDF
    standard: NIST SP 800-218 (SSDF v1.1)
    status: supported
    evidence: "SEC-CODE-01..07, SEC-SC-01..07"
    note: "CI で静的解析・依存監査・SLSA・SARIF を強制"
  - id: ICS-DATA-PRIVACY
    standard: GDPR Art.5 / ISO/IEC 27701 / NIST SP 800-88
    status: supported
    evidence: "SEC-DATA-01..06"
    note: "データ最小化・TLP ラベル・TTL 自動削除・Crypto-Shredding"
  - id: ICS-NIST-AI-SSDF
    standard: NIST SP 800-218A (AI SSDF)
    status: partial
    evidence: "SEC-AI-01..06, AIBOM"
    note: "評価データセットの独立ハッシュ署名検証を拡張中"
  - id: ICS-CISA-SBD
    standard: CISA Secure by Design & Memory Safety
    status: supported
    evidence: "SEC-ARCH-01..04, SEC-CODE-01"
    note: "既定パスワード排除・メモリ安全言語・フィッシング耐性 MFA"
  - id: ICS-EU-CRA
    standard: EU CRA Reg. 2024/2847 Annex I
    status: partial
    evidence: "SEC-REM-04, SEC-SC-03..06"
    note: "整合規格 EN 40000 系の最終確定に合わせ差分照合を実施"
  - id: ICS-UK-NCSC
    standard: UK NCSC Secure by Design & AI Code of Practice
    status: supported
    evidence: "SEC-SYS-01..06, SEC-AI-01..05"
    note: "ETSI EN 304 223 相当のライフサイクル統制を採用"
  - id: ICS-BSI-PQC
    standard: BSI TR-02102-1 (PQC Hybrid & Sunsets)
    status: supported
    evidence: "SEC-PQC-01..08, CBOM"
    note: "ハイブリッド耐量子暗号と 3 段階サンセット運用"
  - id: ICS-SLSA-11
    standard: OpenSSF SLSA v1.1 Build Level 3
    status: partial
    evidence: "SEC-SC-01, SEC-SC-02"
    note: "独立 Observer 署名の横展開を進行中"
  - id: ICS-ID-IAM
    standard: DS-511/DS-512・NIST SP 800-63-4・SP 800-53r5・RFC 9700
    status: supported
    evidence: "SEC-SYS-02, SEC-SYS-08..10"
    note: "IAL/AAL/FAL・DPoP/mTLS 送信者制限・ZSP/JIT・SoD・Break-Glass"
  - id: ICS-DIGITAL-DS200
    standard: DS-200〜222・DS-310・DS-920・NIST CSF 2.0
    status: supported
    evidence: "SEC-SYS-11..14, SEC-REM-06, SEC-AI-06, SEC-SC-07, SEC-GOV-05"
    note: "工程ゲート・責任共有・端末健全性・監査ログ・脆弱性診断・CRSA・復旧訓練・AI ZDR"
```

## A.7 基準対応に関する規範要件

:::requirement{id=SEC-STD-01 title="国内外基準と規範要件の対応管理" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
各システムおよびリポジトリは、本書の規範要件を NIST SP 800-218・EU CRA Annex I・UK NCSC Secure by Design・BSI TR-02102-1・ISO/IEC 27701・DS シリーズの該当項目へ紐付けて管理し、要件追加または廃止時に適合マトリクスを更新しなければならない。
:::

:::requirement{id=SEC-STD-02 title="EU CRA 準拠の段階的脆弱性報告" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
実際に悪用が確認された脆弱性（Actively Exploited Vulnerability）または重大インシデントを認知した場合、EU CRA 報告手順に準拠し {{cra_early_warning_hours}} 時間以内に早期警戒（Early Warning）、{{cra_vuln_report_hours}} 時間以内に詳細脆弱性報告、修正公開後 {{cra_final_report_days}} 日以内に最終報告を発行しなければならない。
:::

:::requirement{id=SEC-STD-03 title="統制・適合証跡の機械可読出力" level=SHOULD status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=governance profile=all}
セキュリティ統制定義、適合状態、脆弱性評価は、人間可読な文書と同一ソースの機械可読形式（OSCAL / CycloneDX / CSAF / SARIF / `spec-ir.json`）で出力し、CI でスキーマ検証を実行することを推奨する。
:::
