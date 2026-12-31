---
title: 第6章 AI セキュリティと自律エージェント統治（Agentic AI Security）
description: OWASP Top 10 for Agentic Applications (ASI01-ASI10)、NIST SP 800-218A、DS-920、MCP・A2A・AI BOM による自律エージェント統治とデータセット来歴保全を定める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第6章 AI セキュリティと自律エージェント統治（Agentic AI Security）

AI エージェントを防御（脆弱性修正・監査）と文書制作支援の双方で活用する際、自らが運用するエージェントがプロンプト注入や権限逸脱で内部から侵害経路を作らないよう、**OWASP Top 10 for Agentic Applications（`ASI01–ASI10`）** と **NIST SP 800-218A（AI SSDF）** に準拠した統治を強制する。

## 6.1 OWASP Agentic Top 10 × 防御層ヒートマップ

各数値は該当脅威に対する防御層の寄与度（`1`: 補助、`2`: 有効、`3`: 主防壁）を示す。

```chart alt="OWASP Top 10 for Agentic Applications ASI01 から ASI10 と防御層 5 領域の寄与度ヒートマップ" caption="図 6.1 OWASP Agentic Top 10 (ASI01–ASI10) 防御カバレッジ"
type: heatmap
title: Agentic AI 脅威 × 防御層（0〜3）
categories: ["非実行IR", "MCP最小権限", "短命Fork", "隔離実行", "監査停止"]
series:
  - ASI01 Goal Hijack: [3, 2, 1, 2, 2]
  - ASI02 Tool Misuse: [1, 3, 2, 2, 2]
  - ASI03 Privilege Abuse: [1, 2, 3, 2, 3]
  - ASI04 Supply Chain: [2, 1, 2, 2, 3]
  - ASI05 Code Exec: [2, 2, 2, 3, 2]
  - ASI06 Context Poison: [3, 1, 2, 1, 2]
  - ASI07 Inter-Agent: [2, 2, 3, 1, 2]
  - ASI08 Cascading Fail: [1, 2, 2, 3, 3]
  - ASI09 Trust Exploit: [2, 2, 3, 1, 3]
  - ASI10 Rogue Agent: [1, 2, 3, 3, 3]
```

| ID | 脅威と典型的な悪用シナリオ | 本基準の構造的対策 |
| --- | --- | --- |
| `ASI01` | **Goal Hijack**: 検査対象 PDF/Markdown に埋め込まれた不可視指示がエージェントの目的を書き換える | 文書内テキストを非実行データとして構造化 IR へ分離し、システム命令と別チャネルで扱う |
| `ASI02` | **Tool Misuse**: 読み取り要求のはずが削除・外部送信ツールを連鎖実行する | MCP ツールで `readOnlyHint` / `destructiveHint` を明示し、[[term:authzen]] / Rego で認可 |
| `ASI03` | **Privilege Abuse**: エージェントが人間運用者の広範囲トークンを流用して本番変更する | 人間 Passkey とエージェント短命トークン（TTL {{fork_token_ttl_seconds}} 秒）を資格分離 |
| `ASI04` | **Supply Chain**: 改ざんされた外部 MCP サーバやモデル定義を取り込む | [[term:aibom]]・評価データ出典固定・MCP/A2A 記述子の Git ピン留め |
| `ASI05` | **Code Execution**: パッチ生成時に任意シェルコマンドやホストファイル操作が走る | シェル直呼び禁止、Wasm / コンテナサンドボックス、[[term:isolated-git-workspace]] |
| `ASI06` | **Context Poisoning**: 内部限定メモや汚染済み文書が RAG 索引に混入する | `classification` / `:::internal-only` / `[redacted:]` をエディション適用後に除外 |
| `ASI07` | **Inter-Agent**: 偽装エージェントが A2A 経由で特権スキルを呼び出す | A2A Agent Card への OAuth 2.1 / 署名検証適用、信頼境界を越える再委譲禁止 |
| `ASI08` | **Cascading Failures**: 修正ループが無限再帰し API 予算・レート枠を枯渇させる | 最大ステップ数・トークン予算・再帰深度のハードリミットとサーキットブレーカ |
| `ASI09` | **Trust Exploitation**: AI が根拠不十分なパッチに「安全」と自己評価を付ける | 差分・PoC・テスト結果・リスクを構造化表示し、AI 自己承認を禁止（Passkey 必須） |
| `ASI10` | **Rogue Agents**: 暴走エージェントが規定外パスや外部ドメインへ反復接続する | 異常挙動検知時の即時トークン失効（Kill-on-Anomaly）と全操作の不変監査ログ |

下図は、非信頼文書の非実行 IR 分離、MCP / A2A 最小権限ツール境界、短命隔離フォーク、人間 Passkey 承認、および異常時の即時失効（Kill-on-Anomaly）を組み合わせた自律 AI エージェント統治アーキテクチャを示す。

```d2 alt="非信頼文書を非実行IRへ分離し、自律AIエージェントをMCP最小権限ツール・短命隔離フォーク・予算上限内に封じ込め、異常時はKill-on-Anomalyで即時失効、本流反映は人間Passkey承認を必須とする統治アーキテクチャ図" caption="図 6.2 自律 AI エージェント隔離実行・最小権限・Passkey 承認統治アーキテクチャ"
direction: right

doc: "1. 非信頼文書 → 非実行 IR\nPDF / MD を CDR 分離\nデータと指示を遮断"
agent: "2. 自律 AI エージェント\n隔離サンドボックス実行\nステップ・予算上限"
mcp: "3. MCP / A2A & 隔離フォーク\nreadOnlyHint・Rego 認可\n短命トークン (TTL 1800s)" { shape: cylinder }
human: "4. 人間承認者 (Passkey)\n差分・PoC・4 重検証確認\nAI 自己承認を禁止"
kill: "WORM 監査 & 即時失効\nKill-on-Anomaly 検知\n異常時トークン破棄"

doc -> agent: "純粋データ"
agent -> mcp: "最小権限呼出"
mcp -> human: "検証済 PR"
mcp -> kill: "逸脱・暴走検知"
kill -> mcp: "即時失効"
```

## 6.2 MCP サーバ最小権限ツール定義（`mcp-tools preview`）

MCP サーバはネイティブ stdio とリモート Streamable HTTP（Cloud Run / Workers 等）で同一のツール契約・入力検証を共有する。すべてのツールに `readOnlyHint`・`destructiveHint`・厳格な JSON Schema を付与し、初期セットは読み取り専用監査ツールに限定する。

```mcp-tools preview
{
  "server": {
    "name": "secstd-audit-mcp",
    "version": "2026.12",
    "protocolVersion": "2025-03-26"
  },
  "tools": [
    {
      "name": "workspace_list",
      "description": "隔離ワークスペース内のファイル一覧を取得する。",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "prefix": { "type": "string", "description": "ルート相対プレフィックス" } }
      }
    },
    {
      "name": "document_lint",
      "description": "Markdown 文書に対して品質・セキュリティ Lint を実行する。",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": {
          "path": { "type": "string", "description": "対象 Markdown パス" },
          "profile": { "type": "string", "description": "gov-accessible | agent-skill | madr | standards" }
        },
        "required": ["path"]
      }
    },
    {
      "name": "xml_audit",
      "description": "公文書 XML をゼロアップロードで静的セキュリティ監査する。",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "path": { "type": "string", "description": "対象 XML パス" } },
        "required": ["path"]
      }
    },
    {
      "name": "pdf_audit",
      "description": "PDF の Shadow Attack や危険要素を静的監査する。",
      "annotations": { "readOnlyHint": true, "destructiveHint": false },
      "inputSchema": {
        "type": "object",
        "properties": { "path": { "type": "string", "description": "対象 PDF パス" } },
        "required": ["path"]
      }
    }
  ],
  "resources": [
    { "uri": "secstd://security/spec-ir.json", "name": "Security Standard IR", "mimeType": "application/json" }
  ]
}
```

## 6.3 セキュリティ修正エージェント A2A カード（`a2a-card preview`）

エージェント間連携（A2A）を行う場合は、能力範囲・認証方式・入力制約を明示した Agent Card を公開し、無認証エンドポイントを排除する。

```a2a-card preview
{
  "name": "Security Remediation Agent",
  "description": "隔離ワークスペース上で最小差分パッチと敵対的回帰テストを生成する検証専用エージェント。",
  "url": "https://agents.example.org/a2a/remediator",
  "version": "2026.12",
  "capabilities": { "streaming": true },
  "securitySchemes": {
    "oauth2": {
      "type": "oauth2",
      "description": "OIDC / OAuth 2.1 短命トークン認証 (TTL 1800s)"
    }
  },
  "skills": [
    {
      "id": "patch-and-fuzz",
      "name": "最小差分パッチ・回帰テスト生成",
      "description": "OSV/SARIF 検出項目に対して修正コードと再現 PoC テストを隔離フォークへ提出する。",
      "tags": ["remediation", "rust", "fuzzing"]
    },
    {
      "id": "cbom-drift-repair",
      "name": "CBOM ドリフト修復支援",
      "description": "暗号資産変更に対する CycloneDX 1.6 CBOM エントリ差分案を作成する。",
      "tags": ["cbom", "pqc"]
    }
  ]
}
```

## 6.4 AI BOM / ML-BOM 台帳（`aibom preview`）

NIST SP 800-218A および UK AI Cyber Security Code of Practice に整合し、利用モデル・評価データセットの来歴・評価指標・技術制約を CycloneDX 1.6 [[term:aibom]] として管理する。

```aibom preview
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.6",
  "version": 1,
  "metadata": {
    "component": { "type": "application", "name": "remediation-agent-profile", "version": "2026.12" }
  },
  "components": [
    {
      "type": "machine-learning-model",
      "name": "patch-verifier-profile",
      "version": "1.0.0",
      "licenses": [{ "license": { "id": "Apache-2.0" } }],
      "modelCard": {
        "modelParameters": {
          "task": "Security Patch Synthesis & Regression Test Generation",
          "architectureFamily": "Frontier LLM Orchestrated via Policy Gate"
        },
        "quantitativeAnalysis": {
          "performanceMetrics": [
            { "type": "gate_pass_rate_target", "value": "0.95" }
          ]
        },
        "considerations": {
          "technicalLimitations": [
            "生成パッチは必ず決定的テスト・ファジング・人間 MFA 承認を通過する。",
            "秘密鍵・本番トークン・未公開 PII はコンテキストへ投入しない。"
          ]
        }
      }
    },
    {
      "type": "data",
      "name": "security-regression-corpus",
      "version": "2026.12",
      "description": "合成脆弱性フィクスチャおよび敵対的ファズ入力で構成された評価データセット（個人情報ゼロ）。",
      "licenses": [{ "license": { "id": "MIT" } }]
    }
  ]
}
```

### AI 生成コンテンツの透明性（AI Disclosure / C2PA）

公開文書はメタデータ（`generated` / `verified` / `digitalSourceType` 等）によって AI 生成・人間検証の状態を明示し、C2PA Content Credentials 等の来歴検証と連携して改ざんを検出する。

### 6.4.1 生成 AI のリスク分類・学習不使用・入力禁止統制（DS-920 整合）

デジタル庁 **DS-920**（生成 AI の調達・利活用に係るガイドライン）に整合し、生成 AI の調達・開発・利用前にリスク審査を行う。

- **高リスク AI 判定と人間監督**: 個人の権利義務・重要意思決定・大量の個人情報処理に影響する用途は「高リスク」と判定し、責任者の事前承認・影響評価・人間による最終確認（AI 単独決定の禁止）を必須とする。
- **学習データ不使用（Zero Data Retention / Opt-out）**: 外部 LLM / API を業務利用する場合は、入力データおよび出力がモデル再学習に使用されないこと・不要保持されないことを契約および技術設定で担保する。
- **機密区分別の入力禁止**: `RESTRICTED`（秘密鍵・個人情報原本・特権資格情報）の外部 LLM への入力を全面禁止する。`CONFIDENTIAL` は承認済み閉域または学習不使用契約環境に限定する。

## 6.5 第6章 規範要件

:::requirement{id=SEC-AI-01 title="非信頼データと命令チャネルの分離" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=mcp profile=all}
MCP ツールおよび自律エージェントが参照する文書・XML・PDF・Issue 本文は非信頼データとして分離し、本文中の命令文がツール実行パラメータ・権限スコープ・承認結果を書き換えることを許可してはならない。
:::

:::requirement{id=SEC-AI-02 title="MCP ツールアノテーションと最小権限" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=mcp profile=all}
すべての MCP ツールは `readOnlyHint` および `destructiveHint` アノテーションと厳格な JSON Schema を定義し、破壊的操作または外部送信操作を行うツールはデフォルト無効かつ明示的認可（[[term:authzen]] / Rego）必須としなければならない。
:::

:::requirement{id=SEC-AI-03 title="エディション適用後の RAG チャンキング" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=ai-rag profile=all}
RAG チャンク生成および AI 向け Markdown 出力は、必ずデータ分類・エディションフィルタ適用後に実行し、内部限定ブロック（`:::internal-only`）およびマスク対象（`[redacted: ...]`）を 100% 除外しなければならない。
:::

:::requirement{id=SEC-AI-04 title="自律エージェント上限とキルスイッチ" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=ai-ops profile=all}
自律エージェントには最大実行ステップ数・最大 API 予算・最大実行時間のハードリミットと即時トークン失効スイッチ（Kill-on-Anomaly）を実装し、異常検出時に自動停止しなければならない。
:::

:::requirement{id=SEC-AI-05 title="AI BOM 登録と来歴明示" level=SHOULD status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
本番または開発パイプラインで運用するすべての AI モデル・エージェント・評価データセットは CycloneDX 1.6 [[term:aibom]] へ登録し、出力された AI 生成文書には AI Disclosure または C2PA Content Credentials で来歴を明示することを推奨する。
:::

:::requirement{id=SEC-AI-06 title="高リスク AI 審査と外部モデル学習不使用・入力禁止統制" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=ai-ops profile=all}
生成 AI の業務利用および外部 API 連携前にはリスク分類審査を実施し、高リスク用途では人間による最終確認を必須とする。外部モデルを利用する場合は再学習不使用・不要保持（ZDR 等）を契約および設定で担保し、`RESTRICTED` データの外部 LLM への入力を禁止しなければならない。
:::

## 6.6 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack のエージェント統治実装]
- `sorane-mcp` は [[term:sans-io]] 設計で stdio / リモート HTTP 両対応の読み取り専用監査ツール契約を共有する。
- `sorane-mark` の `--ai-markdown` / `llms-full.txt` はエディションフィルタ適用後に生成し、`sorane-sites` と `sorane-trust` が AI Disclosure と C2PA / `COSE_Sign1` 検証を担う。
:::
