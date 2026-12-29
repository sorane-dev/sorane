# 第3章 `sorane-trust` API リファレンス（`v{{trust_version}}`）

`sorane-trust` は XML や PDF に一切依存しない、clean-room・`#![forbid(unsafe_code)]`・`Sans-IO` の暗号トラスト基盤です。

- **リポジトリ**: [sorane-dev/trust]({{org_url}}/trust)
- **crates.io**: `sorane-trust = "{{trust_version}}"`
- **ライセンス**: `MIT OR Apache-2.0`

## Cargo Feature

| Feature | 説明 |
| --- | --- |
| `default` | X.509 DER メタデータ解析、SHA-256 ユーティリティ、LTV エビデンスバンドル型、トラストアンカー型 |
| `jp-trust-anchors` | 日本公的 CA プリセット（GPKI / LGPKI / MOJ CRCA / JPKI）を同梱 |
| `verification` | PKI パス・失効確認（`certval`）、CMS / `CAdES` 検証・2-phase 署名、RFC 3161 検証、`JAdES`、`COSE_Sign1`、eIDAS 適格性判定 |
| `experimental-pqc` | `certval/pqc` による ML-DSA / SLH-DSA 検証 |

## 主要モジュールと API

| モジュール | 主な型・関数 | 用途 |
| --- | --- | --- |
| `x509` / `certificate` | `parse_x509_der`, `parse_x509_base64`, `X509CertSummary`, `parse_qc_statements_from_der`, `parse_authority_access_from_der` | X.509 証明書、`QCStatements`（EN 319 412-5）、AIA/CDP 解析 |
| `pki` / `validation` | `CertificateValidator`, `TimestampValidator`, `CertificateValidationOptions`, `SigningEkuPolicy`, `VerifyOptions` | オフライン PKI パス・失効検証（最大 4,096 アンカー・64 MiB 対応、直接 EE アンカー・24h 鮮度検査） |
| `trust_list` / `lote` | `TrustListSnapshot`, `VerifiedTrustList`, `TrustListPool`, `verify_lotl_pivot_chain`, `parse_lote_json`, `verify_and_parse_jades_lote` | ETSI TS 119 612（TLv6 / LOTL）および TS 119 602（JSON LoTE）の共通トラストモデル |
| `eidas` / `eudi` | `determine_certificate_qualification`, `evaluate_eidas_signature`, `EidasValidationReport`, `inspect_eudi_wallet_cert_profile` | eIDAS 適格性エンジン・ETSI EN 319 102-1 IR・EUDI Wallet 証明書検査 |
| `cades` / `cms` / `cms_sign` | `verify_cades_detached`, `CadesLevel`, `CmsSigner`, `prepare_detached_cms`, `sign_detached_cms` | `CAdES` Baseline B-B / B-T / B-LT / B-LTA 検証および `Sans-IO` 2-phase 署名ビルダー |
| `jades` | `parse_compact_jades`, `verify_compact_jades`, `verify_compact_jades_with_validator` | Compact JAdES Baseline B 検証・`x5c` PKI チェーン検証 |
| `c2pa` / `cose` | `parse_c2pa_trust_list_pem`, `parse_c2pa_trust_list_json`, `inspect_c2pa_cert_profile`, `parse_cose_sign1`, `verify_cose_sign1` | C2PA トラストリスト検査とゼロ依存 RFC 9052 `COSE_Sign1` 検証 |
| `timestamp` | `build_timestamp_req_der`, `verify_timestamp_token` | SHA-2 / SHA-3 RFC 3161 タイムスタンプ要求生成・応答検証 |
| `ltv_bundle` | `LtvEvidenceBundle`, `LtvUpgradeRequest` | ゼロアップロード LTV 延長バンドル |

## 使用例：オフライン検証オプションの構築

```rust
use sorane_trust::pki::{CertificateValidationOptions, CertificateValidator, SigningEkuPolicy};

let mut opts = CertificateValidationOptions::new(now_unix_secs, trust_anchor_ders);
opts.crls = crl_ders;
opts.ocsp_responses = ocsp_ders;
opts.require_revocation = true;
opts.eku_policy = SigningEkuPolicy::StrictDocumentSigning;

let validator = CertificateValidator::new(&opts)?;
```

`eIDAS` 向けの標準設定は `CertificateValidationOptions::with_eidas_defaults()` で一括適用できます。

> **セキュリティ原則**: `TrustListPool` や `CertificateValidator` は、呼び出し側が署名と `NextUpdate` を検証済みのアンカーのみを受け入れる前提です。クレート内部から外部 HTTP 取得は一切行いません。

## ワークスペースクレート `sorane-trust-artifacts`（`v0.1.0`）

`sorane-dev/trust` ワークスペースには、非 X.509 暗号成果物のオフライン検査・暗号化を担うコンパニオンクレート `sorane-trust-artifacts`（`MIT OR Apache-2.0`・`#![forbid(unsafe_code)]`・`Sans-IO`・`wasm32-unknown-unknown` 対応）が同梱されています（[ADR-0002](https://github.com/sorane-dev/sorane/blob/main/docs/adr/0002-phase1b-gov-and-trust-migration.md)）。

| Feature | Default | 主なモジュール・機能 |
| --- | --- | --- |
| `keys` | Yes | `keys`: JWK / JWKS、OpenSSH 公開鍵・証明書のオフライン検査（秘密鍵・対称鍵フィールドは表示時に伏字化） |
| `attestation` | Yes | `attestation`: Sigstore Bundle（`v0.1`–`v0.3`、`.intoto.jsonl`）、DSSE エンベロープ、in-toto / SLSA Provenance 検査（埋め込み X.509 は `sorane-trust::parse_x509_der` で解析） |
| `openpgp-sym` | Yes | `openpgp_armor` / `openpgp_sym`: RFC 9580 OpenPGP v6 SKESK + v2 SEIPD（AES-256-GCM AEAD）暗号化・復号と ASCII Armor / パケット検査 |
| `age` | Yes | `age_crypto`: `age-encryption.org/v1`（`age1...` X25519、`ssh-ed25519`、および耐量子ハイブリッド `age1pq1...` ML-KEM-768）暗号化・復号（乱数は呼び出し側注入） |

統一エントリポイント `inspect_artifact(data: &[u8])` は、`attestation` → `keys` の順に入力を判定し、構造化レポート `ArtifactInspection` を返します。OS 乱数依存や rPGP によるレガシー v4 OpenPGP 公開鍵暗号は意図的に分離し、`wasm32-unknown-unknown` 互換性を維持しています。
