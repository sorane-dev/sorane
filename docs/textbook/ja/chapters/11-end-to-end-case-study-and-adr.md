---
title: 第11章 総合ケーススタディ、アーキテクチャ判断（ADR）とガバナンス
description: 第 0〜10 章の全要素を統合した次世代文書検証・暗号化共有・AI 監査プラットフォームの一気通貫設計、全体 DFD（Zone A〜E）、全レイヤー×決定的検証器の統合マップ、6 大トレードオフと実戦 ADR 記述例、Waiver 組織運用と国内外基準（デジタル庁 DS・NIST SSDF/SLSA・EU CRA/GDPR）対応マップを解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第11章 総合ケーススタディ、アーキテクチャ判断（ADR）とガバナンス

:::lead
第 0 章から第 10 章まで、要件・データ・トークン・クラウド・実装・暗号・テスト・サプライチェーン・AI 統治・本番運用のすべてを一本の流れで学んできました。最終章では、公文書・機密文書の検証と暗号化共有、AI 監査を行う次世代プラットフォームを題材に、**すべての知識を一気通貫で 1 つのシステムへ統合し、現実のトレードオフを [[term:adr]] と組織ガバナンスとして定着させる方法**を総仕上げとして確認します。
:::

## 11.1 要件定義と適合ティアの割り当て（過剰設計を避け、急所に集中する）

これから設計するのは、自治体・企業間で公文書および機密文書を扱う次世代プラットフォームです。事業要件は次の 4 つに整理されます。

1. 利用者が公的 XML / PDF 文書を開き、構造と電子署名を**安全に閲覧・検証**できる。
2. 特定の相手やテナント間で機密文書を**暗号化して共有**し、期限到来や削除要求で確実に消去できる。
3. 文書や設定・PR の監査に **AI エージェント（[[term:mcp]]）および社内 [[term:rag]]** を活用する。
4. 公開ポータル、仕様書、技術文書、配布成果物を継続的にビルド・配信する。

まず第 1 章の原則に従い、システム全体を「一律の最大統制」にせず、扱うデータ機密性と公開面に応じてコンポーネントごとに **Tier 1 / 2 / 3** を切り分けます。

| コンポーネント | 役割 | 適合ティア | 根拠と重点統制 |
| --- | --- | --- | --- |
| 認証・BFF・トークン基盤（Passkey / [[term:oidc]]） | 本人確認・`__Host-` Cookie・[[term:dpop]]・[[term:token-exchange]] | **Tier 1** | 全社認証の根幹。[[term:zsp-jit]]・[[term:break-glass]]・負例認可マトリクス |
| E2EE 暗号化配送リレー・共有 API | 暗号文の中継・TTL 保管・削除・RLS 隔離 | **Tier 1** | 機密データ経由点。ハイブリッド [[term:pqc]]・[[term:crypto-shredding]]・[[term:kill-switch]] |
| AI 監査ゲートウェイ / MCP / RAG 基盤 | 隔離ワークスペース・検索前 ACL・文書 Lint | **Tier 1** | 非実行 IR・最小権限スキーマ・[[term:tool-poisoning]] 対策・Passkey [[term:hitl]] |
| 監査ログ・不変バックアップ基盤 | WORM 証跡保全・Sigma 検知・復旧 | **Tier 1** | 別クラウドアカウント・別 KMS 鍵・定期リストア訓練 |
| 文書パーサ / 署名検証コア（Rust + Wasm） | PDF / XML / 署名検証・[[term:cdr]] | **Tier 2** | `#![forbid(unsafe_code)]`・[[term:sans-io]]・5 項目上限・[[term:fuzzing]]・再現可能ビルド |
| 公開ポータル・説明書・静的サイト | 静的 HTML / PDF / EPUB 配信 | **Tier 3** | [[term:strict-csp]]・HSTS `preload`・SHA-384 [[term:sri]]・CI 40 桁 SHA 固定 |

## 11.2 全体 DFD と信頼境界・データ・トークン・クラウド・運用の統合設計

コンポーネントを並べるだけでは全体像は見えません。点線の[信頼境界]{.index term="信頼境界" sort="しんらいきょうかい"}（Zone A〜E）を引いて、「**何が端末から出ないか**」「**どの境界でどのトークンとどの検証器が働くか**」を 1 枚の [DFD]{.index term="DFD (データフロー図)" sort="dfd"} に落とします。

```d2 alt="端末内Wasmで文書検証とCDRを完結するZone A、BFFとPasskeyとDPoPとCSPを強制するZone B、Private VPCとmTLSとToken ExchangeとRLSとPQC暗号化リレーとEgress制御を備えたZone C、隔離AIとRAGとCIと独立SLSA L3 ObserverのZone D、別アカウントのWORM監査ログと不変バックアップのZone Eを結ぶ総合アーキテクチャ図" caption="図 11.1 次世代文書検証・暗号化共有・AI 監査プラットフォームの全体信頼境界"
direction: down

z_client: "Zone A: 端末・ブラウザ（非信頼）" {
  style.stroke-dash: 4
  viewer: "Wasm 文書ビューア (Tier 2)\nゼロアップロード検証・CDR\nStrict-CSP + Trusted Types + SRI"
  portal: "静的ポータル (Tier 3)\nHSTS preload / security.txt"
}

z_edge: "Zone B: 公開エッジ / BFF 境界 (Tier 1)" {
  style.stroke-dash: 4
  gw: "API GW / BFF\n__Host- Cookie + CSRF / DPoP\nレート制限・契約スキーマ・冪等性"
}

z_core: "Zone C: 内部実行・データ境界 (Tier 1)" {
  style.stroke-dash: 4
  auth: "認可・トークン交換\nRFC 8693 Downscoping / ZSP\n原子的述語 + VerifiedActor"
  relay: "E2EE リレー / DB (RLS)\nWorkload Identity・Egress 許可リスト\nハイブリッド PQC・DEK 破棄" { shape: cylinder }
}

z_ai: "Zone D: 隔離 AI / CI・供給網 (Tier 1-2)" {
  style.stroke-dash: 4
  mcp: "AI 監査 & RAG\nAGENTS.md・検索前 ACL\n読取専用 MCP・隔離ワークスペース"
  ci: "CI / SLSA L3 Observer\n40桁 SHA・OIDC・再現可能ビルド\nSBOM / CBOM / VEX・PQC 署名"
}

z_ops: "Zone E: 独立監査・復旧境界 (別アカウント)" {
  style.stroke-dash: 4
  worm: "WORM 監査ログ / Sigma\n不変バックアップ（別 KMS 鍵）\nKill Switch・FEEL 修復ループ" { shape: cylinder }
}

z_client.viewer -> z_edge.gw: "暗号文 + Cookie / DPoP"
z_edge.gw -> z_core.auth: "厳格検証済トークン"
z_core.auth -> z_core.relay: "Token Exchange 後"
z_ai.mcp -> z_ai.ci: "パッチ + Red-Green テスト"
z_ai.ci -> z_edge.gw: "Passkey HITL 後に配備"
z_core.relay -> z_ops.worm: "書込専用・相関 ID"
```

このアーキテクチャの最大の美しさは、**単一障害点が存在しないこと**です。悪意ある PDF が持ち込まれても Zone A の権限ゼロ Wasm 内で処理が完結します。万一フロントエンドの周辺スクリプトが侵害されても、[BFF]{.index term="BFF (Backend for Frontend)" sort="bff"} の `HttpOnly` Cookie・[Strict-CSP]{.index term="Strict-CSP" sort="strict-csp"}・[Trusted Types]{.index term="Trusted Types" sort="trusted types"} が防ぎ、非ブラウザ経路でトークンが漏れても [DPoP]{.index term="DPoP (RFC 9449)" sort="dpop"} / 短寿命 / [Token Exchange]{.index term="Token Exchange (RFC 8693)" sort="token exchange"} が横展開を食い止めます。万一アプリ層に `WHERE tenant_id` 漏れが残っても、Zone C の `FORCE ROW LEVEL SECURITY` と別アカウント [Egress 制御]{.index term="Egress 制御" sort="egress"}が被害を閉じ込めます。そしてすべての操作証跡と復旧用バックアップは Zone E へ隔離されています。

## 11.3 第 1〜10 章の全レイヤー × 決定的検証器 統合マップ

設計書が「絵に描いた餅」にならないよう、各章で学んだ構造パターンを「**目視ではなく自動で赤くする検証器**」と 1 対 1 で対応させます。

| 章 | 採用する設計パターン | 自動的に赤くする決定的検証器 |
| --- | --- | --- |
| 第 1 章 脅威モデル | 適合ティア、テキスト管理 DFD、[[term:shared-responsibility]]、[[term:waiver]] | DFD 更新レビュー、期限切れ Waiver の CI 自動失敗 |
| 第 2 章 データ・多テナント | Zero-Upload、[[term:tlp]]＋TTL、[[term:crypto-shredding]]、`FORCE RLS`＋`SET LOCAL` | 未分類保存/AI 送信拒否テスト、非特権ロール RLS 負例テスト |
| 第 3 章 認証・トークン・認可 | Passkeys、BFF＋`__Host-` Cookie、厳格 JWT、[[term:dpop]]、[[term:token-exchange]]、原子的述語 | `alg:none`/別 `aud`/`typ`/DPoP 欠落・他テナントの**負例認可マトリクス** |
| 第 4 章 クラウド・秘密 | [[term:egress-control]]、[[term:workload-identity]]、[[term:secret-manager]]、硬化コンテナ | [[term:iac]] Policy-as-Code（OPA/Checkov）、[[term:asm-cspm]] ドリフト検知 |
| 第 5 章 Web・API・実装 | 命令分離（`ORDER BY` 許可リスト）、CORS/CSRF/CSP/SRI、SSRF/DNS Rebinding、Rust [[term:sans-io]] | ESLint 禁止ルール、Clippy `deny(unwrap_used)`、5 項目上限・SSRF/ReDoS テスト |
| 第 6 章 暗号・PQC | [[term:aead]]＋AD 束縛、Argon2id/HKDF、プロファイル抽象化、併存ラップ禁止、型分離 | CycloneDX [[term:cbom]] ドリフトゲート、併存ラップ/ダウングレード負例テスト |
| 第 7 章 検証工学 | 3 層 CI ピラミッド、[[term:fuzzing]]、[[term:property-based-testing]]、[[term:contract-testing]]、DI | `cargo-fuzz`・`fast-check`、`CODEOWNERS`、抑制属性差分検査、Red-Green |
| 第 8 章 サプライチェーン | 40 桁 SHA、`persist-credentials: false`、更新クールダウン、[[term:slsa]] L3、VEX | Gitleaks、zizmor、`cargo deny`、`gh attestation verify`、PQC 署名検証 |
| 第 9 章 AI・Agent 統治 | `AGENTS.md`、隔離環境、検索前 ACL [[term:rag]]、読取専用 [[term:mcp]]、[[term:aibom]] | MCP 定義ハッシュ固定、RAG 負例 ACL テスト、プロンプト注入回帰テスト |
| 第 10 章 観測・修復・DR | WORM 構造化ログ、[[term:sigma]]、自動ロールバック、[[term:kill-switch]]、不変バックアップ | Sigma ルール CI テスト、負例 [[term:smoke-test]]、`--verify-decisions-json` |

## 11.4 実務アーキテクトの 6 大トレードオフ判断と ADR の書き方

教科書どおりにすべての理想を同時に押し込めようとすると、開発も事業も止まります。実務のアーキテクトが価値を発揮するのは、**相反する要求の間で現実的な落とし所を決め、なぜそうしたかを記録（[[term:adr]]）として組織に残すとき**です。

| トレードオフ | 安全側（選択肢 A） | 利便・速度・コスト側（選択肢 B） | 推奨される落とし所 |
| --- | --- | --- | --- |
| **1. 処理配置** | 端末内 Wasm 完結（Zero-Upload） | サーバ集中処理（共同編集・検索） | 検証・閲覧・単体変換はローカル完結、共有・承認が必要なものだけ E2EE リレーへ |
| **2. SPA トークン** | BFF＋`__Host-` Cookie（JS 非保持） | SPA から直接 OAuth Bearer | Web/SPA は **BFF＋Cookie** を第一選択、ネイティブ/CLI/外部 API は **DPoP** |
| **3. テナント分離** | Silo 型（顧客別 DB/アカウント） | Pool 型（共有 DB＋RLS） | 標準プランは **Pool＋FORCE RLS＋別 DEK**、高保証/規制顧客のみ Silo 型 |
| **4. PQC 互換性** | ハイブリッド PQC 強制・古典拒否 | 同一封筒で古典単独を併存ラップ | 併存ラップは禁止し、**期限付きの別バージョンプロトコル**で段階移行 |
| **5. 開発速度 vs 検証** | 全テスト・フルファズを毎 PR 実行 | チェックを緩めて高速マージ | **3 層ピラミッド**（PR＝秒単位、結合＝数分、長時間ファズ＝夜間） |
| **6. 障害時の挙動** | 常にフェイルクローズ（拒否） | 利便性のため Fail-Open | 認証・認可・署名検証は**常にフェイルクローズ**。可用性は冗長化で担保 |

### 実戦 ADR 記述例（なぜ「その案」を捨てたのかを残す）

コードには「今どう動いているか」しか残らず、半年後のメンバーや AI エージェントには「なぜ昔、別の案をわざと却下したのか」が伝わりません。次のように 1 ページで [[term:adr]] を残しておけば、AI が「せっかく排除した `localStorage`＋万能 [JWT]{.index term="JWT" sort="jwt"} を良かれと思って再提案する」事故まで防げます。

```markdown title="docs/adr/0007-bff-session-and-token-exchange.md"
# ADR-0007: Web/SPA は BFF + __Host- Cookie、サービス間は Token Exchange を採用

- **Status**: Accepted (2027-01-01)
- **Review By**: 2028-01-01

## Context（背景・制約）
React SPA と 4 つの内部マイクロサービス（文書・請求・承認・AI 連携）の認証設計が必要。
過去プロジェクトでは localStorage 保存の 7 日間有効 Bearer JWT を使い回し、
ログ流出と下流丸投げ（Confused Deputy）のリスクがレビューで指摘された。

## Options Considered（検討した選択肢）
1. **SPA 直接 OAuth + DPoP**: ブラウザにトークンを持たずに済まないが、BFF 層が不要。
   ただしアクティブ XSS 時は WebCrypto 鍵での代理署名を完全には防げない。
2. **BFF + HttpOnly/__Host- Cookie + RFC 8693 Token Exchange（採用）**:
   ブラウザから OAuth トークンを排除し、下流 API ごとに `aud` / `scope` / TTL を縮小。
   BFF の運用コンポーネントが 1 つ増え、CSRF 防御（SameSite + Origin + Sec-Fetch-Site）が必要。

## Decision（決定と理由）
選択肢 2 を採用する。Web UI ではトークン非保持の攻撃面縮小効果が運用コストを上回るため。
CLI / モバイルアプリ向け API のみ別経路で DPoP (RFC 9449) を強制する。

## Deterministic Verifiers（答え合わせ手段）
- `tests/auth/cookie-flags.test.ts`: `HttpOnly` / `Secure` / `SameSite=Lax` / `__Host-` 必須検証
- `tests/auth/negative-matrix.test.ts`: 別 `aud` / `typ !== "at+jwt"` / 下流生トークン転送の拒否検証
- `tests/auth/csrf.test.ts`: 不正 `Origin` / `Sec-Fetch-Site: cross-site` の POST 拒否検証

## Consequences（トレードオフ・残余リスク）
- BFF のセッションストア冗長化と障害監視が必要になる。
- 同一オリジン配置（Reverse Proxy）により CORS の複雑さは完全に排除できる。
```

## 11.5 例外（Waiver）・継続レビュー・国内外基準対応マップの組織定着

技術的な仕組みをどれほど揃えても、組織の中で「例外を握り潰す文化」や「事故が起きたら犯人探しをする文化」が残っていては、システムは数か月で腐敗します。次の 3 つの習慣を日常の開発リズムへ溶け込ませます。

1. **透明で期限付きの [[term:waiver]] 運用**: 「違反ゼロを無理に装う」のをやめ、避けられない暫定例外は代替緩和策・承認者・失効期限付きで Git 管理します。四半期レビューでは「新規 [Waiver]{.index term="Waiver (期限付き例外承認)" sort="waiver"} 件数」と「期限延長回数」を可視化し、慢性化している負債を解消します。
2. **非難のないポストモーテム（Blameless Postmortem）と検証器への還元**: 障害やセキュリティ指摘が出たとき、「誰が気をつけなかったか」を問うのではなく、「**なぜ現在の [[term:verifier-loop]] ではこの欠陥を事前に赤くできなかったか**」を問い、必ず 1 つ以上の[回帰テスト]{.index term="回帰テスト" sort="かいきてすと"}・静的解析ルール・[Sigma]{.index term="Sigma 検知ルール" sort="sigma"} 検知ルールを追加して閉じます。
3. **国内外の規制・基準との自然な接続**: 本書の設計をそのまま実装・証跡化すると、主要フレームワークへも無理なく対応できます。

| 国内外の基準・規制 | 主な要求領域 | 本書での対応章・成果物 |
| --- | --- | --- |
| **デジタル庁 DS シリーズ**（DS-210 / 211 / 511 / 512 / **920 / 930** 等） | ゼロトラスト・端末健全性、[[term:crsa]]（[[term:asm-cspm]]）、[[term:ial-aal-fal]]、生成 AI 調達・AI 駆動開発統治 | 第 1 章・第 3 章・第 4 章・第 9 章・第 10 章 |
| **総務省 地方公共団体情報セキュリティポリシーガイドライン** | 自治体機密性 5 区分（`1`〜`3A`）、閉域分離・無害化、委託先管理 | 第 1 章・第 2 章・第 8 章・第 9 章 |
| **NIST SSDF / SLSA v1.1** | セキュア開発工程、独立 Observer 来歴、自動検査ゲート | 第 5 章・第 7 章・第 8 章（[[term:in-toto]]） |
| **OWASP ASVS / API / Agentic Top 10** | Web/API/トークン/認可、自律エージェント 5 層防御 | 第 3 章・第 5 章・第 9 章 |
| **EU CRA / GDPR** | データ最小化・削除権、[[term:sbom]]/[[term:vex]]、24h/72h 報告・PSIRT | 第 2 章・第 8 章・第 10 章 |

### セキュリティの FinOps（Security FinOps）と Denial of Wallet 防御

どれほど技術的に正しいセキュリティ設計であっても、クラウドや AI の従量課金が青天井になれば、実務では次の 3 つの形でシステムが破綻します。第 1 に **経済的持続性の喪失**（ログ・KMS・高額モデル課金が膨らみ、財務や経営判断で統制自体が止められる）。第 2 に **[Denial of Wallet]{.index term="Denial of Wallet (EDoS)" sort="denial of wallet"}（EDoS）攻撃**（高価な LLM 推論・PDF 変換・SMS 認証・Egress 転送を大量誘発され、課金枠を枯渇させられる）。第 3 に **コスト異常という検知シグナルの見落とし** です。

そこで本書で学んだ各層の統制を、**[Security FinOps]{.index term="Security FinOps" sort="security finops"}**（安全性を落とさず継続運用するためのコスト統治）として次の 6 大領域で横断管理します。

| コスト領域（関連章） | 放置時の請求爆発パターン | 堅牢性を落とさない FinOps 現実解 |
| --- | --- | --- |
| **LLM・サイバー特化モデル（第 9 章）** | 全 PR の構文・Lint・軽微レビューまで高額モデルで回し、リトライ上限もない | 0 円の決定的検証器ファースト、4 層モデル階層化（Plan / Execute 分離）、3〜5 回リトライ遮断、Tier 1・[[term:bod-26-04]] 最優先時のイベント駆動投入 |
| **監査ログ・WORM・SIEM（第 10 章）** | アプリのデバッグログや全 HTTP ヘッダまでそのまま長期 SIEM / WORM へ流す | 短期デバッグログと許可リスト監査証跡のストリーム分離、ストレージ階層化（Lifecycle / Cold）＋必要時のオンデマンド検索 |
| **KMS・HSM・暗号学的消去（第 2・6 章）** | レコード毎・リクエスト毎に KMS API を直接叩き、課金とスロットリング上限に当たる | テナント単位エンベロープ暗号 ＋ 短 TTL の DEK メモリキャッシュ（Data Key Caching）で KMS 呼出を大幅に圧縮 |
| **Egress・NAT・Private Endpoint（第 4 章）** | イメージ pull や同一リージョン通信が NAT Gateway を経由し処理課金が膨らむ | 同一リージョン内の Gateway Endpoint（無料）優先、依存キャッシュ／レジストリミラー化、Private Endpoint の集約設計 |
| **CI/CD・ファジング・隔離実行（第 4・7・8 章）** | 全 PR で長時間ファジングや高価な MicroVM / TEE を常時稼働させる | 3 層検証ピラミッド（長時間ファズ・ミューテーションテストは夜間／Tier 1 コア限定）、Ephemeral / Spot 隔離ランナー活用 |
| **[[term:denial-of-wallet]] 防御（第 5・9・10 章）** | 攻撃者が高額 API（LLM・変換・SMS）を連打して予算を枯渇させる | テナント別・API 別・PR 別のハード予算上限、コスト異常スパイク検知 → **[[term:kill-switch]]** 自動連動 |

重要な副産物として、**クラウドや AI の課金異常スパイクは強力な早期侵害検知シグナル** にもなります。想定外の Egress 転送量急増（大量データ持ち出し）、API / トークン消費急増（鍵漏えい・エージェント暴走）、計算資源の急増（不正マイニング）は、第 10 章のセキュリティ監視（[[term:sigma]]・アラート・Kill Switch）と同じダッシュボード上で日次監視し、「なぜこの統制コストを払うのか／どこを圧縮するか」の判断は [[term:adr]] に残して組織で共有します。

なお、本章のガバナンスや第 10 章の 72 時間緊急修正（[[term:bod-26-04]]）・第 6 章の暗号サンセットは、自社内製チームだけの話ではありません。外部事業者へ委託する発注者であっても、第 1 章 1.5 節で示した **発注者による検証器付きリポジトリとクラウドの直接所有・緊急脆弱性修正の事前契約枠（または契約外対応の費用協議と暫定回避策の判断基準）・引継ぎ時のテストおよび復旧検収** を契約へ落とし込んでおけば、保守事業者のスキルや組織分断に縛られず継続的セキュア開発を回し続けられます。

## 11.6 総合演習（Capstone Exercise）

:::{tip} 総合演習 11.1：自システムの「1 枚セキュア設計書＋ADR 1 本」を仕上げる
現在担当している（または想定する）システムを 1 つ選び、次の 4 点を A4・1〜2 枚で仕上げてみてください。これがそのまま事業者向け設計審査・受入評価の土台になります。

1. **適合ティア割り当て**: 全コンポーネントを Tier 1 / 2 / 3 に分け、「重点的に適用する統制」と「あえて適用しない統制」を書く。
2. **信頼境界入り DFD（Zone A〜E 相当）**: 非信頼入力・認証/BFF 境界・データ/クラウド境界・外部 AI/CI 境界・独立監査/復旧境界を点線で示し、矢印ごとに [[term:tlp]] 分類・トークン種別・検証方式を書く。
3. **検証器マトリクス（最低 7 行）**: AI や人間がやりがちなミス（万能 Bearer、動的 SQL、`unwrap()`、併存ラップ、Egress 全許可、[RAG]{.index term="RAG (検索拡張生成)" sort="rag"} ACL 漏れ、テスト弱体化など）に対し、**目視ではなく自動で赤くする検証器**を 1 対 1 で書く。
4. **[[term:adr]] 1 本**: 本章の 6 大トレードオフのうち自システムで最も悩ましい 1 つを選び、第 11.4 節の形式で決定理由・検証器・見直し期限を記録する。
:::

## 11.7 おわりに — 堅牢なソフトウェアを「プロセス」として作り続けるために

本書では、「PoC / [Vibe Coding]{.index term="Vibe Coding" sort="vibe coding"} の成果物をどうすれば本番で回り続ける堅牢なシステムへ引き上げられるか」という出発点から、要件・契約・データ・トークン・クラウド・実装・暗号・テストと形式検証・供給網・AI 統治・リスクベース運用・FinOps・[ADR]{.index term="ADR (Architecture Decision Record)" sort="adr"} までの全体像を一本の体系としてまとめました。

ここで少しだけ、本書そのものがどのように作られたかという舞台裏を明かしておきます。本書は、**Gemini 4 Neon** によるオーケストレーションを通じて、構成設計・執筆・図表作成・組版・検証までを一貫して構築しました。ただし、その中身は机上の空論ではなく、`sorane-dev` リポジトリ群での実開発・運用を通じて積み上げてきたノウハウを土台としています。さらに本書自身のビルドパイプラインも、`sorane-mark` / `sorane-typeset` による決定論的組版、アクセシビリティ・構文の静的監査（SARIF ゼロ）、第 10 章 FEEL 決定表のビルド時形式検証、全ページ欠字監査、SLSA Build L3 来歴検証、配備後スモークテストという **閉ループ** を何度も回しながら磨き上げました。「AI を使って作る以上、まず教科書自身を閉ループで検証し続ける」――その実践の記録でもあります。

執筆を進めるなかで改めて痛感したのは、**「AI は最新の知識を驚くほど広く持っているが、頼む側に『引き出し』がなければ、それを適切に引き出す指示ができない」** という現実です。最新の標準や RFC、クラウド設計、暗号アルゴリズムを AI は知っています。それでも、こちらから問いを投げない限り、現場で本当に機能する設計や落とし穴がすべて自発的に出てくるわけではありません。

実際、本書で最も実務家の血肉になる章節の多く――たとえば「互換性の名のもとに触れないレガシーパスワードハッシュの二段階移行」「Workload Identity が使えないオンプレ・国産 IaaS の現実解」「`tests/` 全体へ人間承認を掛けて日常開発が詰まる罠」「BOD 26-04 のリスクベース優先順位と Security FinOps」「ソーススキャンだけの CBOM の盲点と PQC アルゴリズムの得手不得手」「日本の SI 構造における開発と運用保守の分離」「形式検証（Lean 4 等）の限界」――は、すべて **頼む側（人間）が現場の違和感や歴史的制約を言語化し、適切な問いをぶつけた瞬間に初めて立ち上がりました**。

AI は放っておくと最新クラウドの理想論へ偏りやすい一方で、現場を本当に動かすのは「理想を降ろさずに補償統制と段階移行を併記する誠実さ」であり、「知っている」ことと「検証器で強制できる」ことのあいだの溝を埋める設計力です。AI がどれほど進化しても、いや進化するからこそ、アーキテクトや発注者自身が信頼境界・運用コスト・組織の現実についての「引き出し」を磨き続ける価値は、むしろ高まり続けています。

AI 駆動開発のセキュリティは、一度ルールを定めて終わる短期戦ではありません。攻撃手法も、モデルの能力も、暗号標準も、契約や調達の慣行も動き続ける **長丁場の戦い** になります。それでも、これからの時代に社会や事業を支えるシステムを守り抜くことを考えれば、避けて通ることはできない道です。私たちが磨くべきものは特定のプロンプトの言い回しではなく、**信頼境界を見抜く目、データと命令を分離する設計力、トークンや権限を最小に絞る規律、そして確率的な生成を囲い込む決定的な検証器（Verifier）を設計する力**です。本書が、皆さんの現場で「人の注意力に頼らず、プロセスとして堅牢なソフトウェアを作り、運用し続ける」ための頼れる伴走者となれば幸いです。

## 11.8 参考文献・関連標準

- Architecture Decision Records（ADR: https://adr.github.io/）
- デジタル庁 DS シリーズ（DS-210 / DS-211 / DS-511 / DS-512 / DS-920 第 2.0 版 / DS-930）
- 総務省「地方公共団体における情報セキュリティポリシーに関するガイドライン」
- NIST SSDF（SP 800-218）・[SLSA]{.index term="SLSA v1.1" sort="slsa"} v1.1・OWASP ASVS / API / Agentic Top 10
- EU CRA / GDPR・本書の付録 A〜E（チェックリスト・演習解答・テンプレート・推奨パラメータ基準・用語集）
- FinOps Foundation Framework（クラウド・AI 運用コスト統治）
