# ADR-0001: `sorane-dev` エコシステム境界・ライセンス境界・`docs` 分離方針

- **ステータス**: Accepted
- **決定日**: 2026-12-29
- **対象リポジトリ**: `sorane-dev` 全リポジトリ（正本: `sorane-dev/sorane`）
- **関連文書**: [横断アーキテクチャ設計書](../architecture.md), [`docs` 棚卸し・移行監査](../docs-audit.md), `sorane-dev/xml` の `adr-001` / `adr-002`

---

## 1. 背景と動機（Context）

`sorane-dev` には現在 16 個の公開リポジトリが存在し、文字・組版・PDF・XML・PKI・電子配送・本人確認・SSG・Office スイート（`docs`）まで文書ライフサイクル全体をほぼ覆っている。しかし、急速な開発の中で次の構造課題が顕在化した。

1. **ライセンスと所有権の非対称性**: `docs` 以外のコアスタックは clean-room の `MIT OR Apache-2.0` である一方、`docs` は `ibis-office` フォークで全クレートが `AGPL-3.0-only`（一部は `ibis inc. and masanork` の CLA 共同著作）である。独自機能が `docs` 側に留まると、再利用・配布・AI エージェント統合が AGPL 境界に縛られる。
2. **`docs` の backport cost 増大**: `docs`（`sorane` ブランチ）は `upstream/main`（`ibis-office v0.8.14`）から **3,579 コミット先行** し、`ibis-formats`（488 ファイル差分）・`ibis-office-shell`（227 ファイル差分）等の肥大化や、`sorane-pki` / `sorane-egov-*` / `sorane-etax` 等の独自クレートと `sorane-trust` / `sorane-pdf` / `sorane-xml` の機能重複が進行している。
3. **`docs` 抜きでの完結性不足**: コア基盤群はほぼ Wasm 対応済みで自立している一方、統合 CLI・統合 MCP・人間が編集／確認／承認できる単一ワークベンチが欠けており、個別 UI（公文書ビューア、`sorane-preview`、`send`、`mikaki`、`moji`）が分散している。

---

## 2. 決定事項（Decision）

1. **`docs` 抜きで成り立つ AI ネイティブ文書環境を主軸とする**
   - 対象は技術者・文書制作者・AI エージェント運用者。
   - OOXML（DOCX / XLSX / PPTX）の編集はコア `sorane` エコシステムでは不要と割り切り、`docs`（`ibisOffice`）の責務とする。
2. **ライセンス・依存方向を一方向（`docs` → コア）に厳格化する**
   - Layer 0–2 は **`MIT OR Apache-2.0`・clean-room・`#![forbid(unsafe_code)]`・Sans-IO・Wasm ファースト**を維持する。
   - AGPL / ibis CLA 付きコードをコアリポへコピーしない。CLA 共同著作領域をコアで持つ場合は仕様ベースで clean-room 実装する。
3. **`docs` では `upstream/main` 本体の仕組みを触らず、はみ出し部分を既存リポへ移管する**
   - `ibis-pdf`, `ibis-vc`, `ibis-ooxml`, `ibis-calc`, `ibis-formats` コア等の upstream 領域は触らず backport cost を最小化する。
   - XML 系（e-Gov 申請・e-Tax・法令 API・XMLDSig 署名）は `sorane-dev/xml` ワークスペース（`crates/sorane-gov` 等）へ、PKI / 非 X.509 検査・C2PA は `sorane-dev/trust` へ、PDF 監査・墨消し・PDF/A 検証は `sorane-dev/pdf` へ集約する。
   - ガバナンス系（DLP / 匿名化 / FOI / 機密分類等）は後回しとする（`ibisOffice` に取り込まれる場合はなおさら触らない）。
4. **新設リポジトリは `sorane-dev/sorane` の 1 つのみに抑える**
   - 横断設計・ADR の正本、統一 Rust CLI `sorane`（`sites` の `@sorane/cli` に制約されない）、統合 `sorane mcp`、汎用 AI 文書ワークベンチ `sorane studio`、クロスリポ統合 E2E を収容する。
5. **`sorane studio` は「1 UI（Web + Wasm）× 3 実行モード」＋ 軽量編集対応とする**
   - Zero-Backend (PWA/OPFS)、Local Web Server (`sorane studio`)、Cloudflare Deploy (Worker + `env.ARTIFACTS` + `mikaki` OIDC) に対応する。
   - `sites` の公開 CMS（`admin-worker`）とは棲み分け、`studio` は Git / Cloudflare Artifacts ベースの汎用 AI 文書ワークベンチとする。
6. **`mikaki` と `moji` の統合粒度**
   - `mikaki` は Studio・Remote MCP・`send` の Passkey / OIDC 認証・承認基盤として統合し、`work-git-host-worker` と Cloudflare Artifacts の融合を評価する。
   - `moji` はまず文選明朝（・ゴシック）を標準書体として組み込み、Studio には薄い IVS/異体字監査パネルのみを置く。フルの外字管理基盤 UI は Studio に作り込まず `moji.sorane.dev` へ委譲する。

---

## 3. 結果・影響（Consequences）

### 良い点
- コア資産がすべて `MIT OR Apache-2.0` + Sans-IO + Wasm として蓄積され、CLI / MCP / Studio / `docs` のすべてで共有できる。
- `docs` の差分が薄いアダプタへ縮退し、`ibisOffice` upstream 追従コストが継続的に下がる。
- 新リポ増設が 1 つに抑えられ、リリース管理・横断設計の迷子を防げる。
- ローカル `.git` と Cloudflare Artifacts が同型（標準 Git）になるため、AI エージェントの隔離実行・人間のレビュー/軽編集/承認・監査パイプラインが破綻なく繋がる。

### トレードオフ・留意点
- `sorane-dev/xml` や `sorane-dev/trust` のワークスペース内クレート設計と独立リリース管理（crates.io Trusted Publishing）を丁寧に維持する必要がある。
- `docs` から移管する際、著作権・CLA の確認を毎回行い、混入事故を防ぐ必要がある。
- `studio` の Cloudflare Artifacts 書き込みは `env.ARTIFACTS` バインディングではなく Git Smart-HTTP 経由の軽量 packfile 送信が必要になる。

---

## 4. 不変条件（Invariants）

1. コアリポ（Layer 0–2）は `docs`（`AGPL-3.0-only`）へ一切依存しない。
2. `sorane-trust` は XML / PDF に依存しない。`sorane-pdf` は `sorane-xml` に依存しない（ADR-001 継承）。
3. `sorane-dev/docs` への機能追加は、まずコア側（Layer 0/1）に置くべきかを判定し、`upstream/main` 既存クレートへの直接追加を原則避ける。
4. AI エージェントによる Cloudflare Artifacts への書き込みは、原則として隔離フォーク + 短命トークン越しに行い、本流反映は人間の承認ゲート（`mikaki` Passkey 等）を通す。

---

## 5. 再検討トリガー（Revisit Triggers）

- 文選 1.0 完了後、自治体・組織向けの外字管理 SaaS UI に明確な実需要が発生したとき（`moji` 側の投資判断）。
- `sorane-gov` 等のサブクレートが独立した高速リリースサイクルや外部コントリビュータ規模になり、`sorane-dev/xml` からのリポ分離が有利になったとき。
- ガバナンス群（DLP / 匿名化 / FOI）の `ibisOffice` 取込状況が確定したとき。
- `docs` 側の `sorane-workspace`（GPUI）や `sorane-pocket`（Slint）を単独利用する明確なニーズが生じたとき。
