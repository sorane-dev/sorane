---
title: 第9章 ガバナンス・納品成果物・守るべき基準一覧・参考文献
description: 版数管理・配布ラベル運用、適合評価の原則、運用 RACI、工程ゲート、納品成果物一覧、守るべき規範要件サマリ、トレーサビリティ、参考文献を収める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第9章 ガバナンス・納品成果物・守るべき基準一覧・参考文献

本章は、責任分掌（RACI）・定期監査と訓練サイクル・工程ゲート・納品成果物一覧・**守るべき規範要件の一覧**・例外承認手続き・追跡可能性・参考文献を定める。

## 9.1 版数管理・改訂ポリシー・配布ラベル運用

- **版数体系**: 初期公表版を `0.1.0` とし、公表前は `0.1.0-draft` とする。以降はセマンティックバージョニング（`MAJOR.MINOR.PATCH`）で管理する。
- **自動刻印**: ビルドごとに表紙・フッターへビルド日時（JST / UTC）と Git 短縮コミット SHA を埋め込む。
- **透かし・TLP ラベル**: `DRAFT` ステータス時は全ページに `DRAFT` 透かしを重畳する。正式公開・配布時は [[term:tlp]] ラベル（現行公開ドラフトは `TLP:CLEAR`）をヘッダ・フッター帯およびメタデータへ付与する。

## 9.2 適合評価の原則

本書は、Sorane プロジェクト（`sorane-dev` 配下リポジトリ群）における **内部規範（Normative）** として策定し、デジタル庁 DS シリーズおよび米英欧の国際標準を参考に要件を整理している。外部組織が参照する場合は **Informative（参考ガイドライン）** として活用できる。適合性評価は **第 1.1 節で定めた適合ティア（Tier 1 / Tier 2 / Tier 3）ごとの適用対象範囲における規範要件（`:::requirement`）ならびにポリシー台帳の達成有無のみ** によって判定し、非該当の要件（例: 非暗号ユーティリティに対する暗号・[[term:pqc]] 実行要件や、下流製品における上流由来領域）を過剰に適用しない。特定のクラウド事業者や特定のソフトウェアスタックの採用有無も条件に含まれず、組織は同一の機械可読証跡（OSCAL / CycloneDX SBOM・CBOM・AI BOM / CSAF VEX / SARIF / 情報資産台帳）を用いて適合を主張できる。

## 9.3 セキュリティ運用 RACI と定期サイクル

```raci
title: セキュリティ運用・データ管理・脆弱性対応 RACI
tasks:
  - task: 規範要件・脅威モデル・暗号アジリティー方針の策定と年次改訂
    responsible: Security Lead
    accountable: Maintainer
    consulted: Downstream Consumer
    informed: AI Remediation Agent
  - task: 情報資産棚卸し・TLP ラベル検査・保存期限消去の監査
    responsible: Security Lead
    accountable: Maintainer
    consulted: Service Owner
    informed: Downstream Consumer
  - task: 振る舞いアラート (Sigma) の監視と暫定封じ込め判断
    responsible: Security Lead
    accountable: Security Lead
    consulted: Maintainer
    informed: Downstream Consumer
  - task: 隔離フォークでの最小差分パッチ・回帰テスト生成
    responsible: AI Remediation Agent
    accountable: Maintainer
    consulted: Security Lead
    informed: Release Approver
  - task: 本流マージ・Passkey 承認・SLSA L3 リリース実行
    responsible: Release Approver
    accountable: Maintainer
    consulted: Security Lead
    informed: Downstream Consumer
  - task: トラストアンカー更新・鍵ローテーション・緊急切替訓練
    responsible: Security Lead
    accountable: Maintainer
    consulted: Release Approver
    informed: Downstream Consumer
  - task: EU CRA 24h / 72h / 14d 報告および CSAF 2.0 VEX 公開
    responsible: Security Lead
    accountable: Maintainer
    consulted: Release Approver
    informed: Downstream Consumer
```

### 定期監査・訓練・例外承認ルール

継続的なセキュリティ保証を維持するため、開発・リリース・四半期・半期・年次の 4 周期で点検・訓練・基準改訂を循環させる。

```d2 alt="全PRとリリース時の自動検証、四半期ごとの棚卸しと権限再認証、半期ごとの42分対応と暗号切替訓練、年次のリストア訓練と標準改訂が循環し、例外承認が期限付きで統制される継続的ガバナンスサイクル図" caption="図 9.1 継続的ガバナンス・監査・訓練サイクル"
direction: right

c1: "1. 全 PR / リリース\nSARIF・IaC・Fuzz ゼロ\nSBOM / CBOM / SLSA L3"
c2: "2. 四半期点検\n資産棚卸し・全権限再認証\nDead API・CA/LOTL 照合"
c3: "3. 半期訓練\n42 分 AI 修正訓練\n暗号消去・緊急切替訓練"
c4: "4. 年次監査・改訂\nクリーン復旧 (RTO) 訓練\n脆弱性診断・付録 A/B 改訂"
waiver: "例外承認 (Waiver)\n代替統制・最長 90 日\nMFA 署名付き失効管理"

c1 -> c2 -> c3 -> c4
c4 -> c1: "基準還流"
c2 -> waiver: "期限監視"
```

- **四半期点検**: 全情報資産棚卸し台帳の更新（シャドーデータ突合含む）、全権限の再認証（Access Recertification）・{{inactive_account_days}} 日非アクティブアカウント凍結確認・[[term:break-glass]] 口座点検、公開エンドポイントの Dead API 棚卸し、CI SHA ピン更新、バンドル済み日本公的 CA / EU LOTL フィンガープリント照合を実施する。
- **半期訓練**: 第5章の 42 分完結インシデント対応シミュレーション（振る舞い検知 → 隔離フォーク AI 修正 → 4 重検証ゲート → Passkey 承認 → SLSA L3 / VEX 公開）、暗号学的消去（Crypto-Shredding）検証、および暗号緊急プロファイル切替訓練を合成データで実行し、実測値を記録する。
- **年次改訂**: 国内外標準（NIST / UK NCSC / EU CRA 整合規格 / BSI / CRYPTREC / ISO 27701 / DS シリーズ）の改定差分を付録 A の OSCAL カタログ・適合マトリクスおよび付録 B の技術パラメータシートへ反映する。
- **例外承認（Waiver）**: 規範要件を一時的に満たせない場合は、① 技術的理由、② 代替緩和統制、③ 最長 {{exception_max_days}} 暦日の失効期限を明記し、責任者のフィッシング耐性 MFA 署名付きで記録する。

### 9.3.1 セキュリティ・バイ・デザイン工程ゲート（DS-200 / DS-201 整合）

企画・調達から設計・実装・検証・リリース・運用・廃棄までのシステムライフサイクル全工程にゲートを設け、次工程へ進む前に必須の納品成果物（`DLV-01〜23`）を確認する。

```d2 alt="企画・設計、実装・配信、運用・改善、廃棄・移行の4フェーズにまたがるDS-200の7工程ゲートと、主要納品成果物DLV-01から23の対応関係を示すシステムライフサイクル全体図" caption="図 9.2 システムライフサイクル全体（DS-200 7 工程ゲート）と主要納品成果物マップ"
direction: right

s1: "I. 企画・設計\n1. 企画・調達\nリスク分析・ISMAP・ZDR\n2. 設計・台帳・IAM\n[DLV-01〜09]"
s2: "II. 実装・配信\n3. 実装・検証\nメモリ安全・CDR・再診断\n4. リリース・SLSA・SBOM\n[DLV-10〜19]"
s3: "III. 運用・改善\n5. WORM ログ・CRSA\nAI 42 分修正・VEX\n6. 再認証・復旧訓練\n[DLV-20〜22]"
s4: "IV. 廃棄・移行\n7. データ返還・TTL 満了\n暗号学的消去\n非 PII 消去証跡\n[DLV-23]"

s1 -> s2: "設計ゲート承認"
s2 -> s3: "本番配信・監視開始"
s3 -> s4: "寿命到達・廃棄"
s3 -> s1: "脅威・設計見直し還流"
```

各工程の必須ゲート成果物と対応標準を下表に示す。

| ライフサイクル工程 | 必須ゲート成果物・検証内容 | 主な対応標準 |
| --- | --- | --- |
| 企画・要件定義 | ハイブリッドリスク分析（ベースライン×事業被害）、データ最小化・分類方針 | DS-200 / DS-201 |
| 調達・クラウド選定 | 責任共有モデル、[[term:ismap]] 等第三者評価確認、リージョン制約・出口戦略 | DS-310 / DS-920 |
| 設計 | STRIDE 脅威モデル、DPIA、IAL/AAL/FAL・トークン設計、信頼境界レビュー | DS-210 / DS-511 |
| 開発・CI/CD | メモリ安全・静的解析ゼロ警告、IaC 検査、SBOM/CBOM・SLSA 来歴 | DS-202 / SLSA v1.1 |
| テスト・リリース前 | 敵対的ファズ、Web/API/基盤脆弱性診断および再診断（リテスト）合格 | DS-221 |
| 運用・保守 | WORM 監査ログ、[[term:asm-cspm]] 常時診断、四半期棚卸し、年次リストア訓練 | DS-211 / DS-220 / DS-222 |
| 廃棄・移行 | データ返還確認、鍵破棄（[[term:crypto-shredding]]）、非 PII 消去証跡記録 | NIST SP 800-88 / DS-310 |

## 9.4 設計・開発・運用で残すべき納品成果物・証跡一覧

企画から廃棄までの各工程で作成・更新・保全すべき設計書、基盤構成図、台帳、SBOM/CBOM 等の納品成果物を以下に定義する。外部公開または調達契約時には、機密区分（第2章）と TLP 2.0 ラベルを付与した上で引き渡す。

| ID | 工程 | 納品成果物・証跡 | 推奨形式 | 更新・提出契機 | 責任ロール / 保存期限 |
| --- | --- | --- | --- | --- | --- |
| `DLV-01` | 企画・調達 | ハイブリッドリスク分析書（DS-201） | Markdown / PDF | 企画時・大規模変更時 | Security Lead / 3 年 |
| `DLV-02` | 企画・調達 | 責任共有マトリクス・クラウド評価確認書（ISMAP 等・出口戦略） | Markdown / PDF | 選定時・年次見直し | Service Owner / 3 年 |
| `DLV-03` | 企画・調達 | 高リスク AI 審査・学習不使用（ZDR）契約確認書 | Markdown / PDF | AI 導入時・更新時 | AI 統括責任者 / 3 年 |
| `DLV-04` | 設計 | **システム基盤構成図・信頼境界図**（Egress 境界含む） | D2 / Mermaid / SVG | 設計時・構成変更時 | Architect / 最新＋3 年 |
| `DLV-05` | 設計 | **データフロー図（DFD）**・STRIDE 脅威モデル | Mermaid / 構造化 YAML | 設計時・機能改修時 | Architect / 最新＋3 年 |
| `DLV-06` | 設計 | データ保護影響評価（DPIA） | 構造化 YAML / PDF | 設計時・年次見直し | Security Lead / 3 年 |
| `DLV-07` | 設計 | **情報資産棚卸し台帳**（分類・TLP・PII・TTL・消去方式） | JSON / CSV / YAML | 四半期ごと | Service Owner / 3 年 |
| `DLV-08` | 設計 | IAM・IAL/AAL/FAL・トークン TTL 設計書＋認可ポリシー | Rego / Cedar / PDF | 設計時・権限変更時 | IAM Owner / 3 年 |
| `DLV-09` | 設計 | 監査ログ設計書（必須種別・UTC 同期・WORM 転送先） | Markdown / IaC | 設計時・構成変更時 | SecOps / 3 年 |
| `DLV-10` | 開発・検証 | 静的解析・セキュリティ Lint レポート | SARIF 2.1.0 | 全 PR / リリース時 | CI/CD / 1 年 |
| `DLV-11` | 開発・検証 | IaC 静的セキュリティ検査結果 | SARIF / JSON | 全 IaC 変更時 | SRE / 1 年 |
| `DLV-12` | 開発・検証 | 敵対的ファズ・自動 E2E・回帰テスト・FEEL 決定表検証結果 | JSON / ログ | 全 PR / リリース時 | Developer / 1 年 |
| `DLV-13` | 開発・検証 | 第三者脆弱性診断報告書・**再診断（リテスト）合格書** | PDF / SARIF | 初回公開前・年次 | Security Lead / 3 年 |
| `DLV-14` | リリース | **SBOM**（ソフトウェア部品表） | CycloneDX 1.6 JSON | 全リリース | Release Eng / 3 年 |
| `DLV-15` | リリース | **CBOM**（暗号資産表・PQC 移行期限付き） | CycloneDX 1.6 JSON | 全リリース・暗号変更 | Crypto Owner / 3 年 |
| `DLV-16` | リリース | **AI BOM / ML-BOM**（モデル・評価データ来歴） | CycloneDX 1.6 JSON | AI 変更時・リリース | AI 統括責任者 / 3 年 |
| `DLV-17` | リリース | **SLSA v1.1 Build L3 Provenance** | in-toto JSON | 全安定リリース | CI/CD / 3 年 |
| `DLV-18` | リリース | チェックサム・耐量子リリース署名（付録 B 準拠） | Checksum + PQC 署名 | 全安定リリース | Release Approver / 3 年 |
| `DLV-19` | リリース | CSAF 2.0 / OpenVEX・トラストアンカー照合記録 | JSON / Markdown | 脆弱性公表・四半期 | Security Lead / 3 年 |
| `DLV-20` | 運用・廃棄 | RPO/RTO・復旧手順書・年次リストア訓練報告書 | Markdown / PDF | 年 1 回以上 | SRE / 3 年 |
| `DLV-21` | 運用・廃棄 | 四半期権限再認証・Break-Glass 点検記録 | JSON / PDF | 四半期ごと | IAM Owner / 3 年 |
| `DLV-22` | 運用・廃棄 | インシデント対応記録・42 分訓練報告書 | Markdown / PDF | 発生時・半期訓練 | CSIRT / 3 年 |
| `DLV-23` | 運用・廃棄 | 暗号学的消去（Crypto-Shredding）証跡・返還完了証明 | 非 PII JSON / PDF | 期限到来・廃棄時 | Service Owner / 3 年 |

## 9.5 守るべき規範要件サマリ（領域別マスター一覧）

本書全体の規範要件（詳細本文は 9.10 の自動生成一覧を参照）を領域別に一覧化する。

| 章・領域 | 要件 ID | 中核となる遵守事項 | 主な検証手段・証跡 |
| --- | --- | --- | --- |
| 第1章 基本原則 | `SEC-ARCH-01..04` | ゼロアップロード、コンテンツ非実行、E2EE 平文非保持、Dead API 7日撤去 | CSP 監査・DPIA・API 台帳 |
| 第2章 データ管理 | `SEC-DATA-01..06` | データ最小化、情報資産台帳棚卸し、4区分＋TLPラベル、TTL 自動失効、Crypto-Shredding、シャドーデータ突合 | `DLV-07`・`DLV-23` |
| 第3章 システム構築・IAM | `SEC-SYS-01..14` | Strict-CSP/SRI、MFA/鍵レス、隔離フォーク、CDR、硬化コンテナ、Confidential Computing、IAL/AAL/FAL、RFC 9700/DPoP/TTL、ZSP/JIT/SoD/Break-Glass、端末健全性、DS-310、WORM 監査ログ、CRSA・リストア訓練 | `DLV-02,04,08,09,20,21` |
| 第4章 セキュア実装 | `SEC-CODE-01..08` | メモリ安全・静的解析ゼロ警告、パニック回避、Sans-IO、パーサ上限・XXE拒否、ログ自動マスク、パス封じ込め/SSRF防御、敵対的ファジング、HITL/IdP テストファースト代替（本番バイパス禁止） | `DLV-10,12` |
| 第5章 診断・AI 修正 | `SEC-REM-01..07` | Sigma 振る舞い検知、AI パッチ 4 重検証ゲート、本番隔離＆即時失効、MTTR/CRA 期限、FEEL 決定表検証、定期脆弱性診断＆再診断、完全自動 E2E・デプロイ後スモーク検証 | `DLV-12,13,22` |
| 第6章 AI 統治 | `SEC-AI-01..06` | 非信頼データ分離、MCP 最小権限、エディション適用後 RAG、実行上限＆キルスイッチ、AI BOM、高リスク審査・ZDR・入力禁止 | `DLV-03,16` |
| 第7章 サプライチェーン | `SEC-SC-01..07` | SLSA L3 独立来歴、耐量子リリース署名、CI SHA 固定、ロックビルド・ライセンス隔離、SBOM/CBOM/VEX、Viewer SRI 検証、IaC 検査・CI Egress・本番 PII 禁止 | `DLV-11,14,15,17,18,19` |
| 第8章 暗号アジリティー | `SEC-PQC-01..08` | ハイブリッド KEM・併存ラップ禁止、識別子固定、多数学基盤予備、CBOM ドリフト、整合性/PKI 分離、3段階サンセット、暗号抽象化・ハードコード禁止、鍵用途分離・切替訓練 | `DLV-15,19`・付録 B |
| 第9章 ガバナンス | `SEC-GOV-01..06` | 版数/時刻/透かし自動刻印、適合評価の中立性、例外承認期限管理、半期訓練、DS-200 工程ゲート、納品成果物保全 | `DLV-01..23` |
| 付録 A 基準整合 | `SEC-STD-01..03` | 国内外基準マッピング更新、EU CRA 段階報告、証跡の機械可読出力 | OSCAL / ICS / `spec-ir.json` |

## 9.6 要件トレーサビリティマトリクス

```traceability
title: 主要規範要件の追跡可能性マトリクス
requirements:
  - id: SEC-ARCH-01
    title: Zero-Upload / connect-src 'none' 強制
    status: verified
    owner: core
    decisions: ["01-philosophy-and-threat-model.md#sec-arch-01"]
    tests: ["strict-csp offline viewer audit"]
  - id: SEC-DATA-02
    title: 全情報資産の台帳棚卸し・TLP ラベル・暗号学的消去
    status: verified
    owner: governance
    decisions: ["02-data-management-and-minimization.md#sec-data-02"]
    tests: ["information-asset-register schema validation"]
  - id: SEC-SYS-01
    title: Strict-CSP と SRI 整合性検証の強制
    status: verified
    owner: viewer
    decisions: ["03-secure-system-building.md#sec-sys-01"]
    tests: ["csp preview audit"]
  - id: SEC-SYS-08..10
    title: 本人確認（IAL/AAL/FAL）・トークン統制（RFC 9700/DPoP）・ZSP/JIT 最小特権
    status: verified
    owner: iam
    decisions: ["03-secure-system-building.md#sec-sys-08"]
    tests: ["iam policy & token ttl verification"]
  - id: SEC-SYS-13..14
    title: 監査ログ WORM・CRSA 常時診断・イミュータブルバックアップ復旧訓練
    status: verified
    owner: operations
    decisions: ["03-secure-system-building.md#sec-sys-13"]
    tests: ["log retention & restore drill verification"]
  - id: SEC-CODE-01
    title: メモリ安全言語と静的解析ゼロ警告
    status: verified
    owner: core
    decisions: ["04-secure-coding-standard.md#sec-code-01"]
    tests: [".github/workflows/ci.yml"]
  - id: SEC-CODE-08
    title: HITL・IdP 境界のテストファースト代替機構と本番バイパス禁止
    status: verified
    owner: services
    decisions: ["04-secure-coding-standard.md#sec-code-08"]
    tests: ["virtual authenticator & synthetic IdP E2E suites"]
  - id: SEC-REM-05
    title: FEEL トリアージ決定表の自動検証
    status: verified
    owner: governance
    decisions: ["05-ai-agile-remediation.md#dt-vuln-triage"]
    tests: ["verify-decisions-json gate"]
  - id: SEC-REM-07
    title: デプロイ前完全自動 E2E とデプロイ後合成スモーク検証
    status: verified
    owner: operations
    decisions: ["05-ai-agile-remediation.md#sec-rem-07"]
    tests: ["unattended pre-deploy E2E & post-deploy smoke rollback gate"]
  - id: SEC-SC-01
    title: SLSA v1.1 Build L3 独立 Observer 署名
    status: in-progress
    owner: ci-cd
    decisions: ["07-supply-chain-security.md#sec-sc-01"]
    tests: ["isolated observer release workflow"]
  - id: SEC-PQC-04
    title: CycloneDX 1.6 CBOM ドリフト検知ゲート
    status: in-progress
    owner: ci-cd
    decisions: ["08-pqc-and-crypto-agility.md#sec-pqc-04"]
    tests: ["cbom drift check"]
  - id: SEC-GOV-05
    title: セキュリティ・バイ・デザイン工程ゲートとハイブリッドリスク分析
    status: verified
    owner: governance
    decisions: ["09-governance-conformance-and-references.md#sec-gov-05"]
    tests: ["sbd phase-gate review checklist"]
```

## 9.7 未解決の標準化追跡課題

:::issue{id=ISS-STD-01 title="FIPS 206 (FN-DSA) および HQC 最終仕様追従" status=open owner=security-lead}
NIST による最終標準化完了後、45 暦日以内に CBOM スキーマおよび付録 B 推奨プロファイルへの対応要否を評価する。
:::

:::issue{id=ISS-STD-02 title="EU CRA 整合規格 (EN 40000 系) 差分照合" status=open owner=security-lead}
欧州標準化機関の最終確定版が公表された時点で、付録 A の OSCAL カタログおよび ICS/PICS 適合声明を更新する。
:::

:::issue{id=ISS-STD-03 title="SLSA Build L3・耐量子リリース署名とマルチ CSP KMS 検証の横展開" status=open owner=maintainer}
独立 Observer 署名・CBOM ドリフト検査および Google Cloud KMS / Cloudflare 等向け運用プロファイルの検証を段階展開する。
:::

## 9.8 第9章 規範要件

:::requirement{id=SEC-GOV-01 title="版数・タイムスタンプ・ステータス表示の自動化" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
本書の配布成果物はビルドごとに版数・ステータス（`DRAFT` / `STABLE`）・ビルド日時・ソースリビジョンを自動刻印しなければならない。正式承認前の版には視認可能な `DRAFT` 透かしを表示すること。
:::

:::requirement{id=SEC-GOV-02 title="適合評価の実装非依存性" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=governance profile=all}
適合性評価は規範要件の達成有無のみに基づいて行わなければならず、特定のクラウド事業者または特定の製品・スタックの採用を必須条件としてはならない。
:::

:::requirement{id=SEC-GOV-03 title="例外承認の期限管理" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
規範要件への一時的例外（Waiver）は技術的理由・代替緩和統制・最長 {{exception_max_days}} 暦日の失効期限を付して責任者のフィッシング耐性 MFA 署名付きで記録しなければならない。
:::

:::requirement{id=SEC-GOV-04 title="半期インシデント・消去・切替訓練の実施" level=SHOULD status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=operations profile=all}
AI 俊敏脆弱性修正の 42 分対応訓練、暗号学的消去（Crypto-Shredding）検証、および暗号緊急プロファイル切替訓練を半期ごとに実施し、実測値を改訂履歴へ反映することを推奨する。
:::

:::requirement{id=SEC-GOV-05 title="セキュリティ・バイ・デザイン工程ゲートとハイブリッドリスク分析" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
すべてのシステム開発・改修は DS-200 / DS-201 に整合する工程ゲート（企画〜調達〜設計〜開発〜診断〜運用〜廃棄）を適用し、ベースライン統制と事業被害評価を組み合わせたハイブリッドリスク分析の結果を各工程移行前に記録しなければならない。
:::

:::requirement{id=SEC-GOV-06 title="納品成果物・設計図書・BOM 証跡の保全と提出" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
システム開発・運用プロジェクトは、9.4 の納品成果物一覧（`DLV-01`〜`DLV-23`：基盤構成図・DFD・情報資産台帳・SARIF・脆弱性診断＆再診断書・SBOM/CBOM/AI BOM・SLSA 来歴・リリース署名・復旧訓練記録・消去証跡等）を規定形式で作成・更新し、所定の保存期限にわたり保全しなければならない。
:::

## 9.9 改訂履歴

```rev-history
title: SORANE-SEC-GL 改訂履歴
entries:
  - version: "0.1.0-draft"
    date: "2026-12-30"
    author: "Security Architecture Working Group"
    summary: "初版ドラフト作成（公表前レビュー版）。"
```

## 9.10 自動生成カタログ・索引

### 規範要件一覧

:::list-of-requirements

### 課題一覧

:::list-of-issues

### 索引

:::index 索引

## 9.11 参考文献

```references
- id: NIST-SSDF
  title: "NIST SP 800-218: Secure Software Development Framework (SSDF) v1.1"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-218/final"
- id: NIST-AI-SSDF
  title: "NIST SP 800-218A: Secure Software Development Practices for Generative AI and Dual-Use Foundation Models"
  org: "NIST"
  url: "https://csrc.nist.gov/pubs/sp/800/218/a/final"
- id: NIST-SP-800-88
  title: "NIST SP 800-88 Rev.1: Guidelines for Media Sanitization (Cryptographic Erase)"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-88/rev-1/final"
- id: NIST-FIPS-203-205
  title: "NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA)"
  org: "NIST"
  url: "https://csrc.nist.gov/projects/post-quantum-cryptography"
- id: NIST-IR-8547
  title: "NIST IR 8547: Transition to Post-Quantum Cryptography Standards"
  org: "NIST"
  url: "https://csrc.nist.gov/pubs/ir/8547/ipd"
- id: ISO-27701
  title: "ISO/IEC 27001 & ISO/IEC 27701: Information Security and Privacy Information Management"
  org: "ISO / IEC"
  url: "https://www.iso.org/standard/71670.html"
- id: GDPR-ART5
  title: "Regulation (EU) 2016/679 (GDPR) Article 5: Principles relating to processing of personal data (Data Minimisation)"
  org: "European Union"
  url: "https://gdpr-info.eu/art-5-gdpr/"
- id: FIRST-TLP-2
  title: "FIRST Traffic Light Protocol (TLP) 2.0 Standards Definition"
  org: "FIRST"
  url: "https://www.first.org/tlp/"
- id: NSA-CNSA-2
  title: "Commercial National Security Algorithm Suite 2.0 (CNSA 2.0)"
  org: "NSA"
  url: "https://media.defense.gov/"
- id: CISA-SBD
  title: "Secure by Design Principles & The Case for Memory Safe Roadmaps"
  org: "CISA / UK NCSC / Five Eyes"
  url: "https://www.cisa.gov/securebydesign"
- id: UK-NCSC-PQC
  title: "Next Steps in Preparing for Post-Quantum Cryptography & AI Cyber Security Code of Practice"
  org: "UK NCSC / DSIT"
  url: "https://www.ncsc.gov.uk/"
- id: EU-CRA
  title: "Regulation (EU) 2024/2847 (Cyber Resilience Act) & ENISA Secure by Design Playbook"
  org: "European Union / ENISA"
  url: "https://digital-strategy.ec.europa.eu/en/policies/cyber-resilience-act"
- id: BSI-TR-02102
  title: "BSI TR-02102-1: Cryptographic Mechanisms — Recommendations and Key Lengths"
  org: "BSI Germany"
  url: "https://www.bsi.bund.de/"
- id: OWASP-AGENTIC
  title: "OWASP Top 10 for Agentic Applications (ASI01-ASI10)"
  org: "OWASP"
  url: "https://genai.owasp.org/"
- id: SLSA-V11
  title: "Supply-chain Levels for Software Artifacts (SLSA) v1.1"
  org: "OpenSSF"
  url: "https://slsa.dev/"
- id: RFC-8446
  title: "RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8446"
- id: RFC-9116
  title: "RFC 9116: A File Format to Aid in Security Vulnerability Disclosure (security.txt)"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9116"
- id: CRYPTREC
  title: "CRYPTREC 暗号リストおよび耐量子計算機暗号（PQC）移行指針"
  org: "CRYPTREC"
  url: "https://www.cryptrec.go.jp/"
- id: AGENTIC-THREAT-ADV
  title: "Joint Security Advisories on Autonomous LLM-Driven Penetration Testing and Intrusion Threats"
  org: "CISA / FBI / NCSC / JPCERT"
  url: "https://www.ic3.gov/"
- id: CCC-TEE
  title: "Confidential Computing: Hardware-Based Trusted Execution for Applications and Data"
  org: "Confidential Computing Consortium"
  url: "https://confidentialcomputing.io/"
- id: DS-511
  title: "DS-511 行政手続等での本人確認におけるデジタルアイデンティティの取扱いに関するガイドライン（Normative）"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-512
  title: "DS-512 行政手続等での本人確認におけるデジタルアイデンティティの取扱いに関するガイドライン 解説書（Informative）"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: NIST-SP-800-63-4
  title: "NIST SP 800-63-4 (63A-4 / 63B-4 / 63C-4): Digital Identity Guidelines"
  org: "NIST"
  url: "https://pages.nist.gov/800-63-4/"
- id: NIST-SP-800-53-R5
  title: "NIST SP 800-53 Rev. 5: Security and Privacy Controls for Information Systems and Organizations (AC-2 / AC-5 / AC-6 / IA-2 / IA-12)"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-53/rev-5/final"
- id: NIST-SP-800-207
  title: "NIST SP 800-207: Zero Trust Architecture"
  org: "NIST"
  url: "https://csrc.nist.gov/publications/detail/sp/800-207/final"
- id: RFC-9700
  title: "RFC 9700 (BCP 240): Best Current Practice for OAuth 2.0 Security"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9700"
- id: RFC-9449
  title: "RFC 9449: OAuth 2.0 Demonstrating Proof of Possession (DPoP)"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc9449"
- id: RFC-8705
  title: "RFC 8705: OAuth 2.0 Mutual-TLS Client Authentication and Certificate-Bound Access Tokens"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8705"
- id: RFC-8693
  title: "RFC 8693: OAuth 2.0 Token Exchange"
  org: "IETF"
  url: "https://www.rfc-editor.org/rfc/rfc8693"
- id: DS-200
  title: "DS-200 政府情報システムにおけるセキュリティ・バイ・デザインガイドライン"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-201
  title: "DS-201 政府情報システムにおけるセキュリティリスク分析ガイドライン ～ベースラインと事業被害の組み合わせアプローチ～"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-202
  title: "DS-202 CI／CDパイプラインにおけるセキュリティの留意点に関する技術レポート"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-210
  title: "DS-210 ゼロトラストアーキテクチャ適用方針"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-211
  title: "DS-211 常時リスク診断・対処（CRSA）のエンタープライズアーキテクチャ（EA）"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-220
  title: "DS-220 政府情報システムにおけるサイバーセキュリティフレームワーク導入に関する技術レポート"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-221
  title: "DS-221 政府情報システムにおける脆弱性診断導入ガイドライン"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-222
  title: "DS-222 政府情報システムにおける脅威の検知・対応のためのログ取得・分析導入ガイドブック"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-310
  title: "DS-310 政府情報システムにおけるクラウドサービスの適切な利用に係る基本方針"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: DS-920
  title: "DS-920 行政の進化と革新のための生成AIの調達・利活用に係るガイドライン"
  org: "デジタル庁"
  url: "https://www.digital.go.jp/resources/standard_guidelines"
- id: NIST-CSF-2
  title: "NIST Cybersecurity Framework (CSF) 2.0"
  org: "NIST"
  url: "https://www.nist.gov/cyberframework"
- id: ISMAP
  title: "政府情報システムのためのセキュリティ評価制度（ISMAP）"
  org: "デジタル庁 / NISC / 総務省 / 経済産業省"
  url: "https://www.ismap.go.jp/"
```

## 9.12 内部運用付録（デュアルエディション分離）

外部公開版（`audience: external`）では以下の内部運用ブロックおよびマスク箇所は出力から自動除外・置換される。

:::internal-only
### 緊急インシデント連絡網・エスカレーション手順（社内限定）

- 一次窓口: Security Lead（非公開チャネル: `[内部連絡先プレースホルダ]`）
- 緊急トークン失効手順: 対象隔離ワークスペースの短命トークンを即時 revoke し、不変監査ログの保全スナップショットを取得する。
- EU CRA 報告責任者: Maintainer 承認の下で SRP ドラフトを作成する。
:::

外部向け配布時は内部識別子 [redacted: INTERNAL-ESCALATION-RUNBOOK-ID] が `[REDACTED]` としてマスクされる。
