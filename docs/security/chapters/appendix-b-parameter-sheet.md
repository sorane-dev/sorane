---
title: 付録 B 技術パラメータシート（現行推奨プロファイル 2026.12）
description: TLS バージョン・暗号スイート・PQC アルゴリズム・サンセット期限・証明書・HTTP ヘッダ・トークン TTL・保存期限・パーサ上限および代表 CBOM / CDDL / X.509 サンプルを集約する。
lang: ja
author: Security Architecture Working Group
date: "2026-12-30"
status: draft
---

# 付録 B 技術パラメータシート（現行推奨プロファイル 2026.12）

:::lead
本付録は、本編の原則・規範要件を現行時点（プロファイル `pqc-hybrid-2026.12`）で実装・設定する際の具体的なパラメータ値を集約したシートである。技術動向や国際標準の改訂に伴い、本編の原則を変更せずに本付録のみを独立更新する。
:::

## B.1 TLS・トランスポート暗号パラメータ

| パラメータ | 現行推奨値・必須設定 | 禁止・非推奨 |
| --- | --- | --- |
| プロトコルバージョン | **TLS 1.3（RFC 8446）必須** | TLS 1.2 以下（レガシー互換例外のみ Waiver 必須）、SSL 全版 |
| 鍵交換グループ | **`X25519MLKEM768`** / **`SecP256r1MLKEM768`**（ハイブリッド PQC 優先） | 2048bit 以下の有限体 DH |
| 暗号スイート | `TLS_AES_256_GCM_SHA384` / `TLS_CHACHA20_POLY1305_SHA256` | CBC・RC4・3DES・NULL・匿名暗号 |
| HSTS | `max-age=63072000; includeSubDomains; preload` | HTTP 平文リダイレクトなし・短い `max-age` |
| サービス間認証 | mTLS（RFC 8705 準拠または短命 OIDC） | 無認証の内部通信 |

## B.2 鍵交換・KEM（E2EE / 保管）およびサンセット期限

| 用途 | 現行既定値 | バックアップ / 備考 | 古典単独廃止期限 |
| --- | --- | --- | --- |
| E2EE・データ鍵ラップ | **`X-Wing`**（`ML-KEM-768 + X25519 + SHA3-256`）または **`ML-KEM-1024`**（FIPS 203） | 同一エンベロープ内で古典 KEM と併存ラップ禁止 | **{{bsi_kem_sunset}}** |
| 機関 / 規格期限 | NSA CNSA 2.0: 2025–2030 / UK NCSC: {{ncsc_high_priority_year}} 優先移行・{{ncsc_full_pqc_year}} 完了 | 棚卸し完了目標: {{ncsc_discovery_year}} | — |

## B.3 電子署名・リリース署名・コード署名

| 用途 | 現行推奨値 | 多数学基盤バックアップ | 古典単独廃止期限 |
| --- | --- | --- | --- |
| リリース・高保証署名 | **`ML-DSA-65`** / **`ML-DSA-87`**（FIPS 204） | **`SLH-DSA-SHAKE-256f`**（FIPS 205） | **{{bsi_sig_sunset}}** |
| 鍵長下限 | ECDSA P-256 以上（移行中）/ RSA-3072 以上（新規推奨外） | 追跡中: FN-DSA（FIPS 206）/ HQC | RSA-2048 以下の新規禁止 |

## B.4 共通鍵 AEAD・ハッシュ・KDF・パスワード

| 機能 | 現行推奨値 | 運用制約・禁止 |
| --- | --- | --- |
| 共通鍵 AEAD | `AES-256-GCM`（SPN）/ `ChaCha20-Poly1305`（ARX）/ `Camellia-256-GCM`（Feistel・CRYPTREC 推奨） | 96-bit nonce 再使用厳禁、128-bit 鍵の新規利用非推奨 |
| ハッシュ / SRI | `SHA-384` / `SHA-512` / `SHA3-256`・`SHA3-512`（SRI は **`SHA-384` 以上**） | MD5 / SHA-1 禁止 |
| KDF | `HKDF-SHA-384` / `HKDF-SHA-512` | 平文結合や独自ハッシュ禁止 |
| レガシーパスワード保護 | `Argon2id`（新規は Passkey 移行） | 平文保存・高速ハッシュ単体禁止 |

## B.5 証明書・PKI・トラストアンカー

| パラメータ | 現行推奨値・運用基準 |
| --- | --- |
| 公開サーバ証明書有効期間 | **47 日以下指向**（現行上限 90 日、ACME 等による自動更新必須） |
| 透明性・発行統制 | Certificate Transparency（CT）必須、DNS CAA レコード設定 |
| トラストアンカー更新 | 日本公的 CA（GPKI / LGPKI / MOJ CRCA / JPKI）および EU LOTL/TSL 更新時は公式フィンガープリント照合＋SHA-256 検証＋変更開示 |

## B.6 HTTP セキュリティヘッダ・Cookie

| ヘッダ / 属性 | 現行推奨値 |
| --- | --- |
| `Content-Security-Policy` | `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'`（オフラインは `connect-src 'none'`） |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` または `strict-origin-when-cross-origin` |
| `Permissions-Policy` | 業務上不要な端末 API（カメラ・マイク・位置情報等）をすべて無効化 |
| セッション Cookie | `Secure; HttpOnly; SameSite=Lax/Strict; Path=/`（`__Host-` 接頭辞推奨） |

## B.7 本人確認（IAL/AAL/FAL）・トークン TTL・運用 SLA

| 項目 | 現行パラメータ値 |
| --- | --- |
| 本人確認水準（一般開発者） | IAL2 相当 / AAL2 以上（同期パスキー可）/ FAL2 |
| 本人確認水準（特権・承認・鍵管理） | IAL2+〜IAL3 相当 / **AAL3（デバイス固定 FIDO2 キー）** / FAL3 指向 |
| アクセストークン TTL 上限 | **{{access_token_ttl_minutes}} 分**（DPoP / mTLS 送信者制限） |
| CI/CD ワークロード OIDC TTL 上限 | **{{workload_oidc_ttl_minutes}} 分**（リポ・ブランチ・環境条件固定） |
| AI 隔離フォーク書き込み TTL 上限 | **{{fork_token_ttl_seconds}} 秒** |
| JIT 特権昇格セッション | 最大 **{{jit_session_max_hours}} 時間**（アイドルタイムアウト **{{jit_idle_timeout_minutes}} 分**） |
| 退職緊急失効 / 非アクティブ凍結 | 緊急時 **{{offboarding_emergency_minutes}} 分以内** / **{{inactive_account_days}} 日**未使用凍結 |
| Dead API 撤去 / 例外承認期限 | 検知後 **{{dead_api_days}} 暦日以内** / Waiver 最長 **{{exception_max_days}} 暦日** |
| 脆弱性修正 MTTR 目標 | Critical: **{{critical_mttr_minutes}} 分** / High: **{{high_mttr_hours}} 時間** |

## B.8 データ保存期限（TTL）・パーサ予算上限

| 項目 | 現行パラメータ値 |
| --- | --- |
| 端末内処理（Wasm 等） | **0 秒**（タブ閉鎖でメモリ解放） |
| 一時セッション / AI 隔離フォーク | **{{retention_session_hours}} 時間** / **{{retention_fork_hours}} 時間** |
| 暗号化リレー一時保管物 | **{{retention_relay_days}} 日**（または DL 完了即時）＋暗号学的消去 |
| アプリ・WAF ログ / 監査ログ | **{{retention_app_log_days}} 日** / **{{retention_audit_log_years}} 年**（WORM） |
| XML パーサ上限 | 署名検証 16 MiB / 深度 128 / C14N 32 MiB（累積 64 MiB） |
| Markdown パーサ上限 | プレビュー 1 MiB / HTML 2 MiB / 階層 32 / 表 1,000 セル |

## B.9 代表 CBOM プロファイル（CycloneDX 1.6）

```cyclonedx preview
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.6",
  "version": 1,
  "metadata": {
    "component": {
      "type": "application",
      "name": "secgl-crypto-profile",
      "version": "2026.12"
    }
  },
  "components": [
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:kem:x-wing",
      "name": "X-Wing (ML-KEM-768 + X25519 + SHA3-256)",
      "description": "既定ハイブリッド耐量子 KEM（HNDL 対策）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "kem",
          "parameterSetIdentifier": "ML-KEM-768+X25519",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 3
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:kem:ml-kem-1024",
      "name": "ML-KEM-1024 (FIPS 203)",
      "description": "CNSA 2.0 相当の高強度耐量子 KEM",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "kem",
          "parameterSetIdentifier": "1024",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:sig:ml-dsa-87",
      "name": "ML-DSA-87 (FIPS 204)",
      "description": "リリース署名・高保証電子署名用耐量子署名",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "parameterSetIdentifier": "87",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:sig:slh-dsa-shake-256f",
      "name": "SLH-DSA-SHAKE-256f (FIPS 205)",
      "description": "格子暗号の保守的バックアップ（ハッシュベース署名）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "parameterSetIdentifier": "SHAKE-256f",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:aes-256-gcm",
      "name": "AES-256-GCM",
      "description": "SPN 構造 AEAD（量子安全共通鍵）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "mode": "gcm",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:chacha20-poly1305",
      "name": "ChaCha20-Poly1305",
      "description": "ARX 構造 AEAD（非ブロック暗号代替）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:aead:camellia-256-gcm",
      "name": "Camellia-256-GCM",
      "description": "Feistel 構造 AEAD（CRYPTREC 推奨・構造的多様性）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "ae",
          "parameterSetIdentifier": "256",
          "mode": "gcm",
          "classicalSecurityLevel": 256,
          "nistQuantumSecurityLevel": 5
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:legacy:ecdh-p256",
      "name": "ECDH-ES-P256 (Legacy Fallback Only)",
      "description": "移行対象（2031-12-31 までに廃止予定・併存ラップ禁止）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "key-agree",
          "curve": "secp256r1",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 0
        }
      }
    },
    {
      "type": "cryptographic-asset",
      "bom-ref": "crypto:legacy:es256",
      "name": "ECDSA-P256-SHA256 (Legacy Migration Candidate)",
      "description": "移行対象（2035-12-31 までにハイブリッド/PQC へ移行）",
      "cryptoProperties": {
        "assetType": "algorithm",
        "algorithmProperties": {
          "primitive": "signature",
          "curve": "secp256r1",
          "classicalSecurityLevel": 128,
          "nistQuantumSecurityLevel": 0
        }
      }
    }
  ]
}
```

## B.10 暗号アジリティー対応エンベロープ構造（CDDL 図）

```cddl preview layout=diagram alt="暗号アジリティー対応 COSE 配信エンベロープの CDDL 型依存関係図" caption="図 B.1 暗号アジリティー対応エンベロープ CDDL 構造"
crypto-envelope = {
  version: uint,
  profile: tstr,
  kem: kem-wrap,
  aead: aead-block,
  signature: sig-block,
}
kem-wrap = {
  alg: tstr,
  ct: bstr,
}
aead-block = {
  alg: tstr,
  nonce: bstr .size 12,
  ciphertext: bstr,
}
sig-block = {
  alg: tstr,
  kid: bstr,
  value: bstr,
}
```

## B.11 PQC / X.509 証明書検査サンプル

```x509 preview
-----BEGIN CERTIFICATE-----
MIHhMIHKoAMCAQICBCAmEicwCwYJYIZIAWUDBAMSMB0xGzAZBgNVBAMMElNvcmFu
ZSBQUUMgUm9vdCBDQTAeFw0yNjAxMDEwMDAwMDBaFw0yNjEyMzEyMzU5NTlaMCAx
HjAcBgNVBAMMFXdhbGxldC5zb3JhbmUuZXhhbXBsZTAbMBMGByqGSM49AgEGCCqG
SM49AwEHAwQABKq7ozIwMDAMBgNVHRMEBTADAQEAMCAGA1UdEQQZMBeCFXdhbGxl
dC5zb3JhbmUuZXhhbXBsZTALBglghkgBZQMEAxIDBQDerb7v
-----END CERTIFICATE-----
```
