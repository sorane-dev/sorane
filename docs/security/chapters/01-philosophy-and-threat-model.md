---
title: 第1章 基本理念・原則・脅威モデル
description: 規範性の二層構造、セキュリティ憲章と 7 つの基本ポリシー、現代的脅威環境と多層防御モデルを定義する。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第1章 基本理念・原則・脅威モデル

:::lead
本章では、本ガイドライン（`SORANE-SEC-GL` 版 {{doc_version}}）の規範性の二層構造、セキュリティ憲章と 7 つの基本ポリシー、および現代的脅威環境に対する多層防御モデルを定義する。国内外の類似ガイドラインとの比較・適合マトリクスは **付録 A**、具体的な暗号アルゴリズムやプロトコル・期限の現行推奨値は **付録 B** に集約している。
:::

## 1.1 規範性の二層構造と適用原則

まえがきで述べたとおり、本書は利用文脈に応じて次の 2 層を区別する。

- **Sorane プロジェクト内部規範（Normative）**: `sorane-dev` 配下のリポジトリ群では、各章の `:::requirement` およびポリシー台帳を適合基準として適用する。規範キーワード（`MUST` / `SHALL` / `SHOULD` / `MAY`）は RFC 2119 および RFC 8174 に従う。
- **外部公開・参考利用（Informative）**: 外部組織が参照する際は、同等以上の保証を満たす任意のクラウド基盤・製品・ライブラリを選択して適用できる参考指針として活用できる。

### 適合ティア（Conformance Tiers）

本ガイドラインの規範要件を一律の重みで非暗号ユーティリティや静的サイトへ適用することによる過剰設計を防ぐため、対象システムの役割・扱うデータの機密区分・外部公開面に応じて次の 3 ティアで適合範囲を整理する。

| ティア | 対象システム種別 | 適用方針・特記事項 |
| --- | --- | --- |
| **Tier 1（高保証サービス・認証・暗号・AI 基盤）** | 認証・本人確認基盤、E2EE 配送リレー、AI エージェント／MCP 基盤、管理系 API、機密データ取扱バックエンド | 原則すべての `MUST` 要件を完全適用する（本人確認・DPoP・[[term:cbom]] ドリフト・[[term:slsa]] Build L3・WORM 監査ログ退避・定期脆弱性診断・AI/MCP 統治）。 |
| **Tier 2（コアライブラリ・ローカル CLI・Wasm モジュール）** | パーサ、検証・署名ライブラリ、組版・変換 CLI、Wasm ビューアモジュール、ローカル知識コンテナリーダ | メモリ安全・パニック回避・境界付きパーサ・[[term:cdr]]・ファジング（第 4 章）およびサプライチェーン統制（ロックビルド・依存/ライセンス監査・SHA 固定・[[term:slsa]] Build L3・組織共通耐量子リリース署名）を厳格適用する。[[term:cbom]] / [[term:pqc]] 要件は暗号機能を実装・利用するモジュールに限り適用し、非暗号ユーティリティは対象外とする。ネイティブ専用の外部パーサ／DB エンジンを組み込むアダプタは、境界上限・読取専用防御設定・分類フィルタを強制する限定枠で管理する。 |
| **Tier 3（静的公開サイト・下流統合製品）** | 静的配信サイト、ドキュメントポータル、上流プロジェクトから派生した下流統合製品 | [[term:strict-csp]]・HSTS `preload`・SHA-384 SRI・RFC 9116 `security.txt`・CI SHA 固定・外部トラッキング JS の排除・配備来歴検証を適用する。外部上流フォークを含む下流製品では、自組織が保守する境界（Web / Worker / AI 送信ゲート / CI・BOM / 独自拡張モジュール）へ厳格適用し、上流コアとの差分最小化と整合させる（逸脱箇所は例外承認または適合対象外として明示管理する）。 |

## 1.2 セキュリティ憲章（日英対訳）

本基準における規範キーワード（`MUST` / `SHALL` / `SHOULD` / `MAY`）は RFC 2119 および RFC 8174 に従う。中核原則を以下に日英対訳で定める。

```bilingual
title: セキュリティ憲章 / Security Charter
languages:
  - code: ja
    label: 日本語
  - code: en
    label: English
segments:
  - id: charter-zero-upload
    heading: 原則 1：データ最小化・ローカル完結 / Data Minimization & Local-First
    ja: 業務上不可欠な最小限のデータのみを扱い、機密文書および公文書の検査・描画・署名検証は端末およびブラウザ内の隔離環境で完結させ、不要なサーバ送信・平文保存を行ってはならない。
    en: Systems MUST collect and retain only strictly necessary data. Inspection, rendering, and signature verification of confidential or official documents SHOULD execute locally inside isolated client environments without uploading plaintext to servers.
    status: verified
  - id: charter-no-exec
    heading: 原則 2：コンテンツは実行しない / Content Does Not Execute
    ja: 著者または AI が編集する文書・フロントマター・図表定義は常に純粋なデータとして扱い、オペレータの明示的許可なく実行可能コードへ昇格させてはならない。
    en: Documents, front matter, and diagram definitions authored by humans or AI MUST be treated strictly as data and MUST NOT execute as code without explicit operator opt-in.
    status: verified
  - id: charter-agile-defense
    heading: 原則 3：マシン速度の防御と暗号アジリティー / Machine-Speed Defense & Crypto Agility
    ja: 攻撃速度の高速化に対し、振る舞い検知・隔離ワークスペースでの検証済み AI パッチ生成・フィッシング耐性のある人間承認ゲート・PQC ハイブリッド暗号への即時切替能力を維持しなければならない。
    en: Against machine-speed attacks, systems MUST maintain behavioral detection, isolated verified AI patching, phishing-resistant human approval gates, and agile switching to PQC hybrid cryptography.
    status: verified
```

## 1.3 中核セキュリティ原則と単一ソースポリシー

本基準は「侵入を完全に防ぐこと」だけを前提とせず、**侵入試行の成功確率を構造的に引き下げたうえで、仮に境界の一部が突破されても盗み出せる平文データが存在しない状態** を設計目標とする。

:::cards 2
:::card[① ゼロアップロードと最小化]
端末内処理（Wasm 等）と [[term:data-minimization]] を優先し、非信頼のサーバ・リレー側に平文データや不要項目をそもそも置かない。
:::
:::card[② 非実行コンテンツ]
すべての Markdown・XML・PDF・図表ソースはスキーマ検証と [[term:cdr]] を経由し、XSS・XXE・マクロ実行・プロンプト注入による命令実行を遮断する。
:::
:::card[③ 爆発半径の極小化]
[[term:isolated-git-workspace]] と短命トークン（TTL {{fork_token_ttl_seconds}} 秒）、フィッシング耐性 MFA（Passkey 等）の承認により侵害時の影響範囲を局所化する。
:::
:::card[④ メモリ安全・Sans-IO]
中核パーサ・検証ライブラリはメモリ安全言語（Rust では `#![forbid(unsafe_code)]`）かつ [[term:sans-io]] 設計とし、メモリ破壊と暗黙の外部 I/O を排除する。
:::
:::card[⑤ 俊敏な AI 脆弱性修正]
振る舞い検知から隔離環境上での回帰テスト付きパッチ生成、4 重自動ゲート、SLSA Build L3 リリースまでを分単位で完遂する。
:::
:::card[⑥ 暗号アジリティー]
[[term:cbom]] ドリフト検査と暗号抽象化プロファイル（付録 B 参照）により、[[term:hndl]]・[[term:tnfl]] に先行対処する。
:::
:::

以下の単一ソースポリシー台帳を、本基準全体の `basis=` および `@policy:*` 参照の正本とする。

```policy
- id: POL-ZERO-UPLOAD
  title: Zero-Upload / Local-First Processing
  status: adopted
  overview:
    - 機密文書・公文書の検査、描画、署名検証をクライアント内 Wasm / ローカル CLI で完結させる。
    - リレーやストレージは暗号化済みデータのみを扱い、平文保管を設計上排除する。
  goals:
    - オフラインビューアの connect-src 'none' を全リリースで維持する。
    - クラウド障害・侵害時の平文データ露出件数を構造的にゼロに保つ。
- id: POL-DATA-MINIMIZATION
  title: Data Minimization, Asset Inventory, Labeling, and Retention Control
  status: adopted
  overview:
    - 目的達成に必要な最小限のデータのみ収集・保持し、全情報資産を台帳で棚卸しする。
    - 4 段階機密区分と TLP 2.0 ラベルを付与し、保存期限到来時は暗号学的消去で確実に廃棄する。
  goals:
    - 四半期ごとの全情報資産棚卸し完了率 100% を維持する。
    - 無期限保持および未分類データストアの本番稼働をゼロに保つ。
- id: POL-NO-EXEC-CONTENT
  title: Content Does Not Execute
  status: adopted
  overview:
    - Markdown・XML・PDF・フロントマター・図表を純粋データとして解析・無害化する。
    - 著者または AI エージェントが編集した内容からスクリプトやシェル実行を起こさせない。
  goals:
    - 全公開配信で Strict-CSP（unsafe-inline/eval 禁止）と sandbox iframe を強制する。
    - 外部入力は静的監査および CDR パイプライン通過後にのみ下流レンダラへ渡す。
- id: POL-LEAST-BLAST
  title: Ephemeral Capabilities and Isolated Blast Radius
  status: adopted
  overview:
    - 恒久的な静的 API キーと広範囲権限を排除し、短命トークンと隔離フォークへ限定する。
    - 重要操作にはフィッシング耐性 MFA（Passkey / WebAuthn）を必須とする。
  goals:
    - AI エージェント書き込みトークンの TTL を 1800 秒以下に制限する。
    - 参照ゼロの廃止済み API を検知後 7 暦日以内に無効化・削除する。
- id: POL-MEMORY-SAFE
  title: Memory Safety and Sans-IO Core Invariants
  status: adopted
  overview:
    - コアライブラリでメモリ安全性を強制し、境界付きパーサと型付きエラー処理を徹底する。
    - I/O・時刻・乱数を外部注入に限定し、決定的なテストとファジングを可能にする。
  goals:
    - "Rust コアで #![forbid(unsafe_code)] と clippy -D warnings を CI 強制する。"
    - 敵対的ファジングおよび回帰テストによる既知パーサ DoS の再発ゼロを維持する。
- id: POL-AGILE-DEFENSE
  title: Machine-Speed Detection and Verified AI Remediation
  status: adopted
  overview:
    - 振る舞い指標（Sigma ルール）で高頻度探索や異常フォーク操作を即時に検知する。
    - AI による最小差分パッチと回帰テスト生成を、自動検証ゲートと人間承認のもとで高速化する。
  goals:
    - Critical 脆弱性の修正パッチ承認準備時間を 60 分以内に収める。
    - 積極悪用時は 24 時間以内の早期警戒・72 時間以内の詳細報告を発行する。
- id: POL-CRYPTO-AGILITY
  title: Hybrid-First PQC and Automated CBOM Governance
  status: adopted
  overview:
    - 暗号抽象化レイヤーとプロファイル切替で、業務コード改修を最小化して暗号方式を更新可能にする。
    - HNDL・TNFL リスクに備え、付録 B の現行プロファイルに基づきハイブリッド耐量子暗号へ段階移行する。
  goals:
    - 全リポジトリで CycloneDX 1.6 CBOM ドリフト検知ゲートを CI 強制する。
    - 安定リリース成果物に SLSA Build L3 来歴と耐量子リリース署名を付与する。
```

## 1.4 現代的脅威環境と多層防御モデル

現代のソフトウェア基盤が備えるべき防御は、次の 4 つの脅威群を同時に見据えたものでなければならない。

1. **クラウド誤設定・資格情報窃取・サプライチェーン侵害**: 過剰な IAM 権限、恒久的な静的 API キー、公開ストレージ、乗っ取られた依存パッケージや CI ワークフローは、現在も最も頻度の高い侵入経路である。
2. **機密データ集中保管による大量漏えい**: 不要なデータや平文機密をサーバ・リレー・ログへ集約した構成は、一点突破の侵害を大規模情報漏えいへ直結させる。
3. **攻撃の自動化・高速化（自律型 AI 攻撃を含む）**: 近年では、**Planner / Worker 型の LLM マルチエージェント** と **共有発見グラフ** を組み合わせた[自律型 AI 攻撃基盤]{.index sub="脅威モデル"}のように、正規ツール連鎖（Living-off-the-Land）と並列探索で **Dead API 発掘から特権奪取・データ持ち出しまでを {{agentic_killchain_hours}} 時間未満** で完了する事例が現れている。[従来のパッチ運用（週次〜月次）や日次バッチ監査では、自動化・高速化した侵入速度に原理的に追いつけない。]{.sidenote}
4. **将来の暗号危殆化（HNDL / TNFL）**: 長期保管される暗号文の将来解読（[[term:hndl]]）および電子署名・証明書の長期信頼性低下（[[term:tnfl]]）は、設計時からの耐量子移行計画を不可欠とする。

```mermaid alt="現代的攻撃チェーン（自動化・AI 活用攻撃を含む）と多層防御の遮断ポイント対応図" caption="図 1.1 現代的攻撃チェーンと構造的遮断ポイント"
flowchart LR
  subgraph Attack["攻撃チェーン（自動化・高速化）"]
    A1["1. 自動偵察・<br/>Dead API 発掘"] --> A2["2. 資格情報<br/>スプレー"]
    A2 --> A3["3. 脆弱性連鎖・<br/>侵入"]
    A3 --> A4["4. 権限昇格・<br/>横展開"]
    A4 --> A5["5. データ窃取・<br/>永続化"]
  end

  subgraph Defense["多層防御・露出最小化"]
    D1["公開面最小化・<br/>Dead API 撤去"]
    D2["Passkey / AAL3・<br/>短命トークン"]
    D3["メモリ安全・CDR・<br/>Strict-CSP"]
    D4["隔離フォーク・<br/>Rego / Cedar 認可"]
    D5["Zero-Upload・<br/>E2EE・鍵破棄"]
  end

  A1 -.->|"遮断"| D1
  A2 -.->|"遮断"| D2
  A3 -.->|"遮断"| D3
  A4 -.->|"遮断"| D4
  A5 -.->|"無価値化"| D5
```

### 機能領域別のデータ露出最小化効果

サーバ側へ平文を集約しないアーキテクチャが、侵害発生時の実被害をどのように抑制するかを下表に示す。

| 機能領域 | 従来型サーバ集約構成での侵害被害 | 本基準が要求する露出極小化設計 |
| --- | --- | --- |
| 公文書・機密文書検査 | アップロード済み申請書・証明書・税務 XML の全件漏えい | [ゼロアップロード]{.index}（端末内 Wasm + `connect-src 'none'`）によりサーバ上に文書自体が存在しない |
| 機密文書配送リレー | リレー DB 侵害で添付ファイル・宛先関係が平文流出 | ハイブリッド耐量子鍵交換によるゼロ知識 E2EE エンベロープ。リレーは暗号文と短命 TTL 情報のみ保持 |
| 認証・秘密保管庫 | パスワードハッシュ流出・秘密メモの復号 | フィッシング耐性 MFA（Passkey）＋ 端末内鍵派生によるクライアント側暗号化保管庫 |
| AI 文書・修正ワークベンチ | 長寿命 PAT や全リポ権限の奪取による改ざん・窃取 | ローカル完結を優先し、クラウド利用時も [[term:isolated-git-workspace]]＋TTL {{fork_token_ttl_seconds}} 秒トークンに限定 |
| 公開サイト・文書配信 | CMS DB 侵害・動的スクリプト注入による訪問者侵害 | 静的配信＋Strict-CSP＋`classification` / `:::internal-only` のビルド時自動除外 |

## 1.5 脅威モデル（STRIDE）とデータ保護影響評価（DPIA）

**ベースライン×事業被害のハイブリッドリスク分析（DS-201 整合）**: 既定のベースライン統制が網羅されているかを確認したうえで、業務停止・機密漏えい・法令違反等の事業被害度に応じて優先統制および残留リスクの受容基準を決定する。

システム全体で最優先に対処すべき 6 種の脅威を STRIDE 形式で分類する。露出最小化統制は [[ctrl:CTRL-ZERO-UPLOAD]]、中核リスクは [[threat:THREAT-EXFIL]] を参照する。

```stride
title: 統合 STRIDE 脅威モデル
threats:
  - id: T-SPOOF-01
    category: Spoofing
    asset: ワークベンチ / Remote MCP / リレー認証境界
    scenario: 自動化スプレーまたはフィッシングで運用者資格情報を奪取する
    mitigation: フィッシング耐性 MFA (WebAuthn Passkey) / HAIP 必須化と静的パスワード廃止
    policy: POL-LEAST-BLAST
  - id: T-TAMPER-01
    category: Tampering
    asset: 配信ビルド・Viewer WASM・リリース成果物
    scenario: CI 侵害や依存乗っ取りにより改ざんされた WASM またはバイナリを配布する
    mitigation: SLSA v1.1 Build L3 独立署名・SRI 検証・耐量子リリース署名・Actions SHA 固定
    policy: POL-CRYPTO-AGILITY
  - id: T-REPUD-01
    category: Repudiation
    asset: AI エージェント修正パッチ・本番公開操作
    scenario: 自律修正や緊急変更の根拠・承認履歴が追跡不能になる
    mitigation: Git コミット履歴・Passkey 承認証跡・透明性ログ記録
    policy: POL-AGILE-DEFENSE
  - id: T-INFO-01
    category: Information Disclosure
    asset: 公文書・機密文書・個人データ・暗号文通信
    scenario: サーバ侵害または HNDL による将来の量子解読で平文データが露出する
    mitigation: Zero-Upload 実行・E2EE リレー・ハイブリッド耐量子暗号・暗号学的消去
    policy: POL-ZERO-UPLOAD
  - id: T-DOS-01
    category: Denial of Service
    asset: XML / PDF / Markdown / Regex パーサ
    scenario: 巨大展開爆弾・深層再帰・ReDoS 入力でブラウザまたはサーバレス関数を停止させる
    mitigation: 入力バイト数・再帰深度・展開倍率の明示上限と線形時間評価
    policy: POL-MEMORY-SAFE
  - id: T-ELEV-01
    category: Elevation of Privilege
    asset: AI エージェント実行環境・コンテンツ描画面
    scenario: 文書内プロンプト注入または悪性 HTML によりツール権限・XSS 実行権を奪う
    mitigation: Content Does Not Execute・Strict-CSP・iframe サンドボックス・MCP 最小権限
    policy: POL-NO-EXEC-CONTENT
```

続いて、露出最小化を監査可能な形で記録する DPIA 統制台帳を定義する。

```dpia
title: データ露出最小化・保存期限統制 DPIA
legal_basis: ["POL-ZERO-UPLOAD", "POL-DATA-MINIMIZATION", "POL-CRYPTO-AGILITY"]
dpo: security-office@example.org
review_date: "2027-06-30"
risks:
  - id: THREAT-EXFIL
    title: クラウド侵害時の機密文書・個人データ大量窃取
    impact: high
    mitigation: 非収集優先・サーバ側平文保管の禁止・E2EE 配送・保存期限到来時の暗号学的消去
    refs: ["req:SEC-ARCH-01", "req:SEC-ARCH-03", "req:SEC-DATA-01"]
  - id: THREAT-HNDL-DOC
    title: 傍受済み暗号化配送データの将来的な量子解読
    impact: high
    mitigation: 鍵交換をハイブリッド耐量子 KEM（付録 B）へ移行し古典併存ラップを禁止する
    refs: ["req:SEC-PQC-01"]
controls:
  - id: CTRL-ZERO-UPLOAD
    title: Zero-Upload / connect-src 'none' 強制
    status: active
  - id: CTRL-E2EE-VAULT
    title: ゼロ知識 E2EE リレーおよびクライアント側暗号化保管庫
    status: active
  - id: CTRL-EPHEMERAL-FORK
    title: 隔離 Git ワークスペース基盤および短命トークン (TTL 1800s)
    status: active
```

## 1.6 合成脅威インテリジェンス（STIX 2.1 モデル）

自律型マルチエージェントによる高頻度偵察・API 列挙の振る舞い指標を STIX 2.1 形式で標準化する。以下の ID・ドメインはすべて訓練・検証用の合成データである。

```stix preview layout=tree
{
  "type": "bundle",
  "id": "bundle--1f0a2b3c-4d5e-4f6a-8b9c-0d1e2f3a4b5c",
  "objects": [
    {
      "type": "indicator",
      "spec_version": "2.1",
      "id": "indicator--2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d",
      "created": "2026-12-20T01:00:00Z",
      "modified": "2026-12-20T01:00:00Z",
      "name": "高頻度 Dead API 探索・認証エラーバースト指標",
      "pattern_type": "stix",
      "pattern": "[network-traffic:dst_ref.value = 'api-probe.example.org' AND network-traffic:protocols[*] = 'https']",
      "valid_from": "2026-12-20T01:00:00Z"
    },
    {
      "type": "domain-name",
      "spec_version": "2.1",
      "id": "domain-name--3b4c5d6e-7f8a-4b9c-8d0e-2f3a4b5c6d7e",
      "value": "api-probe.example.org"
    },
    {
      "type": "observed-data",
      "spec_version": "2.1",
      "id": "observed-data--4c5d6e7f-8a9b-4c0d-9e1f-3a4b5c6d7e8f",
      "created": "2026-12-20T01:01:00Z",
      "modified": "2026-12-20T01:01:00Z",
      "first_observed": "2026-12-20T00:58:00Z",
      "last_observed": "2026-12-20T00:59:30Z",
      "number_observed": 120,
      "object_refs": ["domain-name--3b4c5d6e-7f8a-4b9c-8d0e-2f3a4b5c6d7e"]
    },
    {
      "type": "sighting",
      "spec_version": "2.1",
      "id": "sighting--5d6e7f8a-9b0c-4d1e-8f2a-4b5c6d7e8f9a",
      "created": "2026-12-20T01:02:00Z",
      "modified": "2026-12-20T01:02:00Z",
      "sighting_of_ref": "indicator--2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d",
      "observed_data_refs": ["observed-data--4c5d6e7f-8a9b-4c0d-9e1f-3a4b5c6d7e8f"],
      "count": 120
    }
  ]
}
```

## 1.7 第1章 規範要件

:::requirement{id=SEC-ARCH-01 title="ゼロアップロード原則の強制" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=core profile=all}
機密文書・公文書の検査・描画・署名検証を行うオフラインビューアおよびコア検証モジュールは、外部ネットワーク送信を伴わずに処理を完結させなければならない。サーバ側への文書アップロード機能は明示的オプトインなしに有効化してはならない。
:::

:::requirement{id=SEC-ARCH-02 title="コンテンツ非実行原則" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=core profile=all}
著者・外部投稿者・AI エージェントが作成する本文・フロントマター・図表・添付ファイル内のいかなる文字列も、オペレータの明示的な構成許可なくスクリプトまたはシェルコマンドとして実行してはならない。
:::

:::requirement{id=SEC-ARCH-03 title="クライアント側暗号化と平文非保持" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=services profile=cloud}
クラウド上で機密データまたは個人識別情報を中継・保管するコンポーネントは、クライアント側暗号化（ハイブリッド PQC 対応 E2EE エンベロープまたは端末内鍵派生保管庫）を適用し、リレーおよびストレージ事業者から平文が復号不能であることを設計上保証しなければならない。
:::

:::requirement{id=SEC-ARCH-04 title="公開 API 資産台帳と Dead API 撤去" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=operations profile=cloud}
公開インターネットに面する全 API エンドポイントは資産台帳へ登録し、参照ゼロの廃止済みエンドポイント（Dead API）を検知から {{dead_api_days}} 暦日以内に無効化または削除しなければならない。
:::

## 1.8 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack における構造防御マッピング]
本節は非規範情報であり、Sorane Stack の採用を要求しない。Sorane Stack では各原則を次のように具現化している。
- `SEC-ARCH-01`（ゼロアップロード）: `sorane-xml`・`sorane-pdf`・`sorane studio` Mode 1 が Wasm + `connect-src 'none'` で動作する。
- `SEC-ARCH-03`（クライアント側暗号化）: `soraneSend` が `X-Wing` + `AES-256-GCM` E2EE リレーを提供し、`mikaki` が WebAuthn PRF 派生鍵による [[term:owner-vault]] を提供する。
- `SEC-ARCH-02`（非実行）: `sorane-mark` / `sorane-sites` が静的出力と Strict-CSP、`:::internal-only` のビルド時除外を実装する。
- 適合ティア（1.1）の適用例: **Tier 1** = `mikaki`, `send`, `sorane`（`sorane-mcp` / `studio`）, `sites`（`admin-worker`）, `moji`（認証・レビュー）, `faq`（AI 検索バックエンド）／ **Tier 2** = `trust`, `pdf`, `xml`, `mark`, `typeset`, `font`, `okfc`（ネイティブ読取専用 SQLite アダプタ枠。`font`・`typeset`・`okfc` は暗号・PQC 実行要件の対象外）／ **Tier 3** = `sorane.dev`, `pp2026`, `pqc`, `sites` 静的出力, 下流 `docs`（`www/`・`worker/`・Gemini ゲート・CI/BOM・`crates/sorane-*` を厳格適合対象とし、`upstream/main` 由来の `ibis-*` 本体は ADR-0001 に従い非改変）。
:::
