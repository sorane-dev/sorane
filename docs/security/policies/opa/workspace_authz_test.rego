# SPDX-License-Identifier: MIT OR Apache-2.0
package secstd.authz.workspace_test

import data.secstd.authz.workspace
import rego.v1

test_allow_repo_read_mfa if {
  workspace.allow with input as {
    "action": "repo:read",
    "authenticated": true,
    "mfa_phishing_resistant": true,
    "repo": "sorane-dev/sorane",
    "principal": {"kind": "human", "allowed_repos": ["sorane-dev/sorane"]},
  }
}

test_deny_repo_read_unlisted if {
  not workspace.allow with input as {
    "action": "repo:read",
    "authenticated": true,
    "mfa_phishing_resistant": true,
    "repo": "sorane-dev/send",
    "principal": {"kind": "human", "allowed_repos": ["sorane-dev/sorane"]},
  }
}

test_allow_ai_fork_push_within_ttl if {
  workspace.allow with input as {
    "action": "fork:push",
    "principal": {"kind": "ai_agent"},
    "target": {"is_isolated_fork": true, "is_default_branch": false},
    "token": {"ttl_seconds": 1800},
  }
}

test_deny_ai_fork_push_over_ttl if {
  not workspace.allow with input as {
    "action": "fork:push",
    "principal": {"kind": "ai_agent"},
    "target": {"is_isolated_fork": true, "is_default_branch": false},
    "token": {"ttl_seconds": 1801},
  }
}

test_deny_ai_default_branch_push if {
  not workspace.allow with input as {
    "action": "fork:push",
    "principal": {"kind": "ai_agent"},
    "target": {"is_isolated_fork": true, "is_default_branch": true},
    "token": {"ttl_seconds": 900},
  }
}

test_deny_ai_main_merge if {
  not workspace.allow with input as {
    "action": "main:merge",
    "principal": {"kind": "ai_agent"},
    "mfa_phishing_resistant": true,
    "approval": {"webauthn_verified": true},
  }
}

test_allow_human_release_with_passkey if {
  workspace.allow with input as {
    "action": "release:publish",
    "principal": {"kind": "human"},
    "mfa_phishing_resistant": true,
    "approval": {"webauthn_verified": true},
  }
}

test_deny_human_release_without_passkey if {
  not workspace.allow with input as {
    "action": "release:publish",
    "principal": {"kind": "human"},
    "mfa_phishing_resistant": true,
    "approval": {"webauthn_verified": false},
  }
}

test_allow_mcp_destructive_with_approval if {
  workspace.allow with input as {
    "action": "mcp:destructive_call",
    "approval": {"webauthn_verified": true},
    "classification": "INTERNAL",
  }
}

test_deny_mcp_destructive_restricted if {
  not workspace.allow with input as {
    "action": "mcp:destructive_call",
    "approval": {"webauthn_verified": true},
    "classification": "RESTRICTED",
  }
}
