// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO descriptors for Cloudflare Artifacts (`env.ARTIFACTS`) integration.
//!
//! Reads in Cloudflare Workers go directly through `env.ARTIFACTS` bindings without cloning;
//! writes from browser Studio or remote clients use Git Smart-HTTP with short-lived scoped tokens.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Target repository descriptor for a Cloudflare Artifacts workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudflareArtifactsTarget {
    /// Cloudflare account identifier (subdomain prefix for `artifacts.cloudflare.net`).
    pub account_id: String,
    /// Artifacts namespace name.
    pub namespace: String,
    /// Repository name (or fork name such as `doc-agent-run-42`).
    pub repo: String,
    /// Default Git branch or ref to inspect (e.g. `"main"`).
    pub default_ref: String,
}

impl CloudflareArtifactsTarget {
    /// Build a new descriptor targeting the `main` branch.
    pub fn new(
        account_id: impl Into<String>,
        namespace: impl Into<String>,
        repo: impl Into<String>,
    ) -> Self {
        Self {
            account_id: account_id.into(),
            namespace: namespace.into(),
            repo: repo.into(),
            default_ref: "main".to_owned(),
        }
    }

    /// Compute the Git Smart-HTTP endpoints for this repository.
    pub fn smart_http_endpoints(&self) -> SmartHttpEndpoints {
        let base = format!(
            "https://{}.artifacts.cloudflare.net/git/{}/{}.git",
            self.account_id, self.namespace, self.repo
        );
        SmartHttpEndpoints { base_url: base }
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
    pub fn info_refs_url(&self, service: &str) -> String {
        format!("{}/info/refs?service={service}", self.base_url)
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

/// Short-lived bearer token wrapper whose [`fmt::Debug`] implementation redacts the secret.
#[derive(Clone, PartialEq, Eq)]
pub struct ScopedToken {
    secret: String,
    scope: TokenScope,
    ttl_seconds: u64,
}

impl ScopedToken {
    /// Wrap a newly issued scoped token.
    pub fn new(secret: impl Into<String>, scope: TokenScope, ttl_seconds: u64) -> Self {
        Self {
            secret: secret.into(),
            scope,
            ttl_seconds,
        }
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
        &self.secret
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
