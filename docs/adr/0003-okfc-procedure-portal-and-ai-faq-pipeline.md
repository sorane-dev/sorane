# ADR-0003: OKFC 手続きポータル連携・定期再ビルド・AI FAQ 調製パイプライン

- **ステータス**: Accepted（Phase A〜D 実装済み）
- **決定日**: 2026-12-30
- **対象リポジトリ**: `sorane-dev/okfc`, `sorane-dev/sites`, `sorane-dev/send`, `sorane-dev/sorane`（正本: `sorane-dev/sorane`）
- **関連文書**: [横断アーキテクチャ設計書](../architecture.md) / [ADR-0001: エコシステム境界と `docs` 分離方針](0001-ecosystem-boundaries-and-docs-separation.md) / [ADR-0002: Phase 1B 移管設計](0002-phase1b-gov-and-trust-migration.md) / [`soraneSend` 対話申請コンシェルジュ UX 設計書](https://github.com/sorane-dev/send/blob/main/docs/design/procedure-concierge-ux-ja.md) / [`soraneSites` OKFC multi-unit packing](https://github.com/sorane-dev/sites/blob/main/design/okfc-units.md)

---

## 1. 背景と動機（Context）

`sorane-dev/send` の `/app/guide/` 実装により、URL ごとにカスタマイズされた FAQ と手続きセットの範囲で「相談 → 要件確認 → 手続き勧奨 → チャット内申請書記入 → Wallet / GitHub OAuth 引き出し → E2EE 暗号化提出」を一気通貫で提供できるようになった（防災デモ `#demo=disaster-bcp`、Sorane 参加デモ `#demo=sorane-onboarding`）。

一方で、以下の構造課題が明確になった。

1. **FAQ の更新・再ビルド経路の不足**: 現状の FAQ は `send` 側のビルド／コード内に埋め込まれており、設計書や `SORANE-SEC-STD` の改定に合わせて FAQ マスターを継続編集し、深夜 Cron やリリースタイミングで自動再ビルドする運用経路がない。
2. **既存資産の重複回避**: `sorane-dev/sites` にはすでに OKF v0.3 `type: faq`（`generated` / `verified` / `sources` / `stale_after` / `aiDisclosureNote`）、`data/faq.json` 出力、マルチユニット `.okfc` パック（`okf/units/*.okfc` + `okf/registry.json`）、Mikaki Passkey 認証＋承認付き `admin-worker` / `ssg-worker` / `publish-webhooks` が揃っている。`send` 側で FAQ CMS を再実装すべきではない。
3. **知識と手続きスキーマの統一配布**: `sorane-dev/okfc` は Schema 1 の SQLite + FTS5 コンテナ読取を提供する。FAQ だけでなく、`send` の手続きスキーマ（`.procedure.md`）やポータル勧奨定義も同一 `.okfc` に格納できれば、オフライン配布・AI 検索・暗号署名検証が Sorane Stack 全体で一本化できる。
4. **AI による FAQ 調製の安全なインターフェース**: FAQ の作成・陳腐化検知・検索評価を AI エージェントで効率化しつつ、推測混入や未承認公開を防ぐ決定的ツール境界が必要である。

---

## 2. 決定事項（Decision）

### 2.1 スタック 4 層の明確な責任分界（非重複の徹底）

| 層 | リポジトリ | 責任範囲（持つもの） | 明確に持たないもの |
| --- | --- | --- | --- |
| **L0** | `sorane-dev/okfc` | OKFC Schema 1 互換コンテナ仕様・読取・FTS5 検索・メタデータ検査コア | `send` の暗号・`sites` の HTML 生成 |
| **L1** | `sorane-dev/sites` | OKF 正本（`faq` / `procedure` / `portal`）の編集・検証・人間承認（`admin-worker`）・深夜 Cron / リリース再ビルド（`ssg-worker` / CI）・未署名 `.okfc` / `data/faq.json` / `okf/registry.json` 生成・公開 | 主催者秘密鍵・COSE 封筒・PII・申請台帳 |
| **L1** | `sorane-dev/send` | `.okfc` / `data/faq.json` を入力とした主催者 `did:jwk` による `ProcedurePortalV1` / `SpotFormV2` 署名、`/app/guide/` の署名検証・対話勧奨・チャット内入力・Wallet / OID4VP / GitHub OAuth 引き出し・E2EE 提出・台帳回収・VC 発行 | FAQ CMS・HTML SSG |
| **L2** | `sorane-dev/sorane` | 横断 ADR 正本、および AI FAQ 調製オーケストレーション（`faq_diff_sources` / `faq_lint` / `faq_eval` / `faq_propose` の統一 CLI / MCP インターフェース） | ランタイムデータ・公開鍵管理 |

### 2.2 OKFC Schema 1 互換での手続き・提出スキーマ同梱規約

既存の `okfc_meta`, `concepts`, `chunks`, `sources`, `verified`, `concepts_fts` テーブルを破壊変更せず（`schema_version = 1` を維持し、現行 `sorane-okfc` v0.1.0 で無改造読取可能）、以下の `concepts` 種別規約を採用する。

| 種別 | `concepts.id` | `concepts.type` | `body_format` | 格納内容 |
| --- | --- | --- | --- | --- |
| **FAQ** | `faq/<slug>` | `faq` | `markdown` | 既存互換＋`frontmatter` に `keywords`, `category`, `related_procedure_ids`, `contact` |
| **手続きスキーマ** | `procedure/<procedure_id>` | `procedure` | `procedure-md` | `frontmatter` = `sorane.procedure.template.v1` YAML、`body` = 申請案内 Markdown |
| **窓口ポータル定義** | `portal/<portal_id>` | `portal` | `json` | `triage_questions`, `procedures` 勧奨ルール、`triggers`, `eligibility`, `fallback_guidance`, `quick_prompts` |

#### 決定的コンテナダイジェストと暗号署名の分離

- **未署名・決定的ビルド（`sites`）**: `okfc-pack` は `concepts` を `id` 昇順でソートした `(id, type, source_hash)` 列から決定的 SHA-256（`sorane.content_sha256`）を算出し、`okfc_meta` に記録する。
- **独立署名ステップ（`send`）**: 主催者端末・HSM・署名専用 CI は、`.okfc` 内の全 `procedure` の検証と `SpotFormV2` コンパイルを実行した上で、`sorane.content_sha256`（または `okfc_sha256`）をバインドした `ProcedurePortalV1` に主催者 `did:jwk` で `COSE_Sign1` 署名する。
- **オフライン／オンライン両対応**:
  - **オフライン配布（Signed OKFC）**: `okfc_meta` に `sorane.send.organizer_did`, `sorane.send.portal_id`, `sorane.send.portal_token` を付与した `.okfc` を生成する。
  - **オンライン大容量配布**: リレー `/api/delivery/v1/forms/:id`（64 KiB 上限）にポータル定義を置き、外部参照 `faq_pack_ref` / `okfc_pack_ref`（URL + SHA-256 ピン留め）で数百件規模の FAQ へスケールする。

### 2.3 定期（深夜 Cron）・リリース時再ビルドと固定 URL 署名ポインタ

再ビルドは次の 3 トリガを同一パイプラインで起動する。

1. **深夜 Cron**（定期的な鮮度・リンク・`stale_after` 点検と承認済み差分の反映）
2. **設計書・テンプレートのリリース／マージ**（`sorane/docs/`・`SORANE-SEC-STD`・`.procedure.md` 更新時）
3. **`admin-worker` での `publisher` / `owner` 即時承認**（`publish-webhooks.ts` 経由の通知）

URL の安定性と改ざん耐性を両立するため、`sites` 側が **`.well-known/sorane-portal.json`**（主催者 `did:jwk` 署名付き：`schema`, `organizer_did`, 単調増加 `seq`, `portal_id`, 任意の `okfc_url` / `okfc_sha256`, `updated_at`, `proof`）を公開する。`/app/guide/#site=<host>&owner=<keyHash>` は署名と `seq` を検証して常に最新の承認済みセットを開く（既存のハッシュ直接指定 `/app/guide/#<portal_id>` も併用維持する）。

### 2.4 AI による FAQ 調製インターフェース（4 ツール × 人間承認ゲート）

OKF v0.3 の来歴メタデータ（`generated`, `verified`, `sources`, `stale_after`, `digitalSourceType`, `aiDisclosureNote`）を機械可読プロトコルとして活用し、AI エージェント向けに 4 つの決定的ツールを統一提供する。

| ツール / コマンド | 役割 |
| --- | --- |
| **`faq_diff_sources`** | 一次ソース（`sorane/docs/`・`SORANE-SEC-STD`・`.procedure.md`）の Git 差分から、根拠が更新され陳腐化した既存 FAQ と未カバー新規トピックを構造化 JSON で抽出する。 |
| **`faq_lint`** | 出典リンク実在、数値・バージョン整合、`related_procedure_ids` 存在、文字数上限、重複質問、PII 非混入、`aiDisclosureNote` 必須を検証し、AI の自己修正ループへ構造化診断を返す。 |
| **`faq_eval`** | ゴールデン想定質問集に対して `searchPortalFaqs` / OKFC FTS5 の Top-1 / Top-3 命中率および範囲外フォールバック精度を定量採点する。 |
| **`faq_propose`** | `faq_lint`・`faq_eval` 通過差分のみを隔離ブランチ（PR）または Cloudflare Artifacts フォーク（`admin-worker` proposal、`verified: null`）として提出する。本番への直接公開は禁止する。 |

```mermaid
flowchart LR
  subgraph Sources["一次ソース (Git / Artifacts)"]
    Docs["設計書・SORANE-SEC-STD"]
    Procs[".procedure.md テンプレート"]
  end

  subgraph L2["L2: AI 調製インターフェース (sorane CLI / MCP)"]
    Diff["faq_diff_sources"]
    Lint["faq_lint (決定的検証)"]
    Eval["faq_eval (検索評価)"]
    Prop["faq_propose (verified: null)"]
  end

  subgraph Sites["L1: マスター管理・定期ビルド (sites)"]
    Admin["admin-worker (人間承認・verified 付与)"]
    SSG["ssg-worker / CI (深夜 Cron・リリース)"]
    OKFC["未署名 .okfc (Schema 1) + data/faq.json"]
  end

  subgraph Send["L1: 署名・対話窓口・提出 (send)"]
    Sign["署名ステップ (did:jwk / COSE_Sign1)"]
    Guide["/app/guide/ (相談 → 勧奨 → 入力 → Wallet/GitHub → E2EE)"]
    Relay["リレー /forms/:id + 台帳回収 + VC 発行"]
  end

  Docs --> Diff
  Procs --> Diff
  Diff --> Lint --> Eval --> Prop
  Prop -->|"PR / Artifacts fork"| Admin
  Admin -->|"承認 / 深夜 Cron / リリース"| SSG
  SSG --> OKFC
  OKFC -->|"sorane.content_sha256"| Sign
  Sign -->|"署名済みポータル / Signed OKFC"| Guide
  Guide --> Relay
```

---

## 3. セキュリティ・整合性不変条件（Invariants）

1. **鍵隔離（No Signing Keys in SSG）**: `sites`（`ssg-worker` / `public-worker`）には主催者秘密鍵を一切渡さない。暗号署名は `send` 境界で独立実行する。
2. **Content-Hash Pinning & Fail-Closed**: `.okfc` や `data/faq.json` の `sorane.content_sha256` / ファイル SHA-256 が `COSE_Sign1` 署名内ダイジェストと 1 バイトでも一致しない場合は起動を拒否する。
3. **No Unverified AI Publish**: `verified` 未付与（AI ドラフト状態）の FAQ や `faq_lint` 失敗コンテンツは、本番 `.okfc` / ポータルビルドへ絶対に含めない。
4. **Zero-PII in OKFC & Sites**: `.okfc` および `sites` 公開成果物には個人情報を一切含めず、PII は `send` の端末内処理および E2EE 封筒内に閉じ込める。
5. **OKFC Schema 1 Backward Compatibility**: `sorane-okfc` v0.1.0 が追加テーブルを要求せず `inspect` / `concept` / `search` できる構造を維持する。

---

## 4. 段階的実装ロードマップ（Phase A〜D）

- **Phase A（`sites` 基盤拡張 — 実装済み）**: `@sorane/okf` の `TYPES_03` に `procedure` / `portal`（`sorane-okf/0.3`）対応を追加し、`faq-data.ts` へ `id` / `keywords` / `category` / `related_procedure_ids` / `sources` 任意出力を追加、`okfc-pack.ts` へ決定的 `sorane.content_sha256` を記録する。
- **Phase B（`send` 取り込み・署名・大容量参照 — 実装済み）**: `protocol/procedure-portal.ts` へ `faq_pack_ref` / `okfc_pack_ref`（SHA-256 検証付き）を追加し、`sites` 出力（`data/faq.json` / `.okfc`）＋ `.procedure.md` から署名済み `ProcedurePortalV1` / Signed OKFC を生成する CLI（`scripts/pack-procedure-portal.mjs`）を実装する。
- **Phase C（AI FAQ 調製 CLI/MCP & 定期ビルド — 実装済み）**: `faq_diff_sources` / `faq_lint` / `faq_eval` / `faq_propose` を実装し、GitHub Actions（深夜 Cron + 設計書マージ時）で `sorane-onboarding` 向け FAQ マスター検証・再ビルドを自動化する。
- **Phase D（`admin-worker` UI 統合 & 固定 URL ポインタ — 実装済み）**: `sites` `admin-worker` へ AI 調製差分承認 UI を追加し、`publish-webhooks.ts` と `.well-known/sorane-portal.json`（`seq` 単調増加）で `/app/guide/` の固定 URL 自動更新を完成させる。

---

## 5. トレードオフと再検討トリガー（Consequences & Revisit Triggers）

### トレードオフ
- ビルド（`sites`）と署名（`send`）を分離するため、深夜 Cron での完全自動公開を行う場合は、署名ステップの運用（署名専用 KMS / CI OIDC / 翌朝承認ボタン等）を別途設計する必要がある。

### 再検討トリガー
- ブラウザ Wasm 側で `.okfc` の構造化フィールド検索（`struct_fields` / Schema 2）が必須になったとき。
- ブラウザ内での直接 `.okfc` SQLite 読取の需要が、軽量な `data/faq.json` / `faq_pack_ref` を上回ったとき。
