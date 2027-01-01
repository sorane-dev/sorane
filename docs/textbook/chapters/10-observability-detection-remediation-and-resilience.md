---
title: 第10章 観測性、異常検知、マシン速度の修復とレジリエンス
description: 改ざん不能（WORM）な構造化監査ログ設計、Sigma による振る舞い検知とアラート疲れの克服、負例プローブ付き配備後スモークテストと自動ロールバック、6 ステップのマシン速度脆弱性修正ランブック、形式検証済み FEEL 決定表、Kill Switch・不変バックアップ・ランサムウェア復旧訓練、PSIRT と EU CRA/VEX 継続運用を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 第10章 観測性、異常検知、マシン速度の修復とレジリエンス

:::lead
第 0 章で掲げた「PoC から本番運用を回すところまで持っていく」という問いの最終ピースが、本章です。どれほど堅牢に設計・実装・テストしても、**公開後の未知のバグや新種攻撃、運用ミスをゼロにすることはできません**。本章では、侵害を数分で察知し、証跡を守りながら即座に封じ込め、マシン速度で修正・復旧し続けるための**観測性・検知・自動修復・レジリエンス**の設計を体系的に解説します。
:::

## 10.1 事故シナリオ：「アラートは鳴っていたのに、誰も止められなかった」深夜の侵害

ある中規模 SaaS の運用チームは、Slack にエラー通知とセキュリティ警告を集約し、クラウドの標準バックアップも毎日取得していたため、「運用体制は一応できている」と考えていました。

ところが 1 年ほど運用を続けるあいだに、よく起きる「運用疲れ」が静かに進行していきます。まず、外部ボットからの単純な `401` / `404` スキャンや軽微なタイムアウトが 1 日に何百通も Slack の `#alerts` チャンネルへ流れ込むようになり、いつしかメンバーはそのチャンネルをミュートしてしまいました。ログ出力もサービスごとに形式がバラバラで、トレース用の相関 ID がなく、障害調査のしやすさを優先して HTTP リクエスト本文や認証ヘッダの断片がそのまま混じっていました。さらに、「特定テナントだけ一時的に止める機能」や「該当ユーザーのリフレッシュトークン系譜を丸ごと失効させる手順」は作ったことがなく、本番バックアップも同じクラウドアカウント・同じ管理者ロールで管理されていました。

ある土曜日の深夜、自動化ツールによる不審なリフレッシュトークン再利用と大量ダウンロードが発生しました。実は検知基盤は最初の 3 分で通知を投げていたのですが、ミュートされたチャンネルに埋もれて気づかれたのは翌朝でした。慌てて調査を始めた担当者は、バラバラなログを突き合わせるだけで半日を費やし、しかも侵害されたアカウントを止める **[[term:kill-switch]]** がなかったため、「全ユーザーを巻き込んでサービス全体を再起動するか、そのまま放置するか」という苦しい二択を迫られました。おまけに侵害された管理者権限で本番バックアップまで削除されており、復旧には 4 日間を要しました。

この事故が教えるのは、「**運用やインシデント対応は、事故が起きてから頑張るものではなく、設計段階でシステムに仕込んでおくもの**」だという現実です。

## 10.2 セキュリティログと監査証跡の設計（何を出して、何を絶対に出さないか）

良い監査ログは、「異常を素早く検知し、誰が・いつ・何をしたかを後から確実に再構成できる」と同時に、「**ログそのものが新たな情報漏えい源にならない**」という 2 つの条件を満たさなければなりません。

### 許可リスト方式の構造化監査ログ

第 2 章で触れたとおり、ログに文書本文・個人情報・パスワード・API キー・セッション文字列（`TLP:AMBER` / `RED` 相当）を書き込んでしまうと、データ消去要求（[[term:crypto-shredding]]）と衝突するだけでなく、ログ閲覧権限を持つ全担当者や外部 SaaS が漏えい面になります。**「何でも `JSON.stringify(req)` で吐き出して後からマスクする」のではなく、最初から許可された固定フィールドだけを構造化 JSON として書き出す**のが鉄則です。

```ts title="good/audit-logger.ts"
export interface AuditEvent {
  readonly timestamp_utc: string;      // ISO-8601 UTC（時刻ずれを排除）
  readonly correlation_id: string;     // サービス横断で追跡する不透明 UUID
  readonly tenant_id: string;          // どのテナントの操作か
  readonly actor_id: string;           // 操作主体（不透明 ID / 氏名・メール非格納）
  readonly action: string;             // 例: "doc.update", "token.revoke", "jit.grant"
  readonly resource_id: string;        // 対象 ID（本文・タイトル・URL クエリ非格納）
  readonly outcome: "allow" | "deny" | "error";
  readonly reason_code: string;        // 例: "ok", "aud_mismatch", "rls_denied"
}

/** 許可リストの 8 項目だけを取り出し、余計な秘密値・PII の混入を構造的に防ぐ */
export function writeAuditEvent(sink: (line: string) => void, event: AuditEvent): void {
  const safeRecord = {
    timestamp_utc: event.timestamp_utc,
    correlation_id: event.correlation_id,
    tenant_id: event.tenant_id,
    actor_id: event.actor_id,
    action: event.action,
    resource_id: event.resource_id,
    outcome: event.outcome,
    reason_code: event.reason_code,
  };
  sink(JSON.stringify(safeRecord));
}
```

このように `correlation_id` を全マイクロサービス・ゲートウェイ・DB 監査ログへ引き継げば、第 10.1 節のようなバラバラなログ探しから解放され、**1 リクエストの侵入から拒否・成功までの全経路を数秒で復元**できます。

### 改ざん不能（WORM）保存と別アカウント分離

もう 1 つ見落とせないのが、**攻撃者が侵入後に「自分の足跡（監査ログ）を消す」動き**です。ログが本番アプリと同じクラウドアカウントに置かれ、本番管理者ロールが `DeleteObject` やロググループ削除の権限を持っていると、証跡は数秒で消滅します。

そのため、高保証（Tier 1）のシステムでは、監査ログを **別アカウント（セキュリティ／監査専用アカウント）へ書き込み専用で即時転送し、[[term:worm]]（Object Lock 等のコンプライアンスモード）で保持期間中は最高管理者ですら上書き・削除できない設定**を [[term:iac]] と Policy-as-Code で強制します。なお、アプリケーションのデバッグログ（短命・低コスト）とセキュリティ監査証跡（長期・[WORM]{.index term="WORM (改ざん防止保存)" sort="worm"}・厳格スキーマ）は明確にストリームを分けると、コストを抑えながら必要な証跡だけを確実に守れます。

なお、単一クラウドアカウントで運用している小規模チームや既存基盤で即座に別アカウント分離が難しい場合は、まず **アプリ・通常運用ロールから `Delete*` 権限を剥奪した書込専用ロール分離 ＋ Object Lock（保持ロック）付きバケットへの集約** から着手し、規模拡大に合わせて監査専用アカウントへ段階移行するのが現実的です。

## 10.3 検知エンジニアリングとアラート疲れの克服

:::{note} 基礎補足: WORM・Sigma・FEEL・VEX — 運用防御を支える 4 つの標準
**WORM**（Write Once, Read Many）は一度書いた監査ログを管理者であっても消去・改ざんできない保管方式です。**Sigma** は特定の監視製品（SIEM）に縛られず YAML で攻撃検知ルールを書き、Git 管理・CI テストできる汎用形式です。**FEEL** は「深刻度 × 到達性 → 対応」のようなトリアージ判断表を機械可読かつ漏れ・矛盾ゼロで形式検証するための式言語です。**VEX** は [SBOM]{.index term="SBOM" sort="sbom"} に並ぶ部品の脆弱性に対し「自社製品では実際に悪用可能か・影響なしか」を顧客へ機械可読に伝える標準文書です。
:::

ログを集めるだけでは防御になりません。攻撃者の「振る舞い」を機械的に見つけ出し、**人間が本当に動くべき瞬間だけを起こす検知設計**（Detection Engineering）が必要です。

### Sigma によるコード化された振る舞い検知

特定の SIEM 製品の GUI 画面でポツポツと手動設定した検知ルールは、レビューもテストもバージョン管理もできません。そこで広く使われているのが、製品非依存の YAML 形式で検知ルールを書ける **[[term:sigma]]** です。

```yaml title="detections/token_reuse_burst.yml"
title: DPoP またはリフレッシュトークン再利用異常検知
id: 7c2f9c10-4b7d-4e58-9e2a-2a1d3f4c8b11
status: stable
level: critical
logsource:
  category: application_audit
detection:
  selection:
    outcome: deny
    reason_code:
      - refresh_token_reuse
      - dpop_jti_replay
      - break_glass_login
  condition: selection
falsepositives:
  - 意図されたセキュリティ訓練（チケット登録済）
tags:
  - attack.credential_access
```

このように Git リポジトリでルールを管理すれば、「新しい検知ルールを PR で追加し、模擬ログイベントを使って**期待どおり発火すること・正常ログで誤検知しないこと**を CI で自動テストする」という [[term:verifier-loop]] を検知の世界にもそのまま持ち込めます。

### アラート疲れを防ぐ 3 つの鉄則

どれほど良い検知ルールを書いても、1 日 50 通の誤検知が鳴り続ければチームは必ずミュートします。アラートを健全に機能させる鉄則は 3 つあります。

1. **「起こす通知（Page）」と「チケット化する通知（Ticket）」を厳格に分ける**: 深夜にオンコール担当者を叩き起こす P0 / High 通知は、**Break-Glass 口座ログイン、リフレッシュトークン再利用検知、Egress 許可リスト違反の反復、Kill-on-Anomaly 発火、WORM 設定変更の試み**など、「直ちに封じ込めが必要な高信頼度イベント」だけに絞ります。
2. **すべての Page 通知に「最初の 5 分で叩く Runbook」を紐付ける**: 何をすればよいか書かれていない通知は、ただのノイズです。
3. **月次で誤検知トップ 5 を必ず削る・調整する**: 「そのまま放置された通知チャンネル」は、検知がないのと同じです。

## 10.4 安全なデプロイと自動回復（無人 E2E・配備後スモークテスト・自動ロールバック）

「CI が緑なら本番も安全」とは限りません。本番エッジ設定・環境変数・DNS・証明書・クラウド IAM のわずかな不整合は、実際に配備された瞬間でなければ表に出ないことがあります。そこで配備パイプラインに **[[term:smoke-test]]** と **自動ロールバック** を[閉ループ]{.index term="閉ループ開発" sort="へいるーぷ"}として組み込みます。

```d2 alt="CI全ゲート通過後にダイジェスト固定で新リビジョンをカナリア配備し、正例と負例認証プローブおよびCSPやHSTSヘッダ検査を含む無人E2Eスモークテストを自動実行し、合格なら30分監視を継続し、1件でも失敗なら直前の固定ダイジェストへ即時自動ロールバックして証跡を保全する配備フロー図" caption="図 10.1 配備後スモークテストと自動ロールバックの閉ループ"
direction: down

ci: "1. CI 全ゲート通過\n単体・負例・契約・ファズ・静的解析"
deploy: "2. カナリア配備（ダイジェスト固定）\n新リビジョンへ段階切替\n直前 digest を保持"
smoke: "3. 無人 E2E & スモークテスト\n正例 (200) + 負例認証 (401/404)\nStrict-CSP / HSTS ヘッダ検証" { shape: cylinder }
ok: "4a. 正常：本切替・30 分監視\nエラー率・レイテンシ・401 急増監視"
rb: "4b. 異常：即時ロールバック\n直前の固定 digest へ切替\nアラート発報・相関 ID 保全"

ci -> deploy
deploy -> smoke
smoke -> ok: "全プローブ合格"
smoke -> rb: "1 件でも失敗 / SLO 逸脱"
```

ここで特に重要なのは、[スモークテスト]{.index term="スモークテスト" sort="すもーくてすと"}に **「トップページが `200` で開くか」だけでなく、「未認証リクエストが `401` で弾かれるか」「他テナント ID の参照が `404` で拒否されるか」「`Strict-CSP` や `HSTS` ヘッダが付与されているか」という負例セキュリティプローブを必ず含めること**です。これにより、第 7 章で恐れたような「設定ミスによる認証バイパス」や「ヘッダ欠落」が起きても、数秒以内に検知して直前の安全な不変ダイジェストへ自動で巻き戻せます。

## 10.5 マシン速度の脆弱性修正ランブック（6 ステップ）と形式検証済み FEEL 決定表

自律型攻撃（[[term:agentic-attack]]）がマシン速度で進む以上、脆弱性検知から修正リリース・事後監視までの流れも人間手作業のままでは太刀打ちできません。本書では、次の 6 ステップを標準ランブックとしています。

:::steps 脆弱性検知から修正リリース・事後検証までの 6 ステップ
1. **振る舞い検知・アドバイザリ取込**: 高頻度 401/403/404 バースト、廃止済み API 探索、OSV / GitHub Advisory、夜間[ファジング]{.index term="ファジング (Fuzzing)" sort="ふぁじんぐ"}クラッシュを構造化イベントとして受信し、[[term:sbom]] / [[term:cbom]] / [[term:aibom]] から影響コンポーネントを即時特定する。
2. **自動トリアージと暫定封じ込め**: 次項の [[term:feel]]に従い、積極悪用やデータ露出懸念がある場合は対象ルートの一時遮断・トークン即時失効（[[term:kill-switch]]）を修正完了より先に実行する。
3. **隔離ワークスペースでの AI パッチ生成**: [[term:isolated-git-workspace]] 上に短命トークンで隔離フォークを作り、修正エージェントに「最小差分パッチ」と「**修正前で必ず失敗し修正後で通過する [[term:regression-test]]（Red-Green 証跡）**」の組を生成させる。
4. **4 重の決定的検証ゲート**: ① [回帰テスト]{.index term="回帰テスト" sort="かいきてすと"}・ファズ全通過、② 静的解析・メモリ安全・ビルド通過、③ 依存脆弱性監査および SBOM/CBOM ドリフト検査、④ 構造化文書等の静的セキュリティ監査。不合格なら自動差し戻し（上限回数超過で人間へエスカレーション）。
5. **Passkey 認証による人間承認（[[term:hitl]]）**: 差分サマリ・再現テスト結果・互換性影響・[[term:vex]] 草案を確認した担当者が Passkey でマージ承認し、一時フォークのトークンを即座に破棄する。
6. **[[term:slsa]] L3 リリースと 30 分監視**: 独立 Observer ワークフローで来歴・耐量子署名を付与して配布し、配備後スモークテストと 30 分間のエラー率監視を実施する（異常時は直前の固定成果物へ即時ロールバック）。
:::

### 運用ルール自体も「答え合わせ」する：形式検証済み FEEL 決定表

セキュリティ運用のトリアージ基準を自然言語の「緊急度が高そうなら早めに直す」のままにしておくと、深夜や混乱時に条件の漏れ・重複が必ず起きます。**[[term:feel]]** でルールを記述すれば、ツール（`sorane-render --verify-decisions-json`）が **重複ゼロ・隙間ゼロ・テストケース全件一致** をビルド時に数学的・決定的に証明します。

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

## 10.6 インシデント対応を前提にした設計とレジリエンス

侵害やランサムウェア、大規模障害が「起きた後」の被害を最小限に抑えるには、平時のアーキテクチャ設計に次の 3 つを必ず組み込んでおきます。

### 1. 設計段階から仕込む Kill Switch（即時封じ込め）

インシデントの渦中で「このテナントだけ止めたい」「この API ルートだけ遮断したい」「このユーザーの全トークン系譜を失効させたい」と思ったときにコード修正・再デプロイが必要では遅すぎます。次の 4 つの **[[term:kill-switch]]** を事前に用意し、訓練で実測しておきます。

- **テナント隔離スイッチ**: 1 つの顧客テナントが侵害・悪用されたとき、他社を止めずに該当テナントの書き込み／API だけを数秒で遮断できる。
- **ルート単位のサーキットブレーカ**: 特定の新機能エンドポイントで重大脆弱性が見つかった際、アプリ全体ではなく該当ルートだけを即座に `503` 遮断できる。
- **トークン系譜・エージェント資格の即時失効**: 第 3 章のリフレッシュファミリー失効および第 9 章の **[[term:kill-on-anomaly]]** により、窃取トークンと暴走エージェントを即時に切り離せる。
- **証拠保全の優先**: 異常を起こしたコンテナを反射的に `kill` / 削除してしまうとメモリ・ローカル証跡が消えます。可能な限りネットワーク隔離（Egress 遮断）とスナップショット保全を先に行う手順を Runbook に書いておきます。

### 2. ランサムウェア耐性と不変バックアップ（3-2-1-1-0 と復旧訓練）

「毎日バックアップを取っているから大丈夫」は、現代のランサムウェア攻撃の前では通用しません。攻撃者は本番データを暗号化する**前**に、まず同じクラウドアカウント内にあるバックアップとスナップショットを探し出して削除するからです。

王道の防御は **3-2-1-1-0 の原則** です。データのコピーを **3 つ**、**2 種類**の媒体・基盤に、うち **1 つ**をオフサイト（別リージョン）に、うち **1 つ**を本番環境から論理的・資格的に切り離した **[[term:immutable-backup]]**（別クラウドアカウント＋別 KMS 鍵＋WORM 削除禁止）として保管し、最後の **0** は「**リストア検証のエラーが 0 件**」を意味します。

ここで重要なのは **[[term:rpo-rto]]** を事業オーナーと事前に合意し、「**実際に空の新規環境へバックアップを戻して、アプリが起動し負例スモークテストを通るまでの時間を定期実測する**」ことです。一度も戻したことがないバックアップは、本番障害の日に必ずどこかで失敗します。

### 3. 脆弱性受付・PSIRT と継続的な外部報告（CRA / VEX）

ソフトウェアを外部へ提供する事業者は、**[[term:psirt]]**（製品セキュリティインシデント対応体制）と外部からの報告窓口（`/.well-known/security.txt`、暗号化連絡手段、Safe Harbor 方針）を整えます。EU CRA（サイバーレジリエンス法）のような規制では、積極悪用されている脆弱性や重大インシデントについて、**24 時間以内の早期通知・72 時間以内の正式評価報告・修正パッチおよび [[term:vex]] の迅速な公表**といった厳しい時間軸が求められます。平時から第 8 章の [[term:sbom]] / [[term:cbom]] / [[term:vex]] 生成パイプラインと本章の [FEEL]{.index term="FEEL 決定表" sort="feel"} トリアージ・監査ログを回しておけば、この時間軸に慌てることなく応えられます。

:::{note} 基礎補足: 「検知」と「復旧」を分ける現実的な目標指標
運用体制の健康度は、単なる稼働率（SLA）だけでは測れません。**(1) MTTD（平均検知時間）**、**(2) MTTC（平均封じ込め時間：Kill Switch が効くまで）**、**(3) MTTR（平均修復時間）**、そして **(4) 復元訓練での実測 RTO** を四半期ごとに記録していくと、「どの投資が本当に事故の被害を縮めたか」が数字で見えるようになります。
:::

## 10.7 事業者向け設計レビュー・受入チェックリスト

- [ ] 監査ログが許可リスト方式の構造化 JSON（`correlation_id` 必須・PII/トークン非格納）で設計され、別アカウントの **[[term:worm]]** 領域へ書き込み専用で転送されているか。
- [ ] **[[term:sigma]]** 等のコード化された検知ルールが Git 管理・CI テストされ、アラート疲れを防ぐ Page / Ticket 分離と Runbook 紐付けが行われているか。
- [ ] 配備後の無人 E2E / **[[term:smoke-test]]** に**負例認証プローブとセキュリティヘッダ検証**が含まれ、異常時に直前の固定ダイジェストへ自動ロールバックできるか。
- [ ] 6 ステップ修復ランブックと形式検証済み **[[term:feel]]** が整備され、AI パッチに Red-Green 回帰テストと Passkey [[term:hitl]] 承認が必須化されているか。
- [ ] **[[term:kill-switch]]**（テナント隔離・ルート遮断・トークン即時失効）、別アカウントの **[[term:immutable-backup]]**、**[[term:rpo-rto]]** に基づく復旧訓練、および **[[term:psirt]]**（`security.txt`・VEX・報告手順）が稼働しているか。

:::{tip} 運用設計演習 10.1：深夜 2 時の異常検知から復旧までの設計
[マルチテナント]{.index term="マルチテナント分離" sort="まるちてなんと"}業務 SaaS で、ある 1 社テナントの管理アカウントから深夜 2 時に「通常あり得ない大量ダウンロード」と「リフレッシュトークン再利用拒否」が連続発生したとします。(1) どの構造化監査ログ項目があれば数分で影響範囲を特定できますか？ (2) 他の正常テナントを止めずに被害を止める **[[term:kill-switch]]** と証拠保全の順番を書いてください。(3) 仮に攻撃者が本番データと同一アカウントのスナップショットまで消去していた場合に備える **[[term:immutable-backup]]** の条件を 3 点挙げてください。
:::

## 10.8 参考文献・関連標準

- NIST SP 800-92（Computer Security Log Management）・SP 800-34 Rev.1（Contingency Planning）
- [Sigma]{.index term="Sigma 検知ルール" sort="sigma"} Detection Rule Format Specification
- OMG DMN / FEEL Specification（決定表の形式検証）
- FIRST [PSIRT]{.index term="PSIRT" sort="psirt"} Services Framework v1.1・RFC 9116（`security.txt`）
- EU Cyber Resilience Act（CRA: 24 時間 / 72 時間脆弱性報告要件）
