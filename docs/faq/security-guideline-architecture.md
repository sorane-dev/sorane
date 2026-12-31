---
type: faq
profile: sorane-okf/0.3
title: セキュリティガイドライン：原則・構成・IAM・セキュアコーディング
id: faq-sorane-sec-gl-arch
category: security-guideline
keywords: ["SORANE-SEC-GL", "適合ティア", "Tier", "ゼロアップロード", "実行モード", "マルチCSP", "Confidential Computing", "TEE", "IAL", "AAL", "FAL", "DPoP", "ZSP", "JIT", "Break-Glass", "DS-511", "DS-210", "セキュアコーディング", "CDR", "境界付きパーサ", "SSRF"]
updated: "2026-12-31"
stale_after: "2027-06-30"
generated:
  by: ai:sorane-faq-curator
  at: "2026-12-31T05:30:00Z"
verified:
  by: human:sorane-maintainers
  at: "2026-12-31T05:30:00Z"
digitalSourceType: "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"
aiDisclosureNote: "SORANE-SEC-GL（docs/security/chapters/00-preface, 01, 03, 04）を一次根拠として AI が作成したドラフトです。メンテナによる内容確認と verified 付与の後に公開します。"
sources:
  - resource: docs/security/chapters/00-preface.md
    title: SORANE-SEC-GL まえがき
  - resource: docs/security/chapters/01-philosophy-and-threat-model.md
    title: SORANE-SEC-GL 第1章 基本理念・原則・脅威モデル
  - resource: docs/security/chapters/03-secure-system-building.md
    title: SORANE-SEC-GL 第3章 セキュアシステム構築・本人確認・運用レジリエンス
  - resource: docs/security/chapters/04-secure-coding-standard.md
    title: SORANE-SEC-GL 第4章 セキュアコーディング基準
---

## SORANE-SEC-GL の規範性（Normative / Informative）と適合ティア（Tier 1〜3）・セキュリティ憲章の原則は？ {#tiers}

`sorane-dev` 配下のリポジトリでは各章の `:::requirement` とポリシー台帳を内部規範（Normative、RFC 2119 / RFC 8174 の `MUST` / `SHALL` / `SHOULD` / `MAY`）として適用し、外部組織は参考指針（Informative）として活用できます。過剰設計を防ぐため適合範囲を 3 ティアに分類し、**Tier 1**（高保証サービス・認証・E2EE・AI/MCP 基盤）は原則全 `MUST` を適用、**Tier 2**（コアライブラリ・ローカル CLI・Wasm モジュール）はメモリ安全・境界付きパーサ・CDR・ファジングとサプライチェーン統制を厳格適用（暗号要件は暗号実装モジュールのみ）、**Tier 3**（静的公開サイト・下流統合製品）は Strict-CSP・HSTS `preload`・SHA-384 SRI・`security.txt`・CI SHA 固定・来歴検証を適用します。セキュリティ憲章の中核は①データ最小化・ローカル完結（ゼロアップロード）、②コンテンツは実行しない（スキーマ検証・CDR 徹底）、③マシン速度防御と暗号アジリティー、の 3 原則です。

## 3 つの実行モード（PWA・ローカル・マルチ CSP）と Confidential Computing（TEE）の使い分けは？ {#boundaries}

信頼境界は 5 ゾーン構成で整理し、実行環境を 3 モードに分けます。**Mode 1（Zero-Backend PWA）** はブラウザ内 Wasm と OPFS で `connect-src 'none'` の完全オフライン完結、**Mode 2（Local Workstation）** は `127.0.0.1` 限定バインドで OS キーチェーン・IC カード（PC/SC）を利用、**Mode 3（Multi-CSP Cloud）** はサーバレス・エッジ基盤と隔離 Git ワークスペース（TTL 1800 秒の短命書き込みトークン＋人間 Passkey 承認）を組み合わせます。マルチ CSP 設計の不変条件は①恒久的な静的サービスアカウント JSON 鍵の禁止（OIDC / Workload Identity 強制）、②データ分類ラベル・保存期限タグの統一、③暗号学的消去可能な CMEK / E2EE 鍵分離、④ベンダー固有 SDK 依存のアダプタ層封じ込め、の 4 点です。`CONFIDENTIAL` 以上でサーバ側の平文処理が不可欠な場合に限り、AMD SEV-SNP / Intel TDX などの Confidential Computing（TEE）上で実行します。

## 開発者・運用者の本人確認（IAL/AAL/FAL）、DPoP、常時特権ゼロ（ZSP/JIT）・端末健全性の方針は？ {#iam}

デジタル庁 DS-511 / DS-512 および NIST SP 800-63-4 に基づき、身元確認（IAL）・当人認証（AAL）・フェデレーション（FAL）の 3 要素をリスク別に割り当てます。一般開発者は IAL2 / AAL2 以上（同期パスキー可）/ FAL2、特権運用者・リリース承認者・鍵管理者は IAL2+〜IAL3 / デバイス固定 FIDO2 キーによる **AAL3** / FAL3 指向とします。OAuth 2.0 / OIDC は RFC 9700（BCP 240）に従い Implicit / ROPC を禁止し、PKCE・リダイレクト URI 完全一致・`aud` 検証に加え、高権限経路では DPoP（RFC 9449）または mTLS（RFC 8705）で送信者制限を課します。権限は常時特権ゼロ（ZSP）とし、チケット紐付け＋別担当者承認の時間限定 JIT 昇格と職務分離（SoD）、緊急口座（Break-Glass）の 2 名分割保管・使用後 24 時間以内の事後監査、退職緊急時 15 分以内の一括失効、90 日未使用凍結、四半期権限再認証を徹底します。あわせて DS-210 に整合し、フルディスク暗号化・最新パッチ・EDR/MDM・管理端末証明書の端末健全性を毎回検証します。

## 第 4 章のセキュアコーディング基準と境界付きパーサ・CDR の上限ルールは？ {#coding}

メモリ安全言語（Rust 推奨）では `#![forbid(unsafe_code)]`、非テストでの `unwrap()` / `expect()` / `panic!()` 禁止、`subtle::ConstantTimeEq` と `zeroize::Zeroizing` による定数時間比較・ゼロ化、Sans-IO 設計、線形時間正規表現（ReDoS 回避）を必須とします。Wasm / Browser UI では `innerHTML`・`outerHTML`・`eval`・`new Function`・インラインハンドラを禁止し、`sandbox` 付き `iframe` と SHA-384 以上の SRI を用います。TypeScript / サーバレス環境では `fs.realpath` 後のベースディレクトリ確認（シンボリックリンク封じ込め）、DNS 解決後 IP レンジ検査による SSRF 遮断（`169.254.169.254` 等）、認証ヘッダ自動マスキングを強制します。境界付きパーサ・CDR（`ALGO-BOUNDED-PARSE`）では解析前にサイズ・深度・展開倍率を検証し、XML は署名検証 16 MiB / 深度 128 / C14N 32 MiB（累積 64 MiB）・DTD/XXE 拒否、ZIP は Zip Slip と展開爆弾拒否、PDF は Shadow Attack 分類、Markdown はプレビュー 1 MiB / HTML 2 MiB / 階層 32 / 表 1,000 セルを上限とし、超過時は Fail-Closed で明示的 `Err` を返します。
