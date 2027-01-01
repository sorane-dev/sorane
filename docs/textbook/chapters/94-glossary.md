---
title: 付録 E 用語・攻撃手法クイックリファレンス
description: 本書全体で登場する全 106 語の主要技術用語・攻撃手法・標準規格を 6 カテゴリ別に整理した巻末クイックリファレンス。PDF / EPUB 読者でも本文を読みながら即座に参照できる。
lang: ja
author: Sorane Security Architecture Working Group
date: "2027-01-01"
status: published
---

# 付録 E 用語・攻撃手法クイックリファレンス

:::lead
本付録は、本書全体で登場する主要技術用語・攻撃手法・標準規格（全 106 語）を **6 つのカテゴリ** に分けて整理した巻末クイックリファレンスです。HTML 版では本文中の用語リンクから参照できますが、PDF / EPUB で通読される場合や勉強会での辞書引きにも活用してください。
:::

## E.1 攻撃手法・脆弱性

| 用語 | 解説 |
| --- | --- |
| **Confused Deputy** | 混乱した代理人問題: 権限を持つ中間サービスが、検証不足やトークン丸投げによって本来許可されない操作を代理実行してしまう脆弱性 |
| **CSRF** | Cross-Site Request Forgery: 利用者のブラウザに付随する Cookie を悪用し、別サイトから意図しない状態変更リクエストを送信させる攻撃 |
| **Denial of Wallet (EDoS)** | Economic Denial of Sustainability: 従量課金クラウドや高価な LLM / 変換 API を大量呼び出しして事業者の課金枠を枯渇させ、経済的にサービス停止へ追い込む攻撃 |
| **DNS リバインディング** | 検証時の DNS 応答は公開 IP を返し、実接続時の短い TTL 後の再解決で内部 IP（127.0.0.1 等）へすり替えて SSRF を成立させる手口 |
| **IDOR** | Insecure Direct Object Reference: オブジェクト識別子の差し替えだけで他者や他テナントのデータへ不正アクセスできる脆弱性 |
| **Mass Assignment** | クライアントから受け取った JSON を検証・許可リスト化せずに ORM モデルへ丸ごと代入し、role 等の内部属性を書き換えられる脆弱性 |
| **ReDoS** | Regular Expression Denial of Service: バックトラック型正規表現の指数時間評価を突いて CPU を枯渇させるサービス妨害攻撃 |
| **SQL インジェクション** | SQLi: 入力値を文字列結合してクエリを組み立てることで、データとして扱うべき値が SQL 命令として解釈される脆弱性 |
| **SSRF** | Server-Side Request Forgery: サーバに任意の URL へリクエストを送らせ、内部ネットワークやクラウドメタデータ API へ不正到達させる脆弱性 |
| **TOCTOU** | Time-of-Check to Time-of-Use: 権限や状態の確認時点と実際の利用時点の隙間を突いて制約をすり抜ける競合状態の脆弱性 |
| **XSS** | Cross-Site Scripting: 信頼できない入力が HTML/JS としてブラウザに解釈され、任意スクリプトが実行される脆弱性 |
| **タイポスクワッティング** | 正規パッケージ名に酷似した名前で悪意ある依存関係を公開し、誤入力や AI のハルシネーション（実在しないパッケージ名提案）を突いて混入させる攻撃 |
| **ツールポイズニング** | 外部 MCP ツールの説明文（description）や更新後の定義（Rug Pull）に隠し命令を仕込み、AI エージェントの振る舞いや情報持ち出しを操る攻撃 |
| **プロンプトインジェクション** | 外部データ内に紛れ込ませた指示文によって AI エージェントの本来の目的や制約を乗っ取る攻撃 |
| **権限昇格** | 本来付与されていないロール・操作・他テナント権限を、検証漏れや不適切なトークン転送を通じて獲得する攻撃 |
| **自律型 AI 攻撃基盤** | LLM マルチエージェントが偵察から侵入・横展開・窃取までをマシン速度で連鎖実行する攻撃形態 |

## E.2 認証・セッション・トークン・認可

| 用語 | 解説 |
| --- | --- |
| **AuthZEN** | OpenID Foundation が策定する PDP/PEP 間認可プロトコル |
| **Bearer トークン** | 提示した者（Bearer）なら誰でも行使できる認証・認可トークン。漏えい時の再利用を防ぐため短寿命化・最小権限化・DPoP 等による送信者制限が必要 |
| **BFF** | Backend for Frontend: SPA の代わりにサーバ側で OAuth トークンを保持・更新し、ブラウザには HttpOnly/Secure/SameSite Cookie のみを渡す構成 |
| **Break-Glass** | 緊急時専用の分離特権口座。物理セキュリティキーの分割保管・利用時即時アラート・24時間以内の事後監査と鍵ローテーションを必須とする |
| **Cookie セキュリティ属性** | HttpOnly（JS からの読取禁止）・Secure（HTTPS 限定）・SameSite（クロスサイト送信制御）・__Host- プレフィックスによるセッション保護 |
| **Device Posture** | アクセス時に端末のディスク暗号化・OSパッチ・EDR稼働・管理端末登録等を検証するゼロトラスト統制（DS-210） |
| **DPoP** | Demonstrating Proof of Possession (RFC 9449): クライアント秘密鍵による署名で OAuth 2.0 トークンを送信者制限するアプリケーション層方式 |
| **IAL / AAL / FAL** | DS-511/DS-512 および NIST SP 800-63-4 が定義する身元確認（IAL）・当人認証（AAL）・フェデレーション（FAL）の 3 保証レベル |
| **JWT** | JSON Web Token (RFC 7519): 署名または暗号化されたクレーム集合。JWS のペイロードは Base64URL 符号化にすぎず秘密情報の格納には不適 |
| **mTLS** | 相互 TLS（Mutual TLS / RFC 8705）: サーバだけでなくクライアント証明書でも身元を相互検証し、通信とトークンを証明書に束縛する方式 |
| **OAuth 2.0 / 2.1** | API アクセス権限を安全に委譲するための認可フレームワーク。認証プロトコルである OIDC と混同しないことが重要 |
| **OIDC** | OpenID Connect: OAuth 2.0 上に構築された標準認証・フェデレーションプロトコル。CI/CD では短命 ID トークンによるシークレットレス認証にも使われる |
| **PDP / PEP** | Policy Decision Point（認可判断を行う決定点）と Policy Enforcement Point（実際の通信・操作を遮断する執行点）を分離する認可アーキテクチャ |
| **PKCE** | Proof Key for Code Exchange (RFC 7636): 認可コード横取り攻撃を防ぐチャレンジ・レスポンス検証。OAuth 2.1 では全クライアントで必須 |
| **RBAC / ABAC / ReBAC** | ロール基盤（RBAC）・属性基盤（ABAC）・関係グラフ基盤（ReBAC）の代表的な認可モデル |
| **Token Exchange** | OAuth 2.0 Token Exchange (RFC 8693): 上流で受けたトークンを下流サービス専用の最小スコープ・狭 aud・短寿命トークンへ交換する仕組み |
| **ZSP / JIT** | Zero Standing Privileges / Just-in-Time: 平時の常時特権をゼロにし、承認済みの時間限定セッションのみ特権を付与する運用方式 |

## E.3 Web・API・実装・検証工学

| 用語 | 解説 |
| --- | --- |
| **CDR** | Content Disarm & Reconstruction: 危険要素の静的除去と安全な再構築 |
| **CORS** | Cross-Origin Resource Sharing: 同一生成元ポリシー（SOP）の例外を応答ヘッダで制御する仕組み。認可の代替にはならない |
| **Sans-IO** | 外部 I/O・時刻・乱数をコア内部に持たず呼び出し側から注入する設計 |
| **SRI** | Subresource Integrity: スクリプトやスタイルシートの SHA-384 等のハッシュを検証し、改ざん済み資産の実行をブラウザで拒否する仕組み |
| **Strict-CSP** | unsafe-inline / unsafe-eval を排した厳格な Content-Security-Policy 配信方式 |
| **Trusted Types** | innerHTML 等の危険な DOM シンクへの生文字列代入をブラウザ層で禁止し、検証済み型のみを通す防御機構 |
| **スモークテスト（Smoke Test）** | 配備直後に主要機能・認証拒否などの最低限の健全性を自動確認し、異常時は即座にロールバックを判断する検証 |
| **ファジング（Fuzzing）** | ランダムまたは変異させた不正・極端・深ネスト入力を大量に投入し、クラッシュ・パニック・メモリ枯渇を自動発見する動的検証手法 |
| **プロパティベーステスト** | 手書きの少数例ではなく、不変条件（プロパティ）を定義して数百〜数千の自動生成入力で反例を探索する検証手法 |
| **依存性注入（DI）** | Dependency Injection: 認証器・時計・外部 I/O などの依存先をインターフェース越しに外部から注入し、本番バイパスゼロと決定的テストを両立する設計 |
| **冪等性（Idempotency）** | 同じ操作・同じ Idempotency-Key で再送されても結果状態が一度実行した場合と変わらず、二重決済や重複起票を防ぐ性質 |
| **同一生成元ポリシー（SOP）** | Same-Origin Policy: スキーム・ホスト・ポートが異なるサイト間でのデータ読み取りや DOM 操作をブラウザが遮断する基盤モデル |
| **回帰テスト（Regression Test）** | 一度発見されたバグや脆弱性を「修正前で失敗・修正後で通過」する自動テストとして固定し、再発を恒久的に防ぐテスト |
| **契約テスト** | API やイベントの入出力を JSON Schema / OpenAPI 等の機械可読契約に照らして自動検証し、互換性破壊や意図しない項目漏えいを防ぐ手法 |
| **検証器ループ（Verifier Loop）** | 規約・型システム・自動テスト・ファジング・静的解析などの決定的検証器によって AI の確率的生成結果を答え合わせし、自動修正・収束させる開発閉ループ |

## E.4 クラウド・データライフサイクル・ガバナンス

| 用語 | 解説 |
| --- | --- |
| **ADR** | Architecture Decision Record: 設計上の重要な判断・選択肢・トレードオフ・決定理由を短い文書で記録しリポジトリに残す手法 |
| **ASM / CSPM** | Attack Surface Management（外部公開面の自動発見）と Cloud Security Posture Management（クラウド構成ミスの常時検知） |
| **Cloud KMS / HSM** | 鍵生成・ローテーション・監査・暗号学的消去を担うマネージド鍵管理・ハードウェアセキュリティモジュール（例: Google Cloud KMS/HSM、AWS KMS） |
| **Confidential Computing** | AMD SEV-SNP / Intel TDX 等のハードウェア TEE でメモリ上の使用中データを暗号化し、リモートアテステーションで実行環境の真正性を検証する技術 |
| **CRSA** | 常時リスク診断・対処（DS-211）: ASM・CSPM 等によりシステム・クラウド構成のリスクを継続的に診断・是正する枠組み |
| **Egress 制御** | システムやビルドランナーからの外向き通信を許可リストへ限定し、情報持ち出し・C2 通信・不正ダウンロードを遮断するネットワーク統制 |
| **IaC** | Infrastructure as Code: ネットワーク・IAM・ストレージ構成をコード化し、ポリシー検査とレビューの対象にする手法 |
| **ISMAP** | 政府情報システムのためのセキュリティ評価制度（Information system Security Management and Assessment Program） |
| **Owner Vault** | WebAuthn PRF 等の端末内鍵から派生した鍵でクライアント側暗号化する個人保管庫方式 |
| **RLS** | Row-Level Security: DB エンジン層で行単位のアクセス制御を強制する機能。アプリ層の WHERE 漏れに対する多層防御になる |
| **Secret Manager** | API キーや DB 資格情報を平文ファイルやコード外で暗号化保管し、監査ログ・動的発行・自動ローテーションを提供する基盤 |
| **SPIFFE / SPIRE** | クラウドやコンテナを跨いでワークロードに暗号学的な身元識別子と短命証明書を自動発行する標準仕様 |
| **TLP 2.0** | Traffic Light Protocol 2.0: FIRST が定める情報共有範囲の 4 色ラベル体系（CLEAR / GREEN / AMBER / RED） |
| **Waiver（期限付き例外承認）** | 直ちに解消できない脆弱性や廃止予定暗号に対し、代替策・承認者・失効期限を明記して一時許可する例外管理記録 |
| **Workload Identity** | 静的アクセスキーを使わず、実行基盤が発行する短命の身元証明（OIDC / SPIFFE 等）でワークロードを認証・認可する方式 |
| **データ最小化** | Data Minimization: 目的達成に必要な最小限のデータのみを収集・処理・保持し不要になり次第直ちに消去する原則 |
| **多層防御** | 単一の防御策が破られても被害が致命化しないよう、設計・実装・境界・運用の複数層に独立した統制を重ねる原則 |
| **暗号学的消去** | Crypto-Shredding: 暗号化済みデータの復号鍵（DEK）を安全に破棄することでバックアップを含め復元不能にする消去手法 |
| **責任分界（Shared Responsibility）** | クラウド事業者・開発事業者・発注者の間で、誰がどの層のセキュリティ統制と証跡に責任を持つかを明文化した合意 |

## E.5 暗号設計・暗号アジリティー・耐量子暗号（PQC）

| 用語 | 解説 |
| --- | --- |
| **AEAD** | Authenticated Encryption with Associated Data: 暗号化と改ざん検出（認証タグ）を不可分に提供する現代暗号方式（AES-256-GCM / ChaCha20-Poly1305 等） |
| **CBOM** | Cryptography Bill of Materials: 暗号アルゴリズム・鍵・プロトコルを管理する CycloneDX 台帳 |
| **CSPRNG** | 暗号論的擬似乱数生成器: 次の出力を予測できない安全な乱数源。トークン・Nonce・鍵生成では Math.random() 等を絶対に使わない |
| **HNDL** | Harvest Now, Decrypt Later: 現在傍受・保存した暗号文を将来の量子計算機で解読する脅威 |
| **KDF** | Key Derivation Function: パスワードや共有秘密から暗号用途に安全な鍵を導出する関数（パスワード向けは Argon2id、鍵拡張は HKDF） |
| **KEM** | Key Encapsulation Mechanism: 公開鍵暗号を用いて共通鍵（共有秘密）を安全にカプセル化・共有する仕組み |
| **LOTL** | List of Trusted Lists: eIDAS における加盟国トラストリストの親ルートリスト |
| **PQC** | Post-Quantum Cryptography: 量子計算機の攻撃に耐性を持つ耐量子計算機暗号 (FIPS 203/204/205) |
| **TNFL** | Trust Now, Forge Later: 将来の量子計算機による署名偽造を見越した長期検証リスク |
| **X-Wing** | ML-KEM-768 と X25519 と SHA3-256 を結合したハイブリッド耐量子 KEM |
| **エンベロープ暗号** | データを DEK（データ暗号化鍵）で暗号化し、その DEK を KMS/HSM 内の KEK（鍵暗号化鍵）でラップして管理する方式 |
| **ブラインドインデックス** | 暗号化済みカラムに対する完全一致検索を可能にするため、秘密鍵付き HMAC 等で生成する決定的検索タグ。バージョン・鍵 ID 管理とデュアルルックアップで暗号アジリティーを確保する |

## E.6 サプライチェーン・AI 統治・本番運用

| 用語 | 解説 |
| --- | --- |
| **A2A** | Agent2Agent Protocol: 異なる AI エージェント間で Agent Card や認証スキーマを介して安全にタスク連携するプロトコル |
| **AI BOM** | ML-BOM: モデル・評価データセット・評価指標・既知制約を機械可読で記録する台帳 |
| **CISA BOD 26-04** | Binding Operational Directive 26-04 (Prioritizing Security Updates Based on Risk): 外部公開・KEV・攻撃自動化・技術的影響の 4 軸で 3 日＋フォレンジックトリアージ／14 日／60 日／次回更改へ振り分けるリスクベース指令 |
| **CVSS** | Common Vulnerability Scoring System: 脆弱性の理論上の技術的深刻度を 0.0〜10.0 で表す共通評価指標。悪用実績や資産の外部露出は単独では反映されない |
| **EPSS** | Exploit Prediction Scoring System: 今後 30 日以内に特定の CVE が現実の攻撃で悪用される確率を予測する FIRST のスコアリングモデル |
| **FEEL 決定表** | Friendly Enough Expression Language に基づく意思決定テーブル。ルールの重複・隙間・テストケース一致を機械的に形式検証できる |
| **HITL** | Human-in-the-Loop: 本番リリース・権限昇格・重大判断など不可逆な操作の前に、フィッシング耐性認証を備えた人間承認を必須とする統制 |
| **in-toto Provenance** | 誰が・どのコミットから・どのワークフローと依存関係を使って成果物を生成したかを暗号学的に署名・検証するための来歴フォーマット |
| **KEV** | Known Exploited Vulnerabilities: 米 CISA が管理する、実際のサイバー攻撃で悪用が確認された脆弱性カタログ |
| **Kill Switch** | 侵害や暴走を検知した瞬間に、特定テナント・ルート・API 鍵・エージェントを数秒で安全に遮断できるよう設計段階から仕込む緊急停止機構 |
| **Kill-on-Anomaly** | エージェントの異常反復・規定外パス到達・未許可外部送信を検知した瞬間に、短命トークンと実行セッションを自動失効・遮断する統制 |
| **MCP** | Model Context Protocol: AI エージェントが外部ツールやデータソースへ構造化スキーマ経由で安全にアクセスするための標準プロトコル |
| **PSIRT** | Product Security Incident Response Team: 自社製品の脆弱性受付（security.txt 等）・影響評価・修正・VEX 公表・対外連絡を担う体制 |
| **RAG** | Retrieval-Augmented Generation（検索拡張生成）: 外部知識ベースから検索した文書チャンクを LLM のプロンプトに与えて応答させる構成 |
| **RPO / RTO** | 目標復旧時点（RPO: 許容できる最大データ損失期間）と目標復旧時間（RTO: 停止から復旧までに許容する最大時間） |
| **SBOM** | Software Bill of Materials: ソフトウェア構成部品の機械可読台帳 (CycloneDX 1.6 / SPDX) |
| **Security FinOps** | クラウド・AI トークン・ログ・KMS・CI 等のセキュリティ運用コストを可視化・最適化し、過剰課金による統制形骸化や課金枯渇攻撃を防ぎながら安全性を継続運用する実践 |
| **Sigma** | SIEM 製品に依存せず YAML で振る舞い検知ルールを記述・Git 管理・テストできる汎用ログ検知フォーマット |
| **SLSA** | Supply-chain Levels for Software Artifacts (v1.1): ビルド来歴と成果物完全性の基準 |
| **SSVC** | Stakeholder-Specific Vulnerability Categorization: 悪用状況・自動化・技術的影響・事業影響の決定木で脆弱性対応の優先順位を決めるリスクベース手法 |
| **VEX** | Vulnerability Exploitability eXchange: 脆弱性の実際の影響有無を機械可読で示す文書 |
| **WORM** | Write Once, Read Many: 一度書き込んだ監査ログや証跡を保持期間中は管理者でも上書き・削除できない改ざん防止保存方式（Object Lock 等） |
| **ZDR** | Zero Data Retention: 外部 AI API 等において送信データ・プロンプトを学習や長期保存に使わせない契約・技術統制 |
| **フォレンジックトリアージ** | 外部公開かつ既知悪用の高リスク脆弱性に対し、パッチ適用と並行して対象特定・揮発性証拠保全・侵害有無の初動調査を行う手順 |
| **不変バックアップ** | ランサムウェアや本番管理者侵害から隔離された別アカウント・別鍵・上書き削除禁止（WORM）の復旧用バックアップ |
| **再現可能ビルド** | 同じソースコード・ロック済み依存・ビルド環境から誰がビルドしてもビット単位で同一の成果物（同一ハッシュ）が得られる性質 |
| **隔離 Git ワークスペース基盤** | 短命トークンと自動失効を備えた隔離 Git フォーク実行環境（例: Google Cloud Secure Source Manager、Cloudflare Artifacts、一時 Git worktree） |

:::{note} 本用語集の使い方
最初から全語句を暗記する必要はありません。各章の本文で気になる言葉や攻撃手法に出会ったときだけ、章内の「基礎補足／攻撃の仕組み」コラムと本付録を行き来して理解を深めてください。
:::
