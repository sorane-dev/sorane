---
title: 第3章 認証・セッション・認可のアーキテクチャ
description: パスワードの限界とフィッシング耐性認証（Passkeys / WebAuthn）、なぜ「何でも引ける万能 Bearer トークン」が破綻するのかの徹底解剖（6 つの致命的アンチパターンと正しいトークン設計の 5 原則：BFF＋保護 Cookie、厳格 JWT 検証、DPoP / mTLS、RFC 8693 Token Exchange、PKCE）、常時特権ゼロ（ZSP/JIT）、原子的認可述語と負例認可マトリクスを解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第3章 認証・セッション・認可のアーキテクチャ

:::lead
Web や API のセキュリティ事故を辿っていくと、驚くほど多くのケースが **「トークンを正しく扱えていないこと」** と **「認可チェックをデータ操作から切り離していること」** の 2 つに行き着きます。特に近年は、生成 AI やチュートリアルの影響もあり、「**有効期限の長い万能な [[term:bearer-token]] を 1 本発行し、それでシステム内の何でも引ける**」ような危うい設計が平気で作られています。本章は本書の要（かなめ）として、認証・トークンハンドリング・特権管理・認可の原理と実践を徹底的に掘り下げます。
:::

## 3.1 事故シナリオ：「とりあえず普通に動いた」認証基盤が万能 Bearer トークンに化けるまで

ある中堅の B2B SaaS チームが、古くなった業務システムを React 製の SPA（Single Page Application）とマイクロサービス構成へ刷新することになりました。メンバーは決して怠慢でも素人でもなく、よくある技術記事や公式チュートリアルに目を通し、生成 AI も併用しながら堅実に立ち上げを進めていました。むしろ事故の怖さは、**一つ一つの判断が「現場ではごくありふれた、もっともらしい選択」に見えてしまう**点にあります。

最初の分岐点はログイン方式の選定でした。「これからマイクロサービスへ分割していくのだから、リクエストのたびに Redis を引くセッション方式より、ステートレスな [[term:jwt]] の方がスケールしやすい」「公式サンプルにもそう書いてある」——こうして認証サーバは RS256 で署名した [JWT]{.index term="JWT" sort="jwt"} を発行する設計になりました。ところがテスト運用を始めると、すぐに現場から「毎朝ログインし直すのは面倒だ」という声が上がります。リフレッシュトークンのローテーションをきちんと組むには少し工数がかかるため、「次のスプリントで直そう」というメモをバックログに残し、いったんアクセストークンの有効期限（`exp`）を 7 日間に伸ばしました。トークンの保存先も、SPA のチュートリアルで定番の `localStorage` を採用します。「通信は HTTPS（TLS 1.3）だし、JWT には RS256 で署名してあるから改ざんもされないはずだ」というのがチームの認識でした。

サービスが成長して「文書管理」「請求」「承認ワークフロー」「外部連携」とマイクロサービスが増えてくると、今度はサービス間連携の実装が面倒になってきます。本来の RFC 8693 に沿って下流専用のトークンへ交換し直すのは大掛かりに見えるため、API ゲートウェイはクライアントから受け取った `Authorization: Bearer <jwt>` をそのまま各マイクロサービスへ転送する構成をとりました。「どのサービスでも同じトークンを読めば誰からのリクエストか分かるし、コードもスッキリする」と判断したのです。さらにスコープ設計も、`docs:read` や `billing:write` を毎回切り分けるのが煩雑に感じられた結果、`scope: "api:access"` のような粗い 1 本にまとまり、どの API 向けかを示す `aud`（Audience）検証も「うちはまだ 1 プロダクトしかないから」と見送られました。極めつけに、立ち上げ直後に原因不明の `401` エラーを追った際、リバースプロキシのアクセスログへ一時的にリクエストヘッダを出す設定を入れ、そのまま誰も戻さずに運用へ移行してしまいます。

破綻の引き金は、意外なほど小さな出来事でした。ある日、サポート画面に埋め込んでいた外部ヘルプウィジェットの更新に問題が混入し（あるいは 1 箇所の軽微な [XSS]{.index term="XSS (Cross-Site Scripting)" sort="xss"} から）、利用者のブラウザの `localStorage` からトークン文字列が読み取られました。同じ時期に、調査用ログの閲覧権限を持っていた別チームの作業環境にも、過去の `Authorization` ヘッダが平文で残っていました。

ここから何が起きたかは想像に難くありません。盗まれた文字列は、送信端末にも呼び出し元サービスにも縛られていない単なる **[[term:bearer-token]]** でした。攻撃者は自宅の端末から `curl` でそのヘッダを貼り付けるだけで、7 日間にわたって被害者本人として文書も請求も承認も自由自在に呼び出せたのです。運用チームが異変に気づいて管理画面からユーザーアカウントを「無効化」しても、ステートレス JWT は署名さえ正しければ期限切れまで止まりません。さらに同じ万能トークンが請求サービスのログにも流れていたことで被害は他サービスへ横展開（[[term:privilege-escalation]]）し、ちょうど急ぎで追加した更新 API の `WHERE owner_id = ?` 抜け（[[term:idor]]）と噛み合った瞬間、他テナントのデータ書き換えにまで拡大してしまいました。

振り返ってみると、このチームは「明らかに杜撰な手抜き」をしたわけではありません。「**スケールしやすい」「サンプル通り」「UX のため」「次のスプリントで直す」「うちはまだ小さいから**」という、どの現場でも毎日交わされている小さな判断の積み重ねが、気づけば「1 本漏れたら何でも引けて、しかも止められない万能 [Bearer トークン]{.index term="Bearer トークン" sort="bearer token"}」を作り上げていたのです。TLS も RS256 署名も、設計レベルで生まれたこの弱点を防いではくれませんでした。

## 3.2 認証の原理：パスワードの限界とフィッシング耐性認証（Passkeys / WebAuthn）

トークンの話に入る前に、まず入口である「認証（Authentication：あなたは誰か）」を整理します。

長年にわたり、多くのシステムは「パスワード＋SMS や TOTP（6 桁のワンタイムコード）」を多要素認証（MFA）の到達点だと考えてきました。しかし現在、**AitM（Adversary-in-the-Middle：中継型）フィッシングプロキシ**が一般化したことで、この前提は崩れています。攻撃者が本物のログイン画面にそっくりな偽サイト（例：`login.example-corp.net`）へ利用者を誘導すると、利用者が入力したパスワードと 6 桁の TOTP コードは、プロキシを経由して**リアルタイムに本物のサイトへ転送**され、攻撃者は本物のセッション Cookie やトークンをそっくりそのまま獲得してしまいます。人間がどれほど用心深くても、時刻で変わる 6 桁の数字は偽サイトを区別してくれません。

これに対する本質的な解決策が、**Passkeys / WebAuthn（FIDO2）に代表されるフィッシング耐性認証**です。[WebAuthn]{.index term="WebAuthn" sort="webauthn"} では、ブラウザ自身が「今ユーザーがアクセスしているドメイン（Origin）」を暗号学的な署名対象に強制的に含めます。たとえ偽サイトが本物と 1 ピクセルも違わない画面を表示して認証を求めても、ブラウザが署名する Origin は `login.example-corp.net` になるため、本物のサーバ（`login.example.com`）はその署名を**数学的に必ず拒否**します。

:::{note} 攻撃の仕組み: なぜ従来の MFA が AitM フィッシングで突破されるのか
SMS や TOTP（6 桁の認証アプリコード）は、攻撃者が偽サイトを本物のログイン画面との間に挟む **AitM（Adversary-in-the-Middle）リバースプロキシ**でそのままリアルタイム中継されてしまいます。攻撃者は利用者が入力したパスワードも 6 桁コードも転送し、本物のサーバが発行したセッション Cookie だけを横取りします。一方 [Passkeys]{.index term="Passkeys (WebAuthn / FIDO2)" sort="passkeys"}（WebAuthn）はブラウザが接続先ドメイン（Origin）を署名対象へ暗号学的に束縛するため、偽ドメイン上では署名が成立せず構造的に防げます。
:::

実務では、すべての操作に同じ認証強度を要求するのではなく、[[term:ial-aal-fal]]（身元確認・当人認証・連携の保証レベル）の考え方でメリハリをつけます。一般の閲覧操作は通常の Passkey セッションで通しつつ、アカウント回復・特権権限の有効化・高額送金・本番リリース承認（[[term:hitl]]）といった不可逆操作では、直近数分以内の再認証（[ステップアップ認証]{.index term="ステップアップ認証" sort="すてっぷあっぷにんしょう"}）を必須とする設計が堅牢性と使いやすさを両立させます。

なお、一般消費者向け（B2C）サービスやレガシー業務用端末を多く抱える現場では、初日から全利用者に Passkeys を強制すると利用不能やサポート逼迫を招きます。こうした環境では、まず **管理者・開発者・特権操作・高保証経路で Passkeys を先行必須化** し、一般利用者に対しては既存 MFA を併存させながら登録誘導・異常検知強化・段階的な移行期間で切り替える進め方が現実的です。

:::{note} 基礎補足: 「認証（AuthN）」「認可（AuthZ）」「OIDC と OAuth 2.0」の混同を解く
- **認証（AuthN）**: 「このリクエストを送ってきたのは誰か」を確かめること（例：Passkey で本人確認）。
- **認可（AuthZ）**: 「その主体に、このリソースへのこの操作を許してよいか」を決めること（例：この請求書をこのユーザーが更新してよいか）。
- **[[term:oauth2]]**: 本来は「外部アプリや API に、**どの範囲の権限を委譲するか**」を扱う認可フレームワークです。
- **[[term:oidc]]**: OAuth 2.0 の上に「**本人確認の結果（ID トークン）を安全に伝える**」仕組みを載せた認証プロトコルです。現場で多発する事故の多くは、この「誰であるかの証明（ID トークン）」と「何をしてよいかの鍵（アクセストークン）」を混同したところから始まります。
:::

## 3.3 トークンハンドリングの闇 — なぜ「万能 Bearer トークン」は危険なのか

さて、ここからが本章の最重要テーマです。実務のコードレビューや設計審査に入ると、「**認証したときに JWT を 1 つ発行して、`Authorization: Bearer ...` で全 API を叩けるようにしました**」という設計に驚くほど頻繁に出会います。なぜこれがこれほど危険なのか、根本の性質から分解していきましょう。

### Bearer トークンは「落としたら誰でも使える現金」である

**[[term:bearer-token]]**（RFC 6750）の「Bearer」とは、金融用語の「無記名債券（持参人払い）」に由来します。つまり、**その文字列を提示した者（Bearer）なら、それが本人であれ窃盗犯であれ、サーバは区別せずに権利を行使させてしまう**という性質を持っています。銀行口座の暗証番号や印鑑証明書ではなく、**路上に落とした 1 万円札**と同じです。

多くのエンジニアが「HTTPS で暗号化しているから盗まれない」と油断していますが、TLS が守るのは「ネットワーク上の盗聴」だけです。現実のシステムでは、トークンは通信経路以外のあらゆる場所から漏えいします。

- フロントエンドの XSS や侵害された npm パッケージ・ブラウザ拡張機能による読み取り
- リバースプロキシ、API ゲートウェイ、エラー監視ツール（Sentry 等）、アプリケーションログへの `Authorization` ヘッダ記録
- 開発者や運用者のターミナル履歴、クラッシュダンプ、CI/CD のログ出力
- リダイレクト先や外部埋め込み画像への `Referer` ヘッダ／URL クエリ漏れ
- トークンを転送された周辺マイクロサービスの侵害

だからこそ、「絶対に漏れないように祈る」のではなく、「**仮にトークン文字列が 1 本漏れても、できることが極小で、すぐ失効し、そもそも別端末や別サービスからは使えない**」ように設計するのが現代のトークンハンドリングの鉄則です。

### 現場で平気で起きる 6 つの致命的アンチパターン

まずは、レビューで見つけたら即座に差し戻すべき 6 つの典型的なアンチパターンを言語化しておきます。

1. **万能スコープ・無制限オーディエンス（`aud` 欠落・過剰）**
   1 本のトークンに `scope: "api:* "` のような全能権限を詰め込み、さらにどの API 向けかを示す `aud`（Audience）クレームを検証しない設計です。ユーザープロフィール表示用のマイクロサービスも、決済・削除・管理 API も、すべて同じ 1 本の鍵で開いてしまいます。これは、建物の全フロア・全金庫を開けるマスターキーを全員の首にぶら下げているのと同じです。
2. **ID トークンとアクセストークンの混同**
   [[term:oidc]] のログイン後に受け取る **ID トークン**は「クライアントが認証結果を確かめるための証明書」であり、バックエンド API に送りつける認可トークンではありません。ID トークンの `aud` はクライアントアプリ自身なので、API 側が「同じ IdP が署名した JWT だから通してしまおう」と受理すると、別アプリ向けの認証トークンを横流しされるリスクが生まれます。
3. **長寿命トークンと「失効できない」ステートレス [[term:jwt]]**
   「毎回 DB を引かなくて速いから」という理由だけで、有効期限（`exp`）が 24 時間〜30 日もあるステートレス JWT を発行する設計です。ステートレス JWT は署名さえ正しければ有効期限まで止まりません。社員が退職しても、PC を紛失しても、侵害を検知して強制ログアウトさせても、**最大 30 日間攻撃者がアクセスし続けられる**ことになります。
4. **JWT 検証の罠と「Base64＝暗号化」という誤解**
   JWT ライブラリの誤った使い方により、ヘッダの `alg: "none"` を許したり、非対称署名（`RS256`）の公開鍵を対称署名（`HS256`）の共有秘密として検証させてしまったり（アルゴリズム混同攻撃）する欠陥が後を絶ちません。加えて、`iss`（発行者）・`aud`（対象）・`exp`（有効期限）・`nbf`（開始時刻）・`typ`（種別）の検証が抜けているケースや、署名付き JWT（JWS）のペイロードを**暗号化されていると誤解して**個人情報や内部シークレットを詰め込む事故も頻発します。
5. **`localStorage` / `sessionStorage` への生トークン保存**
   JavaScript から自由に読み出せる Web Storage に長寿命のアクセストークンやリフレッシュトークンを置くのは、「ページ内で動く任意のスクリプト（XSS や汚染されたサードパーティ JS、広告タグ）すべてに鍵束を渡す」行為に等しいです。
6. **下流サービスへの生トークン丸投げ（[[term:confused-deputy]] と Token Replay）**
   API ゲートウェイやサービス A が、ユーザーから受け取った万能 Bearer トークンをそのままサービス B・C・D へ転送する設計です。一見「ユーザー権限が引き継がれて便利」に見えますが、もし周辺にあるログ集計サービス B が侵害されたら、攻撃者は集まった全ユーザーの生トークンを使って、B とは無関係な課金サービス C や管理者 API をユーザー権限で叩き放題になります。

:::{note} 基礎補足: JWT の中身は「誰でも読める付箋付きの JSON」
一般的な [[term:jwt]]（JWS 形式）は `header.payload.signature` の 3 つの文字列をドットでつないだ構造です。前 2 つは単に **Base64URL エンコード**されているだけで、暗号化されていません。ブラウザの開発者ツールや `echo ... | base64 -d` で誰でも 1 秒で中身を読めます。署名が保証するのは「**改ざんされていないこと**」だけであり、「秘密にされていること」ではありません。機密情報を載せたい場合は、不透明（Opaque）なランダムトークンをサーバ側セッションに紐付けるか、明示的な暗号化（JWE）を使う必要があります。
:::

### 正しいトークン設計の 5 原則

では、万能 Bearer トークンから脱却し、実務で堅牢に運用できるトークン設計はどう組めばよいのでしょうか。次の 5 原則を層として組み合わせます。

```d2 alt="ブラウザはトークンを保持せずBFFと保護Cookieで通信し、BFFがPKCEとDPoPまたはmTLSで認可サーバから短寿命かつ狭スコープのトークンを取得し、サービス間ではToken Exchange RFC 8693で権限縮小した別トークンへ交換して各APIが厳格な検証を行うモダンなトークンアーキテクチャ図" caption="図 3.1 万能 Bearer トークンを排したモダンなトークンハンドリング構成"
direction: down

browser: "ブラウザ / SPA\nトークン非保持\nHttpOnly/Secure Cookie"
bff: "BFF (Tier 1)\nセッション管理・CSRF 検証\nPKCE + Token Store"
idp: "認可サーバ / IdP\nPasskeys (WebAuthn)\n短寿命 AT + RT Rotation" { shape: cylinder }
svc_a: "API Service A\naud=service-a / scope=docs:read\nDPoP 証明・JWT 厳格検証"
svc_b: "API Service B\naud=service-b / scope=billing:read\nToken Exchange 後の狭権限"

browser -> bff: "Cookie (__Host-sid)\n+ CSRF 防御"
bff -> idp: "OAuth 2.1 + PKCE\n+ DPoP / mTLS"
bff -> svc_a: "短寿命・狭スコープ AT\n(+ DPoP Proof)"
svc_a -> idp: "RFC 8693 Token Exchange\n（下流へ権限縮小）"
svc_a -> svc_b: "service-b 専用トークン\n（生トークン丸投げ禁止）"
```

#### 原則 1：ブラウザにトークンを持たせない — BFF と堅牢な Cookie

一般的な Web アプリケーション（SPA を含む）では、**ブラウザの JavaScript に OAuth トークンをそもそも渡さない [[term:bff]]（Backend for Frontend）構成**が最も堅牢な第一選択になります。[BFF]{.index term="BFF (Backend for Frontend)" sort="bff"} がサーバ側で認可サーバとトークン交換・保持・更新を担い、ブラウザとのあいだは暗号論的乱数で作った不透明なセッション ID のみでやり取りします。

そのセッション Cookie には、次の **[[term:cookie-attributes]]** を必ずすべて付与します。

- `HttpOnly`：JavaScript から読み取れなくし、XSS によるセッション文字列の直接窃取を封じる。
- `Secure`：HTTPS 通信でのみ送信し、平文 HTTP 経路での露出を防ぐ。
- `SameSite=Lax`（厳格な管理画面では `Strict`）：別サイトからの意図しないクロスサイト送信を抑止する。
- `__Host-` プレフィックス（例：`__Host-sid`）：`Secure`・`Path=/`・`Domain` 属性なしをブラウザに強制させ、サブドメイン侵害による Cookie 上書き（セッション固定化）を防ぐ。

もちろん、Cookie ベースにすれば **[[term:csrf]]** 対策が必須になります。状態変更リクエスト（`POST`/`PUT`/`PATCH`/`DELETE`）では、`SameSite` だけに頼らず、Fetch Metadata ヘッダ（`Sec-Fetch-Site`）の検証と `Origin` ヘッダ一致検査、またはシンクロナイザー・トークンパターンを二重に組み合わせます。また、「Cookie を使うと [[term:cors]] が面倒になる」という声もありますが、**そもそも CORS は認可機構ではなくブラウザの読み取り制御**です。BFF を同一オリジン（Same-Origin）で配置すれば、[CORS]{.index term="CORS" sort="cors"} 設定の複雑さ自体も消え去ります。

#### 原則 2：最小スコープ・厳格な `aud`・短寿命＋リフレッシュトークンローテーション

API へ渡すアクセストークンは、「**1 つの用途（最小 `scope`）」「1 つの宛先サービス（単一の `aud`）」「短い寿命（具体値は付録 D.1 参照）** 」に絞り込みます。

次のコードで、危険な JWT 検証と安全な JWT 検証の違いを行ごとに見てみましょう。

```ts title="bad/verify-jwt.ts"
// NG: 危険: 署名を検証しない decode、または alg / iss / aud / typ の検証漏れ
import { decodeJwt } from "jose";

export function authenticate(authHeader: string) {
  const token = authHeader.replace("Bearer ", "");
  // 誰でもペイロードを偽造して admin になれる
  const payload = decodeJwt(token);
  return { userId: String(payload.sub), role: String(payload.role) };
}
```

AI や急ぎの実装では、`verify` の代わりに `decode` を呼んだり、`jwtVerify(token, key)` のオプション（`issuer` / `audience` / `algorithms`）を省略したりするミスが頻繁に起きます。しかも、**このコードは正常なトークンを渡している限り 100% 正常動作する**ため、正例テストだけでは絶対に気づけません。

これに対し、安全な検証器は次の条件をすべて**フェイルクローズ**で検査します。

```ts title="good/verify-jwt.ts"
import { jwtVerify, type JWTPayload } from "jose";

export interface VerifiedActor {
  readonly userId: string;
  readonly tenantId: string;
  readonly scopes: ReadonlySet<string>;
}

const EXPECTED_ISSUER = "https://idp.example.com";
const EXPECTED_AUDIENCE = "https://docs-api.example.com";
const ALLOWED_ALGS = ["ES256", "EdDSA"]; // 許可アルゴリズムを明示固定（alg:none / 混同拒否）

export async function verifyAccessToken(
  token: string,
  jwks: Parameters<typeof jwtVerify>[1],
  requiredScope: string,
): Promise<VerifiedActor> {
  const { payload, protectedHeader } = await jwtVerify(token, jwks, {
    issuer: EXPECTED_ISSUER,
    audience: EXPECTED_AUDIENCE,
    algorithms: ALLOWED_ALGS,
    clockTolerance: 30, // クロックスキュー許容を最小限に限定
    requiredClaims: ["sub", "iss", "aud", "exp", "iat", "jti", "tenant_id"],
  });

  // ID トークンの誤送信を型（typ）で拒否する（RFC 9068）
  if (protectedHeader.typ !== "at+jwt") {
    throw new AuthError("invalid token type: expected access token");
  }

  const scopeClaim = typeof payload.scope === "string" ? payload.scope : "";
  const scopes = new Set(scopeClaim.split(" ").filter(Boolean));
  if (!scopes.has(requiredScope)) {
    throw new AuthError(`missing required scope: ${requiredScope}`);
  }

  return {
    userId: String(payload.sub),
    tenantId: String(payload.tenant_id),
    scopes,
  };
}
```

このコードで特に注目してほしいのは 3 点です。(1) `algorithms` を許可リストで固定して `alg: none` と鍵混同を構造的に拒否していること、(2) `typ: "at+jwt"`（RFC 9068）を検証して **ID トークンや別種トークンの流用を弾いている**こと、(3) `audience` をこのサービス自身の URL に固定し、`requiredScope` を満たさない限り `VerifiedActor` を一切返さないことです。なお、有効期限を短くする代わりに UX を保つために使うリフレッシュトークンは、**使うたびに新旧を入れ替えるローテーション**（Refresh Token Rotation）を有効化し、**使用済みの古いリフレッシュトークンが再び提示されたら、窃取の兆候とみなして同一ファミリーの全トークンを即時失効**させます。さらに即時失効が必要な高保証（Tier 1）操作では、セッション/リフレッシュ系譜をサーバ側で追跡し、`jti` やセッション ID の失効リスト（または短いイントロスペクション）と組み合わせます。

#### 原則 3：送信者制限トークン（DPoP / mTLS）で「盗まれても使えない」鍵にする

BFF を置けない構成（ネイティブモバイルアプリ、CLI、エッジ間通信、外部開発者 API）や、さらに強固な[多層防御]{.index term="多層防御" sort="たそうぼうぎょ"}が求められる Tier 1 基盤では、Bearer トークンをやめて **送信者制限トークン**（Sender-Constrained Token）へ移行します。代表的な標準がアプリケーション層の **[[term:dpop]]（RFC 9449）** とトランスポート層の **[[term:mtls]]（RFC 8705）** です。

**[[term:dpop]]** の仕組みは驚くほど明快です。クライアントは端末内で秘密鍵と公開鍵のペアを生成し（秘密鍵は外に出さない）、トークン発行時に公開鍵を認可サーバへ見せます。認可サーバは、その公開鍵のハッシュ値（`jkt` サムプリント）をアクセストークン内部の `cnf` クレームへ埋め込みます。以後クライアントが API を叩くときは、毎回次の要素を含む **DPoP Proof JWT** をクライアントの秘密鍵で署名して添付します。

- `htm`（HTTP メソッド：`POST` 等）と `htu`（リクエスト先 URL）
- `iat`（生成時刻）と `jti`（ワンタイム一意識別子：リプレイ防止）
- `ath`（添付しているアクセストークンの SHA-256 ハッシュ：別トークンとのすり替え防止）
- 必要に応じてサーバ発行の `nonce`（事前生成攻撃の防止）

API サーバ側では、アクセストークンの署名検証に加えて、「[DPoP]{.index term="DPoP (RFC 9449)" sort="dpop"} Proof の公開鍵ハッシュがアクセストークン内の `cnf.jkt` と一致するか」「`htm` / `htu` / `ath` が今受けた HTTP リクエストと完全に一致するか」「`jti` が再利用されていないか」を検証します。これにより、仮にプロキシログやメモリダンプからアクセストークン文字列だけが盗まれても、**クライアントの秘密鍵を持たない攻撃者は 1 回たりとも API を呼べません**。

ここで、現場のエンジニアが必ず持つべき正直な理解があります。それは **「DPoP は SPA 上のリアルタイム XSS までは完全には防げない」** という現実です。WebCrypto API で `extractable: false` の秘密鍵を IndexedDB に置けば、秘密鍵そのものを外部へ持ち出すことは防げますが、攻撃者のスクリプトがそのブラウザタブの中で動いている間は、`crypto.subtle.sign()` を呼び出して正規の DPoP 証明を作らせる（プロキシ悪用）ことは可能だからです。それでも「盗まれたトークンを自宅の端末へ持ち帰って長期悪用する」リスクは劇的に下げられます。ネイティブアプリであれば Secure Enclave / Android Keystore などのハードウェア保護と組み合わせ、通常のブラウザアプリであれば前述の **BFF＋保護 Cookie＋[[term:strict-csp]]** を第一選択とするのが、正しい使い分けです。

一方、データセンター内やクラウド内のサービス間通信（Machine-to-Machine）のように TLS 終端を自社で制御できる場所では、クライアント証明書にトークンを束縛する **[[term:mtls]]（RFC 8705）** がきわめて強力に機能します。

なお、既存の IdP や取引先 B2B クライアントが直ちに DPoP へ対応できない場合でも、管理画面や特権経路から優先的に Passkeys / mTLS を適用しつつ、過渡期の Bearer 経路には **短い有効期限（5〜15 分）・リフレッシュトークンローテーション・狭い `aud` / `scope`・送信元ネットワーク制限** を組み合わせて被害半径を抑えます。

#### 原則 4：サービス間連携は生トークン丸投げ禁止 — Token Exchange（RFC 8693）

マイクロサービス構成で最も軽視されがちなのが、「**サービス A が受け取ったトークンを、そのままサービス B に転送してしまう**」問題です。これを断ち切る標準メカニズムが **[[term:token-exchange]]（RFC 8693）** です。

サービス A が請求サービス B を呼ぶ必要があるとき、A はユーザーから受け取った `aud=service-a` のトークンをそのまま B へ渡すのではなく、認可サーバ（または内部トークン交換エンドポイント）に「自分はサービス A である（[mTLS]{.index term="mTLS (相互 TLS)" sort="mtls"} 等で認証）」ことを示したうえで、**`aud=service-b`、`scope=billing:summary:read`、有効期限がさらに短い新しいトークン**へ交換（Downscoping）します。こうすれば、たとえサービス B が侵害されてメモリ上のトークンが全部抜かれても、それらのトークンは B 以外（サービス A や管理 API）では一切通用しません。

ただし商用 IdP の中には、RFC 8693 の Token Exchange に未対応であったり、設定・レイテンシ負荷が高かったりするものもあります。その場合は、ユーザーの生トークンを下流へそのまま流す代わりに、**BFF や API ゲートウェイが下流サービス専用の短命・狭 `aud` / `scope` の内部トークンを独自発行する**か、**[[term:mtls]] に加えて検証可能な署名付き内部アサーションヘッダを渡す**方式を採れば、IdP の制約に縛られず同等の権限縮小を実現できます。

#### 原則 5：OAuth 2.1 の基本衛生 — PKCE と厳格な `redirect_uri`

どれだけAPI側のトークン検証を堅牢にしても、認可コードの受け渡しで横取りされれば元も子もありません。**[[term:pkce]]**（RFC 7636）はかつてネイティブアプリ専用と誤解されていましたが、[OAuth 2.1]{.index term="OAuth 2.1" sort="oauth"} では**機密クライアント（BFF 等）を含むすべての認可コードフローで必須**です。さらに、`redirect_uri` のワイルドカード許可（`https://*.example.com/*`）はオープンリダイレクト経由のトークン窃取に直結するため必ず**完全一致**に固定し、[CSRF]{.index term="CSRF" sort="csrf"} 防御用の `state` と [OIDC]{.index term="OIDC (OpenID Connect)" sort="oidc"} 応答リプレイ防御用の `nonce` を毎回検証します。また、URL のフラグメントにアクセストークンを露出させる **Implicit フロー** や、アプリがユーザーのパスワードを直接受け取る **ROPC（Resource Owner Password Credentials）フロー** は、新規設計では全面禁止とします。

## 3.4 特権管理の設計：常時特権ゼロ（ZSP/JIT）と Break-Glass

一般ユーザーのトークンだけでなく、**運用者・開発者・管理者の権限**は攻撃者にとって最大の標的です。平時から本番データベースの削除権限やクラウドの管理者ロール（`AdministratorAccess`）を持ち歩いているアカウントが存在すると、1 回の端末侵害や認証ミスが即座に全環境破壊へ直結します。

これを防ぐのが **[[term:zsp-jit]]（Zero Standing Privileges / Just-in-Time）** です。原則はシンプルで、「普段は誰一人として本番の特権を持たない」状態を作ります。障害調査やメンテナンスで特権が必要になったときだけ、作業チケット・対象環境・必要権限・理由を申請し、別の承認者の確認（または緊急時の事前定義ルール）を経て、**数十分〜数時間だけ有効な特権セッション**を払い出します。期限が切れれば権限は自動的に消滅し、いつ・誰が・どの理由で・何を実行したかは改ざん不能な監査ログに残ります。なお、少人数チームで高価な商用 PAM 製品を初日から導入しなくても、**クラウド標準の一時ロール引き受け（AssumeRole 等）や一時グループ昇格を、作業チケット紐付け・通知・短い有効期限（1〜2 時間）で運用する**だけで、常時特権リスクの大半は現実的に取り除けます。

ただし、IdP や JIT 承認基盤そのものが障害で落ちているときに復旧できなくなっては本末転倒です。そこで障害復旧専用の **[[term:break-glass]]（緊急突破口座）** を最小数だけ分離して用意します。[Break-Glass]{.index term="Break-Glass 口座" sort="break-glass"} 口座には日常業務で一切触れない強固な物理セキュリティキーを割り当て、金庫保管（あるいは複数名での分割管理）とし、**その口座でログインが行われた瞬間に全セキュリティ担当へ即時アラートが飛ぶ仕組み**と、利用後 24 時間以内の事後監査・資格情報ローテーションを必須運用として組み込みます。

## 3.5 認可アーキテクチャ：モデル選定・原子的認可述語・負例認可マトリクス

トークン検証で「誰であるか（AuthN）」と「どのサービス向けか」が確定したら、次は **「この操作を許可してよいか（AuthZ）」** の設計です。

### RBAC / ABAC / ReBAC の使い分けと PDP / PEP 分離

認可モデルには代表的な 3 つ（**[[term:rbac-abac-rebac]]**）があり、システムの複雑さに応じて組み合わせます。ロールが単純な社内システムなら「管理者／編集者／閲覧者」のような **RBAC** で十分です。そこに「勤務時間帯」「所属部署」「データの [[term:tlp]] 区分」「端末健全性（[[term:device-posture]]）」のような文脈条件を加えたい場合は **ABAC** を使います。Google Drive のように「フォルダ単位の共有・チーム階層・継承関係」が複雑に絡む場合は、関係グラフで判定する **ReBAC** が見通しよく機能します。

システム規模が大きくなると、個々の API ハンドラの中に複雑な `if` 文が散らばり、サービス間で判定結果が食い違い始めます。その段階では、認可の判断ロジックを **PDP（Policy Decision Point：例 [[term:authzen]] 準拠）** へ集約し、API ゲートウェイや業務ハンドラはその結果を忠実に執行する **PEP（Policy Enforcement Point）** に徹する **[[term:pdp-pep]]** 分離が有効です。

### なぜ「確認してから更新（Check-then-Act）」は IDOR と TOCTOU を生むのか

Web / API 開発で最も多発し、しかも AI がもっともらしく書きがちな欠陥が、**認可チェックとデータ操作の分離**です。次のコードを見てください。

```ts title="bad/update-doc.ts"
// NG: 危険: 確認 (Check) と更新 (Use) が 2 つのクエリに分かれている
async function updateDocument(db: D1Database, userId: string, docId: string, body: string) {
  const row = await db
    .prepare("SELECT owner_id FROM docs WHERE id = ?")
    .bind(docId)
    .first<{ owner_id: string }>();

  if (!row || row.owner_id !== userId) {
    throw new Error("forbidden");
  }
  // 別ハンドラへコピペした際、上の if ブロックが 1 行抜けると即 IDOR になる。
  // また SELECT と UPDATE の間に所有者変更が割り込むと TOCTOU 競合が起きる。
  await db
    .prepare("UPDATE docs SET body = ? WHERE id = ?")
    .bind(body, docId)
    .run();
}
```

このコードは一見きれいに見えますが、2 つの構造的な弱点を抱えています。1 つ目は、**確認時点と更新時点の隙間**（[[term:toctou]]）に所有者変更や共有解除が割り込むと、権限を失った直後に更新が通ってしまうことです。2 つ目は、もっと現実的な事故として、別のエンドポイント（削除やエクスポート）を AI や開発者がコピーして作ったときに、**前半の `if` チェックブロックだけが抜け落ちて即座に [[term:idor]] になる**ことです。

これに対し、**原子的認可述語**（Atomic Authorization Predicate）では、データ操作そのものの `WHERE` 句に認証・認可条件を結合します。

```ts title="good/update-doc.ts"
// OK: 安全: 認可述語を SQL の WHERE 句へ原子的に結合し、0 件更新をフェイルクローズで拒否
export async function updateDocument(
  db: D1Database,
  actor: VerifiedActor, // verifyAccessToken を通った型しか渡せない
  docId: string,
  body: string,
): Promise<{ updated: true }> {
  const result = await db
    .prepare(
      `UPDATE docs
          SET body = ?, updated_at = unixepoch()
        WHERE id = ?
          AND tenant_id = ?
          AND owner_id = ?`,
    )
    .bind(body, docId, actor.tenantId, actor.userId)
    .run();

  if (result.meta.changes !== 1) {
    // 「存在しない」と「権限がない」を区別しない（ID 列挙による情報漏えい防止）
    throw new ForbiddenOrNotFoundError();
  }
  return { updated: true };
}
```

この実装には 3 つの強固な不変条件が埋め込まれています。第 1 に、`SELECT` と `UPDATE` の隙間がないため [[term:toctou]] が構造上発生しません。第 2 に、引数の型を素の `userId: string` ではなく **`verifyAccessToken` の戻り値である `VerifiedActor`** に縛ることで、認証・`aud`・`scope` 検証を飛ばした呼び出しをコンパイラ自体が弾きます。第 3 に、更新件数が `1` 以外のとき（0 件＝存在しないか他人のデータ）を**区別せず同じ `404` 相当で拒否**するため、攻撃者は応答の違いから「どの文書 ID が実在するか」を推測できません。そして第 2 章の DB 側 **[[term:rls]]** と重ねれば、仮に将来 `WHERE tenant_id = ?` を書き忘れるバグが紛れ込んでも被害は DB 層で食い止められます。

### 検証器による「答え合わせ」：負例認可マトリクス

正常系テスト（「所有者が自分の文書を更新できる」）が 100 本あっても、認可漏れもトークン検証漏れも 1 件も検出できません。**「絶対に拒否されるべきケース」を網羅した負例認可マトリクス**をテーブル駆動テストとして CI に組み込みます。

| 検証ケース（負例＋正例） | 期待結果 | 何の欠陥を自動で赤くするか |
| --- | --- | --- |
| 認証なし / 壊れたトークン | `401` 拒否 | 認証ミドルウェアの掛け忘れ |
| 署名改ざん / `alg: none` / 期限切れ | `401` 拒否 | `decodeJwt()` の誤用・アルゴリズム検証漏れ |
| 別サービス向け `aud` / ID トークン流用 | `401` 拒否 | `aud` / `typ: "at+jwt"` の検証漏れ |
| 必須 `scope` 欠落 / DPoP Proof 欠落・`ath` 不一致 | `401` / `403` 拒否 | 送信者制限と最小権限チェックの抜け |
| 別テナント利用者（実在 `docId` 指定） | `404` 拒否 | テナント分離漏れ・[[term:idor]]・RLS 未設定 |
| 同テナントの別ユーザー（非所有者） | `404` 拒否 | `owner_id` 述語の抜け落ち |
| 管理者アカウント（JIT 昇格していない平時） | `404` 拒否 | [[term:zsp-jit]] 違反・常時特権の残存 |
| 所有者本人（正しい `aud` / `scope` / DPoP） | `200` 許可 | 正常動作の保証 |

この表がそのまま自動テストになっていれば、AI がリファクタリングや新 API 追加でトークン検証の 1 行や `WHERE` 条件を削った瞬間、CI が数秒で確実に赤く落ちて知らせてくれます。

## 3.6 事業者向け設計レビュー・受入チェックリスト

- [ ] 管理画面・特権操作・重要変更に**フィッシング耐性認証**（Passkeys / WebAuthn）と、操作リスクに応じた **[[term:ial-aal-fal]]** ステップアップ認証が適用されているか。
- [ ] **万能 [[term:bearer-token]]**（広スコープ・`aud` 無制限・長寿命・ID トークン流用）が排除され、SPA/Web では **[[term:bff]]＋保護 Cookie（`HttpOnly`, `Secure`, `SameSite`, `__Host-`）＋ CSRF 防御** が、非ブラウザ・高保証 API では **[[term:dpop]] または [[term:mtls]]** が採用されているか。
- [ ] [[term:jwt]] 検証で **`algorithms` 許可リスト・`iss`・`aud`・`exp`・`nbf`・`typ: "at+jwt"`・必須 `scope`** がすべてフェイルクローズで検証され、秘密情報や PII がペイロードに混入していないか。
- [ ] サービス間連携でユーザーの生トークンを下流へ丸投げせず、**[[term:token-exchange]]**（RFC 8693）または短命・狭 `aud` / `scope` の内部トークン再発行（あるいは mTLS＋署名付き内部アサーション）で権限縮小しているか。
- [ ] 常時特権ゼロ（**[[term:zsp-jit]]**：クラウド標準の一時ロール昇格等の段階導入を含む）と監視付き **[[term:break-glass]]** 口座が整備され、OAuth フローは **[[term:pkce]]** と完全一致 `redirect_uri`（Implicit / ROPC 禁止）になっているか。
- [ ] すべての更新・参照・削除が**原子的認可述語**＋型付き `VerifiedActor` で書かれ、トークン不正（`aud`/`typ`/`alg`/DPoP 欠落）と他テナント/非所有者アクセスを含む**負例認可マトリクス**が CI で毎回実行されているか。

:::{tip} 設計演習 3.1：「万能 Bearer トークン＋IDOR 設計」を全面改修する
ある開発チームが提出した設計書に、次のように書かれていました。「(1) ログイン成功時、30 日有効・`scope: all`・`aud` なしの JWT（ペイロードに住所と電話番号を含む）を返し、SPA の `localStorage` に保存する。(2) API Gateway はその生 JWT を背後のユーザー管理・請求・PDF 変換サービスへそのまま転送する。(3) JWT 検証は `decodeJwt()` で `sub` を取り出し、最初に `SELECT owner_id` してから別クエリで `UPDATE` する。(4) 運用チームは全員が平時から本番管理者ロールを保持している。」本章の知識を使い、**(a) この設計で成立する攻撃シナリオを 3 つ**具体的に描写し、**(b) [[term:bff]]・[[term:dpop]]・[[term:token-exchange]]・厳格 JWT 検証・[[term:zsp-jit]]・原子的認可述語を用いた改善設計**と、**(c) それを自動で守る負例テスト 5 件**を設計してください。
:::

## 3.7 参考文献・関連標準

- W3C WebAuthn Level 2 / Level 3（Passkeys / フィッシング耐性認証）
- NIST SP 800-63-4（Digital Identity Guidelines: IAL / AAL / FAL）
- IETF RFC 6750（Bearer Token）・RFC 7636（[PKCE]{.index term="PKCE" sort="pkce"}）・RFC 8693（[Token Exchange]{.index term="Token Exchange (RFC 8693)" sort="token exchange"}）・RFC 8705（mTLS）・RFC 9068（JWT Profile for OAuth 2.0 Access Tokens）・RFC 9449（DPoP）
- IETF OAuth 2.0 for Browser-Based Applications（BFF パターン）・OAuth 2.1 Draft
- OpenID Foundation [AuthZEN]{.index term="AuthZEN" sort="authzen"}（PDP/PEP 間認可プロトコル）・本書の付録 D.1（推奨 TTL・セッション基準値）
