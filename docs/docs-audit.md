# `sorane-dev/docs` 棚卸し・移行監査

- **監査基準日**: 2026-12-30（2026-12-29 初回監査を最新化）
- **比較対象**:
  - `docs` `HEAD` (`sorane` branch): `730059b5`（`#636` マージ済み）
  - `upstream/main` (`ibisjp/ibis-office`): `b500bf0f`（2026-12-25 / `version.txt 0.8.14`）
- **関連文書**: [横断アーキテクチャ設計書](architecture.md) / [ADR-0001](adr/0001-ecosystem-boundaries-and-docs-separation.md) / [ADR-0002](adr/0002-phase1b-gov-and-trust-migration.md)

---

## 1. 現行の crates.io 依存ドリフト（Phase 1A 進捗・残課題）

| リポジトリ | 依存先 | 現行指定 | 最新 crates.io | 状態・備考 |
| --- | --- | --- | --- | --- |
| `pdf` | `sorane-trust` | `0.2.0` | `0.2.1` | `0.2.0` 追従済み（`pdf#3` / `v0.2.0`） |
| `xml` | `sorane-trust` | `0.2.0` | `0.2.1` | `0.2.0` 追従・`TrustListPool` 統合済み（`xml#44` / `v1.3.0`） |
| `xml` | `sorane-pdf` | `0.2.0` | `0.2.0` | 整合済み（`xml#44` / `v1.3.0`） |
| `docs` (`ibis-formats`) | `sorane-xml` | `1.2.0` | `1.3.0` | `1.2.0` 追従済み（`#636`）→ **`1.3.0` 追従で `sorane-trust 0.2.x` 統一へ** |
| `docs` (`ibis-formats`, `ibis-office-shell`) | `sorane-mark` | `1.1.0` | `1.1.0`（`v1.2.0` 準備済み） | crates.io 最新に整合済み（`#636`） |
| `docs` (`ibis-formats`) | `sorane-typeset` | `1.2.0`（optional） | `1.3.0` | `1.2.0` 追従済み（`#636`）→ `1.3.0` 追従予定 |
| `docs` (`ibis-formats`, 他) | `sorane-trust` | 直接未使用（推移的 `0.1.0`） | `0.2.1` | `sorane-xml 1.3.0` 追従後に `0.2.x` へ一本化・`sorane-pki` / `c2pa_inspect` 統合 |
| `docs` (`ibis-formats`, 他) | `sorane-pdf` | **未使用** | `0.2.0` | `pdfa_validation` / `pdf_redaction` 等と重複 |
| `docs` (`sorane-send-adapter`) | `send-{client,crypto,types}` | git rev `a1a28fcdc` 固定 | `v0.1.0` 準備中 | 定期的な追従・crates.io 化検討 |
| `mikaki` | `@sorane/{cli,core,okf}` | `0.9.1`（`#399`） | `1.0.0` | PR `#401` で `1.0.0` へ更新（`#399` へのリベース対応） |

---

## 2. `upstream/main` 差分ファイル数上位クレート（backport cost の集中箇所）

| クレート | 変更ファイル数 | upstream 所在 | 方針 |
| --- | ---: | --- | --- |
| `ibis-formats` | 488 | あり（`src/` 直下に 110+ 追加ファイル） | コアは触らず、重複追加分を Layer 0/1 へ移管して薄くする |
| `ibis-office-shell` | 227 | あり | 拡張フックのみに最小化 |
| `ibis-ooxml` | 105 | あり | **触らない（Upstream-Owned）** |
| `ibis-doc-service` | 96 | あり | 登録フック最小化 |
| `ibis-office-app` | 75 | あり | 登録フック最小化 |
| `ibis-doc-model` | 70 | あり | **触らない（Upstream-Owned）** |
| `ibis-office-xlsx` / `docx` / `pptx` | 61 / 40 / 30 | あり | **触らない（Upstream-Owned）** |
| `ibis-pdf` / `ibis-office-pdf` | 41 / 13 | あり | **触らない（Upstream-Owned）** |
| `ibis-lawtext` | 36 | なし | 別表参照（CLA 付き・保留/検討） |
| `ibis-mcp` | 33 | あり | 最小差分維持（本体は `sorane mcp` へ） |
| `sorane-identity` / `sorane-workspace` / `sorane-pki` | 31 / 29 / 21 | なし | 別表参照 |
| `ibis-vc` | 8 | あり | **触らない（Upstream-Owned）** |

---

## 3. `upstream/main` からはみ出している 27 クレート

| クレート | LOC | 著作権・CLA | 優先度 | 移行先・扱い |
| --- | ---: | --- | --- | --- |
| `sorane-pki` | 10,525 | AGPL（非 X.509 モジュール `age_crypto.rs` / `openpgp_certificate.rs` / `attestation.rs` / `keys.rs` は `masanork` 単独、`ibis inc.`/CLA ヘッダなし） | **P1** | X.509/CAdES/TSL 重複は `sorane-trust v0.2.1+` で置換。非 X.509 検査（`openpgp_*`, `age_crypto`, `attestation`, `keys`）は `sorane-dev/trust` の workspace/feature へ統合（[ADR-0002](adr/0002-phase1b-gov-and-trust-migration.md)） |
| `ibis-c2pa-web` | 379 | AGPL | **P1** | `sorane-trust v0.2.1+` の C2PA/COSE へ集約検討 |
| `sorane-egov-filing` | 5,543 | AGPL（`ibis inc.`/CLA ヘッダなし・単独領域確認済み） | **P1** | `sorane-dev/xml` workspace の `crates/sorane-gov` へ移管（`ibis-ooxml` 依存は `miniz_oxide` 等へ置換、重複 XMLDSig 署名は `sorane-xml` に統一。[ADR-0002](adr/0002-phase1b-gov-and-trust-migration.md)） |
| `sorane-etax` | 1,826 | AGPL（`ibis inc.`/CLA ヘッダなし・単独領域確認済み） | **P1** | 同上（`crates/sorane-gov`） |
| `sorane-egov-law` | 435 | AGPL（`Copyright (c) masanork` 確認済み） | **P1** | 同上（`crates/sorane-gov`） |
| `sorane-identity` | 5,064 | AGPL（`ibis inc. and masanork` CLA） | **P2** | コピー禁止。`mikaki/crates/identity` + `sorane-trust` 側を正本として仕様ベースで統合し、`docs` は消費側へ |
| `sorane-vc` | 2,494 | AGPL（`ibis inc. and masanork` CLA） | **P2** | コピー禁止。`ibis-vc` 本体は触らず、`mikaki` / `sorane-trust` 側の共通層と整理 |
| `ibis-lawtext` + `ibis-law-viewer` | 9,391 + 32 | AGPL（`ibis inc. and masanork` CLA） | **P2** | コピー禁止。AI ネイティブ法令執筆の需要次第で `sorane-dev/xml` 内に `sorane-law` を clean-room 実装するか判断 |
| `sorane-workspace` | 27,095 | AGPL（`ibis inc.`） | **Keep** | `docs`（GPUI Office）固有シェルとして維持（空音本体は `sorane studio`） |
| `sorane-pocket` | 2,981 | AGPL | **Keep** | 特殊端末（M5Stack Cardputer Zero）向け実験 UI として `docs` 側で維持 |
| `sorane-github` | 1,956 | AGPL（`ibis inc. and masanork`） | **Keep** | 必要に応じ `sorane studio` 側へ仕様ベースで整理 |
| `sorane-http` | 188 | AGPL（`masanork`） | **Keep/Slim** | 薄いトランスポート補助として維持（コアは Sans-IO） |
| `sorane-format-kit` | 271 | AGPL（`masanork`） | **Keep/Slim** | `docs` 内アダプタ補助として維持 |
| `sorane-send-adapter` | 229 | AGPL | **Keep** | `sorane-dev/send` と `docs` を繋ぐ正規の薄いアダプタ |
| `ibis-{asr,asr-web,codec-web,heic-web,ml-models,ocr,ocr-web,spelling-web,test-support,vba-access,vba-web,wgpu-viewport}` | — | AGPL | **Keep/Upstream** | Office / メディア / VBA 領域。`ibisOffice` へ upstream PR するか `docs` 拡張として維持 |

---

## 4. `crates/ibis-formats/src/` の追加ファイル監査

### A. 既存 `sorane` スタックと重複・未徹底のモジュール（移行・薄化対象）

| ファイル | LOC | 現行 `sorane_*` 参照数 | 優先度 | 移行先・対応 |
| --- | ---: | ---: | --- | --- |
| `c2pa_inspect.rs` | 1,086 | 0 | **P1** | `sorane-trust v0.2` の C2PA/COSE へ寄せ、重い `c2pa 0.92.2` 依存を削減検討 |
| `xml_signature.rs` | 1,026 | 8 | **P1** | `sorane-xml v1.2` + `sorane-trust v0.2` へ統一 |
| `xmldsig.rs` | 715 | 10 | **P1** | `sorane-xml v1.2` へ統一（`egov-filing` / `etax` 署名とも共通化） |
| `gov_trust_anchors.rs` | 218 | 5 | **P1** | `sorane-trust` の `jp-trust-anchors` へ統一 |
| `pki.rs` | 193 | 3 | **P1** | `sorane-trust v0.2` の薄い変換へ縮退 |
| `xml.rs` | 158 | 0 | **P1** | `sorane-xml v1.2` 呼び出しへ置換 |
| `pdfa_validation.rs` | 168 | 0 | **P1** | `sorane-pdf` へ移管 |
| `pdf_redaction.rs` | 432 | 0 | **P1** | `sorane-pdf` へ移管 |
| `epub.rs` | 1,368 | 0 | **P2** | `sorane-typeset v1.2` の EPUB 3.3 出力へ寄せ、読込・Office 変換部のみ残す |
| `okf.rs`（+ `okf/`） | 243 | 0 | **P2** | `sorane-okfc` / `sites` の OKF 仕様と整合・共有 |
| `egov.rs` | 579 | 16 | **P2** | `sorane-xml` / `sorane-gov` からの薄い `ibis-doc-model` 変換へ縮退 |
| `etax.rs` | 487 | 4 | **P2** | 同上 |
| `typeset.rs` | 686 | 13 | **P2** | `sorane-typeset v1.2` 追従で薄化 |
| `landxml.rs` | 538 | 7 | **P2** | `sorane-xml` 側の IR 変換へ統一 |
| `myna_xml.rs` | 524 | 2 | **P2** | 同上 |
| `jpo_xml.rs` | 347 | 2 | **P2** | 同上 |
| `scholarly_xml.rs` | 300 | 2 | **P2** | 同上 |

### B. ガバナンス / AI ガードレール系（**Deferred: 追って判断**）

以下計 **13,391 LOC**（14 ファイル）は、当面移行対象外とする。`ibisOffice` 本体へ取り込まれる場合はなおさら触らない。

| ファイル | LOC |
| --- | ---: |
| `classification_stamp.rs` | 1,774 |
| `sensitivity.rs` | 1,723 |
| `tabular_anonymize.rs` | 1,693 |
| `foi_workflow.rs` | 1,265 |
| `sanitize.rs` | 1,233 |
| `classification_taxonomy.rs` | 1,094 |
| `verifier_batch.rs` | 1,017 |
| `content_dlp.rs` | 991 |
| `delivery_preflight.rs` | 908 |
| `egov_preflight.rs` | 643 |
| `static_triage.rs` | 461 |
| `sanitization_text.rs` | 286 |
| `ai_disclosure.rs` | 232 |
| `agent_skill.rs` | 71 |

※ `egov_preflight.rs`（643 LOC）のみ、`crates/sorane-gov` 切り出し時に XML/申請ドメイン側で合わせて扱うかを個別判断する。

---

## 5. 「触らない」リスト（Upstream-Owned / `ibis-office v0.8.14`）

今後の backport cost を最小化するため、以下クレート群はコア `sorane` 側での全面置換や大規模改造を行わない。

- `ibis-pdf`（23,357 LOC） / `ibis-office-pdf`
- `ibis-vc`（8,318 LOC）
- `ibis-ooxml` / `ibis-calc` / `ibis-m-lang` / `ibis-doc-model`
- `ibis-odf` / `ibis-jtd` / `ibis-vsdx` / `ibis-xdw` / `ibis-xdw-read` / `ibis-xps` / `ibis-ofd`
- `ibis-vba` / `ibis-vba-abi` / `ibis-vba-runtime`
- `ibis-office-{app,base,com,docx,macros,pptx,render,shell,shellext,updater,vsdx,xlsx}`
- `ibis-formats` の upstream 由来コア部分
