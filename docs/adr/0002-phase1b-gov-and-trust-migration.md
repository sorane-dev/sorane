# ADR-0002: Phase 1B 移管設計（`crates/sorane-gov` と `sorane-trust` 統合、`docs` 薄いアダプタ化）

- **ステータス**: Accepted（設計確定・実装準備）
- **決定日**: 2026-12-30
- **対象リポジトリ**: `sorane-dev/xml`, `sorane-dev/trust`, `sorane-dev/pdf`, `sorane-dev/docs`
- **関連文書**: [横断アーキテクチャ設計書](../architecture.md), [ADR-0001](0001-ecosystem-boundaries-and-docs-separation.md), [`docs` 棚卸し・移行監査](../docs-audit.md)

---

## 1. 背景（Context）

Phase 1A により `sorane-trust 0.2.1` / `sorane-pdf 0.2.0` / `sorane-xml 1.3.0` / `sorane-typeset 1.3.0` が揃い、コア層の相互整合が完了した。次に、`docs`（`AGPL-3.0-only`）内にはみ出している純粋な空音ドメイン機能のうち、**`ibis inc.` / CLA ヘッダが含まれない `masanork` 単独領域**をコアスタック（`MIT OR Apache-2.0`・clean-room・`#![forbid(unsafe_code)]`・Sans-IO・Wasm 対応）へ移管する。

2026-12-30 の著作権ヘッダ確認結果:
- `sorane-egov-filing`（5,543 LOC）・`sorane-etax`（1,826 LOC）・`sorane-egov-law`（435 LOC）：`ibis inc.` / CLA ヘッダなし（`sorane-egov-law` は `Copyright (c) masanork` 明記）。
- `sorane-pki`（10,525 LOC）の非 X.509 モジュール（`age_crypto.rs`, `openpgp_certificate.rs`, `attestation.rs`, `keys.rs`）：`ibis inc.` / CLA ヘッダなし（`masanork` 単独）。

---

## 2. 決定事項（Decision）

### 2.1 `sorane-dev/xml` ワークスペースに `crates/sorane-gov` を新設

`sorane-dev/xml` は既に Cargo workspace（`members = ["crates/sorane-xml"]`, `resolver = "3"`）構成であるため、新リポジトリを作らず `crates/sorane-gov` を追加する。

- **収容対象（計 ~7,800 LOC）**:
  - `sorane-egov-filing`: e-Gov 電子申請 API v2（Sans-IO クライアント・OAuth2 PKCE）、手続きカタログ、`DataRoot` ZIP パッケージャ、動的フォーム IR（`skeleton_form`）、XSD 上書き抽出、preflight、および分野別モジュール（`cals`, `jpo`, `moj`, `pmda`）。
  - `sorane-etax`: e-Tax（`.xtx`）エンベロープ生成、eLTAX（`.eltax`）補助、控除証明書 XML 解析、申告書バリデーション（`deduction`, `eltax`, `forms`, `validate`, `xtx`）。
  - `sorane-egov-law`: e-Gov 法令 API v2 Sans-IO クライアント（条文検索・履歴付き XML 取得）。
- **品質不変条件**: `MIT OR Apache-2.0`、`#![forbid(unsafe_code)]`、Sans-IO、`wasm32-unknown-unknown` 対応（HTTP 実行やファイル I/O は呼び出し側注入）。
- **依存置換マトリクス（`docs` 固有依存を完全排除）**:

| `docs` 側の既存依存 | `crates/sorane-gov` での置換先 | 理由 |
| --- | --- | --- |
| `ibis_ooxml::zip::{EntryMeta, Writer}` | `miniz_oxide` ベースの軽量純 Rust ZIP ライタ（`sorane-xml` と共通または内部実装） | `ibis-ooxml` 依存を完全切断 |
| `ua-cryptography-xml-c14n = "=0.1.6"` | `bergshamra-c14n`（`sorane-xml` と同一バージョン） | C14N 実装の重複排除・サプライチェーン縮小 |
| `sorane_format_kit::escape_xml` | 内部 `escape_xml` ヘルパ | 薄い依存の排除 |
| `sorane_http::{HttpRequest, SyncHttpTransport}` | `sorane-gov` 内の最小 Sans-IO 型（`GovHttpRequest`, `GovHttpResponse`, `GovHttpTransport` trait） | `docs` 側の `ureq`/`fetch` と疎結合化 |
| `ibis_ooxml::signature::verify_standalone_xml_signatures`（テスト） | `sorane-xml` の XMLDSig 検証 API | テストの自己完結化 |
| `xmldsig_sign.rs`（重複実装） | `sorane-xml`（または `sorane-gov` 経由で `sorane-xml` の C14N・署名プリミティブを利用）へ統一 | XMLDSig 署名の二重保守を解消 |

### 2.2 `sorane-pki` と `c2pa_inspect` の `sorane-dev/trust` 統合

- **既存機能で直接置換する領域（新規実装不要）**:
  - X.509 解析・パス検証・失効確認、CMS / CAdES B-B/T/LT/LTA、RFC 3161 タイムスタンプ、EU TLv6 / LoTE、JAdES、C2PA / `COSE_Sign1`（`c2pa_inspect.rs` 1,086 LOC および `ibis-c2pa-web` 379 LOC を含む）→ **`sorane-trust 0.2.1+`** へそのまま置換する。
- **非 X.509 暗号成果物検査の吸収**:
  - `sorane-pki` の `openpgp_*`（証明書・エンベロープ・対称暗号）、`age_crypto`、`attestation`（Sigstore / in-toto）、`keys`（JWK / JWKS / OpenSSH）は、`sorane-trust` コアの依存量を膨らませないよう **`sorane-dev/trust` 内のワークスペースクレート `crates/sorane-trust-artifacts`（または optional feature）** として切り出して収容する。

### 2.3 `docs` 側の段階的スイッチオーバ（backport cost 最小化）

1. **先行ステップ（今すぐ実施）**: `docs` の `sorane-xml` と `sorane-typeset` を `1.3.0` へ引き上げ、`docs` の推移的 `sorane-trust` を `0.2.x` 系へ一本化する。
2. **移管後ステップ**: `sorane-gov 0.1.0` および `sorane-trust` 拡張が crates.io 公開された後、`docs/crates/sorane-{egov-filing,etax,egov-law,pki}` を crates.io 呼び出しのみの薄い再エクスポート／アダプタ層へ縮退させ、重複モジュールを削除する。
3. **不変ルール**: `upstream/main` 既存の `ibis-pdf` / `ibis-vc` / `ibis-ooxml` / `ibis-calc` 等には手を加えない。

---

## 3. 結果・検証ゲート（Consequences & Gates）

- **依存境界**: `sorane-gov` は `sorane-xml`（および任意で `sorane-trust`）のみに依存し、逆方向依存（`sorane-xml → sorane-gov`）は禁止する。
- **リリース順序**: `sorane-trust` → `sorane-pdf` → `sorane-xml` → `sorane-gov` → `docs` / `sorane`。
- **検証ゲート**: 移管 PR ごとに `cargo fmt --check` / `clippy -- -D warnings` / `cargo doc -D warnings` / `wasm32-unknown-unknown` ビルド / ラウンドトリップテスト（特に XMLDSig 署名→`sorane-xml` 検証、`DataRoot` / `.xtx` 生成→`sorane-xml` 検査）を通す。
