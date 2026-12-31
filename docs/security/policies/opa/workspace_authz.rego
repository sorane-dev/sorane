# SPDX-License-Identifier: MIT OR Apache-2.0
package secstd.authz.workspace

import rego.v1

default allow := false

# 読み取りはフィッシング耐性 MFA 済みかつ対象リポジトリ権限保持者のみ許可
allow if {
  input.action == "repo:read"
  input.authenticated == true
  input.mfa_phishing_resistant == true
  input.repo in input.principal.allowed_repos
}

# AI エージェントの書き込みは隔離フォークかつ TTL 1800 秒以下の短命トークンのみ許可
allow if {
  input.action == "fork:push"
  input.principal.kind == "ai_agent"
  input.target.is_isolated_fork == true
  input.target.is_default_branch == false
  input.token.ttl_seconds <= 1800
}

# 本流マージ・本番公開・鍵ローテーションは人間の Passkey 承認が必須
allow if {
  input.action in {"main:merge", "release:publish", "key:rotate"}
  input.principal.kind == "human"
  input.mfa_phishing_resistant == true
  input.approval.webauthn_verified == true
}

# MCP 破壊的操作は人間 Passkey 承認済みかつ RESTRICTED 以外のみ許可
allow if {
  input.action == "mcp:destructive_call"
  input.approval.webauthn_verified == true
  input.classification != "RESTRICTED"
}
