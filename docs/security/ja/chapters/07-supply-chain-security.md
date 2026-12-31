---
title: 第7章 ソフトウェアサプライチェーン保全（Supply Chain Security）
description: SLSA v1.1 Build L3、独立 Observer 署名、再現可能ビルド、IaC/CI 統制、CycloneDX 1.6 SBOM、CSAF 2.0 VEX、OSV、Viewer Attestation を定める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第7章 ソフトウェアサプライチェーン保全（Supply Chain Security）

自律型攻撃が CI/CD ワークフロー、パッケージレジストリ、バックアップ連携などのサプライチェーン経路を狙う現状を踏まえ、**ソースコード → 依存関係 → ビルド環境 → 成果物配布 → ランタイムロード** の全区間で暗号学的に検証可能な完全性を確立する。

## 7.1 SLSA v1.1 Build Level 3 リリースワークフロー DAG

「ビルドジョブの信頼境界外にある独立 Observer ワークフロー（`slsa-attester`）による [[term:slsa]] Provenance 署名」を標準手順とする。ビルドジョブ自体が侵害されても、Observer ワークフローの署名鍵および来歴記録は改ざんされない。Google Cloud Build / Binary Authorization、GitHub Actions + Sigstore 等、各 CI/CD 基盤で同等の分離を満たせば適合とする。

```github-actions preview layout=diagram alt="SHA ピン留め・静的監査・再現可能ビルド・SBOM/CBOM 生成・独立 SLSA L3 署名・耐量子リリース署名の DAG 構成図" caption="図 7.1 標準リリースパイプライン DAG（GitHub Actions 実装例）"
name: SLSA L3 Release Pipeline
on:
  push:
    tags: ["v*.*.*"]
permissions:
  contents: read
jobs:
  audit_and_deny:
    runs-on: ubuntu-latest
    steps:
      - run: cargo deny check
      - run: npm run bom:check
  reproducible_build:
    runs-on: ubuntu-latest
    needs: [audit_and_deny]
    steps:
      - run: cargo build --locked --release
      - run: sha256sum dist/* > SHA256SUMS.txt
      - run: sha384sum dist/* > SHA384SUMS.txt
  slsa_observer_attest:
    runs-on: ubuntu-latest
    needs: [reproducible_build]
    steps:
      - run: echo "Isolated slsa-framework/actions Build L3 provenance"
  pqc_release_sign:
    runs-on: ubuntu-latest
    needs: [slsa_observer_attest]
    steps:
      - run: node scripts/release-pqc-sign.mjs sign --in SHA384SUMS.txt
  publish_release:
    runs-on: ubuntu-latest
    needs: [pqc_release_sign]
    steps:
      - run: echo "Publish verified archives, SBOM, CBOM, VEX, and attestations"
```

## 7.2 ビルド来歴（SLSA v1.1 / in-toto Statement v1）

ビルドメタデータ（`invocationId`・`startedOn`・`finishedOn`）を必須とし、後日の監査・インシデント調査時にどのコミットからどの時刻に生成された成果物かを一意に追跡する。

```slsa preview
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {
      "name": "app-cli-linux-x86_64.tar.gz",
      "digest": {
        "sha256": "a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0"
      }
    }
  ],
  "predicateType": "https://slsa.dev/provenance/v1",
  "predicate": {
    "buildDefinition": {
      "buildType": "https://actions.github.io/buildtypes/workflow/v1",
      "resolvedDependencies": [
        {
          "uri": "git+https://github.com/example-org/app@refs/tags/v2026.12.0",
          "digest": { "gitCommit": "2061bdc000000000000000000000000000000000" }
        }
      ]
    },
    "runDetails": {
      "builder": {
        "id": "https://github.com/slsa-framework/github-actions-builder"
      },
      "metadata": {
        "invocationId": "https://github.com/example-org/app/actions/runs/20261230001",
        "startedOn": "2026-12-30T01:00:00Z",
        "finishedOn": "2026-12-30T01:08:42Z"
      }
    }
  }
}
```

### 利用者による成果物検証コマンド群

```sh title="リリースアーカイブ・来歴・ML-DSA-87 署名検証手順（例）"
# 1. SHA-384 チェックサム検証
sha384sum -c SHA384SUMS.txt

# 2. SLSA Build Provenance および CycloneDX 1.6 SBOM/CBOM 検証
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --signer-workflow example-org/app/.github/workflows/release.yml
gh attestation verify app-cli-linux-x86_64.tar.gz \
  --repo example-org/app \
  --predicate-type https://cyclonedx.org/bom

# 3. 独立認証済み公開鍵による ML-DSA-87 リリース署名検証
node scripts/release-pqc-sign.mjs verify \
  --in SHA384SUMS.txt \
  --sig SHA384SUMS.txt.pqc.sig.json \
  --pubkey-file "$TRUSTED_SIGNER_JWK"
```

## 7.3 依存関係・ライセンス境界・Viewer Attestation 統制

| 統制領域 | 強制手段 | 検証コマンド / 仕組み |
| --- | --- | --- |
| CI プラグイン改ざん防止 | 全サードパーティ Action / ビルドステップを 40 桁コミット SHA またはイメージダイジェストで固定 | CI ポリシー検査 + Dependabot / Renovate |
| 依存関係ロック | `Cargo.lock` / `package-lock.json` 等の厳格一致 | `cargo build --locked` / `npm ci` |
| 脆弱性・ライセンス監査 | 既知 CVE 遮断・許可ライセンス一覧・強いコピーレフトのコア層への逆流防止 | `cargo deny check` + OSV 照合 |
| 再現可能ビルド | パスマッピング除去・決定論的タイムスタンプ | ホストパス漏えい検査 + `SHA256SUMS.txt` |
| Viewer 真正性検証 | SHA-384 SRI + Ed25519 / ML-DSA マニフェスト署名 | 事前ハンドオフ検証ゲート |
| リリース署名 | 安定タグで ML-DSA-87 公開鍵ピン留め必須（不一致時は公開阻止） | `SHA384SUMS.txt.pqc.sig.json` |

### 7.3.1 CI/CD ランナー隔離・IaC 静的検査・テストデータ統制（DS-202 整合）

デジタル庁 **DS-202** に整合し、CI/CD パイプラインそのものの侵害・誤構成・データ漏えいを防止する。

- **IaC 静的セキュリティ検査**: Terraform・Kubernetes・Dockerfile 等の IaC はマージ前に自動ポリシー検査（公開ストレージ、過剰 IAM 権限、暗号化無効の遮断）を通過させる。
- **CI ランナー Egress 制限**: ビルド・デプロイランナーからの外部送信はパッケージレジストリ・署名サービス等の許可リスト先へ限定し、侵害時の情報持ち出し経路を断つ。
- **本番個人情報のテスト環境持ち込み禁止**: 開発・テスト・CI 環境へ本番の個人情報や機密データを複製してはならず、合成データまたは不可逆匿名化データのみを利用する。

:::informative[複数リポジトリ運用における CI 再利用と署名鍵集約]
多数のリポジトリを運用する場合、静的解析・秘密検知・依存/ライセンス監査・[[term:slsa]] 来歴・耐量子リリース署名の各パイプラインは **組織共通の再利用ワークフロー**（40 桁コミット SHA で固定参照）として集約し、設定ドリフトと保守負荷を抑えることを推奨する。また耐量子リリース署名鍵はリポジトリごとに個別発行して管理を分散させるのではなく、**組織単位または層（コア／サービス）単位の限定された署名鍵** を隔離環境/HSM で保管し、検証用公開鍵を固定配布する運用によって、利用者の検証容易性と鍵保管安全性を両立できる。
:::

## 7.4 脆弱性情報流通（OSV 1.6.0 & OASIS CSAF 2.0 VEX）

依存ライブラリの脆弱性が報告された場合でも、脆弱関数が実行経路に存在しない構成を機械可読な [[term:vex]]（CSAF 2.0 / OpenVEX）として迅速に配布し、利用者の不要な緊急対応負荷と誤検知を抑制する。下図は、ビルド来歴・SBOM/CBOM 配布から利用者検証、および `security.txt`・OSV・CSAF VEX を通じた脆弱性情報流通のエンドツーエンド循環を示す。

```d2 alt="隔離CIビルドで成果物・SLSA L3来歴・SBOM・CBOM・耐量子署名を生成し、利用者がオフライン検証すると同時に、security.txt受付からOSV・CSAF VEX配信へ循環するサプライチェーン保全図" caption="図 7.2 サプライチェーン来歴検証 & 脆弱性情報流通（OSV / CSAF VEX）循環図"
direction: right

ci: "1. 隔離 CI 再現ビルド\nSHA ピン・IaC 検査\nEgress 許可リスト"
attest: "2. 独立 Observer 署名\nSLSA L3 Provenance\nSBOM / CBOM / 耐量子署名" { shape: cylinder }
verify: "3. 利用者オフライン検証\nチェックサム・SLSA 照合\n公開鍵ピン留め確認"
vex: "4. 脆弱性受付 & VEX 公開\nsecurity.txt・OSV 1.6\nCSAF 2.0 VEX 配信"

ci -> attest: "ビルド証跡"
attest -> verify: "検証付導入"
verify -> vex: "報告・照会"
vex -> ci: "修正起動"
```

### OSV 1.6.0 脆弱性アドバイザリ例

```osv preview
{
  "schema_version": "1.6.0",
  "id": "GHSA-2026-secstd-example",
  "modified": "2026-12-28T00:00:00Z",
  "published": "2026-12-27T00:00:00Z",
  "summary": "Synthetic bounded recursion example in optional decoder",
  "aliases": ["CVE-2026-99901"],
  "severity": [
    { "type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H" }
  ],
  "affected": [
    {
      "package": {
        "ecosystem": "crates.io",
        "name": "example-decoder",
        "purl": "pkg:cargo/example-decoder"
      },
      "ranges": [
        { "type": "SEMVER", "events": [{ "introduced": "0.1.0" }, { "fixed": "0.3.1" }] }
      ]
    }
  ]
}
```

### OASIS CSAF 2.0 VEX アドバイザリ例

```csaf preview
{
  "document": {
    "category": "csaf_vex",
    "csaf_version": "2.0",
    "title": "依存クレート影響評価 (合成例)",
    "publisher": { "category": "vendor", "name": "Example Security Team" },
    "tracking": {
      "id": "SEC-SA-2026-EX01",
      "status": "final",
      "version": "1",
      "current_release_date": "2026-12-28T00:00:00Z"
    }
  },
  "product_tree": {
    "full_product_names": [
      { "product_id": "XML-PARSER-130", "name": "example-xml-parser 1.3.0" }
    ]
  },
  "vulnerabilities": [
    {
      "cve": "CVE-2026-99901",
      "product_status": { "known_not_affected": ["XML-PARSER-130"] },
      "flags": [
        { "label": "vulnerable_code_not_in_execute_path", "product_ids": ["XML-PARSER-130"] }
      ]
    }
  ]
}
```

## 7.5 脆弱性受付窓口（RFC 9116 `security.txt`）

すべての公開ドメインは、HTTPS 配下 `/.well-known/security.txt` に有効期限・正規 URL・連絡先を備えた RFC 9116 ファイルを配信する。

```security-txt preview
Contact: https://github.com/example-org/app/security/advisories/new
Contact: mailto:security@example.org
Canonical: https://example.org/.well-known/security.txt
Policy: https://example.org/security/
Preferred-Languages: ja, en
Expires: 2027-12-31T23:59:59Z
```

## 7.6 第7章 規範要件

:::requirement{id=SEC-SC-01 title="SLSA v1.1 Build L3 独立来歴署名" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=release}
全安定リリース（`v*.*.*`）はエフェメラルランナー上でビルドし、ビルドジョブの信頼境界外にある独立 Observer ワークフローで生成した [[term:slsa]] v1.1 Build Level 3 来歴証跡を添付しなければならない。
:::

:::requirement{id=SEC-SC-02 title="耐量子リリース署名検証" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=release}
安定リリースのチェックサムマニフェストは、リポジトリ外で独立認証された公開鍵で検証可能な耐量子署名（現行推奨プロファイルは付録 B 参照）を伴わなければならず、検証不一致時は公開ジョブを自動停止しなければならない。
:::

:::requirement{id=SEC-SC-03 title="CI 依存の 40 桁 SHA 固定と最小権限" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=ci-cd profile=all}
CI/CD パイプライン内の全サードパーティ Action・コンテナ・スクリプトは 40 桁コミット SHA または SHA-256 ダイジェストで固定し、ワークフローおよびジョブ単位の権限を最小権限（既定読み取り専用）へ制限しなければならない。
:::

:::requirement{id=SEC-SC-04 title="ロックビルドとライセンス境界遮断" level=MUST status=active basis=POL-MEMORY-SAFE since=2026.12 component=core profile=all}
CI ビルドはロックファイル完全一致（`--locked` / `npm ci` 等）を強制し、自動監査ツールにより既知脆弱性・非互換ライセンス・隔離対象ライセンス（例: 強いコピーレフト）のコア層への混入を遮断しなければならない。
:::

:::requirement{id=SEC-SC-05 title="SBOM/CBOM 添付と 72 時間 VEX 発行" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=ci-cd profile=release}
全リリース成果物は CycloneDX 1.6 [[term:sbom]] と [[term:cbom]] の attestation を伴い、重大な依存脆弱性の通知から {{cra_vuln_report_hours}} 時間以内に影響評価を含む CSAF 2.0 [[term:vex]] または OpenVEX を公開しなければならない。
:::

:::requirement{id=SEC-SC-06 title="Viewer 真正性と SRI 事前検証ゲート" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=viewer profile=web}
配信される公文書ビューアおよび WASM バンドルは、Subresource Integrity（SRI）属性および署名付きマニフェスト（強度は付録 B 参照）を伴い、配布前の自動真正性検証ゲートを通過しなければならない。
:::

:::requirement{id=SEC-SC-07 title="IaC 静的検査・CI Egress 制限・本番 PII 持ち込み禁止" level=MUST status=active basis=POL-DATA-MINIMIZATION since=2026.12 component=ci-cd profile=all}
IaC 構成変更はマージ前に静的セキュリティ検査を実施し、CI ランナーの外部通信は必要な許可リスト先へ制限しなければならない。また開発・テスト・CI 環境への本番個人情報および機密データの複製持ち込みを禁止する。
:::

## 7.7 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack のサプライチェーン統制]
- `soraneSend` の独立 Observer 署名・ML-DSA-87 リリース署名をスタック標準として横展開中。
- Layer 0–2（`MIT OR Apache-2.0`）と下流 `sorane-dev/docs`（`AGPL-3.0-only`）の一方向依存を `cargo deny check` で強制している。
- `sorane verify-viewer` によりビューア WASM バンドルの真正性・SRI を事前検証する。
:::
