// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO descriptors for Cloudflare Artifacts (`env.ARTIFACTS`) integration.
//!
//! Reads in Cloudflare Workers go directly through `env.ARTIFACTS` bindings without cloning;
//! writes from browser Studio or remote clients use Git Smart-HTTP with short-lived scoped tokens.

use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::WorkspaceError;

/// Maximum permitted lifetime for a short-lived isolated fork token (30 minutes, `SEC-SYS-03`).
pub const MAX_FORK_TOKEN_TTL_SECONDS: u64 = 1800;

/// Allowlisted Git Smart-HTTP service identifiers.
pub const ALLOWED_SMART_HTTP_SERVICES: &[&str] = &["git-upload-pack", "git-receive-pack"];

const MAX_SEGMENT_LEN: usize = 128;

fn validate_url_segment(label: &str, value: &str, allow_dot: bool) -> Result<(), WorkspaceError> {
    if value.is_empty() || value.len() > MAX_SEGMENT_LEN {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: must be 1..={MAX_SEGMENT_LEN} ASCII characters"
        )));
    }
    if value == "." || value == ".." || value.contains("..") {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: must not contain '.' traversal segments"
        )));
    }
    if value.starts_with('.') || value.ends_with('.') {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: must not start or end with '.'"
        )));
    }
    let Some(first) = value.bytes().next() else {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: empty value"
        )));
    };
    if !first.is_ascii_alphanumeric() {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: must start with an ASCII letter or digit"
        )));
    }
    let valid_chars = value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || (allow_dot && b == b'.'));
    if !valid_chars {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid {label}: contains disallowed characters"
        )));
    }
    Ok(())
}

fn validate_git_ref_name(value: &str) -> Result<(), WorkspaceError> {
    if value.is_empty() || value.len() > MAX_SEGMENT_LEN {
        return Err(WorkspaceError::InvalidConfig(format!(
            "invalid git ref: must be 1..={MAX_SEGMENT_LEN} ASCII characters"
        )));
    }
    if value.starts_with('-')
        || value.starts_with('/')
        || value.ends_with('/')
        || value.contains("..")
        || value.contains("@{")
        || value.contains("//")
        || value.ends_with(".lock")
    {
        return Err(WorkspaceError::InvalidConfig(
            "invalid git ref: disallowed ref syntax".into(),
        ));
    }
    let valid_chars = value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'));
    if !valid_chars {
        return Err(WorkspaceError::InvalidConfig(
            "invalid git ref: contains disallowed characters".into(),
        ));
    }
    Ok(())
}

/// Return `true` if `git_ref` names a protected default branch (`main` or `master`).
pub fn is_protected_default_ref(git_ref: &str) -> bool {
    let branch = git_ref
        .strip_prefix("refs/heads/")
        .unwrap_or(git_ref)
        .to_ascii_lowercase();
    matches!(branch.as_str(), "main" | "master")
}

/// Target repository descriptor for a Cloudflare Artifacts workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudflareArtifactsTarget {
    /// Cloudflare account identifier (subdomain prefix for `artifacts.cloudflare.net`).
    pub account_id: String,
    /// Artifacts namespace name.
    pub namespace: String,
    /// Repository name (or fork name such as `doc-agent-run-42`).
    pub repo: String,
    /// Default Git branch or ref to inspect (e.g. `"main"` or `"fork/run-42"`).
    pub default_ref: String,
    /// Whether this target represents an isolated fork suitable for short-lived write tokens.
    #[serde(default)]
    pub is_isolated_fork: bool,
}

impl CloudflareArtifactsTarget {
    /// Build a validated descriptor targeting the `main` branch (read-only for write tokens).
    pub fn new(
        account_id: impl Into<String>,
        namespace: impl Into<String>,
        repo: impl Into<String>,
    ) -> Result<Self, WorkspaceError> {
        let target = Self {
            account_id: account_id.into(),
            namespace: namespace.into(),
            repo: repo.into(),
            default_ref: "main".to_owned(),
            is_isolated_fork: false,
        };
        target.validate()?;
        Ok(target)
    }

    /// Build a validated descriptor targeting an isolated fork branch (non-default ref).
    pub fn new_isolated_fork(
        account_id: impl Into<String>,
        namespace: impl Into<String>,
        repo: impl Into<String>,
        fork_ref: impl Into<String>,
    ) -> Result<Self, WorkspaceError> {
        let target = Self {
            account_id: account_id.into(),
            namespace: namespace.into(),
            repo: repo.into(),
            default_ref: fork_ref.into(),
            is_isolated_fork: true,
        };
        target.validate()?;
        if is_protected_default_ref(&target.default_ref) {
            return Err(WorkspaceError::InvalidConfig(
                "isolated fork ref must not be a protected default branch".into(),
            ));
        }
        Ok(target)
    }

    /// Validate all URL segments and the Git ref name on this descriptor.
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        validate_url_segment("account_id", &self.account_id, false)?;
        validate_url_segment("namespace", &self.namespace, false)?;
        validate_url_segment("repo", &self.repo, true)?;
        validate_git_ref_name(&self.default_ref)?;
        Ok(())
    }

    /// Validate that `token` is permitted to target this repository descriptor.
    ///
    /// Write tokens are restricted strictly to isolated forks pointing at non-default branches
    /// (`SEC-SYS-03`).
    pub fn validate_for_token(&self, token: &ScopedToken) -> Result<(), WorkspaceError> {
        self.validate()?;
        if token.scope() == TokenScope::Write
            && (!self.is_isolated_fork || is_protected_default_ref(&self.default_ref))
        {
            return Err(WorkspaceError::InvalidConfig(
                "write tokens require an isolated fork targeting a non-default branch".into(),
            ));
        }
        Ok(())
    }

    /// Compute the validated Git Smart-HTTP endpoints for this repository.
    pub fn smart_http_endpoints(&self) -> Result<SmartHttpEndpoints, WorkspaceError> {
        self.validate()?;
        let base = format!(
            "https://{}.artifacts.cloudflare.net/git/{}/{}.git",
            self.account_id, self.namespace, self.repo
        );
        Ok(SmartHttpEndpoints { base_url: base })
    }
}

/// Git Smart-HTTP endpoint URLs for a [`CloudflareArtifactsTarget`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartHttpEndpoints {
    /// Base repository URL (`https://<account>.artifacts.cloudflare.net/git/<ns>/<repo>.git`).
    pub base_url: String,
}

impl SmartHttpEndpoints {
    /// Discovery endpoint for `git-receive-pack` / `git-upload-pack`.
    pub fn info_refs_url(&self, service: &str) -> Result<String, WorkspaceError> {
        if !ALLOWED_SMART_HTTP_SERVICES.contains(&service) {
            return Err(WorkspaceError::InvalidConfig(format!(
                "disallowed Git Smart-HTTP service: '{service}'"
            )));
        }
        Ok(format!("{}/info/refs?service={service}", self.base_url))
    }

    /// Push endpoint used by browser/edge Smart-HTTP packfile writers.
    pub fn receive_pack_url(&self) -> String {
        format!("{}/git-receive-pack", self.base_url)
    }
}

/// Access scope granted by a short-lived Cloudflare Artifacts token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenScope {
    /// Read-only repository access (`read`).
    Read,
    /// Read/write repository access (`write`).
    Write,
}

/// Short-lived bearer token wrapper that zeroizes on drop and redacts [`fmt::Debug`].
#[derive(Clone, PartialEq, Eq)]
pub struct ScopedToken {
    secret: Zeroizing<String>,
    scope: TokenScope,
    ttl_seconds: u64,
}

impl ScopedToken {
    /// Wrap a newly issued scoped token, enforcing non-empty header-safe secrets and
    /// `1 <= ttl_seconds <= MAX_FORK_TOKEN_TTL_SECONDS`.
    pub fn new(
        secret: impl Into<String>,
        scope: TokenScope,
        ttl_seconds: u64,
    ) -> Result<Self, WorkspaceError> {
        let secret = Zeroizing::new(secret.into());
        if secret.trim().is_empty() {
            return Err(WorkspaceError::InvalidConfig(
                "scoped token secret must not be empty".into(),
            ));
        }
        if secret.bytes().any(|b| b < 0x20 || b == 0x7f) {
            return Err(WorkspaceError::InvalidConfig(
                "scoped token secret must not contain control characters".into(),
            ));
        }
        if ttl_seconds == 0 || ttl_seconds > MAX_FORK_TOKEN_TTL_SECONDS {
            return Err(WorkspaceError::InvalidConfig(format!(
                "scoped token ttl_seconds must be in 1..={MAX_FORK_TOKEN_TTL_SECONDS}"
            )));
        }
        Ok(Self {
            secret,
            scope,
            ttl_seconds,
        })
    }

    /// Return the token scope.
    pub fn scope(&self) -> TokenScope {
        self.scope
    }

    /// Return the requested lifetime in seconds.
    pub fn ttl_seconds(&self) -> u64 {
        self.ttl_seconds
    }

    /// Borrow the raw bearer token value for an outgoing `Authorization` header.
    pub fn expose_secret(&self) -> &str {
        self.secret.as_str()
    }
}

impl fmt::Debug for ScopedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScopedToken")
            .field("secret", &"[REDACTED]")
            .field("scope", &self.scope)
            .field("ttl_seconds", &self.ttl_seconds)
            .finish()
    }
}
