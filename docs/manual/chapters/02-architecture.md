# 第2章 アーキテクチャと境界設計

> **正本参照**: エコシステム全体の詳細設計・適合ティア割当・信頼境界図（`DLV-04`）・DFD / STRIDE 脅威モデル（`DLV-05`）・IAM / 暗号配置（`DLV-08`）の正本は英語規範仕様 **[`SORANE-ARCH`](https://sorane.dev/architecture/toc.html)**（`docs/architecture/`）に集約されています。本章はマニュアル利用者向けの要約です。

Sorane エコシステムは 4 層構造（Layer 0 基盤クレート、Layer 1 ドメイン基盤・公開サービス、Layer 2 統合 CLI・MCP・Studio、および下流 `docs`）で責務とライセンス境界を厳格に分離しています。

## 全体構成図

```mermaid
flowchart TB
  subgraph L0["Layer 0: Pure-Rust / Sans-IO / Wasm コア (MIT OR Apache-2.0)"]
    trust["sorane-trust v0.2.1"]
    pdf["sorane-pdf v0.2.0"]
    xml["sorane-xml v1.3.0"]
    gov["sorane-gov v0.1.0"]
    mark["sorane-mark v1.2.0"]
    typeset["sorane-typeset v1.3.0"]
    font["sorane-font v0.1.0"]
    okfc["sorane-okfc v0.1.0"]
  end

  subgraph L1["Layer 1: ドメイン基盤・公開サービス"]
    send["sorane-send"]
    mikaki["mikaki (Passkey / OIDC / Vault)"]
    sites["sorane-sites (OKF SSG)"]
    moji["moji (文選書体 / KAGE)"]
  end

  subgraph L2["Layer 2: 統合ワークベンチ (sorane-dev/sorane)"]
    studio["統一 sorane CLI / sorane mcp / sorane studio"]
  end

  subgraph Down["下流コンシューマ (AGPL-3.0-only)"]
    docs["soraneDocs (ibisOffice フォーク)"]
  end

  pdf --> trust
  xml --> trust
  xml --> pdf
  gov --> xml
  xml -.-> mark
  typeset -.-> mark
  L0 --> L1
  L0 --> L2
  L1 --> L2
  L0 -.->|"crates.io 一方向消費"| Down
```

## 依存不変条件（Invariants）

1. **`sorane-trust` は XML にも PDF にも依存しない。**
2. **`sorane-pdf` は `sorane-xml` に依存しない。** PDF 埋込 XML や XFA の再帰監査は、抽出バイト列を上位の `sorane-xml` へ渡して実行します。
3. **`sorane-gov` は `sorane-xml`（および任意で `sorane-trust`）のみに依存し、逆方向依存は禁止する。**
4. **コア層（Layer 0–2）は `sorane-dev/docs`（`AGPL-3.0-only`）へ一切依存しない。**

## `sorane studio` と 3 実行モード

将来の統合ワークベンチ `sorane studio` は、1 本の静的 Strict-CSP SPA + Wasm フロントエンドと薄い `WorkspaceBackend` 抽象により、以下の 3 モードで同一体験を提供します。

- **Mode 1: Zero-Backend（PWA）** — Cloudflare Pages の静的配信のみで、OPFS / File System Access API を使って完全ローカル完結。
- **Mode 2: Local Web Server（`sorane studio`）** — ローカル Git リポジトリ直読、ファイル監視、ローカル MCP（stdio/HTTP）、高速ネイティブ組版、PC/SC IC カード橋渡し。
- **Mode 3: Cloudflare Deploy** — Worker + **`Cloudflare Artifacts`**（`env.ARTIFACTS` による隔離フォーク・短命トークン・`cf.artifacts.repo.pushed` 自動監査）+ `mikaki` OIDC / Passkey 承認ゲート + Remote MCP。

```mermaid
sequenceDiagram
  participant Agent as AI エージェント
  participant Worker as Studio Worker (env.ARTIFACTS)
  participant Art as Cloudflare Artifacts (Git)
  participant Human as 人間 (Studio UI + mikaki)

  Human->>Worker: AI 作業開始を承認
  Worker->>Art: repo.fork() + createToken("write", ttl)
  Worker-->>Agent: 隔離フォーク URL + 短命トークン
  Agent->>Art: git push (Markdown / OKF / 申請 XML)
  Art-->>Worker: cf.artifacts.repo.pushed イベント
  Worker->>Worker: 自動 lint / CDR / 差分検査
  Human->>Art: Studio Wasm プレビュー & 軽量編集
  Human->>Worker: Passkey 承認・本流統合・トークン失効
```
