---
title: 第4章 クラウド・ネットワーク境界・実行隔離とシークレット管理
description: 1 件の SSRF と静的キーが全クラウド侵害へ広がる仕組み、ゼロトラスト境界と Egress 制御の威力、Workload Identity（OIDC / SPIFFE）による静的キー全廃、Secret Manager と型レベルのログ秘匿、Wasm・コンテナ硬化・MicroVM・Confidential Computing の隔離選択、IaC ポリシーゲートと継続 CSPM を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第4章 クラウド・ネットワーク境界・実行隔離とシークレット管理

:::lead
第 1〜3 章でデータ・認証・トークン・認可の構造を固めても、それを載せる**クラウド基盤・ネットワーク境界・シークレット管理**がザルであれば、たった 1 つの脆弱性が環境全体の乗っ取りへ直結します。本章では、「内側に入られても横へ広げさせない・外へ持ち出させない」ための境界設計と、静的アクセスキーや `.env` ファイルへの依存を断ち切る実践手法を解説します。
:::

## 4.1 事故シナリオ：「とりあえず動かす」リンクプレビュー 1 つが全クラウドを落とすまで

ある開発チームが、チャットや業務画面に貼られた外部 URL のスクリーンショットを自動取得してサムネイル表示する、小さなマイクロサービスを Kubernetes 上に追加しました。アプリ本体のコードは丁寧なレビューを通過しており、チームも「たかがプレビュー用の脇役サービスだし、すぐ出そう」と軽い気持ちで構築を進めました。

しかしインフラ側の設定には、スピードを優先したときに誰もがやりがちな 4 つの「あとで締める」判断がそのまま残っていました。まずベースイメージは使い慣れた公式 `node:22` をそのまま使い（既定の `root` ユーザー・書き込み可能なルート FS）、Distroless 化は後回しにします。次に、外部サイトの URL を取りに行くのが本業のサービスなので、「いちいち宛先を絞るのは無理がある」と判断してアウトバウンド（Egress）通信を `0.0.0.0/0` の全許可のままにし、クラウドのメタデータサービス（[IMDSv1]{.index term="IMDSv1 / IMDSv2" sort="imds"}）への到達遮断も漏れていました。さらにローカル開発・ステージング・本番の設定ファイルを揃える手軽さから、`.env` と環境変数経由で長期の静的アクセスキー（`CLOUD_ACCESS_KEY_ID` 等）を注入し、権限は「検証中に権限不足で詰まるのが面倒」と既存プロジェクトから流用した広範なロールを付けたままにしていました。起動エラーの調査中に入れた「失敗時に環境変数キーをログへダンプする」処理も、いつの間にか本番ログ基盤へ流れ続けています。

そして数週間後、外部 URL のリダイレクト処理に潜んでいたごく小さな [[term:ssrf]] の隙が突かれました。攻撃者はリダイレクト先としてクラウドのメタデータエンドポイントや内部管理パスを指定し、返ってきたスクリーンショット画像やエラー応答から認証情報と環境変数を読み取ります。あとは全許可だった Egress 経由でその長期キーを外部の C2 サーバへ持ち出し、広大な IAM 権限を使って本番ストレージや DB スナップショットへ横展開するだけでした。**「たかが脇役のプレビュー機能」の小さなバグ 1 件から、わずか 10 分で本番クラウドアカウント全体が侵害されたのです。**

## 4.2 ゼロトラスト・ネットワーク境界と Egress 制御の威力

かつてのオンプレミス中心の設計では、「会社の外と内の境界に強いファイアウォールを立て、内側は信頼して自由につなぐ」という城郭型（境界防御）が主流でした。しかし現代のクラウド環境では、SaaS 連携・リモートワーク・CI/CD・マルチクラウド・サードパーティ製コンテナが複雑に絡み合っており、**「内側に入ったから安全」という前提は完全に成り立ちません**。

ゼロトラスト・ネットワーク境界では、次の 3 つの考え方で被害の拡大（ラテラルムーブメント：横展開）を物理的に断ち切ります。

```d2 alt="インターネットからのIngressをTLS終端とWAFとゲートウェイで受け、業務サブネット・内部DB/KMSサブネット・隔離パーササブネットをVPC分離・Private Endpoint・TLS 1.3（DBやサービス間はmTLS）で接続し、外向き通信はEgress許可リストプロキシ経由で許可された宛先とLLMのみに限定し、メタデータAPIや未知C2を遮断するクラウド境界構成図" caption="図 4.1 ゼロトラスト VPC・Private Endpoint・mTLS・Egress 制御の全体像"
direction: down

inet: "インターネット\n利用者 / 攻撃者"
edge: "公開エッジ / WAF\nHTTPS 終端・レート制限\nIngress 最小ポート"
vpc_app: "アプリ実行サブネット\n(Private / 非 root)\nWorkload Identity\n(静的キーなし)"
vpc_data: "データ境界\nPrivate Endpoint 専用\nDB / KMS / Secret Manager\n(パブリック IP なし)" { shape: cylinder }
egress: "Egress 許可リスト\nプロキシ / FW\n既定拒否 (Deny All)\nIMDSv1 遮断"
ext_ok: "許可済み外部 API\n決済 / IdP / ZDR LLM\n(FQDN 明示許可)"

inet -> edge: "Ingress（公開面最小）"
edge -> vpc_app: "mTLS / 内部認証"
vpc_app -> vpc_data: "Private Endpoint\n+ 最小 IAM + RLS"
vpc_app -> egress: "全外向き通信を強制経由"
egress -> ext_ok: "許可リスト一致のみ通過"
```

### なぜ「Egress 制御」は最も費用対効果の高い防御なのか

現場の設計レビューを見ると、Ingress（内向き通信：どのポートをインターネットに開けるか）には熱心でも、**[[term:egress-control]]**（外向き通信：コンテナやサーバがどこへ通信してよいか）が完全に素通り（全許可）になっているケースが圧倒的に多く見られます。

しかし攻撃者の視点に立ってみると、初期侵入に成功した後に必ず行う行動のほとんどが **外向き通信** に依存しています。マルウェアや攻撃ツールをダウンロードする、外部のコマンド＆コントロール（C2）サーバへリバースシェルを張り直す、盗んだデータベースの中身を外部バケットや Webhook へアップロードする、侵害された依存パッケージが秘密情報をこっそり外部ドメインへビーコン送信する——これらはすべて、「**既定拒否（Default Deny）＋許可リスト方式の Egress 制御**」があれば、侵入が起きた瞬間に行き止まりになります。

実務での導入は、いきなり全サービスで厳密にやろうとすると運用が止まるため、**まず「ログ記録（観察）モード」で 2 週間ほど通信先 FQDN を洗い出し、決済・IdP・外部監視など正当な宛先だけを許可リストに登録して強制遮断へ切り替える**手順が現実的です。加えて、DB・オブジェクトストレージ・[[term:cloud-kms]]・[[term:secret-manager]] はインターネット経路を通さない **Private Endpoint（閉域接続）** に寄せ、AWS であれば IMDSv1 を無効化して hop limit を `1` に絞った IMDSv2 強制とするだけで、[SSRF]{.index term="SSRF" sort="ssrf"} やコンテナ侵害の破壊力は劇的に低下します。

さらに、アプリ層とコンテナ間の横通信では **[[term:mtls]]** を有効化し、「同じ VPC の中にいるから信用する」のではなく「正規の暗号学的身元を持つサービスからしか接続を受けない」状態を作ります。

```yaml title="good/k8s-egress-policy.yaml"
# OK: 既定拒否 + 許可された内部 DB と Egress プロキシのみへ到達を限定
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: pdf-worker-egress-restrict
  namespace: tier1-apps
spec:
  podSelector:
    matchLabels:
      app: pdf-worker
  policyTypes: ["Ingress", "Egress"]
  ingress:
    - from:
        - podSelector:
            matchLabels:
              app: api-gateway
      ports:
        - protocol: TCP
          port: 8080
  egress:
    # 1. クラスタ内 DNS のみ許可（名前解決）
    - to:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: kube-system
      ports:
        - protocol: UDP
          port: 53
        - protocol: TCP
          port: 53
    # 2. FQDN 許可リストを持つ Egress プロキシのみへ限定
    - to:
        - podSelector:
            matchLabels:
              app: egress-allowlist-proxy
      ports:
        - protocol: TCP
          port: 3128
```

ここで見落としがちなのが **IMDS（`169.254.169.254`）やクラスタ内部 IP 帯への直接到達**です。上の `NetworkPolicy` では `169.254.169.254` が許可リストに入っていないため、アプリ層に [[term:ssrf]] が残っていてもネットワーク層で確実に弾かれます。ただし、実務では「DNS を使って別ドメインへ情報持ち出し（DNS トンネリング）」されるリスクも残るため、高保証（Tier 1）環境では DNS 解決先の異常パターン監視や、許可ドメイン以外の解決を止める DNS ファイアウォールも併用します。

## 4.3 クラウド IAM と Workload Identity（静的キー廃止と補償統制）

クラウド事故で最も多く、最も防ぎやすい原因は **長期の静的アクセスキー（`AWS_ACCESS_KEY_ID`、GCP のサービスアカウント JSON 鍵、長期 API トークン等）の漏えい** です。静的キーは「コピーできて、有効期限がなく、どこで使われても本人と見分けがつかない」ため、実質的にクラウド版の最強 [[term:bearer-token]] にほかなりません。一度 Git リポジトリ・チャット・ローカル PC・CI ログに紛れ込めば、数か月後に忘れたころに悪用されます。

現代のクラウド設計では、原則として **「静的アクセスキーの発行を組織ポリシーで禁止し、すべて [[term:workload-identity]] へ置き換える」** ことが標準解です。

| 項目 | 静的アクセスキー（レガシー） | Workload Identity（OIDC / SPIFFE） |
| --- | --- | --- |
| 資格情報の寿命 | 無期限（人が手動でローテーションしない限り永久） | **数分〜1 時間程度の短命**・自動更新 |
| 保存場所 | `.env`、設定ファイル、CI シークレット、開発者 PC | **秘密鍵ファイル自体を永続保管しない**（実行基盤が都度発行） |
| 検証対象 | 「その文字列を知っているか」のみ | **どのリポジトリ／ブランチ／Pod／サービスアカウントか**の実行時証明 |
| 漏えい時の被害 | 別の場所から無期限に悪用可能 | 短時間で失効し、実行境界外では再取得不能 |

具体的には、CI/CD（GitHub Actions 等）からクラウドへデプロイする場合は **[[term:oidc]] フェデレーション** を組み、「特定リポジトリの `main` ブランチ／特定環境からの実行だけ」を短命トークンでロール引き受け可能にします。Kubernetes や複数クラウドを跨ぐマイクロサービス間では、各ワークロードに暗号学的身元を自動発行する **[[term:spiffe]]** などの基盤が同じ思想を実現します。

### Workload Identity が使えない環境での現実解（オンプレ・国産 IaaS・外部 API）

ここで実務の現場から必ず上がる疑問に向き合っておきます。**「理屈は分かるが、オンプレミスの基幹サーバや国産 IaaS、閉域網の CI、固定 API キーしか受け付けない外部サービスばかりで、Workload Identity が使えない環境はどうすればいいのか？」**

結論は明快です。**理想（Workload Identity）を降ろす必要はありませんが、「使えないから無防備に放置する」のではなく、環境の制約に応じた段階的な代替策と補償統制で同等の被害極小化を図ります。** 具体的には次の 2 段階で設計します。

1. **代替 1（最有力：短命資格情報・証明書へ寄せる）**: クラウド側が提供するハイブリッド連携（AWS IAM Roles Anywhere 等）を使ってオンプレ端末を短命ロール引き受けへ乗せるか、社内 PKI が発行する **短命クライアント証明書（[[term:mtls]]）** を利用します。データベース認証であれば、[[term:secret-manager]] や Vault による **動的資格情報（短 TTL の一時 DB ユーザ自動発行）** に寄せることで、長期パスワードの共有を排除できます。
2. **代替 2（やむを得ず静的キーを残す場合の 5 つの補償統制）**: 外部決済・配送・行政連携 API や OIDC 未対応基盤のように固定キーが残る場合は、次の 5 点をセットで実装・運用します。
   - **最小権限 ＋ 送信元制限**: 対象リソースを最小限に絞り、送信元 IP アドレスや Private Endpoint の許可リストを必須化します（キー文字列単体では外から使えない状態にする）。
   - **配置隔離**: Git リポジトリ・コンテナイメージ・共有 `.env` に置かず、OS 権限を絞った保護領域や秘密保管庫から起動時にメモリへ読み込みます。
   - **デュアルスロット無停止ローテーション**: 新旧 2 鍵を並存させ、サービスを止めずに定期自動入替します（目安 90 日以内）。
   - **異常利用の即検知 ＋ 即時失効（Kill Switch）**: 想定外 IP や想定外 API 呼出を即アラートし、数分以内に無効化できる手順を用意します。
   - **台帳管理と期限付き [[term:waiver]]**: 用途・所有者・次期移行条件を台帳へ記録し、誰のものか分からない放置キーをなくします。

「OIDC / SPIFFE が使える基盤では迷わず静的キーを廃止し、制約上残る箇所は上の 5 つの補償統制で固めて棚卸しし続ける」——これが理想論にも妥協にも偏らない、現場で機能するクラウド IAM の姿です。

### 最小権限 IAM と「ガードレール（権限境界）」

もう一つの急所は、AI や開発者が面倒くさがって `Action: "*"` / `Resource: "*"` というワイルドカード IAM ポリシーを書いてしまうことです。個別のロール設計を完全に監視するのは難しいため、クラウドの組織レベル（AWS SCP / GCP Organization Policy / Permission Boundaries）で **「絶対に超えられない上限（ガードレール）」** を先に引きます。たとえば「指定リージョン外へのリソース作成禁止」「暗号化なしのストレージ作成禁止」「監査ログの削除・停止禁止」「静的キー作成禁止」といった上限を掛けておけば、仮に個別サービスの IAM が多少緩く設定されても、決定的な破壊や証跡隠滅は起きません。

## 4.4 シークレット管理のライフサイクル：`.env` とログ漏えいを構造でなくす

どれだけ静的クラウドキーをなくしても、外部決済 API キー、メール配信 API キー、レガシー DB パスワード、Webhook 署名鍵など、どうしてもアプリが扱わなければならない秘密値（シークレット）は残ります。

シークレット管理の基本は、**「生成 → 保管 → 配布 → 利用 → ローテーション → 失効」のライフサイクル全体から平文ファイルを追い出す**ことです。

- **リポジトリと `.env` からの排除**: 開発者のローカル端末でも本番キーの共有 `.env` を配らない（テスト用ダミーや短命の個人サンドボックスのみ）。本番環境では **[[term:secret-manager]]** と **[[term:cloud-kms]]** を唯一の正本とし、起動時に [[term:workload-identity]] 経由でメモリへ取得します。
- **動的シークレットとデュアルローテーション**: データベース接続は可能であれば IAM 認証や動的短命資格情報に切り替えます。静的 API キーを使う場合は、「新鍵発行 → 新旧両方有効の状態で段階切替 → 旧鍵のトラフィックゼロ確認 → 旧鍵失効」の**ゼロダウンタイムローテーション**を自動化します。
- **「ログやエラーに漏れない型」を使う**: シークレット漏えいで意外と多いのが、`console.log(config)` や Rust の `dbg!(&config)`、あるいはエラー応答での環境変数・リクエストヘッダ出力です。これを注意力で防ごうとするのではなく、**型レベルでシリアライズや文字列表現をマスクするラッパー**を必ず使います。

```rust title="good/secret_wrapper.rs"
use core::fmt;
use zeroize::Zeroizing;

/// Debug / Display / 誤ったログ出力から秘密値を構造的に守る型
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    /// 秘密値へ触れる箇所を `expose_secret()` という検索・監査可能な呼び出しに限定する
    pub fn expose_secret(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
```

このように `SecretString` で包んでおけば、誰かが `tracing::info!("{config:?}")` と書いてもログには `[REDACTED]` としか出力されません。さらに `zeroize` を組み合わせれば、ドロップ時にメモリ上の平文もゼロ化されます。そして「秘密値を取り出す行」が `expose_secret()` という明示的なメソッド名に統一されるため、PR レビューや静的解析で「秘密が不要な場所へ流れていないか」を一瞬で監査できるようになります。

:::{note} 基礎補足: 「Gitleaks に引っかかったので履歴から消しました」では終わらない
API キーや秘密鍵を誤って Git にコミットしてしまい、慌てて `git revert` や Force Push で消す人がいます。しかし、一度でもリモートリポジトリへ Push された秘密値は、**すでに自動化ボットに収集・悪用可能な状態**（漏えい済み）だと見なさなければなりません。履歴の書き換えは必要であれば補助的に行いますが、**必須かつ最優先の対応は「その鍵を即座に失効させ、新しい鍵へローテーションすること」** です。
:::

## 4.5 実行環境の隔離戦略：Wasm・コンテナ硬化・MicroVM・Confidential Computing

:::{note} 基礎補足: コンテナ・MicroVM・Wasm・TEE は何が違うのか
**コンテナ**はホスト OS のカーネルを共有しつつプロセス空間だけを分けるため軽量ですが、カーネル脆弱性で突破され得ます。**MicroVM**（Firecracker 等）は処理ごとに独立した軽量カーネルを起動して隔離を強めます。**Wasm サンドボックス**はネットワークやファイル権限を明示的に渡さない限り一切触れない最小権限の実行箱です。**TEE（Confidential Computing）** は CPU ハードウェアがメモリ内容を暗号化し、クラウド基盤管理者からも使用中データを覗けなくします。
:::

どれほど入力検証や IAM を固めても、「未知の脆弱性を抱える外部ライブラリ」「利用者がアップロードした非信頼コードや文書」「AI エージェントが生成したパッチのテスト実行」のように、**侵害される可能性をゼロにできない処理**は存在します。こうした処理ほど、より狭い隔離境界（サンドボックス）へ押し込めて被害半径を閉じ込めます。

| 隔離技術 | 隔離境界・仕組み | 強み | 向いている用途・適合ティア |
| --- | --- | --- | --- |
| **Wasm サンドボックス** | ブラウザ／ランタイム上の線形メモリ＋Capability ベース権限制御 | ミリ秒起動・極めて軽量。デフォルトでファイル・ネット権限ゼロ | 非信頼文書パーサ（PDF/XML）、[[term:cdr]]、プラグイン実行、エッジ処理（Tier 2） |
| **硬化コンテナ（Rootless / Distroless）** | Linux Namespace / cgroups / seccomp / AppArmor | 既存エコシステムと高い互換性。不要なシェル・ツールを物理排除 | 通常の Web API・バックエンド（ただしホストカーネルは共有） |
| **MicroVM / gVisor（Firecracker 等）** | 独立した最小ゲストカーネルまたはシステムコール隔離 | コンテナ脱出リスクを大幅低減。マルチテナントの任意コード実行向き | AI エージェントのコード実行、SaaS 顧客スクリプト実行、CI 隔離ランナー |
| **[[term:confidential-computing]]（TEE）** | AMD SEV-SNP / Intel TDX 等のハードウェア暗号化メモリ＋リモートアテステーション | ホスト OS・クラウド管理者からも使用中メモリを保護し真正性を証明 | 極めて機密性の高い鍵管理、規制対象の機密 AI 推論（Tier 1 高保証） |

### 硬化コンテナで外してはいけない最小 5 設定

通常のコンテナを本番で動かす場合でも、デフォルトのままでは攻撃者に多くの武器を渡してしまいます。少なくとも次の 5 点は **IaC と CI ポリシーゲート** で必須化します。

1. **非 root 実行（`runAsNonRoot: true`）** と、最小限のベースイメージ（Distroless / Scratch：攻撃者が使える `curl`・`sh`・パッケージマネージャを最初から入れない）
2. **読み取り専用ルートファイルシステム（`readOnlyRootFilesystem: true`）**：一時領域が必要な場合のみサイズ上限付き `tmpfs` をマウントする
3. **Linux Capabilities の全破棄（`drop: ["ALL"]`）** と特権昇格禁止（`allowPrivilegeEscalation: false`）
4. **CPU・メモリ・PID 上限の設定**（Fork Bomb やメモリ枯渇による他コンテナへの巻き添え DoS を防止）
5. **不変ダイジェスト固定（`@sha256:...`）**：`:latest` のような可変タグ参照を禁止し、スキャン・署名済みの同一イメージだけが本番で動くようにする

## 4.6 IaC ポリシー検証ゲートとドリフト検知

どれほど美しいクラウド境界を設計書に描いても、管理コンソールから誰かが手作業でセキュリティグループを `0.0.0.0/0` に開けたり、AI が生成した Terraform 定義に `public-read` のストレージバケットが混入したりすれば、設計は一瞬で崩壊します。ここでも本書の中核思想である **[[term:verifier-loop]]** をインフラ層へ適用します。

まず、ネットワーク・IAM・ストレージ・KMS・ログ保持のすべてを **[[term:iac]]**（Terraform / OpenTofu / CDK / Kubernetes Manifest 等）としてコード管理し、コンソールからの直接変更を原則禁止（緊急 [Break-Glass]{.index term="Break-Glass 口座" sort="break-glass"} 変更のみ例外＋即時アラート）とします。その上で、PR 時に次の **Policy-as-Code 検証器**（OPA / Conftest / Checkov / Trivy 等）を必須ゲートとして走らせます。

- `0.0.0.0/0` の不要な Ingress、および未許可の `0.0.0.0/0` Egress ルールを自動拒否
- ストレージバケットの公開設定、保存時暗号化の無効化、KMS 顧客管理鍵の未指定を自動拒否
- IAM のワイルドカード権限（`*`）および静的アクセスキーリソースの新規作成を自動拒否
- コンテナの `privileged: true`、`root` 実行、書き込み可能ルート FS、`:latest` タグを自動拒否
- 監査ログの暗号化・改ざん防止（[WORM]{.index term="WORM (改ざん防止保存)" sort="worm"}）設定の無効化を自動拒否

さらに、CI 通過後の実環境では設定変更や手作業による「ドリフト（設計とのズレ）」が必ず発生し得ます。そのため、**[[term:asm-cspm]]** による **[[term:crsa]]（常時リスク診断・対処）** を組み合わせ、外部に意図せず公開されたポートやストレージ、期限切れ証明書、未使用のまま残っている IAM ロールを自動検知して是正チケットや封じ込めフローへつなげます。

## 4.7 事業者向け設計レビュー・受入チェックリスト

- [ ] Ingress だけでなく **[[term:egress-control]]（既定拒否＋許可リスト）** が設計され、DB / KMS / Secret Manager への接続が **Private Endpoint（閉域接続）＋ TLS 1.3**（DB やサービス間通信では **[[term:mtls]]** または IAM 認証）で保護され、メタデータ API（IMDSv1）が遮断されているか。
- [ ] **[[term:workload-identity]]（[[term:oidc]] / [[term:spiffe]]）** が使える基盤では長期の静的アクセスキーを廃止し、オンプレ・国産 IaaS・外部 API 等の制約で残る静的キーには最小権限・送信元制限・定期ローテーション・即時失効手順（補償統制）および組織レベルの IAM ガードレール（Permission Boundaries / SCP）が適用されているか。
- [ ] 本番シークレットがコード・Git・共有 `.env` から排除されて **[[term:secret-manager]]** で管理され、ログ・エラー漏えいを防ぐ型ラッパーとゼロダウンタイムローテーション手順があるか。
- [ ] 処理のリスクに応じて **Wasm / 硬化コンテナ / MicroVM / [[term:confidential-computing]]** が選定され、コンテナに非 root・読取専用 FS・Capabilities 破棄・ダイジェスト固定が適用されているか。
- [ ] インフラ構成が **[[term:iac]]** 管理され、Policy-as-Code ゲートと **[[term:asm-cspm]]** による継続的なドリフト検知が稼働しているか。

:::{tip} 設計演習 4.1：SSRF から全環境侵害を防ぐ多層防御を設計する
ある企業が「外部 URL から PDF をダウンロードし、テキスト抽出して AI 要約する」新機能を Kubernetes 上に構築しました。現在の設計では、コンテナは `root` 実行、Egress は全許可、AWS の長期アクセスキーを `.env` に保存して環境変数に注入、IAM は `PowerUserAccess`、ログにはデバッグ目的で全環境変数を出力しています。**(1) 攻撃が全環境侵害へ連鎖する経路を 4 段階で説明**し、**(2) ネットワーク（Egress / Private Endpoint）・IAM（Workload Identity）・シークレット・実行隔離（Wasm / 硬化コンテナ）・IaC ゲートの各層でどの統制を追加すれば、仮にアプリに SSRF が残っていても被害を最小化できるか**を整理してください。
:::

## 4.8 参考文献・関連標準

- NIST SP 800-207（Zero Trust Architecture）
- [SPIFFE]{.index term="SPIFFE / SPIRE" sort="spiffe"} / SPIRE Specification（[Workload Identity]{.index term="Workload Identity" sort="workload identity"}）
- [Confidential Computing]{.index term="Confidential Computing (TEE)" sort="confidential computing"} Consortium Technical Overview（TEE / Remote Attestation）
- Kubernetes Documentation: Network Policies / Pod Security Standards
- Open Policy Agent（OPA）/ Conftest / Checkov（Policy-as-Code）
