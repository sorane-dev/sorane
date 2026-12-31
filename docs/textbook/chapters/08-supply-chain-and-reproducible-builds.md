---
title: 第8章 サプライチェーン防衛と再現可能ビルド
description: GitHub Actions 40桁 SHA 固定、OIDC Trusted Publishing、Gitleaks/zizmor/OSV-Scanner/cargo deny ゲート、SLSA Build L3 独立 Observer、CycloneDX SBOM/CBOM、CSAF VEX、再現可能ビルドと耐量子リリース署名検証を解説する。
lang: ja
author: Sorane Security Architecture Working Group
date: "2026-12-31"
status: living
---

# 第8章 サプライチェーン防衛と再現可能ビルド

:::informative[v2.0 改訂予定について]
本章は、第 3 部（サプライチェーンと AI 時代の統治）の一部として章番号・構成を再編したものです。依存汚染の具体手口や組織横断 CI 運用を含む全面書き下しは、v2.0 Batch 3 で公開予定です。
:::

:::lead
アプリケーション本体をメモリ安全言語と厳格なテストで堅牢にしても、**ビルドや配布の途中で改ざんされればすべてが無意味**になります。本章では、ソースコードから依存関係、CI/CD パイプライン、成果物配布、利用者の検証までを一本の検証可能な鎖でつなぐサプライチェーン防衛を学びます。
:::

## 8.1 事故シナリオ：堅牢なアプリが CI から乗っ取られる

ある事業者が、第 5 章の規約に従ってメモリ安全でテスト網羅率の高い CLI ツールを開発しました。しかしリリース後、配布バイナリに不審な通信コードが混入していることが発覚しました。原因はアプリコードではなく CI/CD パイプラインでした。

1. **可変タグの乗っ取り**: ワークフローがサードパーティ Action を `@v4` のように可変タグで参照しており、上流アカウント侵害後に同じタグが差し替えられた。
2. **長寿命シークレットと過剰権限**: `permissions: write-all` のジョブに本番デプロイ用の長期 API キーが登録されており、PR 経由の悪意あるスクリプトから窃取された。
3. **検証手段のない配布**: 配布サイトにチェックサムも来歴証明も署名もなく、利用者は公式ビルドかどうかを検証できなかった。

AI 時代の攻撃者は、堅牢なアプリ本体を正面突破するよりも、**手薄な CI 定義や依存パッケージを狙う**方が効率的であることを知っています。

## 8.2 エンドツーエンドのサプライチェーン信頼モデル

信頼できる配布は、「ビルド担当者を信じる」のではなく、**「誰が・どのコミットから・どの環境で・何を使ってビルドし、改ざんされていないか」を暗号学的に検証できること**で成立します。

```d2 alt="固定コミットとロック依存から静的監査・IaC検査・シークレット検査を通過し、隔離ランナーでの再現可能ビルドを経て、別信頼境界のSLSA L3 Observerが来歴を署名し、さらに耐量子リリース署名とSBOM/CBOM/VEXとともに配布され、利用者が検証するサプライチェーン構成図" caption="図 8.1 SLSA v1.1 Build L3 と独立 Observer によるリリースパイプライン"
direction: right

src: "1. ソース & 依存固定\nロックファイル厳格一致\n40 桁 SHA 固定"
audit: "2. 決定的 CI ゲート\nGitleaks / zizmor\ncargo deny / OSV / IaC"
build: "3. 隔離・再現可能ビルド\nEgress 制限・OIDC 認証\nSHA-256/384 マニフェスト"
obs: "4. 独立 SLSA L3 Observer\nビルド境界外で来歴署名\n(in-toto Provenance)" { shape: cylinder }
sign: "5. 耐量子リリース署名\nSBOM / CBOM / VEX 同梱\n公開鍵ピン留め検証"
verify: "6. 利用者・配備側検証\nハッシュ・来歴・署名を照合\n不一致なら導入拒否"

src -> audit -> build -> obs -> sign -> verify
```

### なぜ「ビルドジョブ自身」ではなく独立 Observer が署名するのか

もしビルドを実行するジョブ自身が「これは正当なビルドです」という来歴（Provenance）に署名できるなら、ビルド中に混入した悪意ある依存スクリプトが署名鍵まで奪って偽の証明を作れてしまいます。**[[term:slsa]] v1.1 Build Level 3** では、来歴生成・署名をビルドジョブの信頼境界外にある**独立 Observer ワークフロー**へ分離することで、改ざん耐性を担保します。

## 8.3 CI/CD ハードニング：Before / After

GitHub Actions を例に、典型的な危険パターンと堅牢化後のパターンを比較します（他 CI/CD 基盤でも、権限最小化・不変ダイジェスト固定・[[term:oidc]]・Egress 制限という原則は同じです）。

:::tabs
:::tab[Before（危険なワークフロー）] active
```yaml title="bad/.github/workflows/release.yml"
name: Release
on:
  push:
    tags: ["v*"]
# ❌ 既定または write-all の過剰権限
permissions: write-all

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      # ❌ 可変タグ参照（タグ差し替えで任意コード実行）
      - uses: actions/checkout@v4
      # ❌ ロック無視・再解決で別バージョンが混入し得る
      - run: npm install
      - run: cargo build --release
      # ❌ 長期保存の静的トークンに依存
      - env:
          PUBLISH_TOKEN: ${{ secrets.LONG_LIVED_NPM_TOKEN }}
        run: npm publish
```
:::
:::tab[After（最小権限・SHA 固定・OIDC）]
```yaml title="good/.github/workflows/release.yml"
name: Release
on:
  push:
    tags: ["v*.*.*"]

# ✅ トップレベルは常に読み取り専用に固定
permissions:
  contents: read

jobs:
  build_and_audit:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      id-token: write # OIDC 短命トークンが必要なジョブのみ付与
    steps:
      # ✅ 40 桁コミット SHA で固定（コメントにバージョン名を併記）
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      # ✅ ロックファイル厳格一致
      - run: npm ci
      - run: cargo build --locked --release
      - run: sha384sum dist/* > SHA384SUMS.txt
```
:::
:::

さらに、組織で CI/CD を運用する際は次の 3 点を原則化します。

- **IaC 静的検査**: Terraform・Kubernetes・Dockerfile の公開ストレージ設定・過剰 IAM 権限・暗号化無効をマージ前に機械的に遮断します。
- **CI ランナー Egress 制限**: ビルド環境の外部通信先をレジストリや署名基盤の許可リストへ限定し、侵害時の情報持ち出しを困難にします。
- **本番データのテスト環境持ち込み禁止**: CI やステージング環境へ本番の個人情報・機密データを複製せず、合成データまたは不可逆匿名化データだけを使います。

## 8.4 CI の決定的検証器：スキャナと例外（Waiver）の統治

サプライチェーン防御を人手の目視に頼らず、**毎回同じ基準で落ちる自動検証ゲート**として組み込みます。

| 検証器（ツール例） | 自動検出するリスク | 運用上の急所 |
| --- | --- | --- |
| **Gitleaks** | コミット履歴・差分内の API キー、秘密鍵、トークン | PR ごと＋定期スキャン。検出時は削除だけでなく**鍵ローテーション**を必須化 |
| **zizmor** | ワークフローの SHA 未固定、過剰権限、スクリプトインジェクション | AI が生成した YAML の抜け穴を機械的に赤くする |
| **OSV-Scanner / `cargo deny`** | 既知 CVE、未許可ライセンス、コア層への強コピーレフト混入 | 依存ロックと組み合わせて判定。ビルド前に遮断 |
| **CBOM / SBOM 生成・検査** | 未登録暗号アルゴリズム、構成部品の把握漏れ | CycloneDX 1.6 形式で成果物と一緒に生成・署名 |
| **期限付き [[term:waiver]]** | 修正不能な上流 CVE への一時例外 | 代替緩和策・承認者・**失効期限**を必須とし、期限超過で自動的に CI 失敗 |

多数のリポジトリを管理する場合は、これらを**組織共通の再利用ワークフロー**（同じく 40 桁 SHA で固定参照）に集約し、設定のばらつきを防ぎます。

## 8.5 成果物の検証：SBOM / CBOM / VEX と耐量子リリース署名

成果物を公開するときは、バイナリ単体ではなく**検証に必要な材料一式**を同梱します。

- **[[term:sbom]]（CycloneDX 1.6 / SPDX）**: 含まれる全ソフトウェア部品の機械可読台帳。
- **[[term:cbom]]**: 使用する暗号アルゴリズム・鍵・プロトコルの台帳（第 6 章と連動）。
- **[[term:vex]]（OASIS CSAF 2.0）**: 部品に既知 CVE が含まれていても「実際には呼び出されない／影響を受けない」ことを機械可読で表明する文書。不要な緊急対応ノイズを劇的に減らせます。
- **チェックサム・SLSA 来歴・耐量子署名（ML-DSA-87 等）**: 公開鍵は配布ページ本文ではなく、独立した信頼済みチャネルでピン留めします。

```sh title="利用者・導入事業者側の成果物検証コマンド例"
# 1. SHA-384 チェックサム検証
sha384sum -c SHA384SUMS.txt

# 2. SLSA Build Provenance と CycloneDX 1.6 SBOM/CBOM の検証
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --signer-workflow example-org/app/.github/workflows/release.yml
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --predicate-type https://cyclonedx.org/bom

# 3. 事前にピン留めした公開鍵による耐量子リリース署名検証
node scripts/release-pqc-sign.mjs verify \
  --in SHA384SUMS.txt \
  --sig SHA384SUMS.txt.pqc.sig.json \
  --pubkey-file "$TRUSTED_SIGNER_JWK"
```

:::informative[基礎補足: 再現可能ビルド・OIDC・SBOM と VEX]
- **再現可能ビルド（Reproducible Builds）**: 同じソースコードとロック済み依存から誰がビルドしても、バイト単位で同一の成果物（同じ SHA-256 ハッシュ）が得られる性質です。パスの埋め込みや現在時刻の混入を排除することで、ビルド環境が改ざんされていないかを独立検証できます。
- **[[term:oidc]] Trusted Publishing**: 長期間使える秘密鍵を CI に保存する代わりに、CI 実行時に発行される短命な身分証明書（ID トークン）をパッケージレジストリが検証し、そのリポジトリの特定ワークフローからの公開だけを許可する仕組みです。
- **[[term:sbom]] と [[term:vex]]**: SBOM が「何が入っているか（成分表）」、VEX が「その成分の脆弱性がこの製品では実際に悪用可能か（影響有無の診断書）」です。両方あることで、過検知による運用疲弊を防げます。
:::

## 8.6 事業者向け設計レビュー・受入チェックリスト

- [ ] 全サードパーティ Action / 再利用ワークフローが **40 桁コミット SHA で固定**され、トップレベル権限が `contents: read` に絞られているか。
- [ ] 長期公開シークレットを廃し、可能な限り **[[term:oidc]] Trusted Publishing** と短命トークンへ移行しているか。
- [ ] `cargo build --locked` / `npm ci` に加え、**Gitleaks / zizmor / OSV-Scanner（`cargo deny`）/ IaC 検査**が PR の必須ゲートになっているか。
- [ ] リリース成果物に **[[term:slsa]] v1.1 Build L3 来歴・[[term:sbom]]・[[term:cbom]]・必要に応じた [[term:vex]]** と耐量子署名が同梱され、導入手順に検証コマンドが含まれているか。
- [ ] CI・ステージング環境に本番の個人情報や機密データが持ち込まれておらず、例外（[[term:waiver]]）に必ず失効期限があるか。

:::informative[設計演習 8.1：CI パイプラインの「単一信頼点」を洗い出す]
自組織で最も重要なリポジトリのリリースワークフローを開き、次の 3 つを確認してください。(1) 可変タグ（`@v4` や `@main`）で参照されている外部 Action は何個ありますか？ (2) もし依存パッケージの `build.rs` や `postinstall` に悪意あるコードが紛れ込んだ場合、リリース署名鍵や本番デプロイ権限へ到達できてしまいますか？ (3) 昨日リリースされた成果物に対して、どのコミットの誰の実行から作られたかを **暗号学的に検証** できますか？
:::

## 8.7 規範リファレンス

- [`SORANE-SEC-GL` 第7章 サプライチェーン保全]({{sec_gl_url}})
- [`SORANE-CODE` 第8章 CI/CD ハードニング・セキュリティスキャナ・サプライチェーン実践]({{code_url}})
