---
title: 第4章 セキュアコーディング基準（Secure Coding Standard）
description: メモリ安全言語（Rust 等）・Wasm/Browser・TypeScript/サーバレスランタイムの禁止パターン、境界付きパーサ、CDR、ファジング、形式検証を定める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第4章 セキュアコーディング基準（Secure Coding Standard）

設計段階の信頼境界を実装レベルで確実に維持するため、言語・ランタイム別の禁止パターン、典型的な脆弱性発生メカニズム、推奨実装、境界付きパーシング算法、および自動検証ゲートを定める。

## 4.1 言語・ランタイム別セキュアコーディング規約

:::tabs
:::tab[メモリ安全言語 (Rust 等)] active
非信頼データを解析・検証するコアライブラリはメモリ安全言語（Rust を推奨プロファイルとし、他言語では同等の境界検査・型安全性を確保）で実装し、パニック回避・[[term:sans-io]] 徹底・静的解析警告ゼロを必須とする。

**典型的な失敗例**: 外部入力長を検証せずに `unwrap()` でパースし、不正入力によるクラッシュ（DoS）を引き起こす。また通常の `==` 比較でトークン照合を行い、タイミング差による推測攻撃を許す。

```rust{1-2,13-16} title="crates/core/src/lib.rs"
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NESTING_DEPTH: usize = 128;

/// 秘密トークンを定数時間で照合し、スコープ終了時にメモリからゼロ化する。
pub fn verify_capability_token(expected: &[u8], provided: &[u8]) -> bool {
    let expected_buf = Zeroizing::new(expected.to_vec());
    if expected_buf.len() != provided.len() {
        return false;
    }
    expected_buf.as_slice().ct_eq(provided).into()
}
```

- **禁止**: `unsafe` ブロック、非テストでの `unwrap()` / `expect()` / `panic!()`、コア内部での暗黙の `std::fs` / `std::net` / `SystemTime::now()` / `thread_rng()` 呼び出し。
- **必須**: 署名整合性検証と PKI 信頼パス検証の型レベル分離、エラー時のフェイルクローズ、上限超過時の明示的 `Err` 返却。
- **ReDoS 回避**: ユーザー入力に適用する正規表現は線形時間エンジンに限定し、後方参照・先読みを含むバックトラック型エンジンを使用しない。
:::
:::tab[Wasm & Browser UI]
ブラウザ内 Wasm およびフロントエンドは、DOM シンク汚染と CSP 違反を完全に排除する。

**典型的な失敗例**: プレビュー対象文書のメタデータや診断メッセージを `innerHTML` へ直接挿入し、悪意ある `<img onerror=...>` による XSS を許す。

```ts{3-6,9-12} title="web/src/safe-render.ts"
export function renderSafeFragment(container: HTMLElement, text: string): void {
  // innerHTML / outerHTML / eval / new Function は全面禁止
  const paragraph = document.createElement("p");
  paragraph.textContent = text;
  container.replaceChildren(paragraph);
}

export function isSameOriginHttps(rawUrl: string, baseOrigin: string): boolean {
  const parsed = new URL(rawUrl, baseOrigin);
  return parsed.protocol === "https:" && parsed.origin === baseOrigin;
}
```

- **禁止**: `innerHTML`・`outerHTML`・`document.write`・`eval`・`new Function`・インラインイベントハンドラ（`onclick=` 等）・未検証の `data:` / `javascript:` URL。
- **必須**: `sandbox` 属性付き `iframe` での非信頼 HTML 表示、SRI（付録 B 参照）付き外部 JS/WASM ロード、シークレットを含む診断・プレビュー出力の自動マスキング。
:::
:::tab[TypeScript & サーバレスランタイム]
Cloud Run / Cloud Functions / Cloudflare Workers / Node.js 等のサーバレスおよびエッジ実行環境は、パス封じ込め・SSRF 防御・ログマスキング・厳格スキーマ検証を必須とする。

**典型的な失敗例**: `path.join(baseDir, input)` だけでファイルを開き、`../` やシンボリックリンク経由でワークスペース外を読み取る。または利用者指定 URL をそのまま `fetch()` し、クラウドメタデータ IP（`169.254.169.254` / `metadata.google.internal`）へ到達させる。

```ts{1,3-13,15-21} title="service/src/security-guards.ts"
const BLOCKED_HOSTS = new Set(["localhost", "127.0.0.1", "0.0.0.0", "169.254.169.254", "metadata.google.internal"]);

export function assertSafeOutboundUrl(raw: string): URL {
  const url = new URL(raw);
  if (url.protocol !== "https:") {
    throw new Error("outbound request requires https");
  }
  const host = url.hostname.toLowerCase();
  if (BLOCKED_HOSTS.has(host) || host.endsWith(".internal") || host.endsWith(".local")) {
    throw new Error("blocked internal or metadata destination");
  }
  return url;
}

export function redactHeaderValue(name: string, value: string): string {
  const lower = name.toLowerCase();
  if (lower === "authorization" || lower === "cookie" || lower === "x-api-key") {
    return "[REDACTED]";
  }
  return value;
}
```

- **禁止**: 未検証パス結合、リダイレクト未検証の任意 URL `fetch`、構造化ログへの Bearer トークン・Cookie・秘密鍵出力。
- **必須**: `fs.realpath` 後のベースディレクトリ接頭辞確認（シンボリックリンク封じ込め）、DNS 解決後 IP レンジ検査（RFC 1918 / Loopback / Link-Local / ULA 遮断）、JSON/TOML/YAML 入力の Draft 2020-12 JSON Schema 検証。
:::
:::

## 4.2 境界付きパーサ・CDR 無害化の規範アルゴリズム

XML / PDF / ZIP / Markdown / 正規表現のパーサに対する DoS・XXE・Shadow Attack・Zip Slip を防ぐ共通パイプラインと規範アルゴリズムを以下に定義する。

```d2 alt="非信頼入力を予算検証とCDR危険要素除去、メモリ安全Sans-IOコアIRを経て安全な下流出力へ渡し、上限超過や不正構造は即Fail-Closedで拒否・監査記録する境界付きパーサおよびCDR無害化パイプライン図" caption="図 4.1 境界付きパーサ & CDR 無害化パイプライン"
direction: right

input: "非信頼入力\nXML / PDF / ZIP / MD\n外部 API ペイロード"
gate: "1. 予算検証 & CDR 無害化\n最大サイズ・再帰深度・展開倍率\nDTD / XXE / Zip Slip / Script 除去"
ir: "2. 型安全コア IR\nメモリ安全・Sans-IO\n非実行データへ正規化"
out: "3. 安全な下流出力\n描画・署名検証・変換\n予測可能なリソース消費"
fail: "Fail-Closed 拒否\n明示的 Err 返却\nパニックゼロ・異常記録"

input -> gate: "境界検査"
gate -> ir: "予算内・無害化済"
ir -> out: "IR 出力"
gate -> fail: "上限超過・不正構造"
```

:::algorithm{id=ALGO-BOUNDED-PARSE}
**入力**: 非信頼バイト列 `raw`、予算プロファイル `budget`（最大バイト数 `max_bytes`、最大再帰深度 `max_depth`、最大展開倍率 `max_ratio`、最大ステップ数 `max_steps`）

1. `len(raw) > budget.max_bytes` の場合、解析前に即座に `Err(InputTooLarge)` を返す。
2. アーカイブ（ZIP 等）の場合、エントリ数・単体展開サイズ・累積展開サイズ・ネスト深度を検証し、`expanded / compressed > budget.max_ratio` または `..` / 絶対パス / シンボリックリンクを検出した時点で拒否する。
3. XML の場合、DTD・XXE・XInclude・外部エンティティ参照を無効化し、深度 `budget.max_depth`（既定 128）および C14N 展開サイズ（参照あたり 32 MiB / 累積 64 MiB）で打ち切る。
4. PDF の場合、ストリーム展開サイズ・オブジェクト数・Form XObject 再帰深度・画像寸法を制限し、署名後の増分更新を `LtvOnly` と `ContentModified`（Shadow Attack）に分類する。
5. 正規表現および DSL 評価（FEEL / XPath / XSLT）では、ステップ数とワーキングメモリ上限を超過した時点で中断する。
6. 危険要素を除去して安全な内部 IR のみを下流レンダラへ引き渡す（[[term:cdr]]）。
:::

### リソース上限の基準値

| 対象 | 入力上限 | 展開・構造上限 | 禁止要素 |
| --- | --- | --- | --- |
| XML パーサ | 署名検証 16 MiB | 深度 128 / C14N 32 MiB（累積 64 MiB） | DTD / XXE / XInclude / 外部エンティティ |
| ZIP アーカイブ | 宣言上限内 | ネスト深度制限・Zip Slip 拒否 | 絶対パス・`..`・展開爆弾 |
| PDF パーサ | 制限付き | ストリーム展開・オブジェクト数・再帰制限 | 未認証スクリプト・Shadow Attack |
| Markdown パーサ | プレビュー 1 MiB | HTML 2 MiB / 階層 32 / 表 1,000 セル | 生スクリプト・未許可スキーム URL |

## 4.3 検証駆動開発・敵対的ファジング・形式検証

ローカル実装から CI マージ判定までの全段に決定的検証ゲートを配置し、脆弱性の混入を本番到達前に遮断する。

```d2 alt="ローカル実装と静的解析から敵対的ファジング・形式検証、SARIF 2.1.0およびCBOMゲートを経てPRマージへ至るシフトレフト多段検証ゲート図" caption="図 4.2 シフトレフト多段検証ゲート"
direction: right

dev: "1. 実装 & 静的解析\nメモリ安全・型分離\nfmt / clippy / IaC ゼロ警告"
fuzz: "2. 敵対的ファズ・形式検証\n境界値・展開爆弾テスト\n不変条件 (Lean4 / TLA+)"
sarif: "3. SARIF 2.1.0 & CBOM ゲート\n高重大度 error ゼロ\n暗号ドリフト自動検知"
merge: "4. PR マージ許可\n人間レビュー + Passkey\nSLSA ビルドへ引渡"
block: "マージ自動ブロック\n修正・回帰テスト追加"

dev -> fuzz -> sarif -> merge
fuzz -> block: "クラッシュ・違反"
sarif -> block: "error / ドリフト"
block -> dev: "即時修正"
```

1. **決定的敵対的ファジング**: 境界超過・展開爆弾・不正エンコーディング入力を集めた回帰テストおよびファジングハーネスを CI で継続実行し、パニック・無制限ループ・メモリ枯渇をゼロに保つ。
2. **プロパティベーステスト**: 境界値（`limit - 1`, `limit`, `limit + 1`）・不正 UTF-8 バイト列・制御文字・サロゲートペア・ネスト上限付近の入力に対する不変条件を検証する。
3. **形式検証（Formal Verification）**: 重要な暗号プロトコル・状態遷移モデルについては、機械検証可能な証明モデル（Lean 4 / TLA+ 等）で秘密非漏えい・ダウングレード不在を確認することを推奨する。

### 4.3.1 HITL・外部 IdP 境界のテストファースト代替設計（本番バイパス禁止）

第 3 章および第 6 章が義務付ける高保証統制（WebAuthn/Passkey 認証、外部 OIDC/HAIP IdP 連携、端末健全性検証、人間承認・同意 UI、ボット対策チャレンジ、外部ウォレット連携など）は Human-in-the-Loop（HITL）境界を伴うため、テスト容易性を後回しにすると自動テストが手動 QA へ退行しデプロイ速度を阻害する。高いセキュリティ保証とマシン速度のデプロイ速度を両立するため、実装は次の 3 原則を必須とする。

1. **機能実装に先立つテストファースト代替機構**: HITL または外部 IdP 境界を新設・変更する際は、実装に先立って CI 上で無人で決定的に実行できる代替テスト機構（WebDriver/CDP 仮想認証器、テスト鍵を用いた一時合成 OIDC IdP、決定的なローカルポリシー／ウォレットエミュレータ等）を用意し、人間のクリック操作や個人・本番 IdP アカウントなしで E2E 検証が完結する設計とする。
2. **本番バイパス禁止の不変条件（Zero Production Bypass）**: 代替機構はプロトコル層・仮想デバイス層・隔離テスト環境層で注入し、**本番と同一の暗号署名検証・トークン検証・認可ポリシー評価コードパス** をそのまま実行する。本番到達可能な認証スキップフラグ（`SKIP_AUTH=true` 等）、テスト用バイパス HTTP ヘッダ、署名・MFA 検証の無効化、ハードコードされたテスト認証情報の混入は厳禁とする。
3. **認定ゲート境界の明示的分離**: 仮想認証器や合成 IdP による自動 E2E は、全 PR・全デプロイにおけるプロトコル整合性・UI 遷移・認可不変条件・回帰の検証を担うが、実機ハードウェア鍵（物理 FIDO2 AAL3 鍵、対象 OS 固有の WebAuthn PRF 等）や本番外部 IdP 連携・失効挙動の実機認定ゲートの代替として混同してはならない。実機・実 IdP 認定は初回リリースおよび認証基盤の大型変更時の独立ゲートとして分離運用する。

```sh title="標準ローカル検証コマンド群（Rust プロファイル例）"
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --test security_and_robustness --test v1_adversarial_fuzz
cargo check --locked --target wasm32-unknown-unknown --lib
```

## 4.4 静的解析ゲート（SARIF 2.1.0）

すべての CI パイプラインは、静的解析・カスタムセキュリティルール・ドキュメント Lint の結果を SARIF 2.1.0 形式で集約し、高重大度（`error`）検出時にマージを自動ブロックする。

```sarif preview
{
  "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
  "version": "2.1.0",
  "runs": [
    {
      "tool": {
        "driver": {
          "name": "secstd-security-gate",
          "version": "2026.12",
          "rules": [
            {
              "id": "SEC-GATE-001",
              "name": "ForbidUnsafeCode",
              "shortDescription": { "text": "Core Rust crates must declare #![forbid(unsafe_code)]." },
              "defaultConfiguration": { "level": "error" }
            },
            {
              "id": "SEC-GATE-002",
              "name": "PotentialSecretLeak",
              "shortDescription": { "text": "Hardcoded private keys or tokens must not appear in source or external docs." },
              "defaultConfiguration": { "level": "error" }
            }
          ]
        }
      },
      "results": [
        {
          "ruleId": "SEC-GATE-001",
          "level": "note",
          "message": { "text": "All core crates verified memory-safe invariants with 0 violations." },
          "locations": [
            { "physicalLocation": { "artifactLocation": { "uri": "crates/core/src/lib.rs" } } }
          ]
        }
      ]
    }
  ]
}
```

## 4.5 第4章 規範要件

:::requirement{id=SEC-CODE-01 title="メモリ安全言語と静的解析ゼロ警告" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
コアライブラリはメモリ安全言語で実装しなければならない。Rust を採用する場合は `#![forbid(unsafe_code)]` を宣言し、CI にて `cargo clippy --locked --all-targets -- -D warnings` をエラーゼロで通過しなければならない。
:::

:::requirement{id=SEC-CODE-02 title="非テストコードでのパニック回避" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=rust}
非テストコードにおいては未処理パニック（Rust では `clippy::unwrap_used` および `clippy::expect_used`）を禁止し、すべての境界超過・不正入力・パース失敗を型付きエラー値で呼び出し元へ返却しなければならない。
:::

:::requirement{id=SEC-CODE-03 title="Sans-IO 外部注入設計" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
コアパーサ・検証ライブラリは [[term:sans-io]] 原則に従い、ネットワーク I/O・ファイルシステム I/O・現在時刻取得・暗号乱数生成を外部から注入するインターフェースを備えることを必須とする。
:::

:::requirement{id=SEC-CODE-04 title="パーサ予算上限と XXE 拒否" level=MUST status=active basis=POL-NO-EXEC-CONTENT since=2026.12 component=xml-pdf profile=all}
非信頼の XML・PDF・ZIP・Markdown・正規表現を扱う全パーサは、入力バイト数・再帰深度・展開倍率・実行ステップ数の上限を強制し、DTD / XXE / XInclude / 外部エンティティ参照を拒否しなければならない。
:::

:::requirement{id=SEC-CODE-05 title="ログ・診断・プレビューの自動マスキング" level=MUST status=active basis=POL-ZERO-UPLOAD since=2026.12 component=web profile=all}
フロントエンドおよびサーバレス実行環境のログ・診断出力・エラーレスポンス・プレビュー出力は、認証トークン・秘密鍵・API キー・Cookie 値を自動マスキングし、生値を出力してはならない。
:::

:::requirement{id=SEC-CODE-06 title="パス封じ込めと SSRF ガード" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=services profile=all}
ファイルパスを扱う全処理は正規化後のベースディレクトリ接頭辞確認およびシンボリックリンク封じ込めを実装し、外部 URL へアクセスする処理は HTTPS 強制とプライベート IP / メタデータ IP（`169.254.169.254` / `metadata.google.internal` 等）遮断を実装しなければならない。
:::

:::requirement{id=SEC-CODE-07 title="敵対的回帰テストとファジング維持" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
メモリ安全・サニタイズ・署名検証・[CDR]{.index} 無害化の各セキュリティ境界には、敵対的入力を含む回帰テストまたはファジングコーパスを必ず追加し、CI で毎回実行しなければならない。
:::

:::requirement{id=SEC-CODE-08 title="HITL・IdP 境界のテストファースト代替機構と本番バイパス禁止" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=services profile=all}
Human-in-the-Loop（HITL）または外部 IdP 境界（WebAuthn/Passkey 認証、OIDC 連携、端末健全性検査、人間承認・同意 UI、ボット対策チャレンジ等）を導入する機能は、自動 E2E テストを無人で実行できるよう、プロトコル層または仮想デバイス層で動作する決定的な CI 実行可能代替機構をテストファーストで設計・整備しなければならない。代替機構は本番と同一の検証・認可コードパスを実行するものとし、本番到達可能なバイパスフラグ、署名検証無効化、ハードコードされたテスト認証情報を導入してはならない。合成・仮想自動 E2E の結果は、実機ハードウェアおよび実 IdP 認定ゲートと明確に区別して記録しなければならない。
:::

## 4.6 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack のセキュアコーディング実践]
- `sorane-xml` / `sorane-pdf` / `sorane-trust` / `sorane-mark`: 全クレートで `#![forbid(unsafe_code)]`・Sans-IO・Wasm ビルド互換を維持している。
- `sorane-mark`: `tests/v1_adversarial_fuzz.rs` や `tests/security_and_robustness.rs` で敵対的入力を CI 検証している。
- `mikaki`: Playwright と Chromium CDP `WebAuthn.addVirtualAuthenticator` および一時合成 OIDC IdP ハーネスを使い、使い捨てのローカル `workerd` D1/R2 上で Passkey・OIDC の E2E テストを完全自動化する一方、実機 PRF および物理認証器の認定ゲートは別枠で管理している。
- `soraneSend`: 主要暗号プロトコルの状態遷移・安全性に Lean 4 形式検証モデルを併用している。
:::
