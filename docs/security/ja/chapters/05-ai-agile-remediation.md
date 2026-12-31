---
title: 第5章 AI 駆動の俊敏な脆弱性修正とマシン速度インシデント対応
description: 自動化・高速化された攻撃に対抗する振る舞い検知、FEEL トリアージ決定表、隔離ワークスペースでの AI パッチ生成、SLSA 即時リリース、定期脆弱性診断と再診断手順を定める。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 第5章 AI 駆動の俊敏な脆弱性修正とマシン速度インシデント対応

[[term:agentic-attack]] が偵察から特権奪取までを **{{agentic_killchain_hours}} 時間未満** で完了し得る現在、手作業中心のパッチ運用（数日〜数週間）だけでは十分ではない。本章は、**振る舞い検知 → 自動トリアージ → 隔離ワークスペースでの AI パッチ＋回帰テスト生成 → 4 重の決定的検証ゲート → フィッシング耐性 MFA（Passkey 等）承認 → SLSA Build L3 即時リリース＆[[term:vex]] 発行** を分単位で完結させる防御ループおよび定期脆弱性診断を規定する。

## 5.1 AI 俊敏脆弱性修正ランブック（6 ステップ）

:::steps 脆弱性検知から修正リリース・事後検証までの標準手順
1. **振る舞い検知・アドバイザリ取り込み**: Sigma アラート・OSV / GitHub Security Advisory・ファジングクラッシュを構造化イベント（`CloudEvents` / `SARIF`）として受信し、影響コンポーネントと公開バージョンを自動特定する。
2. **自動トリアージと暫定封じ込め**: 下節の FEEL 決定表（`DT-VULN-TRIAGE`）に従い、積極悪用またはデータ露出が疑われる場合は対象ルートの一時遮断（エッジ WAF レート制限 / Feature Flag オフ）と該当トークンの即時失効を実行する。
3. **隔離フォーク作成と AI パッチ生成**: [[term:isolated-git-workspace]] 上に一時隔離フォークを作成し、TTL {{fork_token_ttl_seconds}} 秒の書き込みトークンのみを与えた修正エージェントが「最小差分パッチ」と「修正前で必ず失敗し修正後で通過する回帰テスト」を生成する。本番設定・秘密鍵・外部ネットワークへのアクセスは与えない。
4. **決定的検証ゲート（4 重自動検査）**: ① 再現 PoC を含む回帰テスト、敵対的ファズ、および手動 QA クリックを排した **完全自動 E2E テスト**（`SEC-CODE-08` に基づくテストファースト HITL/IdP 代替機構を使用）の全通過、② 静的解析・メモリ安全・ターゲットビルド確認、③ 依存関係脆弱性監査および SBOM / CBOM ドリフト検査、④ 構造化文書・XML 等の静的セキュリティ監査。1 つでも失敗した場合は自動的に差し戻し、3 回連続失敗で人間メンテナへエスカレーションする。
5. **人間のフィッシング耐性 MFA 承認**: リリース経路上の Human-in-the-Loop（HITL）を承認境界の 1 点に集約する。差分サマリ・自動 E2E およびテスト結果・互換性影響・CSAF VEX 草案を確認したメンテナがフィッシング耐性 MFA（Passkey / WebAuthn 等）で本流マージとリリースを承認し、承認直後に一時フォークの書き込みトークンを破棄する。
6. **SLSA Build L3 リリース・デプロイ後スモーク検証・通知・ロールバック備え**: 独立 Observer ワークフローで来歴・耐量子リリース署名（付録 B 参照）を付与して配布し、CSAF 2.0 VEX / OpenVEX および必要に応じ EU CRA 報告（{{cra_early_warning_hours}}h / {{cra_vuln_report_hours}}h / {{cra_final_report_days}}d）を公開する。公開直後に **デプロイ後自動合成 E2E スモーク検証** を実行し、公開後 30 分間はエラー率・レイテンシを監視して、スモーク検証失敗または SLO 逸脱時は直前タグのダイジェスト固定成果物へ即時ロールバックする。
:::

## 5.2 脆弱性トリアージ FEEL 決定表（検証可能ルール）

以下の決定表は機械検証ツール（例: `sorane-render --verify-decisions-json`）により、**重複ゼロ・隙間ゼロ・テストケース全件一致** を CI で自動検証する。

```decision-table id=DT-VULN-TRIAGE
title: 脆弱性自動トリアージ・AI 修正ディスパッチ決定表
hit_policy: UNIQUE
inputs: [severity, exploited, data_exposure]
outputs: [response_track]
rules:
  - id: R-EMERG-EXPLOIT
    when: ["\"critical\", \"high\"", "true", "-"]
    then: [p0_contain_ai_patch_24h_cra]
    note: 積極悪用あり -> 即時封じ込め + AI パッチ + EU CRA 24h 早期警戒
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
    then: [p1_ai_patch_24h_cra]
    note: 中低でも積極悪用あり -> 24 時間以内修正 + CRA 報告評価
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
    expected: [p0_contain_ai_patch_24h_cra]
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
    expected: [p1_ai_patch_24h_cra]
  - id: TC-MED-EXPOSURE
    inputs: ["medium", false, true]
    expected: [p2_ai_patch_72h]
  - id: TC-LOW-STD
    inputs: ["low", false, false]
    expected: [p3_scheduled_pr]
```

## 5.3 AI 自動修正ワークフロー（Arazzo 1.0）

```arazzo preview layout=diagram alt="検知から隔離フォーク作成、AI パッチ生成、決定的検証ゲート、Passkey 承認、SLSA L3 リリースおよび VEX 公開までの自動修復ワークフロー図" caption="図 5.1 AI 俊敏脆弱性修正 Arazzo ワークフロー"
arazzo: "1.0.1"
info:
  title: AI Agile Vulnerability Remediation Workflow
  version: "2026.12"
sourceDescriptions:
  - name: secops
    url: https://example.org/openapi/secops.yaml
workflows:
  - workflowId: agile-vuln-remediation
    summary: 検知から検証済み修正パッチ配信までの標準フロー
    steps:
      - stepId: ingestAndTriage
        operationId: secops.classifyAlert
      - stepId: createIsolatedFork
        operationId: secops.forkIsolatedWorkspace
      - stepId: generatePatchAndTest
        operationId: secops.runRemediationAgent
      - stepId: deterministicVerify
        operationId: secops.runStaticFuzzCbomGates
      - stepId: passkeyApproval
        operationId: secops.verifyHumanPasskey
      - stepId: releaseAndVex
        operationId: secops.publishSlsaAndVex
```

## 5.4 自律型プロービング振る舞い検知ルール（Sigma）

正規の HTTP クライアントや CLI を使う攻撃に対してはシグネチャ検知が効かないため、**高頻度バースト・廃止済み API への連続アクセス・短時間での認証エラー急増・異常なリポジトリフォーク作成** の振る舞い指標を監視する。本ルールは特定の CSP に依存せず、Google Cloud Armor / Cloud Logging・Cloudflare Logs・AWS WAF Logs などのエッジ／WAF テレメトリを正規化して適用する。

```sigma preview
title: Automated High-Frequency API Probing and Dead Endpoint Enumeration
id: 7a8b9c0d-1e2f-4a3b-8c4d-5e6f7a8b9c0d
status: stable
level: high
author: Security Architecture Working Group
date: 2026-12-30
tags:
  - attack.discovery
  - attack.credential_access
  - attack.t1595
  - attack.t1110
logsource:
  category: webserver
  product: edge_waf_telemetry
detection:
  selection_burst:
    http_status:
      - 401
      - 403
      - 404
    client_request_rate_1m: ">= 120"
  selection_dead_api:
    endpoint_lifecycle: "deprecated_or_unregistered"
  condition: selection_burst or selection_dead_api
falsepositives:
  - Misconfigured automated monitoring probe or authorized red-team exercise
```

## 5.5 42 分完結インシデント対応シミュレーション

下図は、高頻度プロービング検知から暫定封じ込め・AI 修正パッチ検証・人間 Passkey 承認・[SLSA]{.index} L3 リリース完了までを **42 分** で完了する半期訓練シナリオである。

```incident format=csv layout=diagram table=true lang=ja title="自律型プロービング対応訓練" caption="図 5.2 検知から AI 修正パッチ配信まで 42 分の時系列" alt="検知基盤・隔離フォーク・AI 修正・人間の 4 レーンで、10:00 の異常検知から 10:42 の VEX 公開までの対応順を示す。詳細は図の下の表を参照。"
time,system,phase,summary,certainty,precision,id,evidence
2026-12-28T10:00:00+09:00,検知基盤,検知,Sigma 高頻度 404/401 バーストを検知,確認済み,秒,SIM-01,LOG-01
2026-12-28T10:03:00+09:00,検知基盤,封じ込め,対象トークン失効とエッジ遮断を実行,確認済み,分,SIM-02,EDGE-01
2026-12-28T10:06:00+09:00,隔離フォーク,分析,隔離 Git ワークスペースに一時フォーク生成,確認済み,分,SIM-03,WS-42
2026-12-28T10:18:00+09:00,AI 修正,修正生成,境界チェック修正パッチと回帰テストを push,確認済み,分,SIM-04,GIT-42
2026-12-28T10:29:00+09:00,隔離フォーク,検証,静的解析・ファズ・CBOM 全自動ゲート通過,確認済み,分,SIM-05,CI-991
2026-12-28T10:34:00+09:00,人間,承認,フィッシング耐性 MFA 承認とトークン破棄,確認済み,分,SIM-06,PASS-07
2026-12-28T10:42:00+09:00,検知基盤,復旧,SLSA L3 パッチリリースと CSAF VEX 公開,確認済み,分,SIM-07,REL-12
```

### EU CRA 報告記載事項チェックリスト（積極悪用時）

- **24 時間早期警戒**: 事案 ID、発見日時（UTC）、対象製品・バージョン、積極悪用の根拠（ログ要約）、他組織への波及見込み。
- **72 時間脆弱性通知**: CVE/GHSA ID、CVSS ベクトルとスコア、影響範囲（PURL ベース）、悪用緩和策、パッチ提供状況、CSAF 2.0 VEX リンク。
- **14 日最終報告**: 根本原因分析（CWE 分類）、恒久修正コミット・SLSA 証跡参照、再発防止ゲート（新規 Lint・ファズ・Sigma ルール）。

## 5.6 復旧・修正時間目標（OpenSLO v1）

```openslo preview
apiVersion: openslo/v1
kind: Service
metadata:
  name: vuln-remediation-orchestrator
  displayName: Vulnerability Remediation Pipeline
spec:
  description: AI 支援の検証付き脆弱性修正・リリース・VEX 公開パイプライン
---
apiVersion: openslo/v1
kind: SLI
metadata:
  name: critical-patch-mttr
spec:
  ratioMetric:
    counter: true
    good:
      metricSource:
        type: Prometheus
    total:
      metricSource:
        type: Prometheus
---
apiVersion: openslo/v1
kind: SLO
metadata:
  name: critical-mttr-60m
spec:
  service: vuln-remediation-orchestrator
  indicatorRef: critical-patch-mttr
  budgetingMethod: Occurrences
  timeWindow:
    - duration: 90d
      isRolling: true
  objectives:
    - displayName: Critical 脆弱性の 60 分以内修正パッチ承認準備率 99%
      target: 0.99
```

## 5.7 定期・リリース前脆弱性診断と再診断（DS-221 整合）

静的解析・ファジング・AI 修正ループを補完し、実環境固有の設定不備や認可漏れを検出するため、デジタル庁 **DS-221** に整合した脆弱性診断を実施する。

- **実施契機と対象**: 初回本番リリース前、認証・認可・データ構造を伴う大規模改修時、および年 1 回以上の定期に、Web アプリケーション診断・API 診断・クラウドプラットフォーム診断（重要システムはペネトレーションテスト含む）を実施する。
- **優先度評価と再診断（リテスト）**: 検出された脆弱性は CVSS v3.1/v4.0 および EPSS / 積極悪用状況に基づき是正期限を割り当て、修正完了後に **再診断（リテスト）で解消を確認** してから完了判定・リリースを行う。

```mermaid alt="第三者脆弱性診断からトリアージ、隔離フォークでのAI修正・検証、再診断（リテスト合格）、および積極悪用時のEU CRA 24時間・72時間・14日報告へ連係するクローズドループシーケンス図" caption="図 5.3 脆弱性診断・AI 修正・再診断（DS-221）・EU CRA 報告クローズドループ"
sequenceDiagram
  participant Diag as 脆弱性診断 / CRSA (DS-221)
  participant AI as AI 修正・隔離検証基盤
  participant Human as セキュリティ責任者 (Passkey)
  participant CRA as ENISA SRP / 利用者 (VEX)

  Diag->>AI: 1. 検出報告 (CVSS / EPSS / 再現条件)
  Note over AI: FEEL 決定表で優先度・SLA 自動判定
  AI->>Human: 2. 最小差分パッチ + 回帰 PoC + 4 重検証結果
  Human->>Diag: 3. Passkey 承認・ステージング反映 → 再診断依頼
  Diag-->>Human: 4. 再診断 (リテスト) 合格証跡発行
  Human->>CRA: 5. SLSA L3 リリース + CSAF VEX 公開
  Note over Human,CRA: 積極悪用時は 24h 早期警戒 / 72h 通知 / 14日最終報告
```

## 5.8 第5章 規範要件

:::requirement{id=SEC-REM-01 title="振る舞い指標による異常探索検知" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
検知基盤は静的シグネチャだけでなく、高頻度 401/403/404 バースト、廃止済み API アクセス、異常なフォーク作成を含む振る舞い指標（Sigma ルール）で自律型プロービング活動を監視しなければならない。
:::

:::requirement{id=SEC-REM-02 title="AI 生成パッチの 4 重検証ゲート" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=studio profile=all}
AI 修正エージェントが生成した全パッチは、本流統合前に ① 再現 PoC を含む回帰テスト追加、② 敵対的ファズおよび既存テスト全通過、③ 静的解析・メモリ安全チェック・CBOM ドリフト検査通過、④ フィッシング耐性 MFA（Passkey 等）による人間承認、の 4 関門すべてを必須とする。
:::

:::requirement{id=SEC-REM-03 title="修正エージェントの本番隔離と即時失効" level=MUST status=active basis=POL-LEAST-BLAST since=2026.12 component=studio profile=cloud}
AI 修正エージェントの実行環境には、本番シークレット・リリース署名鍵・デフォルトブランチへの書き込み権限を付与してはならない。承認またはタイムアウト時には一時フォークの書き込みトークンを即時失効しなければならない。
:::

:::requirement{id=SEC-REM-04 title="MTTR および EU CRA 報告期限遵守" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
Critical 脆弱性は検知から {{critical_mttr_minutes}} 分以内、High 脆弱性は {{high_mttr_hours}} 時間以内に修正パッチを準備し、積極悪用が確認された場合は {{cra_early_warning_hours}} 時間以内の早期警戒および {{cra_vuln_report_hours}} 時間以内の詳細報告を発行しなければならない。
:::

:::requirement{id=SEC-REM-05 title="トリアージ決定表の自動検証" level=SHOULD status=active basis=POL-AGILE-DEFENSE since=2026.12 component=governance profile=all}
トリアージおよび修正優先度ルールは FEEL 決定表（`DT-VULN-TRIAGE`）などの実行可能仕様で管理し、CI でルール重複・隙間・テストケース不一致を自動検査することを推奨する。
:::

:::requirement{id=SEC-REM-06 title="定期・リリース前脆弱性診断と再診断の必須化" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=public}
公開システムは初回リリース前・大規模改修時・年 1 回以上の定期に Web アプリケーション／API／プラットフォーム脆弱性診断を実施し、CVSS / EPSS に基づき是正した上で再診断（リテスト）により解消を確認しなければならない。
:::

:::requirement{id=SEC-REM-07 title="デプロイ前完全自動 E2E とデプロイ後合成スモーク検証" level=MUST status=active basis=POL-AGILE-DEFENSE since=2026.12 component=operations profile=cloud}
マシン速度のデプロイおよび脆弱性修正速度を維持するため、通常の昇格および緊急パッチのパイプラインは、手動 QA クリックや対話的な人間ログインに依存しない完全自動のデプロイ前 E2E 検証およびデプロイ後合成スモーク検証を実行しなければならない（HITL・IdP 境界には `SEC-CODE-08` に従うテストファースト代替機構を用いる）。リリース経路上の Human-in-the-Loop 操作は意図されたフィッシング耐性 MFA 承認ゲートに限定し、スモーク検証失敗または公開後 SLO 逸脱時には直前のダイジェスト固定成果物へ即時ロールバックしなければならない。
:::

## 5.9 実装例（Sorane Stack）

:::informative[実装例（非規範）: Sorane Stack の AI 俊敏修正ループ]
Sorane Stack では、`sorane-render --verify-decisions-json` による FEEL 決定表の自動検査、`mikaki` Passkey 承認、および Cloudflare Artifacts / Google Cloud Secure Source Manager 等を差し替え可能な隔離ワークスペース設計により、本章のループを具現化する。
:::
