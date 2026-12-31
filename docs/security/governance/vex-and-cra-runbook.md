# CSAF 2.0 / OpenVEX 公開 & EU CRA 24h/72h/14d 報告ランブック（`DLV-19`）

- **準拠要件**: `SORANE-SEC-GL` `SEC-REM-04`（MTTR・EU CRA 報告期限）・`SEC-SC-05`（SBOM/CBOM/VEX 連携）・`SEC-STD-02`
- **分類**: `TLP:CLEAR`
- **テンプレート**: [csaf-vex-template.json](templates/csaf-vex-template.json) / [openvex-template.json](templates/openvex-template.json)

---

## 1. 標準対応フロー（検知 → VEX 公開 → トラストアンカー記録）

1. **トリアージ（`DT-VULN-TRIAGE`）**: [05-ai-agile-remediation.md](../chapters/05-ai-agile-remediation.md) の決定表（CI 自動検証済み）で優先度・SLA を判定する。
2. **暫定封じ込め**: 積極悪用または情報露出の疑いがある場合、WAF / Feature Flag で対象ルートを遮断し、該当トークンを即時失効させる。
3. **隔離フォーク修正と 4 重検証**: 隔離ワークスペース（`TTL <= 1800s`）で修正パッチを生成し、静的解析・ファズ・`cargo-deny`・CBOM/AI BOM 検証を通過させる。
4. **人間承認・SLSA L3 + PQC リリース**: Passkey（AAL3）承認で統合し、`reusable-slsa-pqc-release.yml` 経由で `SHA384SUMS.txt`・SLSA Build L3 Provenance・`ML-DSA-87` + `SLH-DSA` 二重署名を付与して公開する。
5. **CSAF 2.0 VEX / OpenVEX 発行**: `templates/` を複製して PURL・CVSS・`product_status`（`fixed` / `not_affected` / `under_investigation` / `known_affected`）を記載し、リリース添付および `sorane-dev/sorane` へ公開する。
6. **トラストアンカー照合記録**: 署名検証結果・公開キー指紋・タイムスタンプを WORM 監査ログ（`sorane.audit.event.v1`）へ記録する。

---

## 2. EU CRA 法定報告タイムライン（積極悪用・重大脆弱性時）

| 期限 | フェーズ | 必須記載事項（非 PII） | 責任者 |
| --- | --- | --- | --- |
| **24 時間以内** | **早期警戒（Early Warning）** | 事案 ID、発見日時（UTC）、対象製品/バージョン（PURL）、積極悪用の根拠要約、他組織への波及見込み | Security Arch WG Lead |
| **72 時間以内** | **脆弱性通知（Vulnerability Notification）** | CVE/GHSA ID、CVSS ベクトル/スコア、影響範囲（PURL）、暫定緩和策、パッチ提供状況、CSAF 2.0 / OpenVEX URL | Security Arch WG Lead + Repo Owner |
| **14 日以内** | **最終報告（Final Report）** | 根本原因分析（CWE 分類）、恒久修正コミット・SLSA Build L3 証跡参照、再発防止ゲート（新規 Lint・ファズ・Sigma ルール） | Security Arch WG Lead |

---

## 3. 公開前チェックリスト

- [ ] `csaf_version == "2.0"` かつ `document.category == "csaf_vex"` を満たしていること。
- [ ] OpenVEX の `@context` が `"https://openvex.dev/ns/v0.2.0"` を参照し、全ステートメントに PURL と正当化理由（`not_affected` 時）があること。
- [ ] 公開文書に PII・秘密鍵・未修正の悪用可能詳細（ゼロデイ再現コード）を含まないこと。
- [ ] 修正済みリリースの `release-pqc-sign.mjs verify` および `slsa-verifier` 検証記録を保全していること。
