---
title: 第5章 Web・API・モダンセキュアコーディング実践
description: データと命令の分離によるインジェクション根絶（SQLi・動的識別子・OS コマンド・SSTI）、ブラウザと HTTP の防御線（SOP・CORS・CSRF・XSS・Trusted Types・Strict-CSP・SRI）、API の堅牢性（Mass Assignment・SSRF・DNS リバインディング・ReDoS・レート制限・冪等性）、Rust コアによる型・メモリ安全の検証器化と他言語への移植、AI 6 大アンチパターンを解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第5章 Web・API・モダンセキュアコーディング実践

:::lead
第 I 部で[信頼境界]{.index term="信頼境界" sort="しんらいきょうかい"}・データ・トークン・クラウド基盤の構造を固めたら、次はいよいよ「実際のコード」で脆弱性クラスを封じ込める段階です。「気をつけて書けば安全になる」は人間にとっても AI にとっても最悪の戦略です。本章では、Web・HTTP・API の基礎原理から Rust による型とメモリ安全までを貫き、**危険なコードを書いた瞬間にコンパイラや自動テストが赤く落ちる「構造的防御」** を学びます。
:::

## 5.1 事故シナリオ：「とりあえず通った」Web API とパーサが 1 日で崩れるまで

ある開発チームが、顧客企業が提出した XML / JSON 形式の申請データを一覧表示し、指定した Webhook URL へ処理結果を通知する管理ポータルを開発していました。どの実装も機能テストでは気持ちよく通っており、コードレビューでも「まあ読みやすいし、納期も近いから出そう」と判断されたものばかりでした。

ところが公開に向けて動き出すと、現場でよくある小さな妥協が連鎖し始めます。まず一覧画面に「並び替えカラムをユーザーが選べるようにしてほしい」という要望が入り、SQL のプレースホルダはカラム名に使えないため、`${sortBy}` をそのままテンプレート文字列で埋め込みました。次にローカル開発のフロントエンドから API が弾かれたため、[CORS]{.index term="CORS" sort="cors"} の設定でリクエストの `Origin` ヘッダをそのまま反射させ、`Access-Control-Allow-Credentials: true` を有効化してその場をしのぎます。

画面表示では「申請書タイトルの太字や改行をきれいに見せたい」というデザイン要望に応えて React の `dangerouslySetInnerHTML` を 1 箇所だけ使い、Webhook 通知機能では「`https://` で始まっていれば大丈夫だろう」と `startsWith("https://")` だけで URL を検査しました。メールアドレス検証には AI が提案してくれた正規表現をそのまま貼り付け、XML の件数パース処理では「形式が決まっている内部連携データだから」と Rust 側で `.unwrap()` を書いてしまいます。

そして本番公開の翌日、これらが一斉に火を噴きました。一覧 API の `sortBy` 経由でデータベースの中身が抜かれ（[[term:sqli]]）、悪意あるサイトを踏んだ管理者のブラウザから反射 CORS 経由で認証付きレスポンスが読み取られ、細工された文書タイトルで [[term:xss]] が発火します。さらに Webhook のリダイレクトから内部メタデータ API へ到達され（[[term:ssrf]]）、細工されたメールアドレス文字列で CPU が張り付き（[[term:redos]]）、深くネストした XML 1 通で Rust ワーカープロセスがパニック停止しました。

ここに並んだ欠陥は、決して「奇抜なゼロデイ攻撃」ではありません。**一つ一つが「動いたから次へ行こう」という日常的な実装判断から生まれる定番の落とし穴**であり、しかも言語の型・安全なラッパー・数個の負例テストがあればマージ前に 100% 機械的に止められたものばかりです。

## 5.2 すべてのインジェクションの本質 — 「データと命令の分離」

Web セキュリティを学び始めると、[[term:sqli]]、OS コマンドインジェクション、LDAP インジェクション、サーバサイドテンプレートインジェクション（SSTI）、ヘッダインジェクション、さらには第 9 章で扱う [[term:prompt-injection]] まで、次々と新しい名前が登場して圧倒されます。しかし、これらを別々の暗記科目として覚える必要はありません。**本質はすべてたった 1 つ、「外部から受け取った『データ』を、次の処理系の『命令（構文）』と混ぜて組み立ててしまったこと」** に集約されます。

私たちが「名前」や「並び順」のつもりで文字列結合を使ってしまうと、次の処理系（SQL エンジン、シェル、HTML パーサ、テンプレートエンジン、LLM）は、どこまでが開発者の書いた命令でどこからがユーザーの入力なのかを区別できません。その結果、データの中に混ぜ込まれた引用符やセミコロン、`<script>` タグが「新しい命令」として昇格してしまうのです。

### SQL インジェクションと「動的識別子」の落とし穴

現在では多くのエンジニアが「`WHERE email = '${email}'` と書いてはいけない、プレースホルダを使うべきだ」と知っています。それでも現場で [[term:sqli]] がなくならない最大の理由の 1 つが、**`ORDER BY` のカラム名や昇順・降順（`ASC`/`DESC`）、テーブル名といった「値ではなく識別子」** を動的に扱いたい場面です。SQL のプレースホルダ（`?` や `$1`）は値にしか使えないため、ここで開発者や AI がつい文字列結合に戻ってしまいます。

まず、よくある危険なコードを見てみましょう。

```ts title="bad/list-docs.ts"
// NG: 危険: 値だけでなく識別子（sortBy / dir）をテンプレート文字列で直接埋め込んでいる
export async function listDocs(db: D1Database, tenantId: string, sortBy: string, dir: string) {
  const sql = `
    SELECT id, title, updated_at
      FROM docs
     WHERE tenant_id = ?
     ORDER BY ${sortBy} ${dir}
     LIMIT 50
  `;
  return db.prepare(sql).bind(tenantId).all();
}
```

攻撃者が `sortBy` に `CASE WHEN (SELECT 1 FROM users WHERE role='admin') THEN title ELSE id END` や DB 方言に応じた遅延式を送り込めば、`tenant_id` をプレースホルダで守っていても SQL 構文そのものが書き換えられてしまいます。

これを構造的に防ぐ方法は、「危険な文字を削る（ブラックリスト）」ことではありません。「**許可された識別子の集合（ホワイトリスト / `Map`）を定義し、外部文字列そのものを SQL に一切入れず、プログラム側が持つ定数文字列へ変換する**」ことです。

```ts title="good/list-docs.ts"
// OK: 安全: 入力文字列はマップのキー参照にのみ使い、SQL には定数文字列だけを渡す
const SORT_COLUMNS = new Map<string, string>([
  ["title", "title"],
  ["updated_at", "updated_at"],
  ["created_at", "created_at"],
]);

const SORT_DIRS = new Map<string, string>([
  ["asc", "ASC"],
  ["desc", "DESC"],
]);

export async function listDocs(
  db: D1Database,
  tenantId: string,
  sortBy: string,
  dir: string,
) {
  const column = SORT_COLUMNS.get(sortBy);
  const direction = SORT_DIRS.get(dir.toLowerCase());
  if (!column || !direction) {
    throw new BadRequestError("invalid sort parameter");
  }
  const sql = `
    SELECT id, title, updated_at
      FROM docs
     WHERE tenant_id = ?
     ORDER BY ${column} ${direction}
     LIMIT 50
  `;
  return db.prepare(sql).bind(tenantId).all();
}
```

この書き方なら、ユーザーや AI がどんな文字列を送り込んでも、`SORT_COLUMNS.get()` を通り抜けた `column` は 100% ソースコード内の固定文字列 3 種類のいずれかになります。データと命令の境界が完全に守られているため、攻撃者が SQL 構文を操る余地は物理的にゼロになります。

### OS コマンドとテンプレートの分離

まったく同じ原理が、PDF 変換や画像リサイズで外部プロセスを呼ぶときにも成り立ちます。``exec(`convert ${filename} out.png`)`` のようにシェル（`/bin/sh -c`）を経由する関数を呼ぶと、ファイル名に `; curl attacker.example` が入った瞬間に任意コマンドが実行されます。必ず `execFile` や Rust の `std::process::Command::new("convert").arg(path)` のように**シェルを介さず引数配列で渡す API** を使い、さらにファイル名が `-`（ハイフン）から始まってオプション扱いされないよう `--` 区切りとパス正規化を組み合わせます。同様に、メール本文や HTML の生成でも、ユーザー入力をテンプレートソース文字列としてコンパイルする（SSTI）のではなく、必ず「固定テンプレート＋データ変数」として分離します。

## 5.3 ブラウザと HTTP の防御線：Origin・SOP・CORS・CSRF・XSS・Strict-CSP

バックエンドのインジェクションを抑えても、ブラウザをまたぐ HTTP 通信の仕組みを誤解したまま設計すると、利用者のブラウザそのものが攻撃の踏み台になります。ここでは実務で混同されがちな 4 つの概念を一本の線でつないで整理します。

:::{note} 攻撃の仕組み: XSS・CSRF・CORS・SOP を 1 枚の地図で整理する
ブラウザの基本防御が **SOP（同一生成元ポリシー）** です。別サイト（異なるオリジン）の画面や応答を勝手に読ませない壁として働きます。**CORS** はサーバが「このオリジンになら応答を読ませてよい」と例外を開く許可証です。**CSRF** は「Cookie が自動送信される性質」を悪用し、別サイトから意図しない更新リクエストを送りつける攻撃で、応答を読めなくても実行できてしまいます。**XSS** は正規サイトの中に攻撃者の JavaScript をねじ込む攻撃で、[SOP]{.index term="SOP (同一生成元ポリシー)" sort="sop"} の内側から実行されるため画面操作やデータ奪取を自在に行えます。
:::

### 同一生成元ポリシー（SOP）と CORS の致命的な誤解

Web ブラウザのセキュリティを支える最大の土台が **[[term:sop]]** です。Origin とは「スキーム（`https`）＋ホスト（`app.example.com`）＋ポート（`443`）」の 3 つ組であり、ブラウザは原則として「ある Origin 上のスクリプトが、別 Origin のレスポンスを勝手に読み取ること」を遮断しています。この壁があるからこそ、利用者が同じブラウザで銀行サイトと怪しいニュースサイトを同時に開いていても、ニュースサイト上のスクリプトが銀行の残高を盗み読めずに済むのです。

ところが開発中にフロントエンド（`https://app.example.com`）と API（`https://api.example.com`）を分けると、ブラウザがこの壁を発動してリクエストをブロックします。そこで登場するのが、例外的にクロスオリジン読み取りを許可する **[[term:cors]]** です。

ここで驚くほど多くのエンジニアが踏む罠が 2 つあります。1 つ目は **「CORS が設定されているから認証・認可はいらない」という誤解**です。CORS はあくまで「ブラウザに読み取りを許すかどうか」の指示にすぎず、`curl` や攻撃者のサーバから直接叩く API リクエストを一切止められません。2 つ目は、開発中のエラーを消すために **`Access-Control-Allow-Origin` にリクエストの `Origin` ヘッダをそのままオウム返しし、さらに `Access-Control-Allow-Credentials: true` を付けてしまう**設定ミスです。これをやると、「Cookie 付きの認証リクエストを世界中どの悪意あるサイトからでも送れて、結果の JSON まで丸ごと盗み読める」状態になり、SOP の防御が完全に破壊されます。

CORS を安全に運用する鉄則は、(1) そもそも第 3 章の [BFF]{.index term="BFF (Backend for Frontend)" sort="bff"} のように同一オリジン構成にして CORS を不要にすること、(2) どうしても必要な場合は `Origin` を完全一致の許可リスト（`ALLOWED_ORIGINS.has(origin)`）と照合し、一致しない場合はヘッダ自体を返さないこと、(3) `null` オリジンや緩い部分一致（`origin.includes("example.com")` — `evil-example.com` が素通りします）を絶対に許可しないことです。

### CSRF：Cookie の自動送信を突く攻撃と 3 層防御

第 3 章で、ブラウザにはトークンを持たせず `HttpOnly` / `Secure` / `SameSite=Lax` の Cookie でセッションを維持するのが王道だと述べました。その Cookie 方式で必ずセットで理解すべき攻撃が **[[term:csrf]]** です。ブラウザは「宛先サイトの Cookie を自動的に添付する」性質があるため、利用者が業務 SaaS にログインしたまま悪意あるサイトを訪れ、そこから `https://app.example.com/api/transfer` 宛ての隠しフォームを自動送信させられると、サーバ側からは正規の Cookie 付きリクエストに見えてしまいます。

現代の [CSRF]{.index term="CSRF" sort="csrf"} 防御は、単一の仕組みに頼らず次の 3 層を重ねます。第 1 に Cookie へ `SameSite=Lax`（管理画面など厳格な領域は `Strict`）を付与してクロスサイト POST の自動送信を止めること。第 2 に状態変更リクエスト（`POST`/`PUT`/`PATCH`/`DELETE`）で、ブラウザが改ざん不能なヘッダとして付与する **`Sec-Fetch-Site`（`same-origin` を要求）および `Origin` ヘッダの一致検証**を行うこと。第 3 に、必要に応じてセッションに紐づく予測不能な CSRF トークン（シンクロナイザー・トークン）をカスタムヘッダで送らせることです。また、`GET` リクエストでデータの作成・更新・削除を行う設計はキャッシュやプリフェッチ、CSRF の温床になるため厳禁です。

### XSS の構造的根絶：DOM シンク排除・Trusted Types・Strict-CSP・SRI

**[[term:xss]]** は「データであるはずの文字列が、ブラウザで HTML や JavaScript として解釈・実行される」脆弱性です。一度 [XSS]{.index term="XSS (Cross-Site Scripting)" sort="xss"} が成立すると、Cookie の窃取こそ `HttpOnly` で防げても、攻撃者のスクリプトは被害者のブラウザ内で被害者本人の権限としてあらゆる API を呼び出せるため、第 3 章の BFF や [DPoP]{.index term="DPoP (RFC 9449)" sort="dpop"} すら乗り越えられてしまいます。

よくある危険なパターンは次のような記述です。

```ts title="bad/ui.ts"
// NG: 危険: タイトルに <img src=x onerror=...> が混入した瞬間に任意 JS が実行される
export function renderTitle(container: HTMLElement, title: string): void {
  container.innerHTML = `<p>${title}</p>`;
}
```

これを「危険なタグを正規表現で置換する」といった小手先で直そうとしてはいけません。属性値の引用符抜けやイベントハンドラ、Unicode 表現など、HTML パーサの抜け穴は常に人間の想像を上回ります。王道の対策は、**文字列を HTML として解釈する危険な DOM シンク（`innerHTML` / `outerHTML` / `document.write` / `dangerouslySetInnerHTML` / `eval` / `new Function`）をリンタで全面禁止し、`textContent` や `replaceChildren()` に固定する**ことです。

```ts title="good/ui.ts"
// OK: 安全: textContent 経由なら入力文字列は常に純粋テキストとして描画される
export function renderTitle(container: HTMLElement, title: string): void {
  const paragraph = document.createElement("p");
  paragraph.textContent = title;
  container.replaceChildren(paragraph);
}
```

どうしてもリッチテキスト（Markdown 変換結果など）を HTML として描く必要がある場合は、実績あるサニタイザ（DOMPurify 等）の厳格許可リスト設定を単一のヘルパ関数に集約し、さらにブラウザ層で次の 3 つの防御線を重ねます。

1. **[[term:strict-csp]]**: レスポンスヘッダで `unsafe-inline` と `unsafe-eval` を排除し、暗号論的 `nonce` またはハッシュで許可したスクリプトしか実行できなくします。仮にどこかに DOM 操作のバグが残っても、注入されたインラインスクリプトはブラウザが拒否します。
2. **[[term:trusted-types]]**: CSP に `require-trusted-types-for 'script'` を加えることで、万一 `innerHTML` に生文字列が代入された瞬間にブラウザが型エラーを投げて実行を止めます。
3. **SHA-384 [[term:sri]]**: 配信する JS/CSS アセットにハッシュ属性を付け、配信経路や CDN 側でのファイル改ざんをブラウザが検知・拒否できるようにします。

:::{note} 実務の現実解: レガシー SPA や外部タグがある場合の段階導入
既存の Web サービスに決済ウィジェット・解析タグ・チャットツール等のサードパーティ JS が組み込まれている場合、初日から全画面へ厳格な Strict-CSP と Trusted Types を適用すると画面が壊れやすくなります。現場では、(1) まず **`Content-Security-Policy-Report-Only`** で違反ログを観測し、(2) 被害の大きい **認証・決済・管理画面から先行して強制（Enforce）** し、(3) 必須の外部ウィジェットは別オリジンの **`sandbox` 属性付き `iframe`** へ隔離する、という段階導入が現実的です（危険な DOM シンクの ESLint 禁止は初日から全画面へ適用できます）。
:::

## 5.4 API の堅牢性設計：入力正規化・Mass Assignment・SSRF・ReDoS・レート制限と冪等性

Web 画面だけでなく、バックエンド API やバッチ連携にも典型的な事故パターンがいくつもあります。

### パス隔離と入力正規化

ユーザー指定のファイル名や相対パスを使ってストレージやローカル FS に触る場合、`userPath.replace("../", "")` のような置換では `....//` や URL エンコード、NULL バイト混入で容易にすり抜けられます。必ず正規化後の絶対パスをベースディレクトリと比較し、境界外への脱出を拒否します。

```ts title="good/path-guard.ts"
import { resolve, sep } from "node:path";

/** ベースディレクトリ外への脱出（パストラバーサル）を構造的に防止 */
export function confinePath(baseDir: string, userRelativePath: string): string {
  if (userRelativePath.includes("\0")) {
    throw new BadRequestError("null byte is forbidden");
  }
  const base = resolve(baseDir);
  const target = resolve(base, userRelativePath);
  if (target !== base && !target.startsWith(`${base}${sep}`)) {
    throw new ForbiddenError("path escapes base directory");
  }
  return target;
}
```

この最後の比較で `base + sep`（末尾の `/` や `\`）まで含めているのが非常に大事な急所です。もし `target.startsWith(base)` だけだと、`/var/data` というベースディレクトリに対して `/var/data-secret/keys.txt` が素通りしてしまうからです。なお、シンボリックリンクが混在し得る環境では `realpath` による解決後の確認も行います。

### Mass Assignment：リクエスト JSON の丸ごと代入を防ぐ

モダンな ORM やフレームワークで極めて起きやすいのが **[[term:mass-assignment]]** です。プロフィール更新 API で「`await db.user.update({ where: { id }, data: req.body })` と書けばコードが 3 行で済んで便利！」という誘惑に負けると、攻撃者は通常の `{ "displayName": "Alice" }` に `{ "role": "admin", "tenantId": "victim" }` を 1 行足すだけで自分自身を管理者へ昇格させてしまいます。

対策は明快で、**外部入力は必ず「許可されたフィールドだけを持つ厳格スキーマ（Zod / Serde `deny_unknown_fields` 等）」でパースし、内部状態や権限に関わるカラムをスキーマから物理的に除外する**ことです。

### SSRF と DNS リバインディング：Webhook・プレビュー機能の落とし穴

第 4 章でもインフラ側の[多層防御]{.index term="多層防御" sort="たそうぼうぎょ"}（[[term:egress-control]]）を解説しましたが、アプリ側でも外部 URL を取得する処理では徹底した検証が必要です。`rawUrl.startsWith("https://")` だけでは、`https://user:pass@169.254.169.254/`、`http://[::ffff:127.0.0.1]/`（IPv6 射影 IPv4 アドレス）、あるいは `https://allowed.example.com/redirect?to=http://169.254.169.254/` のリダイレクト悪用をまったく防げません。

```ts title="good/url-guard.ts"
/** 許可ホストかつ https のみ通す（固定宛先連携向け SSRF ガード） */
export function assertAllowedHttpsUrl(rawUrl: string, allowedHosts: ReadonlySet<string>): URL {
  const parsed = new URL(rawUrl);
  if (parsed.protocol !== "https:") {
    throw new BadRequestError("only https is allowed");
  }
  if (parsed.username !== "" || parsed.password !== "") {
    throw new BadRequestError("userinfo in URL is forbidden");
  }
  if (!allowedHosts.has(parsed.hostname)) {
    throw new ForbiddenError("host is not allowlisted");
  }
  return parsed;
}
```

もし Webhook のように**任意の外部顧客ホスト**へ接続させる必要がある場合は、上記に加えて **[[term:dns-rebinding]]** への備えが欠かせません。ホスト名を一度 DNS 解決してプライベート IP でないと確認した直後に、HTTP クライアントがもう一度 DNS を引いて短い TTL 後の `127.0.0.1` へ接続してしまう手口です。これを防ぐには、(1) ループバック・プライベート IPv4/IPv6・リンクローカル（`169.254.0.0/16`）・IPv6 射影アドレスを拒否し、(2) **検証した IP アドレスへそのまま接続をピン留め**（Host ヘッダと TLS SNI だけ元のホスト名を維持）し、(3) リダイレクトを原則無効化するかホップごとに同じ検証をやり直す設計にします。

### ReDoS：正規表現 1 行による CPU 枯渇

生成 AI は入力チェックで `(a+)+$` や `^([a-zA-Z0-9._-]+)+@` のような**入れ子量指定子を含む正規表現**を平気で生成します。バックトラック型の正規表現エンジン（JavaScript 標準 `RegExp` 等）は、末尾に 1 文字だけマッチしない文字を付けた短い文字列を受け取ると、指数時間（`O(2^n)`）の探索に陥り、たった 1 リクエストでイベントループや CPU を数分間ロックさせます（**[[term:redos]]**）。

ユーザー入力に正規表現を適用する原則は、第 1 に**入力長の上限を最初に弾くこと**、第 2 に**Rust の `regex` クレートや RE2 など線形時間（`O(n)`）保証のエンジンを使うこと**、第 3 に JS 標準 `RegExp` を使わざるを得ない場合は入れ子量指定子・後方参照を禁止し、静的解析ルールで CI 検査することです。

:::{note} 攻撃の仕組み: SSRF・DNS リバインディング・ReDoS はどう悪用されるか
**SSRF** は「外部 URL を取得する機能」に `http://169.254.169.254` 等を渡して、本来外から届かない社内網やクラウド認証情報へサーバ自身からアクセスさせる手口です。**DNS リバインディング**はその検査をすり抜ける技で、1 回目の DNS 確認では安全な公開 IP を返し、数ミリ秒後の実接続時には内部 IP へ切り替えます。**ReDoS** は正規表現のバックトラックが入力長に対して指数関数的に膨らむ弱点を突き、たった数十バイトの文字列で CPU を 100% 張り付かせる DoS 攻撃です。
:::

### レート制限・冪等性・安全なエラー設計

API の公開面では、認証前のエンドポイント（ログイン・パスワードリセット・共有リンク）だけでなく認証後も、利用者単位・テナント単位・IP 単位でのレート制限を設け、コストの重い処理（PDF 変換や LLM 呼び出し）には厳しめのバジェットを設定します。また、決済・契約確定・承認・ジョブ起票などの状態変更 API では、通信タイムアウトやクライアントの自動リトライで二重実行が起きないよう **`Idempotency-Key` ヘッダによる [[term:idempotency]]** を設計します。

そして見落としがちなのが**エラー応答の設計**です。スタックトレース、SQL エラー文、内部ホスト名、使用ライブラリのバージョンをそのまま HTTP レスポンスで返せば、攻撃者に「無料の偵察レポート」を渡しているのと同じです。利用者へ返すのは「不透明な相関 ID（Correlation ID）＋簡潔なエラーコード・案内文」にとどめ、詳細情報はアクセス制限された構造化ログ側へだけ記録します。

## 5.5 型システムとメモリ安全を「最強の検証器」にする（Rust コアと他言語への移植）

非信頼文書（XML / PDF / ZIP / JSON）の解析や署名検証のように、攻撃者が最も細工された入力をぶつけてくるコア処理は、メモリ安全言語（本書では Rust を標準例として採用）で実装するのが王道です。Rust の最大の強みは実行速度だけでなく、**コンパイラとリンタ自体を「最強の決定的検証器」にできる**点にあります。

### Before：AI がプロトタイプで書きがちな Rust

```rust title="bad/parse.rs"
// NG: 危険: 非信頼入力に対して unwrap() と通常の比較 `==` を使用
pub fn verify_and_parse(expected_token: &[u8], provided: &[u8], input: &str) -> usize {
    assert!(expected_token == provided); // タイミング差 + 不正時にパニック停止
    let count: usize = input.trim().parse().unwrap(); // 想定外文字列でクラッシュ
    count
}
```

このコードは正常なテストデータを渡せば 100% 通りますが、1 バイトでも不正なデータや非数字が届けばプロセスごとパニック停止します。さらに `==` は先頭から不一致を見つけた瞬間に `false` を返すため、応答時間の微細な差から秘密トークンを 1 バイトずつ推測されるタイミング攻撃の余地を残します。

### After：コンパイラ属性・定数時間比較・Sans-IO・5 項目上限パーサ

```rust title="good/parse.rs"
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NESTING_DEPTH: usize = 128;

/// 秘密トークンを定数時間で照合し、スコープ終了時にメモリからゼロ化する
pub fn verify_token(expected: &[u8], provided: &[u8]) -> bool {
    let secret = Zeroizing::new(expected.to_vec());
    if secret.len() != provided.len() {
        return false;
    }
    secret.as_slice().ct_eq(provided).into()
}

/// 外部時計を読まず、検証時刻 `now` を呼び出し側から注入する（Sans-IO）
pub fn check_validity(not_before: u64, expires_at: u64, now: u64) -> Result<(), ParseError> {
    if now < not_before {
        return Err(ParseError::NotYetValid);
    }
    if now >= expires_at {
        return Err(ParseError::Expired);
    }
    Ok(())
}

/// サイズ上限・UTF-8・オーバーフロー・ネスト深度をすべて Err で安全に拒否する
pub fn parse_bounded_count(input: &[u8], current_depth: usize) -> Result<usize, ParseError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(ParseError::InputTooLarge);
    }
    let _next = current_depth
        .checked_add(1)
        .filter(|&d| d <= MAX_NESTING_DEPTH)
        .ok_or(ParseError::NestingTooDeep)?;
    let s = core::str::from_utf8(input).map_err(|_| ParseError::InvalidUtf8)?;
    s.trim().parse::<usize>().map_err(|_| ParseError::InvalidNumber)
}
```

先頭の `#![forbid(unsafe_code)]` と `deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)` を置いておけば、**将来 AI や開発者がどれほど急いで `.unwrap()` を書いても、コンパイル自体が通らなくなります**。外部時計や I/O をコア内部で読まず引数で受け取る **[[term:sans-io]]** 構造にすれば、そのまま Wasm にコンパイルしてブラウザ内完結処理（第 2 章）へ持ち出せるうえ、期限切れ境界テストが 1 ミリ秒で決定的に走ります。また、非信頼入力パーサ（JSON / XML / 文書等）では「**入力バイト数・ネスト深度・展開後サイズ（ZIP ボム対策）・要素数・処理ステップ数**」の 5 つに必ずハードコード上限を設けます。さらに、**PDF・Office 文書・画像・アーカイブ等の外部ファイルアップロードや文書変換経路**においては、後段のシステムや画面へ渡す前に危険要素（マクロ・埋め込みスクリプト・外部参照等）を取り除いて安全な構造へ再構築する **[[term:cdr]]** を通します（通常の JSON REST API ペイロード全体に CDR を要求する必要はありません）。

### Rust を使えない既存案件（TypeScript / Go / Java）へどう移植するか

実務では「既存システムが TypeScript や Go、Java だから Rust には書き換えられない」という相談が必ず出ます。大切なのは言語名ではなく、**同じ不変条件をその言語のコンパイラとリンタへ落とすこと**です。

| Rust での不変条件 | TypeScript / Node.js での相当実装 | Go での相当実装 |
| --- | --- | --- |
| `unsafe`・`unwrap()` 禁止 | `strict: true`、`noUncheckedIndexedAccess`、`@typescript-eslint/no-non-null-assertion`、Zod で境界パース | `panic` 禁止（Err 返却徹底）、`gosec` / `staticcheck` 必須化 |
| `VerifiedActor` 型強制 | Branded Types（`type VerifiedActor = { readonly __brand: "VerifiedActor"; ... }`）で生文字列の混入を防止 | 非公開フィールドを持つ struct 型を認証器パッケージからのみ返却 |
| 定数時間比較 | `crypto.timingSafeEqual`（事前に長さ一致確認＋Buffer 化） | `crypto/subtle.ConstantTimeCompare` |
| [[term:sans-io]] 時刻注入 | `clock: () => number` 引数または DI インターフェース | `now func() time.Time` または `Clock` インターフェース |
| 線形時間正規表現 | 入力長上限＋RE2 互換ライブラリ（`re2`）または ReDoS 静的検査 | 標準 `regexp` パッケージ自体が RE2（線形時間保証） |

## 5.6 AI 生成コードの 6 大アンチパターンと決定的検証器対応表

本章のまとめとして、AI 駆動開発で日常的に混入する 6 大アンチパターンと、それを人間の目視ではなく自動で赤くする検証器の対応を図と表で整理します。

```d2 alt="外部HTTPやファイル入力がインジェクション分離と境界上限検証を通過し、コア処理でSans-IOと型安全と定数時間比較を守り、出力層でDOM安全とStrict-CSPとSRIと非漏えいエラー応答を強制するセキュア実装パイプライン図" caption="図 5.1 入力から出力まで構造で脆弱性を封じる多層実装パイプライン"
direction: down

in: "1. 非信頼入力境界\nサイズ/深度/要素数上限\nDTO スキーマ (Mass Assignment 防止)"
sep: "2. 命令との分離 & 外部アクセス制御\nプレースホルダ + 識別子許可リスト\nShell 非経由 / SSRF・DNS Rebinding 検証"
core: "3. コア実行（型・メモリ安全）\nforbid(unsafe) / panic 禁止 / Sans-IO\n線形時間 regex / 定数時間比較"
out: "4. 出力・ブラウザ境界\ntextContent / Trusted Types / Strict-CSP\nSHA-384 SRI / CORS 許可リスト / 安全エラー" { shape: cylinder }

in -> sep -> core -> out
```

| # | AI が書きがちなアンチパターン | なぜ生成されやすいのか | 自動的に赤くする決定的検証器 |
| --- | --- | --- | --- |
| 1 | `ORDER BY ${col}`・`exec()`・`innerHTML` の混入 | 最短で動くチュートリアル例が学習データに多いため | ESLint / Semgrep 禁止ルール、SQL 識別子負例テスト、[[term:strict-csp]] |
| 2 | `Origin` 反射 CORS ＋ `credentials: true` | ローカル開発エラー回避の回答が頻出するため | 悪意ある `Origin` を送って応答ヘッダ欠落を確かめる結合テスト |
| 3 | `req.body` の ORM 丸渡し（[[term:mass-assignment]]） | ボイラープレートを減らす例が多いため | `role` 等の禁止項目を混ぜて無視・拒否される負例テスト |
| 4 | `startsWith("https://")` だけの URL 検証・`../` 置換 | 正常系 URL が単純なため | 内部 IP・IPv6 射影・リダイレクト・脱出パスの単体テスト |
| 5 | バックトラック正規表現・上限なしパーサ・`unwrap()` | テストデータが小さく正常系前提のため | 境界超過・深ネスト・ReDoS 入力テスト、[[term:fuzzing]]、Clippy 禁止属性 |
| 6 | 通常 `==` 秘密比較・スタックトレース露出 | デバッグのしやすさを優先するため | 定数時間比較規約、エラー応答に内部情報が含まれない負例テスト |

## 5.7 事業者向け設計レビュー・受入チェックリスト

- [ ] SQL の値だけでなく動的識別子（`ORDER BY` 等）・OS コマンド・テンプレートで**データと命令が分離**されているか。
- [ ] [[term:cors]] が `Origin` 反射や緩い部分一致にならず、[[term:csrf]] 対策（`SameSite` + `Sec-Fetch-Site` / `Origin` + トークン）と [[term:strict-csp]]・[[term:trusted-types]]・SHA-384 [[term:sri]] が配信・検証されているか（レガシー画面や外部タグがある場合は `Report-Only` 観測 → 認証・管理画面先行厳格化 → `sandbox` iframe 分離で段階導入しているか）。
- [ ] 全 API 入力が厳格 DTO スキーマで制限され（[[term:mass-assignment]] 防止）、パス隔離・[[term:ssrf]] / [[term:dns-rebinding]] 検証・線形時間正規表現・レート制限・[[term:idempotency]]・非漏えいエラー設計が適用されているか。
- [ ] 非信頼入力パーサにメモリ安全・パニック禁止・[[term:sans-io]]・定数時間比較・**5 項目上限**（および外部ファイルアップロード・文書変換経路での **[[term:cdr]]**）が適用され、他言語採用時も同等の不変条件がリンタ・型で強制されているか。

:::{tip} 実装・レビュー演習 5.1：Webhook 通知＋一覧 API の負例テスト設計
「外部からアップロードされた JSON 設定ファイルを読み込み、`webhook_url` へ POST 通知する関数」と「`sortBy` を受け取って申請一覧を返す API」を題材に、それぞれの実装が通過すべき**負例テストを合計 7 つ**（サイズ上限、深ネスト、不正プロトコル、内部 IP / IPv6 射影、リダイレクト悪用、動的 `ORDER BY` 注入、許可外フィールド `role: "admin"` 混入）書き出し、期待する拒否ステータスと理由を整理してください。
:::

## 5.8 参考文献・関連標準

- OWASP ASVS（Application Security Verification Standard）/ OWASP API Security Top 10（2023）
- W3C Content Security Policy Level 3 / [Trusted Types]{.index term="Trusted Types" sort="trusted types"} / Subresource Integrity（[SRI]{.index term="SRI (Subresource Integrity)" sort="sri"}）
- MDN Web Docs: Same-Origin Policy / CORS / HTTP Cookies / CSRF
- The Rust Reference & Clippy Lints（`forbid(unsafe_code)`, `unwrap_used`, `expect_used`）
