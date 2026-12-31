# 第4章 `sorane-pdf` API リファレンス（`v{{pdf_version}}`）

`sorane-pdf` は clean-room・`#![forbid(unsafe_code)]`・pure-Rust の PDF スタックです。検査・Strict-CSP SVG/HTML 描画・セキュリティ監査・`CDR` 無害化・PDF/A-3 ハイブリッド埋込・`PAdES` 署名/検証を 1 クレートで提供します。

- **リポジトリ**: [sorane-dev/pdf]({{org_url}}/pdf)
- **crates.io**: `sorane-pdf = "{{pdf_version}}"`（`sorane-trust 0.2.0` 依存）
- **npm / Wasm**: `@sorane/pdf`（SHA-384 `wasmIntegrity` 検証・pre-compiled `wasmModule` 対応）

## Cargo Feature

| Feature | 説明 |
| --- | --- |
| `default` | 検査・テキスト抽出・Strict-CSP SVG/HTML 描画・静的監査・`CDR`・PDF/A-3 埋込 |
| `pades` | `sorane-trust/verification` による `PAdES` B-B / B-T / B-LT / B-LTA 署名・検証 |
| `jp-trust-anchors` | 日本公的 CA プリセットを有効化 |
| `experimental-pqc` | ML-DSA / SLH-DSA 署名検証 |
| `cli` | `sorane-pdf` CLI バイナリ（`inspect` / `audit` / `render` / `disarm` / `embed` / `verify`） |
| `wasm` / `wasm-full` | `wasm-bindgen` ブリッジ（WebCrypto 2-phase `PAdES` 署名対応） |

## レンダリングとセキュリティ機能

- **Strict-CSP-safe 描画**: インライン `style="..."` を一切出力せず、CFF 1.0/CFF2、TrueType アウトライン、Type 1/3 フォント、CCITT G4、JPEG 2000（`JPXDecode`）、JBIG2、Adobe-Japan1 Identity-H/V CMap、縦書き、透過・`SMask`、Shading グラデーション、`/Indexed` パレット、`/AP /N` 注釈外観・AcroForm ウィジェットを描画します。
- **PDF セキュリティ監査 & Shadow Attack 検知**: JavaScript・アクティブアクション・XFA・外部 URI・暗号化・埋込ファイル・署名後更新の種別判定（LTV 追記 vs 改ざん Shadow Attack）。
- **PDF `CDR`（`disarm_pdf`）**: 危険なアクションやスクリプトを静的除去して安全な PDF を再構築します。
- **PDF/A-3 ハイブリッド埋込**: `embed_pdf_attachments`, `embed_pdf_xmp`, `embed_pdf_a3_hybrid` により Factur-X / ZUGFeRD / JP PINT / `spec-ir.json` などの `/AF` 関連ファイルを増分埋込します。

## CLI クイックリファレンス

```sh
# 構造・メタデータ・埋込ファイル検査
sorane-pdf inspect document.pdf --json

# 静的セキュリティ監査と CDR 無害化
sorane-pdf audit untrusted.pdf --json
sorane-pdf disarm untrusted.pdf -o clean.pdf

# PAdES 署名検証（日本公的 CA / パスワード保護 PDF 対応）
sorane-pdf verify signed.pdf --password secret --json

# PDF/A-3 関連ファイル埋込
sorane-pdf embed base.pdf --attach spec-ir.json:application/json:"Spec IR" -o hybrid.pdf
```

## Wasm 整合性検証（SHA-384）

`@sorane/pdf` ローダーは `wasmIntegrity`（SHA-384 SRI）検証および事前コンパイル済み `WebAssembly.Module` 注入に対応しており、Strict-CSP 環境でも安全に起動できます。
