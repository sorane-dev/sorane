# 第5章 `sorane-xml` API リファレンス（`v{{xml_version}}`）

`sorane-xml` は XML セキュリティ監査・`CDR` 無害化・純 Rust XSLT 1.0 レンダラ・XMLDSig / `XAdES` / `ASiC` / `PAdES` 検証・46 フォーマット超の国際/日本公文書 IR・オフライン / Strict-CSP **公文書ビューア**（`viewer.html` / `viewer-strict`）を統合したスイートです。

- **リポジトリ**: [sorane-dev/xml]({{org_url}}/xml)
- **crates.io**: `sorane-xml = "{{xml_version}}"`（`sorane-trust 0.2.0`・`sorane-pdf 0.2.0` 依存）
- **npm / Wasm**: `@sorane/xml`

## 主な機能

| 領域 | 代表 API / 機能 |
| --- | --- |
| セキュリティ監査 & `CDR` | `audit_xml_security`, `disarm_xml`, `disarm_svg`, `disarm_zip`, `disarm_pdf`（XXE / XInclude / Billion Laughs / UTF-7 / XSW / ZIP Slip 検知） |
| 純 Rust XSLT 1.0 | `PureRustXslt1Engine`, `render_official_package`（外部 `document()` 既定禁止、ステップ数・出力サイズ上限、Strict-CSP HTML サンドボックス） |
| 署名検証 | `verify_xml_signatures`, `verify_xml_signatures_with_trust_pool`, `evaluate_xml_signature_eidas`, `verify_egov_zip`, `signature::asic`, `signature::tsl` |
| 検証レポート & LoTE | ETSI TS 119 102-2 XML `ValidationReport` 出力、JSON LoTE（ETSI TS 119 602）& `JAdES` CLI/WASM 検証 |
| 2 段トラストパイプライン | `LOTL` → `TSL` 署名・`NextUpdate` 検証済み `TrustListPool` 構築 |
| 公文書ビューア | `viewer.html`（SHA-384 整合性検証）、`viewer-strict`、Embed Protocol v2（`MessageChannel` attestation） |

## CLI クイックリファレンス

```sh
# 静的 XXE / XInclude / XSLT / ZIP / XSW 監査
sorane-xml audit untrusted.xml --json

# e-Gov ZIP / 公文書 XML / PDF の検証（SARIF / TSL 指定対応）
sorane-xml verify signed-notice.xml --tsl eu-tsl.xml --trust-anchor lotl-cert.pem
sorane-xml verify ./documents --format sarif

# 差分比較と対応フォーマット一覧
sorane-xml diff before.xml after.xml
sorane-xml list-formats --json
```

## 公文書ビューアの真正性検証

`sorane.dev/viewer.html` はリリースアーティファクト `v{{xml_version}}` から **SHA-256 ダイジェスト検証済み** で組み込まれ、Strict-CSP・`Referrer-Policy: no-referrer`・`frame-ancestors 'none'` で配信されます。外部サイトへ埋め込む場合は `sorane-dev/sites` の `sorane verify-viewer`（Ed25519 / ML-DSA マニフェスト署名検証）と Embed Protocol v2 の `MessageChannel` Pre-handoff Gate を併用します。
