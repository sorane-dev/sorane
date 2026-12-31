---
title: 第7章 検証ループとテスト工学：ファジング、契約テスト、ゼロバイパス
description: 敵対的ファジングと回帰テスト固定、契約テスト・SemVer 検証、本番バイパスをゼロにするテストファースト HITL/IdP 代替設計（DI）を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: living
---

# 第7章 検証ループとテスト工学：ファジング、契約テスト、ゼロバイパス

:::informative[v2.0 改訂予定について]
本章は、第 2 部（実装・暗号・検証エンジニアリング）の一部として構成を再編したものです。AI 生成コードのテスト弱体化検出やプロパティベーステストを含む O'Reilly 準拠の全面書き下しは、v2.0 Batch 2 で公開予定です。
:::

:::lead
「規約と検証器で堅牢なシステムを作る」ための核心は、思いついた正常系テストではなく、**未知の反例を自動収集する敵対的 [[term:fuzzing]]**、**契約テスト**、そして **本番バイパスをゼロにするテスト容易性設計（DI）** です。
:::

## 7.1 事故シナリオ：テスト用バイパスが本番に残る惨事

ある事業者が、自動 E2E テストを回すために認証ミドルウェアへ `if (env.ALLOW_TEST_BYPASS === "1") return next();` という環境変数フラグを入れました。ところが、ステージング構成を本番へ流用した際にそのフラグが混入し、**誰でも管理者としてログインできる状態**で 1 週間公開されていました。本番コードにテスト用の近道を混ぜない設計が不可欠です。

## 7.2 敵対的ファジングと契約テスト（未知の反例を自動収集する）

AI や人間が書いた単体テストは、「思いついたケース」しか試せません。想定外の入力を発見するために、**[[term:fuzzing]]** と **契約テスト（SemVer / JSON Schema）** を [[term:verifier-loop]] に加えます。

| 検証手法 | 見つけるもの | 答え合わせとしての固定方法 |
| --- | --- | --- |
| **敵対的 [[term:fuzzing]]** | パニック、無限ループ、メモリ枯渇、境界オーバーフロー、未処理の不正エンコーディング | 見つかったクラッシュ入力（最小再現ケース）を永続的な **[[term:regression-test]]** として `tests/regressions/` に保存 |
| **契約テスト（JSON Schema / OpenAPI）** | AI のリファクタリングによる意図しないレスポンス構造崩れ、欠落フィールド、型変更 | 公開スキーマに対する自動検証を CI 必須ゲート化 |
| **SemVer 互換性検証** | ライブラリ更新時の破壊的変更や列挙型の非互換追加 | `#[non_exhaustive]` や API 差分チェックで事前検出 |

## 7.3 本番バイパスをゼロにする「テストファースト HITL / IdP 代替」

自動 E2E テストを通すために、本番コードに「テスト時だけ認証を飛ばす分岐」を書いてはいけません。代わりに、**依存性注入（DI）で検証器インターフェースを差し替える構造**にします。

### Before（危険：本番コードにバイパス分岐）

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

### After（安全：インターフェース注入で本番にバイパスなし）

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

## 7.4 事業者向け設計レビュー・受入チェックリスト

- [ ] 本番コード・設定に `ALLOW_TEST_BYPASS` 等の**テスト用認証バイパス分岐が存在せず**、DI によるテスト代替で検証しているか。
- [ ] 非信頼入力を扱うパーサに **[[term:fuzzing]]** が組み込まれ、発見クラッシュが **[[term:regression-test]]** として永続化されているか。
- [ ] API 応答・イベントスキーマに対する**契約テスト**が CI の必須ゲートとして機能しているか。

:::informative[設計演習 7.1：テスト容易性とゼロバイパスを両立する]
外部の決済サービスまたは IdP に依存する承認フローに対して、E2E テストを安定実行したいと考えています。「本番コードに `if (testMode)` を入れず、かつ実環境に偽の承認経路を作らない」ための境界設計（インターフェース・DI・CI 検査）を 3 点にまとめてみてください。
:::

## 7.5 規範リファレンス

- [`SORANE-CODE` 第4章 テスト・敵対的ファジング・契約検証]({{code_url}})
