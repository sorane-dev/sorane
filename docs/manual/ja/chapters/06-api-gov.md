# 第6章 `sorane-gov` API リファレンス（`v{{gov_version}}`）

`sorane-gov` は `sorane-dev/xml` ワークスペース内の独立クレートで、日本の電子申請（e-Gov API v2）・国税庁 e-Tax (`.xtx`) / eLTAX・e-Gov 法令 API v2・純 Rust XML-DSig 署名を **`MIT OR Apache-2.0`・`#![forbid(unsafe_code)]`・`Sans-IO`・`wasm32-unknown-unknown` 対応** で提供します。

- **リポジトリ**: [sorane-dev/xml/crates/sorane-gov]({{org_url}}/xml/tree/main/crates/sorane-gov)
- **依存**: `ibis-*` 依存ゼロ（`miniz_oxide`、`bergshamra-xml`、`bergshamra-c14n`、`roxmltree`、`sha2` のみ）

## モジュール構成

| モジュール | 責務 |
| --- | --- |
| `client` / `catalog` | e-Gov 電子申請 API v2 `Sans-IO` クライアント（OAuth 2.0 PKCE S256、申請提出・状況照会・公文書取得）および 88 手続きの組込カタログ |
| `package` / `zip_writer` | `DataRoot` ZIP パッケージャ（UTF-8 ファイル名フラグ `0x0800`・決定的時刻・100 MiB / 999 サブディレクトリ上限検査） |
| `xmldsig_sign` | Enveloped / `#Id` 指定 XML-DSig 署名（Inclusive C14N + RSA-SHA256、`sorane_xml::signature::xml::verify_xml_signatures` と相互検証済み） |
| `skeleton_form` / `xsd` / `preflight` / `mapping` | 動的フォーム IR、反復グループ展開、XSD 上書き抽出、添付 preflight、西暦⇄和暦・全角変換・VC クレーム対応付け |
| `cals` / `jpo` / `moj` / `pmda` | CALS/EC 納品 ZIP、特許庁 ST.96 XML、法務局登記申請 ZIP、PMDA eCTD シーケンス ZIP ビルダー & preflight |
| `etax` | e-Tax `.xtx` エンベロープ（`KOA110` / `SHZ010` / `HOZ600` / `KOA210` / `KOA220`）、控除証明書 XML 解析（`TEG800` 等）、eLTAX 給与支払報告書・法人税、検証器 |
| `law` | e-Gov 法令 API v2 `Sans-IO` 検索・履歴付き XML 取得 |
| `http` | `HttpRequest` / `HttpResponse` / `SyncHttpTransport` trait / RFC 3986 パーセントエンコード |

## 使用例：Enveloped / `#Id` 指定 XML-DSig 署名

```rust
use sorane_gov::{FilingError, XmlSigner, sign_enveloped_xml_sha256, sign_xml_sha256_with_target};

struct MySigner;

impl XmlSigner for MySigner {
    fn sign_rsa_sha256(&self, signed_info_c14n: &[u8]) -> Result<Vec<u8>, FilingError> {
        // JPKI カード / PKCS#11 / ソフトウェア鍵で署名
        unimplemented!()
    }
    fn certificate_der(&self) -> &[u8] {
        unimplemented!()
    }
}

let signed_doc = sign_enveloped_xml_sha256(xml_bytes, &MySigner, Some("Sig1"))?;
let signed_part = sign_xml_sha256_with_target(xml_bytes, Some("KouseiInfo"), &MySigner, Some("Sig2"))?;
```

## 使用例：`Sans-IO` 法令 API v2 検索

```rust
use sorane_gov::law::{SearchEgovLawQuery, search_egov_law};
use sorane_gov::SyncHttpTransport;

fn lookup(transport: &dyn SyncHttpTransport) -> Result<serde_json::Value, String> {
    search_egov_law(
        transport,
        &SearchEgovLawQuery {
            keyword: "デジタル手続法".into(),
            as_of: "2026-12-30".into(),
            limit: Some(10),
            offset: Some(0),
        },
    )
}
```
