---
title: 第5章 モダン・セキュアコーディング実践 — 構造で脆弱性を封じる
description: 型システム・コンパイラ・静的解析・テストを決定的検証器に変える方法。Rust コア実装（forbid unsafe, Sans-IO, 境界付きパーサ, 定数時間比較, CDR）と Web/Wasm/Workers（Strict-CSP, SRI, DOM安全, パス隔離, SSRF, ReDoS）の Before/After、および AI が踏みがちな 6 大アンチパターンと検証器マトリクスを解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2026-12-31"
status: living
---

# 第5章 モダン・セキュアコーディング実践 — 構造で脆弱性を封じる

:::informative[v2.0 改訂予定について]
本章は、第 2 部（実装・暗号・検証エンジニアリング）の一部として章番号・構成を再編したものです。Origin/CORS/Cookie/CSRF/Strict-CSP・SQLi/コマンド/SSTI 等のインジェクション本質・Mass Assignment・API 堅牢性を含む全面書き下しは、v2.0 Batch 2 で公開予定です。
:::

:::lead
「気をつけて書けば安全になる」は、人間にとっても AI にとっても最悪の戦略です。本章では、言語の型システム・コンパイラ属性・境界付きパーサ・安全な DOM API・[[term:strict-csp]] を組み合わせて、**危険なコードを書いた瞬間にコンパイルエラーや自動テストで止まる「構造的防御」**を Rust と TypeScript（Web / Wasm / Workers）の実例で学びます。
:::

## 5.1 事故シナリオ：もっともらしい AI コードが落とすサービス

外部から受け取った XML / JSON 形式の公文書を解析し、ブラウザにプレビュー表示するモジュールを AI に実装させたとしましょう。テスト用の正常ファイルでは完璧に動作しましたが、本番公開後に次の 3 つが同時に発生しました。

1. **パニック DoS**: 100 段階ネストした細工データを送られた瞬間、Rust 側の `unwrap()` がパニックを起こしワーカープロセスが停止した。
2. **格納型 XSS**: 文書タイトルに `<img src=x onerror=...>` が含まれており、プレビュー画面が `innerHTML` でそのまま差し込んだためスクリプトが実行された。
3. **[[term:ssrf]] と [[term:redos]]**: 外部参照 URL の取得機能が内部メタデータアドレスへアクセスでき、さらにメール抽出用のバックトラック正規表現が細工文字列で CPU を 100% 占有した。

これらすべてに共通するのは、**コンパイラ属性と最小限の安全ラッパー、そして数個の負例テストがあれば 100% マージ前に自動検出できた**という事実です。

## 5.2 Rust コア実装：コンパイラを最強の検証器にする

非信頼データを解析・検証するコアライブラリは、メモリ安全言語（Sorane では Rust を標準プロファイル）で実装します。他言語を採用する場合も、同じ不変条件（パニック回避・副作用分離・境界上限・定数時間比較）を満たすように設計します。

:::tabs
:::tab[パニック禁止と unsafe 排除] active
**Before（危険：AI がプロトタイプで書きがち）**: 入力が正常である暗黙の前提を置き、`unwrap()` や通常の文字列比較 `==` を使ってしまいます。

```rust title="bad/parse.rs"
// ❌ 非信頼入力に対して unwrap() と通常の比較を使用
pub fn verify_and_parse(expected_token: &[u8], provided: &[u8], input: &str) -> usize {
    assert!(expected_token == provided); // タイミング差 + パニック DoS
    let count: usize = input.trim().parse().unwrap(); // 不正入力でクラッシュ
    count
}
```

**After（安全：コンパイラ属性で危険な書き方を禁止）**: `unsafe` と非テストでの `unwrap()` / `expect()` をクレート先頭で禁止すれば、AI がどう書き換えてもコンパイル自体が通りません。

```rust{1-2,13-17} title="good/parse.rs"
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NESTING_DEPTH: usize = 128;

/// 秘密トークンを定数時間で照合し、終了時にメモリからゼロ化する。
pub fn verify_token(expected: &[u8], provided: &[u8]) -> bool {
    let secret = Zeroizing::new(expected.to_vec());
    if secret.len() != provided.len() {
        return false;
    }
    secret.as_slice().ct_eq(provided).into()
}

pub fn parse_bounded_count(input: &[u8]) -> Result<usize, ParseError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(ParseError::InputTooLarge);
    }
    let s = core::str::from_utf8(input).map_err(|_| ParseError::InvalidUtf8)?;
    s.trim().parse::<usize>().map_err(|_| ParseError::InvalidNumber)
}
```
:::
:::tab[Sans-IO と決定的なテスト]
コアロジックの内部で `std::fs`・`std::net`・`SystemTime::now()`・`thread_rng()` を直接呼ぶと、「時刻や通信に依存して再現しないテスト」が生まれ、AI の検証器ループが機能しなくなります。外部 I/O や時刻を引数で注入する **[[term:sans-io]]** 設計にすると、Wasm へそのまま移植できる上に、期限切れや失効の境界テストが 1 ミリ秒で決定的に走ります。

```rust title="good/sans_io.rs"
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnixSeconds(pub u64);

#[derive(Debug, PartialEq, Eq)]
pub enum TokenError {
    Expired,
    NotYetValid,
}

/// 外部時計を読まず、検証時刻 `now` を呼び出し側から注入する。
pub fn check_validity(not_before: UnixSeconds, expires_at: UnixSeconds, now: UnixSeconds) -> Result<(), TokenError> {
    if now.0 < not_before.0 {
        return Err(TokenError::NotYetValid);
    }
    if now.0 >= expires_at.0 {
        return Err(TokenError::Expired);
    }
    Ok(())
}
```
:::
:::tab[境界付きパーサと CDR]
非信頼文書（XML / PDF / ZIP / JSON）のパースでは、「**入力サイズ・ネスト深度・展開後サイズ・要素数・処理ステップ数**」の 5 つに必ずハードコードされた上限を設け、超過時は即座に `Err` で停止します。さらに、外部から受け取った文書を別システムや画面へ渡す際は、危険要素（スクリプト・外部エンティティ DTD・マクロ・埋め込み JavaScript 等）を取り除いて安全な表現へ再構築する **[[term:cdr]]（Content Disarm & Reconstruction）** を通します。

```rust title="good/bounded_depth.rs"
pub fn enter_node(current_depth: usize, max_depth: usize) -> Result<usize, ParseError> {
    current_depth
        .checked_add(1)
        .filter(|&next| next <= max_depth)
        .ok_or(ParseError::NestingTooDeep)
}
```

整数の加算も `checked_add` を使うことで、オーバーフローによる境界すり抜けを防ぎます。
:::
:::

## 5.3 Web / Wasm / TypeScript / Cloudflare Workers 実践

フロントエンドとエッジランタイムは、攻撃者のブラウザや外部 URL に最も近い境界です。ここでは 4 つの必須ガードレールを Before / After で確認します。

:::tabs
:::tab[DOM シンク排除 & Strict-CSP] active
**Before（危険）**: 外部由来の文字列を `innerHTML` に流し込み、HTML として解釈させています。

```ts title="bad/ui.ts"
// ❌ タイトルに <img onerror=...> が混入すると即 XSS
container.innerHTML = `<p>${doc.title}</p>`;
```

**After（安全）**: `innerHTML` / `outerHTML` / `eval` / `new Function` を ESLint 等で全面禁止し、`textContent` と `replaceChildren()` だけを使います。さらに配信ヘッダに **[[term:strict-csp]]**（`unsafe-inline` / `unsafe-eval` なし）と、全ローカル JS/CSS への **SHA-384 [[term:sri]]** を組み合わせることで、万一 DOM 操作のバグが残ってもスクリプト実行を二重に阻止します。

```ts title="good/ui.ts"
export function renderTitle(container: HTMLElement, title: string): void {
  const paragraph = document.createElement("p");
  paragraph.textContent = title;
  container.replaceChildren(paragraph);
}
```
:::
:::tab[SSRF ガード & パス隔離]
サーバや Worker がユーザー指定の URL を取得したりファイルを読み書きしたりする際は、**文字列の `startsWith` ではなく正規化後の検証**を行います。

```ts title="good/guards.ts"
import { resolve, sep } from "node:path";

/** 許可されたオリジンかつ https のみ通す（SSRF / javascript: 対策） */
export function assertAllowedHttpsUrl(rawUrl: string, allowedHosts: ReadonlySet<string>): URL {
  const parsed = new URL(rawUrl);
  if (parsed.protocol !== "https:") {
    throw new Error("only https is allowed");
  }
  if (parsed.username !== "" || parsed.password !== "") {
    throw new Error("userinfo in URL is forbidden");
  }
  if (!allowedHosts.has(parsed.hostname)) {
    throw new Error("host is not allowlisted");
  }
  return parsed;
}

/** ベースディレクトリ外への脱出（../ によるパストラバーサル）を防止 */
export function confinePath(baseDir: string, userRelativePath: string): string {
  if (userRelativePath.includes("\0")) {
    throw new Error("null byte is forbidden");
  }
  const base = resolve(baseDir);
  const target = resolve(base, userRelativePath);
  if (target !== base && !target.startsWith(`${base}${sep}`)) {
    throw new Error("path escapes base directory");
  }
  return target;
}
```

※ 任意外部ホストへアクセスさせる必要がある場合は、DNS 解決後の IP アドレス（プライベート IPv4/IPv6、ループバック、リンクローカル `169.254.169.254` 等）も必ず拒否し、リダイレクト先ごとに再検証します。
:::
:::tab[ReDoS 回避（線形時間制約）]
AI は入力バリデーションで `(a+)+$` のような入れ子量指定子を含む正規表現を生成することがあります。これは短い細工文字列で CPU を長時間ロックする **[[term:redos]]** の原因になります。

- ユーザー入力に適用する正規表現は、Rust の `regex` クレートや RE2 などの**線形時間保証エンジン**を使う。
- JavaScript の標準 `RegExp` を使う場合は、入れ子量指定子・後方参照・複雑な先読みを禁止し、**入力長上限の事前チェック**＋静的解析（ReDoS 検出ルール）を CI に組み込む。
:::
:::

## 5.4 AI 生成コードが踏みがちな 6 大アンチパターンと「答え合わせ」検証器

この表は、そのまま自チームの PR レビュー基準兼 CI 設計表として使えます。

| # | AI が書きがちなアンチパターン | なぜ AI が生成するのか | 自動的に赤くする決定的検証器（答え合わせ） |
| --- | --- | --- | --- |
| 1 | `unwrap()` / `expect()` / 未捕捉例外によるパニック DoS | チュートリアルや最短コード例に多く含まれるため | `#![deny(clippy::unwrap_used, clippy::expect_used)]` ＋ 不正入力テスト・ファジング |
| 2 | `innerHTML` / `dangerouslySetInnerHTML` / `eval` | 短い記述で動く UI サンプルが学習データに多いため | ESLint 禁止ルール ＋ [[term:strict-csp]] 配信ヘッダ検証テスト |
| 3 | 確認と更新が分離した認可（IDOR / [[term:toctou]]） | 「取得→if→更新」が自然言語の手順に近いため | `actor` 必須の型設計 ＋ **負例認可マトリクス**の自動テスト |
| 4 | 上限のないパース・ZIP 展開・正規表現（DoS / [[term:redos]]） | 正常系テストのデータが常に小さく単純なため | 境界超過入力テスト、展開比テスト、線形時間正規表現制約 |
| 5 | `http` / 内部 IP / `../` を許す URL・パス処理 | 単純な文字列結合や `new URL()` だけで終わるため | `allowedHosts` / `confinePath` の境界・脱出パターン単体テスト |
| 6 | 秘密値の通常 `==` 比較・エラー詳細・シークレットのハードコード | 開発時のデバッグしやすさを優先するため | `subtle::ConstantTimeEq` 規約 ＋ Gitleaks ＋ エラー応答の非漏えいテスト |

:::informative[基礎補足: 定数時間比較・CDR・Strict-CSP・SRI]
- **定数時間比較（Constant-Time Comparison）**: 通常の `==` は先頭から不一致のバイトを見つけた瞬間に `false` を返します。応答時間のわずかな差を統計的に測定すると、秘密トークンを 1 バイトずつ推測できてしまいます（タイミング攻撃）。全バイトを同じ時間で比較する専用関数を使います。
- **[[term:cdr]]**: ウイルス検知（ブラックリスト）だけに頼らず、文書構造を一度解析して安全な要素だけをホワイトリストで再構築する手法です。未知の細工に対しても高い耐性を持ちます。
- **[[term:strict-csp]] と [[term:sri]]**: Strict-CSP は「許可していないスクリプトの実行」そのものをブラウザに禁止させ、SRI は「配信元で改ざんされた JS/CSS ファイル」の読み込みをハッシュ照合で止めさせます。
:::

## 5.5 事業者向け設計レビュー・受入チェックリスト

- [ ] コア実装にメモリ安全・パニック禁止のコンパイラ/リンタ設定が適用され、CI で警告ゼロが強制されているか。
- [ ] 外部 I/O・現在時刻・乱数がコアロジックから分離され（[[term:sans-io]]）、決定的な単体テストが組めているか。
- [ ] すべての外部入力パーサに **サイズ・ネスト深度・展開後サイズ・要素数・ステップ数** の上限があり、超過時に安全に拒否されるか。
- [ ] フロントエンドで `innerHTML` / `eval` 等が禁止され、**[[term:strict-csp]]** とローカル資産への **SHA-384 [[term:sri]]** が配信・検証されているか。
- [ ] URL 取得・ファイル操作・正規表現のそれぞれに対し、SSRF / パストラバーサル / ReDoS の**負例テスト**が CI に存在するか。

:::informative[実装・レビュー演習 5.1：AI 出力に検証器を設計してぶつける]
「外部からアップロードされた JSON 設定ファイルを読み込み、`webhook_url` に POST 通知する関数」を AI に書かせてみてください（または頭の中で想像してください）。次に、そのコードが通るべき**負例テストを 5 つ**（サイズ上限、深ネスト、不正プロトコル、内部 IP アドレス、リダイレクト悪用）書き出してみてください。5 つすべてのテストで確実に拒否されるまで実装を直せば、それが本章の検証器ループそのものです。
:::

## 5.6 規範リファレンス

- [`SORANE-SEC-GL` 第4章 セキュアコーディング基準]({{sec_gl_url}})
- [`SORANE-CODE` 第2章 Rust コア実装実践]({{code_url}})
- [`SORANE-CODE` 第5章 Web / Wasm / TypeScript / Cloudflare Workers 実践]({{code_url}})
- [`SORANE-CODE` 第4章 テスト・敵対的ファジング・契約検証]({{code_url}})
