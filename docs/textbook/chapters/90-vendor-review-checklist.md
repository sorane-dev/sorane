---
title: 付録 A 事業者向け設計レビュー・受入チェックリスト総覧
description: v2.0.0 全章（第 1〜11 章）のレビュー観点を 8 フェーズ 40 項目に統合した事業者向け設計審査・受入チェックリスト総覧、および規範文書・関連リソースクロスリファレンス。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: living
---

# 付録 A 事業者向け設計レビュー・受入チェックリスト総覧

:::lead
本付録は、v2.0.0 の全章（第 1〜11 章）の設計レビュー観点を、**発注者・事業者が RFP・設計審査・実装レビュー・受入試験でそのまま使える 8 フェーズ 40 項目**に統合したものです。各項目は「口頭での誓約」ではなく、**図・コード・CI 実行結果・検証コマンド・ADR の証跡**で確認します。
:::

## A.1 マスターチェックリスト（8 フェーズ 40 項目）

### フェーズ 1：脅威モデル・適合ティア・責任分界（第1章）

- [ ] **1.1** 重要資産（3〜5 点）が明文化され、構成要素ごとに **Tier 1 / 2 / 3** が割り当てられて過剰設計・過少設計が整理されているか。
- [ ] **1.2** DFD がテキスト管理され、すべての信頼境界（端末 / エッジ / 内部 / 外部 AI・SaaS / 独立監査）とデータ分類・検証方式が明示されているか。
- [ ] **1.3** 各信頼境界の STRIDE 脅威が自然言語のメモで終わらず、**自動テスト・静的検査ルール（決定的検証器）**と対応づけられているか。
- [ ] **1.4** 想定外エラー・設定漏れ・依存障害時の振る舞いがすべて**フェイルクローズ（拒否）**になっているか。
- [ ] **1.5** 発注者×事業者の**検証可能な要件**と**[[term:shared-responsibility]] マトリクス**が合意され、例外は期限付き **[[term:waiver]]**、重要判断は **[[term:adr]]** で記録されているか。

### フェーズ 2：データライフサイクル・マルチテナント（第2章）

- [ ] **2.1** 端末内・ブラウザ内（Wasm）で完結できる機密処理を、不必要にサーバへアップロード・平文保存していないか。
- [ ] **2.2** 保存する全データに **[[term:tlp]] 区分・必須 TTL** が付与され、未分類データの永続化・外部 AI 送信がコードで遮断されているか。
- [ ] **2.3** 削除要求・TTL 到達時の **[[term:crypto-shredding]]**（DEK 破棄）または物理消去経路があり、**検索インデックス・DWH・キャッシュ**に平文が残留しないか。
- [ ] **2.4** 監査ログに機密本文・PII・秘密値が混入せず、法的保持義務と削除要求が両立しているか。
- [ ] **2.5** マルチテナント分離（Pool＋**[[term:rls]]** / Bridge / Silo）の根拠が ADR 化され、RLS 採用時は非特権ロール・`FORCE RLS`・`SET LOCAL` が接続プール再利用込みで検証されているか。

### フェーズ 3：認証・トークンハンドリング・認可（第3章）

- [ ] **3.1** 管理画面・特権操作・重要変更に**フィッシング耐性認証（Passkeys / WebAuthn）**と **[[term:ial-aal-fal]]** ステップアップ認証が適用されているか。
- [ ] **3.2** **万能 [[term:bearer-token]]** が排除され、Web/SPA は **[[term:bff]]＋保護 Cookie（`HttpOnly`, `Secure`, `SameSite`, `__Host-`）＋CSRF 防御**、非ブラウザ API は **[[term:dpop]] / [[term:mtls]]** を採用しているか。
- [ ] **3.3** [[term:jwt]] 検証で **`algorithms` 許可リスト・`iss`・`aud`・`exp`・`nbf`・`typ: "at+jwt"`・必須 `scope`** が強制され、サービス間連携は **[[term:token-exchange]]（RFC 8693）** で権限縮小しているか。
- [ ] **3.4** 常時特権ゼロ（**[[term:zsp-jit]]**）・監視付き **[[term:break-glass]]**・OAuth 2.1（**[[term:pkce]]**＋完全一致 `redirect_uri`）が徹底されているか。
- [ ] **3.5** 更新・参照・削除が**原子的認可述語**＋型付き `VerifiedActor` で書かれ、トークン不正と他テナント/非所有者を含む**負例認可マトリクス**が CI で毎回実行されているか。

### フェーズ 4：クラウド・ネットワーク境界・実行隔離・シークレット（第4章）

- [ ] **4.1** Ingress だけでなく **[[term:egress-control]]（既定拒否＋許可リスト）** が設計され、DB/KMS 接続が **Private Endpoint + [[term:mtls]]**、IMDSv1 が遮断されているか。
- [ ] **4.2** 長期の静的クラウドアクセスキーが全廃され、**[[term:workload-identity]]（[[term:oidc]] / [[term:spiffe]]）** と組織ガードレール（SCP / Permission Boundary）が適用されているか。
- [ ] **4.3** 本番シークレットがコード・Git・共有 `.env` から排除されて **[[term:secret-manager]]** で管理され、ログ漏えいを防ぐ型ラッパーと無停止ローテーションがあるか。
- [ ] **4.4** 処理リスクに応じて **Wasm / 硬化コンテナ / MicroVM / [[term:confidential-computing]]** が選ばれ、コンテナは非 root・読取専用 FS・Capabilities 破棄・ダイジェスト固定になっているか。
- [ ] **4.5** インフラが **[[term:iac]]** 管理され、Policy-as-Code ゲートと **[[term:asm-cspm]]** による継続的なドリフト検知が稼働しているか。

### フェーズ 5：Web・API・セキュアコーディング（第5章）

- [ ] **5.1** SQL の値だけでなく動的識別子（`ORDER BY` 等）・OS コマンド・テンプレートで**データと命令が分離**されているか。
- [ ] **5.2** [[term:cors]] が `Origin` 反射や緩い部分一致にならず、[[term:csrf]] 3 層防御・**[[term:strict-csp]]**・**[[term:trusted-types]]**・SHA-384 **[[term:sri]]** が配信・検証されているか。
- [ ] **5.3** 全 API 入力が厳格 DTO スキーマで検証され（**[[term:mass-assignment]]** 防止）、パス隔離・**[[term:ssrf]] / [[term:dns-rebinding]]**・線形時間正規表現・レート制限・**[[term:idempotency]]**・非漏えいエラーが実装されているか。
- [ ] **5.4** コア実装にメモリ安全・パニック禁止（Rust `#![forbid(unsafe_code)]` 等）と **[[term:sans-io]]**・定数時間比較が適用され、他言語採用時も同等の型・リンタ制約があるか。
- [ ] **5.5** 非信頼入力パーサに **サイズ・ネスト深度・展開後サイズ・要素数・ステップ数** の 5 項目上限と **[[term:cdr]]** が適用されているか。

### フェーズ 6：暗号設計・暗号アジリティー・PQC 移行（第6章）

- [ ] **6.1** 共通鍵暗号に **[[term:aead]]**＋AD 束縛＋Nonce 非再利用設計が使われ、パスワード／鍵導出には **[[term:kdf]]**、乱数には **[[term:csprng]]** のみを使っているか。
- [ ] **6.2** 業務コードにアルゴリズム名・鍵長・OID がハードコードされず、**プロファイル ID と統一暗号抽象層**を経由しているか。
- [ ] **6.3** 長期保管・鍵交換でハイブリッド **[[term:pqc]]** が既定化され、**古典単独 KEM との併存ラップ禁止**と**ダウングレード拒否**が負例テストで証明されているか。
- [ ] **6.4** 署名検証 API が**暗号学的整合性（`SignatureIntegrity`）**と **PKI 信頼判定（`TrustVerdict`）**を型分離して返しているか。
- [ ] **6.5** CycloneDX 1.6 **[[term:cbom]]** が CI ドリフトゲートと連動し、3 段階サンセット・緊急切替訓練が運用されているか。

### フェーズ 7：検証工学・サプライチェーン・AI 統治（第7〜9章）

- [ ] **7.1** 3 層 CI ピラミッド・**[[term:fuzzing]]**（クラッシュの [[term:regression-test]] 固定）・**[[term:property-based-testing]]**・`additionalProperties: false` の **[[term:contract-testing]]** が稼働しているか。
- [ ] **7.2** 本番バイパス分岐がゼロ（**[[term:di]]** 配線境界分離＋禁止トークン検出）で、AI のテスト弱体化・抑制属性追加が **`CODEOWNERS`＋Passkey [[term:hitl]]** で自動阻止されているか。
- [ ] **7.3** 全 Action が **40 桁 SHA 固定**・最小権限・`persist-credentials: false`・式展開注入対策・更新クールダウン・**Gitleaks / zizmor / OSV / `cargo deny`** で守られているか。
- [ ] **7.4** 重要成果物に **[[term:reproducible-builds]]**・**独立 Observer [[term:slsa]] L3 来歴（[[term:in-toto]]）**・**[[term:sbom]] / [[term:cbom]] / [[term:vex]]**・耐量子署名が同梱されているか。
- [ ] **7.5** `AGENTS.md`・隔離ワークスペース・検索前 ACL **[[term:rag]]**・最小権限 **[[term:mcp]]**（サーバ側再検証・**[[term:tool-poisoning]]** 固定）・**[[term:aibom]]**・**[[term:a2a]]** 権限縮小が徹底されているか。

### フェーズ 8：観測性・検知・修復・レジリエンス（第10〜11章）

- [ ] **8.1** 監査ログが許可リスト構造化 JSON（`correlation_id` 必須・PII/秘密非格納）で別アカウントの **[[term:worm]]** 領域へ転送されているか。
- [ ] **8.2** **[[term:sigma]]** 等のコード化検知ルールが CI テストされ、アラート疲れを防ぐ Page / Ticket 分離と Runbook 紐付けがあるか。
- [ ] **8.3** 配備後 **[[term:smoke-test]]**（負例認証プローブ・ヘッダ検証含む）と直前固定ダイジェストへの自動ロールバックが機能しているか。
- [ ] **8.4** 6 ステップ修復ランブックと形式検証済み **[[term:feel]]**、Red-Green 回帰テスト、Passkey **[[term:hitl]]** 承認が運用されているか。
- [ ] **8.5** **[[term:kill-switch]]**（テナント隔離・ルート遮断・トークン即時失効）、別アカウントの **[[term:immutable-backup]]**、**[[term:rpo-rto]]** 復旧訓練、**[[term:psirt]]**（`security.txt`・VEX・報告手順）が稼働しているか。

## A.2 規範文書・関連リソース クロスリファレンス

| 本書の章 | 対応する正本・参照資料 |
| --- | --- |
| 第0章 PoC の壁と閉ループ | [`SORANE-SEC-GL` まえがき]({{sec_gl_url}})・[`SORANE-CODE` 第1章]({{code_url}}) |
| 第1章 脅威モデル・適合ティア・責任分界 | [`SORANE-SEC-GL` 第1章/第9章]({{sec_gl_url}})・[`SORANE-ARCH` 第1章/第3章]({{arch_url}}) |
| 第2章 データ・暗号学的消去・多テナント | [`SORANE-SEC-GL` 第2章/第3章]({{sec_gl_url}})・[`SORANE-ARCH` 第4章]({{arch_url}}) |
| 第3章 認証・トークン・認可 | [`SORANE-SEC-GL` 第3章・付録 B]({{sec_gl_url}})・[`SORANE-CODE` 第3章/第4章]({{code_url}}) |
| 第4章 クラウド・Egress・隔離・秘密 | [`SORANE-SEC-GL` 第3章/第7章]({{sec_gl_url}})・[`SORANE-ARCH` 第3章/第4章]({{arch_url}}) |
| 第5章 Web・API・セキュアコーディング | [`SORANE-SEC-GL` 第4章]({{sec_gl_url}})・[`SORANE-CODE` 第2章/第3章]({{code_url}}) |
| 第6章 暗号設計・アジリティー・PQC | [`SORANE-SEC-GL` 第8章・付録 B]({{sec_gl_url}})・[PQC 移行メモ]({{pqc_url}}) |
| 第7章 検証工学・ファジング・ゼロバイパス | [`SORANE-CODE` 第4章]({{code_url}})・[`SORANE-SEC-GL` 第5章]({{sec_gl_url}}) |
| 第8章 サプライチェーン・再現可能ビルド | [`SORANE-SEC-GL` 第7章]({{sec_gl_url}})・[`SORANE-CODE` 第5章]({{code_url}}) |
| 第9章 AI 駆動開発・Agentic AI 防御 | [`SORANE-SEC-GL` 第6章]({{sec_gl_url}})・[`SORANE-CODE` 第6章]({{code_url}}) |
| 第10章 観測・検知・修復・レジリエンス | [`SORANE-SEC-GL` 第5章]({{sec_gl_url}}) |
| 第11章 総合事例・ADR・ガバナンス | [`SORANE-ARCH` 全章]({{arch_url}})・[`SORANE-SEC-GL` 第9章]({{sec_gl_url}}) |

:::informative[v2.0.0 完全版と今後の継続改訂（Living Textbook）]
`v2.0.0` では、全 4 部・序章＋11 章すべての O'Reilly 準拠書き下しに加え、**8 フェーズ 40 項目のマスターチェックリスト（付録 A）**、**全 12 演習の解答・解説ガイド（付録 B）**、および **明日から使える即戦力テンプレート集（付録 C）** を収録しています。今後も実務・教育現場のフィードバックに合わせて継続改訂を行います。修正提案や追加要望は [`sorane-dev`]({{org_url}}) の Issue / Pull Request へお寄せください。
:::
