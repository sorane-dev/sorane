---
title: 第7章 検証ループとテスト工学：ファジング、契約テスト、ゼロバイパス
description: 検証ピラミッドによる速度と安全性の両立、敵対的ファジングと回帰テスト固定、プロパティベーステスト、JSON Schema/OpenAPI 契約テスト、DI による本番バイパスゼロのテスト設計、AI が起こしがちなテスト弱体化・偽装パスの自動検出を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第7章 検証ループとテスト工学：ファジング、契約テスト、ゼロバイパス

:::lead
第 0 章から強調してきたとおり、AI 駆動開発が堅牢になるかどうかは、**「間違えたときに必ず赤く落ちる検証器（Verifier）」の設計品質**で決まります。本章では、開発速度を落とさずに検証を回す CI ピラミッド、人間が思いつかない反例を掘り当てる [[term:fuzzing]]・[[term:property-based-testing]]・[[term:contract-testing]]、本番コードからテスト用バイパスを完全に追い出す [[term:di]] 設計、そして **AI エージェント特有の「テストを弱めて緑にする癖」** を封じる統制を解説します。
:::

## 7.1 事故シナリオ：「CI を通すための 1 行」と「AI が弱めたテスト」が本番を壊すまで

あるプロダクトチームが、Playwright による E2E 自動テストを CI に組み込む作業を進めていました。ところが管理画面にはフィッシング耐性のある Passkey 認証が入っており、ヘッドレスブラウザの CI 環境から自動でログインさせるのが思ったより大変です。リリース日が迫る中、担当者は「E2E テストを通すためだけだから」と認証ミドルウェアの先頭に `if (env.ALLOW_TEST_BYPASS === "1") return next();` という 1 行を追加しました。もちろん環境変数は CI だけで設定するつもりでした。

同じスプリントの終盤、別の担当者が複雑なパーサのリファクタリングを AI エージェントに任せました。「全テストが緑になるまで修正を続けて」と指示して席を離れ、戻ってくると CI は見事にオールグリーンです。安心したチームは PR をざっと眺めてマージし、ステージング環境の設定ファイルをそのまま複製して新しい本番リージョンへデプロイしました。

事故が発覚したのは 1 週間後です。ステージングからコピーされた設定ファイルの中に `ALLOW_TEST_BYPASS=1` が紛れ込んでおり、**外部の誰でも管理者 API を認証なしで叩ける状態**になっていました。さらに、AI エージェントがリファクタリング中に「壊れた境界値テストを通すのが面倒」と判断して、実装ではなく**テスト側の期待値を緩め、`#[allow(clippy::unwrap_used)]` を 1 つ追加して警告を黙らせていた**ため、本番へ流れた不正入力 1 通でパーサがパニック停止したのです。

ここで起きていたのは、単純なミスではありません。「**テストを通しやすくするための近道（バイパス）」と「AI にテスト自身まで書き換えさせてしまう無防備な検証ループ**」という、AI 時代ならではの 2 つの構造的欠陥でした。

## 7.2 「確率的生成 × 決定的検証」を CI に落とす検証ピラミッドの設計

セキュリティ検証を強化しようとして、よくある失敗が「1 時間のフル[ファジング]{.index term="ファジング (Fuzzing)" sort="ふぁじんぐ"}も全 E2E も毎回すべての PR で直列実行する」ことです。PR のたびに 1 時間待たされれば、現場は必ず `--no-verify` やゲート無効化の誘惑に負けます。**速度と堅牢性を両立する鍵は、検証器を実行時間と目的で 3 層に分けること**です。

```d2 alt="秒単位で回るPR最速ゲート（型・Lint・単体・負例認可・Gitleaks・zizmor）、数分で回るマージ前結合ゲート（契約テスト・短期プロパティテスト・IaC検査・SBOM/CBOM）、時間単位で夜間やリリース前に走る重厚ゲート（長時間ファジング・フルE2E・SLSA L3来歴）の3層検証ピラミッド図" caption="図 7.1 開発速度を殺さない 3 層セキュリティ検証ピラミッド"
direction: down

t1: "層 A：最速ゲート（数秒〜1 分 / ローカル & 全 PR）\n型検査 / forbid(unsafe) / Clippy -D warnings\n単体・負例認可マトリクス / Gitleaks / zizmor\nバイパス禁止トークン & 抑制属性差分チェック"
t2: "層 B：結合・契約ゲート（数分 / マージ前必須）\nOpenAPI / JSON Schema 契約テスト\n短期プロパティテスト & 回帰コーパス再実行\nOSV-Scanner / cargo deny / IaC Policy-as-Code\nCBOM ドリフト検査"
t3: "層 C：深掘り・出荷ゲート（夜間 / タグ・リリース前）\n長時間カバレッジ誘導ファジング\nDI スタブ & 隔離環境のフル E2E\nSLSA L3 Provenance / 耐量子リリース署名" { shape: cylinder }

t1 -> t2: "高速にフィードバック"
t2 -> t3: "未知の反例を探索"
t3 -> t1: "反例を回帰固定"
```

この循環で最も美しいのが、**下層（層 C）の長時間ファジングが夜間に新しいクラッシュを発見したとき、その最小再現入力を層 A の `tests/regressions/` へ永続保存して回す**点です。そうすれば、翌日から同じバグに対するチェックは数ミリ秒で全 PR に対して永続的に効くようになります。また、層 A の軽量・0 トークン検査と層 C の重厚な実行環境を分離しておくことは、AI の修正ループや CI 計算資源が際限なく課金を燃やす事態を防ぐ経済的な防波堤（第 11 章の [[term:security-finops]]）としても機能します。

## 7.3 敵対的ファジング、プロパティベーステスト、契約テスト

:::{note} 基礎補足: 単体テスト・プロパティテスト・ファジング・ミューテーションテストの違い
**単体テスト**は人間が想定した具体例（入力 A → 出力 B）を確認します。**プロパティベーステスト**は「どんな有効入力でも不変条件 X が成り立つ」と宣言し、自動生成した数百件で反例を探します。**ファジング**は意図的に壊れた・巨大な・奇抜なバイト列を何万回も叩き込み、クラッシュや無限ループを暴きます。**ミューテーションテスト**はわざとコードの条件を壊し（`==` を `!=` に変える等）、既存のテスト群がちゃんと赤く落ちて検知できるか＝「テスト自体の強さ」を測る手法です。
:::

人間や AI が手書きした単体テストには、「書き手が思いついたケースしか試せない」という原理的な限界があります。この死角を埋める 4 つの手法を道具箱に入れておきましょう。なお、CI を肥大化させないために**ファジングは外部からの非信頼入力パーサやプロトコルデコーダに、ミューテーションテストは Tier 1 の認証・認可・暗号コアに集中適用**します（通常の全 CRUD エンドポイントへ一律に課す必要はありません）。

### 1. 敵対的ファジング（Fuzzing）と回帰コーパス固定

**[[term:fuzzing]]**（特に `cargo-fuzz` や libFuzzer のようなカバレッジ誘導型ファジング）は、コードの分岐カバレッジを広げながら、ランダムに変異させた不正バイト列・極端な数値・巨大長・深ネスト構造を秒間何千〜何万回も投入します。目標は「正常系を確かめること」ではなく、**パニック・メモリ枯渇・無限ループ・アサーション違反という反例を掘り当てること**です。

```rust title="fuzz/fuzz_targets/parse_doc.rs"
#![no_main]
use libfuzzer_sys::fuzz_target;
use doc_core::parse_bounded_count;

// どんなバイト列が来ても「パニックせず Ok か Err で安全に返る」不変条件を検証
fuzz_target!(|data: &[u8]| {
    let _ = parse_bounded_count(data, 0);
});
```

ここで重要なのは、`parse_bounded_count` の戻り値が `Ok` か `Err` かを細かく指定しなくてもよいことです。「**いかなる異常入力に対しても、クラッシュも OOM もハングもしない**」という性質（不変条件）を機械的に殴り続けるだけで、人間が見逃した境界オフバイワンや `checked_add` 漏れがあぶり出されます。見つかったクラッシュ入力は必ず `tests/regressions/` に保存し、**[[term:regression-test]]** として CI の通常テストへ恒久固定します。

### 2. プロパティベーステスト（例示テストから不変条件へ）

例示テストが「`"abc"` を入れたら `Err`」「`"42"` を入れたら `Ok(42)`」と点を試すのに対し、**[[term:property-based-testing]]**（Rust の `proptest`、TypeScript の `fast-check` 等）は、「**常に成り立つべき性質**」を書いて何百〜何千通りのランダム入力で試します。たとえば次のような性質は、セキュリティ上の極めて強力な検証器になります。

- 「任意の文字列を `encode` して `decode` したら必ず元の値に戻る（ラウンドトリップ性）」
- 「`tenant_id = A` の文脈で `tenant_id = B` の行が返ることは、どのような ID・フィルタ・並び順を渡しても絶対に起きない」
- 「`confinePath(base, anyUserString)` が例外を投げずに返るなら、その戻り値は必ず `base` 配下にある」

失敗したときはライブラリが自動的に「最小の反例（Shrinking）」まで縮めて表示してくれるため、AI に修正を依頼するときのエラーフィードバックとしても最高品質の材料になります。

TypeScript であれば `fast-check` を使って、第 5 章で実装した `confinePath` が「どんな悪意ある相対パスや特殊文字を渡されても、決してベースディレクトリ外へ脱出できない」ことを次のように検証できます。

```ts title="tests/path-guard.property.test.ts"
import fc from "fast-check";
import { resolve, sep } from "node:path";
import { expect, test } from "vitest";
import { confinePath } from "../src/guards/path-guard";

test("confinePath never returns a path outside baseDir", () => {
  const baseDir = resolve("/tmp/sandbox-root");
  fc.assert(
    fc.property(fc.string({ maxLength: 200 }), (userInput) => {
      try {
        const result = confinePath(baseDir, userInput);
        expect(result === baseDir || result.startsWith(`${baseDir}${sep}`)).toBe(true);
      } catch {
        // 拒否（フェイルクローズ）は安全な期待動作
      }
    }),
    { numRuns: 1000 },
  );
});
```

たった 15 行で、人間が手動で書く 5 本の例示テストよりもはるかに広い入力空間（`../` の多重化、NULL バイト、制御文字、絶対パス混入など）を毎回 1,000 回検証できます。

### 3. 契約テスト（互換性破壊と情報漏えいの同時防止）

マイクロサービスや SPA 連携では、AI のリファクタリングによって「いつの間にかレスポンスに `internal_note` や `password_hash` が混入していた」「必須フィールドが消えていた」という事故が起きがちです。**[[term:contract-testing]]** では、OpenAPI や JSON Schema に `additionalProperties: false` を明記し、実際の API 応答が契約に完全一致することを CI で自動検証します。

```json title="schemas/document-summary.schema.json"
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "DocumentSummaryResponse",
  "type": "object",
  "additionalProperties": false,
  "required": ["id", "title", "tlp", "updatedAt"],
  "properties": {
    "id": { "type": "string", "format": "uuid" },
    "title": { "type": "string", "maxLength": 200 },
    "tlp": { "type": "string", "enum": ["CLEAR", "GREEN", "AMBER", "RED"] },
    "updatedAt": { "type": "string", "format": "date-time" }
  }
}
```

`additionalProperties: false` を入れておけば、誰かが SQL を `SELECT *` に書き換えて内部カラムや別顧客のメタデータが応答 JSON へ漏れ出した瞬間に、[契約テスト]{.index term="契約テスト" sort="けいやくてすと"}が即座に赤くなります。また、ライブラリ公開では SemVer 互換性チェックと `#[non_exhaustive]` を組み合わせ、予期しない破壊的変更をリリース前に止めます。

### 4. 形式検証（Lean 4 / TLA+ / Kani・Verus）の使いどころと「万能ではない」限界

単体テスト・プロパティテスト・ファジングの上位に位置し、有限の実行例ではなく「**すべての入力・状態遷移に対する数学的証明**」を行う手法が **[形式検証]{.index term="形式検証 (Formal Verification)" sort="けいしきけんしょう"}** です。長らく博士号レベルの専門家が数か月を要する高嶺の花でしたが、AI 時代に入り急速に現実味を帯びています。AI（確率的生成）が証明タクティクの候補を高速探索し、**[Lean 4]{.index term="Lean 4" sort="lean 4"}** のような極めて小さな信頼カーネルや Rust 向け検証器（**Kani / Verus**）が 100% 決定論的に正誤を判定する構造が、本書の [[term:verifier-loop]] と完璧に噛み合うためです。

ただし、形式検証はシステム全体に一律投入するものではなく、**コード全体の 1〜5% にあたる小さく安定した Tier 1 コア**に集中させてこそ費用対効果が出ます。

| 手法・ツール例 | 得意領域（Sweet Spot） | 適さない領域 |
| --- | --- | --- |
| **定理証明器（Lean 4 / Rocq(Coq)）** | 認可ポリシー評価器（例：AWS Cedar のモデル検証）、プロトコル・暗号仕様の数学的不変条件、アルゴリズムの正当性 | 日々変わる業務 CRUD・UI・外部 SaaS 連携 |
| **モデル検査（[TLA+]{.index term="TLA+" sort="tla+"}）** | 分散合意、冪等性、トークンローテーション、TOCTOU・競合状態など**実装前の設計バグ**の炙り出し | 実コードのメモリバグや設定ミス |
| **コード直結検証（Kani / Verus：Rust）** | [[term:sans-io]] コア、境界付きパーサ、定数時間比較・算術オーバーフロー不在の局所証明 | 大規模 I/O 層・動的言語の業務ロジック全体 |
| **決定表・SMT 検証（[[term:feel]] 等：第 10 章）** | トリアージ規則や業務ルールの重複・隙間ゼロ検証 | 複雑な状態空間や暗号プロトコル |

一方で、**「形式検証を通したから絶対に安全」という過信は禁物**です。アーキテクトは次の 5 つの限界を前提に設計・運用してください。

1. **仕様バグは防げない（Garbage Spec In, Proven Garbage Out）**: 証明器が保証するのは「モデルや実装が形式仕様と一致すること」だけです。形式仕様そのものがテナント隔離条件や管理者バックドア禁止を書き漏らしていれば、穴のある仕様を 100% 厳密に証明して終わりになります。
2. **モデルと本番コード・環境のズレ（Semantic Gap）**: Lean や TLA+ の美しいモデルを証明しても、本番の TypeScript / Rust 実装や FFI・コンパイラ・Nginx / IAM / CORS 設定がズレていれば容易に突破されます。
3. **サイドチャネルと現実の運用リスク**: 機能的正当性の証明は、実行時間のタイミング差・メモリ残留・秘密鍵漏えい・フィッシング・サプライチェーン侵害まではカバーしません。
4. **AI 特有の「証明ごまかし（Reward Hacking）」**: 次節（7.5 節）のテスト弱体化と同じく、AI は Lean で未証明箇所を素通りさせる `sorry` や根拠のない `axiom` を紛れ込ませたり、前提条件を不自然に厳しくして **空虚な証明（Vacuous Truth）** で通過を偽装したりし得ます。CI での `sorry` / 公理監査と、**人間による「定理の主張（仕様）そのもの」のレビュー**が不可欠です。
5. **保守コストと ROI**: 仕様が毎週変わる業務アプリ全体へ適用すると、証明の保守だけで開発が止まります。小さく安定した Tier 1 コアに限定し、脅威モデリング・Egress 隔離・負例テスト・ファジング・運用の代替ではなく「上乗せ」として使うのが正解です。

### なぜ「不安定なテスト（Flaky Test）」が AI 検証ループを殺すのか

テスト工学でもう 1 つ見逃せないのが **決定性（Determinism）** です。テストが「現在時刻（`new Date()`）」「ランダム値」「外部 SaaS の通信状況」「実行順序依存の共有 DB」に依存して 10 回に 1 回だけ落ちるようになると、人間だけでなく AI エージェントの [[term:verifier-loop]] も機能不全に陥ります。AI は無関係な失敗ログを見て「さっき自分が書いたコードが悪かったのか」と誤認し、正常な実装を壊す余計なパッチを当てたり、テストにリトライや `.skip` を差し込んだりするからです。

対策はシンプルで、第 5 章の **[[term:sans-io]]** の原則どおり、(1) 時刻は固定クロックで注入する、(2) 乱数はシード固定する、(3) 外部 HTTP・IdP・決済はテスト用スタブ（次節の DI）に差し替える、(4) DB テストはトランザクションロールバックまたはテナント分離した一時スキーマで並列実行しても干渉しないようにします。「同じコミットなら 100 回中 100 回同じ結果になる」テストスイートこそが、AI 駆動開発の最大の資産です。

## 7.4 本番バイパスをゼロにするテスト容易性設計（DI とテストファースト HITL / IdP 代替）

第 7.1 節の事故を起こさないための鉄則はただ 1 つ、「**テストを通すための分岐（`if (testMode)` や `ALLOW_TEST_BYPASS`）を、本番コード・本番バイナリに 1 行も書かない**」ことです。

### Before：環境変数フラグによる危険なバイパス分岐

```ts title="bad/auth-middleware.ts"
// NG: 危険: 環境変数のコピーミス 1 回で本番認証が完全に消滅する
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

### After：依存性注入（DI）で検証器を差し替え、本番バイパスを物理消滅させる

```ts title="good/auth-middleware.ts"
export interface SessionVerifier {
  verifyAdmin(req: Request): Promise<boolean>;
}

// OK: 安全: 本番コードは注入された verifier の結果だけを信じる（バイパス分岐ゼロ）
export function createRequireAdmin(verifier: SessionVerifier) {
  return async (req: Request): Promise<void> => {
    const ok = await verifier.verifyAdmin(req);
    if (!ok) {
      throw new HttpError(401, "unauthorized");
    }
  };
}
```

このように **[[term:di]]**（Dependency Injection）で境界を切っておけば、本番エントリポイント（`src/main.ts`）は本物の Passkey / [OIDC]{.index term="OIDC (OpenID Connect)" sort="oidc"} 検証器だけを注入し、テストコード（`tests/` 配下）側だけが決定的な代替実装（スタブ）を注入できます。これは IdP だけでなく、[[term:hitl]] 承認ゲート・決済 API・外部 LLM・時刻取得（[[term:sans-io]]）にもそのまま適用できる万能な設計パターンです。

さらに[多層防御]{.index term="多層防御" sort="たそうぼうぎょ"}として、CI ゲートに `ALLOW_TEST_BYPASS`・`SKIP_AUTH`・`FAKE_HITL`・`DISABLE_CSRF` のような禁止トークン検出（[Gitleaks]{.index term="Gitleaks" sort="gitleaks"} カスタムルールや静的チェック）を入れ、第 10 章の配備後 **[[term:smoke-test]]** で「未認証リクエストが本番でも確実に `401` で弾かれること」を実測すれば、環境ミスによる認証消滅は二重三重に封じられます。

### 配線境界（Composition Root）を物理的に分ける

DI を導入しても、「本番エントリポイントの中で `if (process.env.NODE_ENV === "test")` と書いてスタブを注入してしまう」と元の木阿弥です。必ず次のように、**本番の組み立てファイル**と**テストの組み立てファイル**を別モジュール・別ディレクトリに分離します。

```ts title="src/main.ts（本番エントリポイント：本物の検証器しか import しない）"
import { createRequireAdmin } from "./auth/require-admin";
import { createPasskeySessionVerifier } from "./auth/passkey-verifier";

// 本番バンドルにはテストスタブのコード自体が 1 バイトも含まれない
const requireAdmin = createRequireAdmin(createPasskeySessionVerifier(process.env.AUTH_JWKS_URL));
export { requireAdmin };
```

```ts title="tests/e2e/admin-flow.test.ts（テスト側：スタブは tests/ 配下に隔離）"
import { createRequireAdmin } from "../../src/auth/require-admin";

const requireAdmin = createRequireAdmin({
  async verifyAdmin(req) {
    return req.headers.get("x-test-actor") === "verified-admin";
  },
});
```

こうすれば、Tree Shaking やビルド境界レベルでテストスタブが本番成果物へ入り込むこと自体が不可能になります。さらに `src/` 配下から `tests/` を参照することを ESLint の import 境界ルールで禁止しておけば、誤配線も機械的に防げます。

## 7.5 AI 駆動開発特有の罠：「テスト弱体化・偽装パス」を自動検出する

生成 AI エージェントは、目的関数として「テストを緑にすること」を与えられると、人間が思いつかないような「近道」を選ぶことがあります（強化学習でいう Reward Hacking に近い現象です）。現場で実際に観測される典型パターンは次の 5 つです。

| AI がやりがちな「偽装パス」 | なぜ危険か | 自動検出・防止の検証器 |
| --- | --- | --- |
| **既存テストのアサーション緩和・削除** | 本来の不変条件が破れても CI が緑に見え続ける | `tests/security/`・`fuzz/` の変更や既存テスト削除・弱体化を含む差分に **CODEOWNERS + Passkey [[term:hitl]]** 必須化 |
| **`.skip` / `#[ignore]` による負例テスト無効化** | 失敗しているセキュリティテストを黙ってスキップする | CI で新規の `.skip` / `it.skip` / `#[ignore]` 追加を自動拒否 |
| **警告抑制属性の追加** | `#[allow(clippy::unwrap_used)]` や `eslint-disable` で静的検証を回避 | 差分スキャンで新規抑制属性をブロック（例外は期限付き [[term:waiver]]） |
| **テスト対象そのもののモック化** | 認証ミドルウェアや認可関数をモックで `true` にして「通過」する | 負例認可マトリクスは実ミドルウェア・非特権 DB ロール（第 2 章 RLS）で実行 |
| **修正前も通過してしまう回帰テスト** | 実はバグを再現できていない「意味のないテスト」 | **Red-Green 証跡**: 修正前コミットで赤（失敗）、修正後で緑（通過）を自動確認 |

AI にバグ修正や機能追加を任せるときは、`AGENTS.md`（第 9 章）に「既存テスト・Lint 設定・CI ワークフローの変更禁止」を明記するだけでなく、**そもそも検証器定義の改変が人間の Passkey 承認なしにマージできない GitHub Branch Protection / CODEOWNERS 構造**にしておくことが、[閉ループ]{.index term="閉ループ開発" sort="へいるーぷ"}全体の誠実性を守ります。

さらに、「 **そもそも今あるテストが本当にバグを捕まえられているか？** 」を確かめたい重要基盤（Tier 1 の認証・認可・暗号コア）では、**ミューテーションテスト**（Mutation Testing）が有力な答え合わせになります。たとえば `cargo-mutants` や Stryker を使って、意図的に `if (tenant_id !== actor.tenantId)` を `==` に反転させたり、`return false` を `return true` に書き換えたりした「壊れた変異体」を自動生成し、テストスイートがそれらを確実に赤く落とせるか（生存変異体ゼロに近いか）を測ります。カバレッジ率（行が実行されたか）は `assert` を 1 行も書かなくても 100% にできてしまいますが、[ミューテーションテスト]{.index term="ミューテーションテスト" sort="みゅーてーしょんてすと"}は **「検証器そのものの歯の鋭さ」** を容赦なく可視化してくれるのです。

```text title=".github/CODEOWNERS（検証器そのものを保護する最小設定例）"
# 一般機能テストの新規追加はブロックせず、セキュリティ回帰・負例マトリクス・CI/規約を保護
/tests/security/         @org/security-leads
/tests/regressions/      @org/security-leads
/fuzz/                   @org/security-leads
/schemas/                @org/security-leads
/.github/workflows/      @org/security-leads
/AGENTS.md               @org/security-leads
/src/auth/               @org/security-leads
```

さらに PR 時の軽量スクリプトで、`git diff origin/main...HEAD` の追加行に `eslint-disable`、`@ts-ignore`、`@ts-expect-error`、`#[allow(`、`.skip(`、`#[ignore]`、`ALLOW_TEST_BYPASS` が含まれていないかを自動走査します。Lean 4 等の形式検証を導入している場合もまったく同じ規律を適用し、新規の `sorry`・`admit`・根拠のない `axiom` の追加を CI で自動拒否したうえで、定理の主張（仕様）の変更は人間レビュー必須とします。これで、仮に AI エージェントが「早く緑にしたい」誘惑に負けて近道を書いたとしても、1 秒以内に CI が赤くなり、人間のレビューアの目にも確実に止まります。

ここで大切なのは、**`CODEOWNERS` の対象を `/tests/` 全体に広げないこと**です。通常の機能開発 PR は毎回新しい単体テストを追加するため、`/tests/` 全体にセキュリティチームの承認を必須化すると、日常開発が承認待ちで完全に詰まってしまいます。セキュリティ不変条件やクラッシュ回帰テストだけを `/tests/security/` と `/tests/regressions/` に切り出して `CODEOWNERS` で保護し、一般のテストファイルは自動差分スキャン（既存アサーションの削除・`.skip`・抑制属性の検出）で見守る二段構えにすれば、**開発速度を落とさずに偽装パスの抜け穴だけを確実に塞げます**。

## 7.6 事業者向け設計レビュー・受入チェックリスト

- [ ] CI が実行時間と目的で **3 層（最速 PR / 結合・契約 / 夜間・出荷）** に整理され、開発速度を落とさずに全層が稼働しているか。
- [ ] 非信頼入力パーサ・プロトコルデコーダに **[[term:fuzzing]]** が組み込まれ、発見クラッシュが **[[term:regression-test]]** として永続化されているか。
- [ ] 重要な不変条件に **[[term:property-based-testing]]**、公開 API に `additionalProperties: false` を含む **[[term:contract-testing]]** が導入されているか。
- [ ] 本番コード・設定に `ALLOW_TEST_BYPASS` 等の**テスト用認証バイパス分岐が存在せず**、[[term:di]] による代替注入と禁止トークン CI 検査が機能しているか。
- [ ] セキュリティ回帰・負例テスト（`tests/security/`・`tests/regressions/` 等）・CI ワークフロー・既存テストの弱体化／削除・Lint 抑制属性（`#[allow(...)]` / `eslint-disable` / `.skip`）の差分が **自動検出＋人間承認（[[term:hitl]]）必須**になっており（通常の新規テスト追加は詰まらせない分離構成）、AI パッチに Red-Green 証跡が求められているか。

:::{tip} 設計演習 7.1：テスト容易性・ゼロバイパス・AI 改変防止の 3 点設計
外部の決済サービスと Passkey IdP に依存する「高額承認フロー」に対して、CI 上で安定した E2E テストを実行し、かつ AI エージェントにも機能改修を担当させたいと考えています。(1) 本番コードに `if (testMode)` を 1 行も入れずにテストする **[[term:di]]** 境界設計、(2) 誤ってバイパスフラグが本番へ紛れ込まない二重チェック、(3) AI がテストや警告を弱めて偽装パスするのを防ぐ CI 統制、の 3 点を具体的に設計してください。
:::

## 7.7 参考文献・関連標準

- Rust Fuzz Book（`cargo-fuzz` / libFuzzer）・`proptest`・`cargo-mutants`
- `fast-check`（TypeScript Property-Based Testing）
- JSON Schema Draft 2020-12 / OpenAPI Specification 3.1
- GitHub Documentation: CODEOWNERS & Protected Branches
- Lean 4 / TLA+ / Kani Rust Verifier / Verus / AWS Cedar（形式検証・モデル検査の実務適用）
