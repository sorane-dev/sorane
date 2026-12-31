---
title: 第7章 敵対的テスト・ファジング・マシン速度の脆弱性対応
description: 敵対的ファジングと回帰テスト固定、本番バイパスをゼロにするテストファースト HITL/IdP 代替設計、無人 E2E・スモークテスト・自動ロールバック、6 ステップ AI 修正ランブック、形式検証済み FEEL 決定表を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2026-12-31"
status: living
---

# 第7章 敵対的テスト・ファジング・マシン速度の脆弱性対応

:::lead
第 0 章から第 6 章までで、「規約と検証器で堅牢なシステムを作る」土台は整いました。本章では、**公開後に必ず起きる未知のバグや新種脆弱性**に立ち向かうための、敵対的 [[term:fuzzing]]・本番バイパスゼロのテスト設計・配備後自動ロールバック・そして **[[term:feel]] でルール自体を形式検証するマシン速度の脆弱性修正ループ**を学びます。
:::

## 7.1 事故シナリオ：テスト用バイパスが本番に残る惨事

ある事業者が、自動 E2E テストを回すために認証ミドルウェアへ `if (env.ALLOW_TEST_BYPASS === "1") return next();` という環境変数フラグを入れました。ところが、ステージング構成を本番へ流用した際にそのフラグが混入し、**誰でも管理者としてログインできる状態**で 1 週間公開されていました。さらに、外部から脆弱性報告が届いてからも、担当者の再現確認と手作業パッチ作成に数日かかり、その間に自動化スキャンに突かれました。

原因は 2 つあります。**「本番コードにテスト用近道を混ぜたこと」**と、**「検知から修正・検証・ロールバックまでのループが人間速度のままだったこと」**です。

## 7.2 敵対的ファジングと契約テスト（未知の反例を自動収集する）

AI や人間が書いた単体テストは、「思いついたケース」しか試せません。想定外の入力を発見するために、**[[term:fuzzing]]** と **契約テスト（SemVer / JSON Schema）** を検証器ループに加えます。

| 検証手法 | 見つけるもの | 答え合わせとしての固定方法 |
| --- | --- | --- |
| **敵対的 [[term:fuzzing]]** | パニック、無限ループ、メモリ枯渇、境界オーバーフロー、未処理の不正エンコーディング | 見つかったクラッシュ入力（最小再現ケース）を永続的な **[[term:regression-test]]** として `tests/regressions/` に保存 |
| **契約テスト（JSON Schema / OpenAPI）** | AI のリファクタリングによる意図しないレスポンス構造崩れ、欠落フィールド、型変更 | 公開スキーマに対する自動検証を CI 必須ゲート化 |
| **SemVer 互換性検証** | ライブラリ更新時の破壊的変更や列挙型の非互換追加 | `#[non_exhaustive]` や API 差分チェックで事前検出 |

## 7.3 本番バイパスをゼロにする「テストファースト HITL / IdP 代替」

自動 E2E テストを通すために、本番コードに「テスト時だけ認証を飛ばす分岐」を書いてはいけません。代わりに、**依存性注入（DI）で検証器インターフェースを差し替える構造**にします。

:::tabs
:::tab[Before（危険：本番コードにバイパス分岐）] active
```ts title="bad/auth-middleware.ts"
// ❌ 環境変数ミスや設定漏れで本番認証が完全に消滅する
export async function requireAdmin(req: Request, env: Env): Promise<void> {
  if (env.ALLOW_TEST_BYPASS === "1") {
    return; // ← 本番バイナリにこの 1 行がある時点で設計欠陥
  }
  const ok = await verifyPasskeySession(req, env.AUTH_JWKS);
  if (!ok) {
    throw new HttpError(401, "unauthorized");
  }
}
```
:::
:::tab[After（安全：インターフェース注入で本番にバイパスなし）]
```ts title="good/auth-middleware.ts"
export interface SessionVerifier {
  verifyAdmin(req: Request): Promise<boolean>;
}

// ✅ 本番コードは verifier の結果だけを信じる（バイパス分岐が存在しない）
export function createRequireAdmin(verifier: SessionVerifier) {
  return async (req: Request): Promise<void> => {
    const ok = await verifier.verifyAdmin(req);
    if (!ok) {
      throw new HttpError(401, "unauthorized");
    }
  };
}
```
テストコード側からのみ `createRequireAdmin({ verifyAdmin: async (req) => ... })` という決定的な代替実装（スタブ）を注入します。さらに CI で `ALLOW_TEST_BYPASS` や `SKIP_AUTH` のような禁止トークン混入を Gitleaks / grep ゲートで遮断すれば、**設定ミスで本番認証が外れるリスクを物理的にゼロ**にできます。
:::
:::

## 7.4 無人 E2E・配備後スモークテスト・自動ロールバック

「CI が緑なら本番も安全」とは限りません。本番エッジ設定や環境変数の不整合を早期に捉えるため、配備パイプラインに **[[term:smoke-test]]** と **自動ロールバック** を組み込みます。

```d2 alt="CIの検証通過後に新リビジョンをカナリア配備し、正例と負例認証プローブを含む無人E2Eとスモークテストを自動実行し、SLO逸脱や失敗時は直前のダイジェスト固定成果物へ即時自動ロールバックし、正常なら監視を継続する配備フロー図" caption="図 7.1 配備後スモークテストと自動ロールバックの閉ループ"
direction: right

ci: "1. CI 全ゲート通過\n単体・負例・ファズ・静的解析"
deploy: "2. 配備（ダイジェスト固定）\n新リビジョン切替\n旧リビジョン digest を保持"
smoke: "3. 無人 E2E & スモークテスト\n主要導線 (200) 確認\n未認証・他テナント (401/404) 確認" { shape: cylinder }
ok: "4a. 正常：監視継続\n公開後 30 分エラー率監視\nCSP / HSTS ヘッダ検証"
rb: "4b. 異常：即時ロールバック\n直前の固定 digest へ切替\nアラート発報・原因保全"

ci -> deploy
deploy -> smoke
smoke -> ok: "全プローブ合格"
smoke -> rb: "1 件でも失敗 / SLO 逸脱"
```

特に重要なのは、スモークテストに **「正常にページが開くか」だけでなく「未認証リクエストが `401` で弾かれるか」「Strict-CSP / HSTS ヘッダが付いているか」という負例プローブを含めること**です。

## 7.5 マシン速度の脆弱性修正ランブック（6 ステップ）

自律型攻撃（[[term:agentic-attack]]）に対抗するため、検知からリリース・事後監視までの流れを標準化します。

:::steps 脆弱性検知から修正リリース・事後検証までの 6 ステップ
1. **振る舞い検知・アドバイザリ取込**: 高頻度 401/403/404 バースト、廃止済み API 探索、OSV / GitHub Advisory、ファジングクラッシュを構造化イベントとして受信し、影響コンポーネントを特定する。
2. **自動トリアージと暫定封じ込め**: 次節の [[term:feel]] 決定表に従い、積極悪用やデータ露出懸念がある場合は対象ルートの一時遮断・トークン即時失効を先に実行する。
3. **隔離ワークスペースでの AI パッチ生成**: [[term:isolated-git-workspace]] 上に短命トークンで隔離フォークを作り、修正エージェントに「最小差分パッチ」と「**修正前で必ず失敗し修正後で通過する [[term:regression-test]]**」の組を生成させる。
4. **4 重の決定的検証ゲート**: ① 回帰テスト・ファズ全通過、② 静的解析・メモリ安全・ビルド通過、③ 依存脆弱性監査および SBOM/CBOM ドリフト検査、④ 構造化文書等の静的セキュリティ監査。不合格なら自動差し戻し（上限回数超過で人間へエスカレーション）。
5. **Passkey 認証による人間承認（[[term:hitl]]）**: 差分サマリ・再現テスト結果・互換性影響・[[term:vex]] 草案を確認した担当者が Passkey でマージ承認し、一時フォークのトークンを即座に破棄する。
6. **[[term:slsa]] L3 リリースと 30 分監視**: 独立 Observer ワークフローで来歴・耐量子署名を付与して配布し、配備後スモークテストと 30 分間のエラー率監視を実施する（異常時は直前の固定成果物へ即時ロールバック）。
:::

## 7.6 運用ルール自体も「答え合わせ」する：形式検証済み FEEL 決定表

セキュリティ運用のトリアージ基準を自然言語の「緊急度が高そうなら早めに直す」のままにしておくと、深夜や混乱時に条件の漏れ・重複が起きます。**[[term:feel]] 決定表**でルールを記述すれば、ツール（`sorane-render --verify-decisions-json`）が **重複ゼロ・隙間ゼロ・テストケース全件一致** をビルド時に数学的・決定的に証明します。

```decision-table id=DT-TEXTBOOK-TRIAGE
title: 脆弱性自動トリアージ・AI 修正ディスパッチ決定表
hit_policy: UNIQUE
inputs: [severity, exploited, data_exposure]
outputs: [response_track]
rules:
  - id: R-EMERG-EXPLOIT
    when: ["\"critical\", \"high\"", "true", "-"]
    then: [p0_contain_ai_patch_24h]
    note: 積極悪用あり -> 即時封じ込め + AI パッチ + 24h 以内対応・報告評価
  - id: R-EMERG-EXPOSURE
    when: ["\"critical\", \"high\"", "false", "true"]
    then: [p0_contain_ai_patch_60m]
    note: データ露出懸念あり -> 即時封じ込め + 60 分以内修正目標
  - id: R-CRIT-STD
    when: ["\"critical\"", "false", "false"]
    then: [p1_ai_patch_passkey_60m]
    note: Critical -> AI パッチ生成 + 60 分以内 Passkey 承認
  - id: R-HIGH-STD
    when: ["\"high\"", "false", "false"]
    then: [p1_ai_patch_passkey_24h]
    note: High -> AI パッチ生成 + 24 時間以内 Passkey 承認
  - id: R-MED-EXPLOIT
    when: ["\"medium\", \"low\"", "true", "-"]
    then: [p1_ai_patch_24h]
    note: 中低でも積極悪用あり -> 24 時間以内修正 + 報告評価
  - id: R-MED-EXPOSURE
    when: ["\"medium\", \"low\"", "false", "true"]
    then: [p2_ai_patch_72h]
    note: データ露出懸念あり -> 72 時間以内 AI パッチ PR
  - id: R-LOW-MED-STD
    when: ["\"medium\", \"low\"", "false", "false"]
    then: [p3_scheduled_pr]
    note: 通常スケジュールでバッチ修正
test_cases:
  - id: TC-CRIT-ACTIVE
    inputs: ["critical", true, false]
    expected: [p0_contain_ai_patch_24h]
  - id: TC-HIGH-EXPOSURE
    inputs: ["high", false, true]
    expected: [p0_contain_ai_patch_60m]
  - id: TC-CRIT-CLEAN
    inputs: ["critical", false, false]
    expected: [p1_ai_patch_passkey_60m]
  - id: TC-HIGH-CLEAN
    inputs: ["high", false, false]
    expected: [p1_ai_patch_passkey_24h]
  - id: TC-LOW-ACTIVE
    inputs: ["low", true, true]
    expected: [p1_ai_patch_24h]
  - id: TC-MED-EXPOSURE
    inputs: ["medium", false, true]
    expected: [p2_ai_patch_72h]
  - id: TC-LOW-STD
    inputs: ["low", false, false]
    expected: [p3_scheduled_pr]
```

本書のビルドパイプライン（`scripts/build-textbook.sh`）自身も、ビルドのたびにこの決定表を自動検証し、`decisions-verification.json` を出力しています。コードだけでなく、**判断ルールまで検証器ループに乗せる**のが AI 時代のガバナンスです。

:::informative[基礎補足: ファジング・回帰テスト・スモークテスト・形式検証]
- **[[term:fuzzing]]**: 「開発者が思いつかない変な入力」を秒間数千〜数万回投げ続けてクラッシュを探すテスト手法です。
- **[[term:regression-test]]**: 一度直したバグをテストに刻み込み、将来の変更で同じバグが復活しないことを保証します。AI パッチでは「修正前に赤、修正後に緑」を確認するのが鉄則です。
- **[[term:smoke-test]]**: 電子機器の電源を入れて煙が出ないか確かめることに由来し、配備直後にシステムの基本動作と最低限の防御ヘッダ・認証拒否が機能しているかを確認するテストです。
- **形式検証（決定表検証）**: テストケースを何本か試すのではなく、入力空間の全組み合わせを数学的に走査して「どの 2 ルールも同時に当たらない（重複ゼロ）」「どの入力にも必ず 1 つのルールが当たる（隙間ゼロ）」ことを証明します。
:::

## 7.7 事業者向け設計レビュー・受入チェックリスト

- [ ] 本番コード・設定に `ALLOW_TEST_BYPASS` 等の**テスト用認証バイパス分岐が存在せず**、DI によるテスト代替で検証しているか。
- [ ] 非信頼入力を扱うパーサに **[[term:fuzzing]]** が組み込まれ、発見クラッシュが **[[term:regression-test]]** として永続化されているか。
- [ ] 配備後の無人 E2E / **[[term:smoke-test]]** に**負例認証プローブとセキュリティヘッダ検証**が含まれ、失敗時に固定ダイジェストへ自動ロールバックできるか。
- [ ] AI 生成パッチが「修正前失敗→修正後通過」の回帰テストと 4 重自動ゲートを通過し、**Passkey 認証による人間承認**を経てリリースされているか。
- [ ] 脆弱性トリアージ・エスカレーション基準が **[[term:feel]] 決定表**等で機械可読化され、ルールの漏れ・矛盾がないことが検証されているか。

:::informative[設計演習 7.1：テスト容易性とゼロバイパスを両立する]
外部の決済サービスまたは IdP に依存する承認フローに対して、E2E テストを安定実行したいと考えています。「本番コードに `if (testMode)` を入れず、かつ実環境に偽の承認経路を作らない」ための境界設計（インターフェース・DI・CI 検査）を 3 点にまとめてみてください。
:::

## 7.8 規範リファレンス

- [`SORANE-SEC-GL` 第5章 AI 駆動の俊敏な脆弱性修正とマシン速度インシデント対応]({{sec_gl_url}})
- [`SORANE-CODE` 第4章 テスト・敵対的ファジング・契約検証]({{code_url}})
