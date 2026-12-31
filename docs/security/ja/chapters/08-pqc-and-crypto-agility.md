---
title: 第8章 暗号アジリティーと耐量子移行原則
description: 暗号危殆化に迅速対応するための暗号抽象化・鍵用途分離・ゼロダウンタイムローテーション・緊急切替訓練・CBOM 3段階サンセット運用と規範要件を定める。具体的な現行アルゴリズムとパラメータ値は付録 B に集約する。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第8章 暗号アジリティーと耐量子移行原則

:::lead
暗号の危殆化は量子計算機（CRQC）の出現だけでなく、古典暗号の新たな数学的進展や計算資源・AI 解析の加速によっても起こり得る。本章では **原則・アーキテクチャ・運用手順** を規定する。具体的な推奨アルゴリズム・鍵長・TLS バージョン・サンセット期限および代表 CBOM / CDDL / X.509 サンプルは **付録 B（技術パラメータシート）** に集約している。
:::

## 8.1 暗号アジリティーの目的と脅威の二類型（HNDL / TNFL）

- **[[term:hndl]]（機密性・鍵交換）**: [HNDL]{.index} では現在傍受・保存された暗号文が将来の量子計算機で復号される。過去へ遡って暗号化をやり直すことはできないため、鍵交換（KEM）および長期保管データ暗号化を最優先でハイブリッド耐量子方式へ移行する。
- **[[term:tnfl]]（真正性・署名）**: [TNFL]{.index} では署名偽造が量子計算機出現時点でのみ成立する。長期署名（CAdES / PAdES / XAdES B-LTA）のタイムスタンプ更新・鍵ローテーション・多数学基盤バックアップを組み合わせて段階移行する。

## 8.2 暗号アジリティーの 4 大設計原則

アルゴリズム名や鍵長をアプリケーションコードから切り離し、外部プロファイル（付録 B）と抽象プロバイダ層を経由して運用することで、危殆化時にも業務ロジックを改変せず迅速に切替可能な構造を維持する。

```d2 alt="業務アプリから統一暗号プロバイダ抽象層を介し、付録Bの外部プロファイル定義でハイブリッド鍵交換や多数学基盤署名プロファイルを切り替え、さらに署名整合性検証とPKI信頼検証を分離する暗号アジリティー構成図" caption="図 8.1 暗号アジリティー抽象アーキテクチャ（原則と実装プロファイルの分離）"
direction: right

app: "業務アプリ / プロトコル層\nアルゴリズム名・OID 非参照\nプロファイル ID のみ指定"
provider: "統一暗号プロバイダ抽象層\n鍵用途固定・ダウングレード拒否\n古典単独との併存ラップ禁止"
prof: "付録 B 外部プロファイル\n現行 / 次世代アルゴリズム選定\nサンセット期限・強度基準" { shape: cylinder }

suite: "暗号実行モジュール\nハイブリッド耐量子 KEM\n多数学基盤署名・AEAD"
sig_int: "署名整合性検証\n暗号学的検証結果のみ返却\n(型レベル分離)"
pki_trust: "PKI 信頼検証\n証明書パス・失効状態\n公的 CA / LOTL 照合"

app -> provider: "プロファイル ID 呼出"
prof -> provider: "設定・プロファイル注入"
provider -> suite: "暗号演算委譲"
suite -> sig_int: "真正性・完全性"
suite -> pki_trust: "信頼アンカー検証"
```

1. **暗号抽象化レイヤーとハードコード禁止**: 業務コード・プロトコル定義から具体的なアルゴリズム名・鍵長・OID を直接参照せず、プロファイル識別子（例: `pqc-hybrid-2026`）と統一プロバイダ抽象（ライブラリ / [[term:cloud-kms]] ラッパー）を経由して呼び出す。これにより、アルゴリズム危殆化時のコード改修箇所を最小化する。
2. **ハイブリッド優先・ダウングレード拒否・併存ラップ禁止**: エンベロープや通信プロトコルではアルゴリズム識別子を明示的に固定し、未知・非推奨アルゴリズムへの暗黙フォールバック（ダウングレード）を拒否する。同一エンベロープ内でコンテンツ暗号化鍵（CEK）を「ハイブリッド耐量子 KEM」と「古典単独 KEM」の双方で併存ラップしてはならない（弱い古典側だけを解読されることで HNDL 耐性が失われるため）。
3. **多数学基盤（Algorithmic Diversity）とプロトコル分離**: 単一の数学的仮定が破られた場合に備え、異なる数学基盤（例: 格子暗号とハッシュベース署名、異なる内部構造の共通鍵 AEAD）へワイヤフォーマットを変更せずに切り替えられる構造を維持する。
4. **署名整合性検証と PKI 信頼検証の分離**: 暗号学的な署名検証結果と、証明書パス・失効状態・トラストアンカー検証結果を型・API レベルで分離する。公的 CA および EU [[term:lotl]]/TSL 等のトラストアンカー更新時は、公式フィンガープリント照合・ダイジェスト整合検証・変更開示を実施する。

## 8.3 鍵ライフサイクル・ローテーション・緊急切替訓練

鍵の生成から現行運用、ゼロダウンタイムの移行併用、3 段階サンセットによる計画的廃止、および暗号学的廃棄までのライフサイクルと緊急切替訓練の連動を下図に示す。

```d2 alt="鍵の生成・用途固定から現行運用、新旧併存のゼロダウンタイムローテーション、CBOM連動の3段階サンセット（警告・新規遮断・実行拒否）と暗号学的廃棄へ進み、緊急切替訓練が切替時間を検証する鍵ライフサイクル図" caption="図 8.2 鍵ライフサイクル・ゼロダウンタイムローテーション＆3 段階サンセット"
direction: right

k1: "1. 生成・用途固定\nHSM / KMS 内部生成\n用途分離 (暗号/署名/ラップ)"
k2: "2. 現行プロファイル運用\nCBOM 台帳登録済\n単一現行鍵で新規生成"
k3: "3. ゼロダウンタイム移行\n新規生成＝新鍵のみ\n検証側＝新旧デュアル受入"
k4: "4. 3 段階サンセット & 廃棄\n①警告 → ②CI 新規遮断\n③実行拒否・鍵破棄証跡"

cbom: "CycloneDX 1.6 CBOM\nCI ドリフトゲート監視\n移行期限 (target-date)" { shape: cylinder }
drill: "緊急切替訓練\nCrypto-Agility Drill\n再署名・再暗号化時間を実測"

k1 -> k2 -> k3 -> k4
cbom -> k2: "資産可視化"
cbom -> k4: "段階 1〜3 強制"
drill -> k3: "半期・年次検証"
```

| 統制項目 | 設計・運用原則 |
| --- | --- |
| **鍵用途分離** | 暗号化鍵・署名鍵・認証鍵・鍵ラップ鍵を混用せず、鍵ごとに用途（`key_ops` / `KeyUsage`）を固定する。 |
| **ゼロダウンタイム・ローテーション** | 新旧プロファイルの移行期間中は、**新規生成は新鍵・新プロファイルのみ**としつつ、検証側は新旧双方を受け入れるデュアル検証ウィンドウを設ける。 |
| **緊急切替訓練（Crypto-Agility Drill）** | 特定アルゴリズムの危殆化を想定し、プロファイル切替・再署名・再暗号化（または鍵ラップ更新）の所要時間を年次・半期訓練で実測・検証する。 |

## 8.4 暗号資産管理（CBOM）と 3 段階サンセット運用

全リポジトリで CycloneDX 1.6 [[term:cbom]] をソース管理し、CI ドリフトゲートで未登録暗号の利用を遮断する。廃止予定アルゴリズムは **3 段階** で計画的に排除する。

1. **段階 1（警告・棚卸し）**: CBOM 上で `target-migration-date` を設定し、利用箇所と依存関係を可視化して警告を出力する。
2. **段階 2（新規利用遮断）**: CI ゲートで対象アルゴリズムの新規コード・新規鍵生成をブロックし、例外は期限付き Waiver で管理する。
3. **段階 3（実行時拒否）**: 付録 B に定めるサンセット期限の到来時点で、設定プロファイル切替により実行時の利用・受入を拒否する。

```chart alt="2026 年から 2035 年までの暗号アジリティー・国際規制マイルストーンのガントチャート" caption="図 8.3 暗号アジリティーおよび国際移行マイルストーン（2026–2035）"
type: gantt
title: 暗号アジリティー・国際規制マイルストーン
tasks:
  - name: "EU CRA 報告稼働 → CE 適用"
    start: "2026-09-11"
    end: "2027-12-11"
    category: "Regulation"
    progress: 0.35
  - name: "CBOM 棚卸し・検証"
    start: "2026-12-01"
    end: "2028-12-31"
    category: "Inventory"
    progress: 0.60
  - name: "ハイブリッド KEM 移行完了"
    start: "2026-12-01"
    end: "2031-12-31"
    category: "KEM (HNDL)"
    progress: 0.45
  - name: "耐量子署名移行完了"
    start: "2027-01-01"
    end: "2035-12-31"
    category: "Signature"
    progress: 0.25
```

```adr
title: "ADR-SEC-PQC-01: 暗号アジリティー 5 原則（アルゴリズム選定は付録 B 参照）"
status: accepted
date: "2026-12-30"
decisions:
  - id: D1
    decision: Hybrid-First & No-Downgrade
    rationale: "鍵交換には付録 B のハイブリッド耐量子 KEM を既定とし、HNDL 安全性を損なう古典単独 KEM との同一エンベロープ併存ラップを禁止する。"
  - id: D2
    decision: 多数学基盤バックアップ (Algorithmic Diversity)
    rationale: "異なる数学的基盤のバックアップ署名および複数構造の共通鍵 AEAD へ切替可能な構成を維持する。"
  - id: D3
    decision: 暗号抽象化とプロファイル切替
    rationale: "業務コードへのアルゴリズム名ハードコードを禁止し、プロファイル識別子の切替のみで移行可能にする。"
  - id: D4
    decision: CBOM-as-Code 3 段階サンセット
    rationale: "全リポジトリで CycloneDX 1.6 CBOM を管理し、未登録暗号を CI ドリフトゲートで阻止する。"
  - id: D5
    decision: 整合性検証と PKI 信頼検証の分離
    rationale: "署名整合性検証と PKI 信頼検証を分離し、トラストアンカー更新時に公式フィンガープリント照合を実施する。"
```

## 8.5 第8章 規範要件

:::requirement{id=SEC-PQC-01 title="ハイブリッド耐量子鍵交換の既定化と併存ラップ禁止" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
新規に設計・構築する機密データ暗号化および鍵交換は、付録 B に定めるハイブリッド耐量子 KEM を既定とし、HNDL 耐性を損なう古典単独 KEM とハイブリッド KEM の同一エンベロープ併存ラップを禁止しなければならない。
:::

:::requirement{id=SEC-PQC-02 title="アルゴリズム識別子固定とダウングレード拒否" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=core profile=all}
署名・検証および鍵交換プロトコルはアルゴリズム識別子を明示的に固定し、未知または非推奨アルゴリズムへの暗黙フォールバック（ダウングレード攻撃）を拒否しなければならない。
:::

:::requirement{id=SEC-PQC-03 title="多数学基盤バックアップ署名の切替能力維持" level=SHOULD status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
長期信頼が必要な電子署名およびリリース署名基盤は、主力耐量子署名とは異なる数学的基盤の保守的バックアップ（付録 B 参照）への切替手順を維持することを推奨する。
:::

:::requirement{id=SEC-PQC-04 title="CBOM 自動管理と CI ドリフト検知ゲート強制" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=ci-cd profile=all}
暗号資産を扱う全リポジトリは CycloneDX 1.6 [[term:cbom]] をソース管理し、CI のドリフト検知ゲートで未登録の暗号アルゴリズム利用・新規暗号ソースファイル追加をブロックしなければならない。
:::

:::requirement{id=SEC-PQC-05 title="署名整合性と PKI 信頼検証の分離およびトラストアンカー検証" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=trust profile=all}
電子署名検証器は、暗号学的署名整合性チェックと PKI 証明書パス・失効検証を分離して報告し、バンドル済みトラストアンカー（公的 CA・EU [[term:lotl]]/TSL 等）の更新時に公式フィンガープリント照合とダイジェスト検証を実施しなければならない。
:::

:::requirement{id=SEC-PQC-06 title="古典単独暗号の 3 段階サンセット期限追跡" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=governance profile=all}
移行対象の古典単独暗号は CBOM 上に `target-migration-date`（付録 B の期限を参照）を設定し、警告→新規利用 CI 遮断→期限到来時の実行拒否の 3 段階で廃止を追跡しなければならない。
:::

:::requirement{id=SEC-PQC-07 title="暗号抽象化レイヤーとアルゴリズム名ハードコード禁止" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=core profile=all}
業務ロジックへの具体的な暗号アルゴリズム名・鍵長・OID のハードコードを禁止する。暗号機能はプロファイル識別子および暗号抽象化レイヤー（[[term:cloud-kms]] ラッパー等）経由で呼び出すことを必須とする。
:::

:::requirement{id=SEC-PQC-08 title="鍵用途分離・ゼロダウンタイムローテーション・緊急切替訓練" level=MUST status=active basis=POL-CRYPTO-AGILITY since=2026.12 component=crypto profile=all}
暗号鍵は用途ごとに分離し、移行期間中のデュアル検証ウィンドウによるゼロダウンタイムローテーションを実装しなければならない。また暗号危殆化を想定した緊急プロファイル切替訓練を定期実施し、所要時間を記録すること。
:::

## 8.6 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack の暗号アジリティー実装]
- `soraneSend` が `X-Wing` / `ML-KEM-1024` / `ML-DSA-87` / `SLH-DSA` / `Camellia-256-GCM` PoC と 6,700 行超の CBOM ドリフト検査（`checkCbomSourceCoverage`）を先行運用している。
- `sorane-trust` が `SignatureCheck` / `SignerTrust` 分離と `TrustListPool`（日本公的 CA / EU LOTL→TSL）を実装し、`sorane-mark` が X.509 PQC OID 検査を提供する。
:::
