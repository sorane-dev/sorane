// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sans-IO workspace backend abstraction shared across `sorane` CLI, `sorane-mcp`,
//! and `sorane studio`.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod artifacts;
pub mod error;
#[cfg(not(target_arch = "wasm32"))]
pub mod local;
pub mod memory;
pub mod model;
pub mod path;

pub use artifacts::{
    ALLOWED_SMART_HTTP_SERVICES, CloudflareArtifactsTarget, MAX_FORK_TOKEN_TTL_SECONDS,
    ScopedToken, SmartHttpEndpoints, TokenScope, is_protected_default_ref,
};
pub use error::WorkspaceError;
#[cfg(not(target_arch = "wasm32"))]
pub use local::LocalFsBackend;
pub use memory::MemoryBackend;
pub use model::{
    MAX_WORKSPACE_FILE_BYTES, WorkspaceCapabilities, WorkspaceEntry, WorkspaceKind,
    WorkspaceMetadata,
};
pub use path::{normalize_prefix, normalize_rel_path};

/// Unified abstraction over local Git working trees, in-memory sandboxes, browser OPFS,
/// and Cloudflare Artifacts repositories.
pub trait WorkspaceBackend {
    /// Return metadata and capabilities describing this workspace.
    fn metadata(&self) -> WorkspaceMetadata;

    /// Deterministically list workspace entries, optionally filtered by a relative path prefix.
    fn list_entries(&self, prefix: Option<&str>) -> Result<Vec<WorkspaceEntry>, WorkspaceError>;

    /// Read raw file bytes at `rel_path`.
    fn read_file(&self, rel_path: &str) -> Result<Vec<u8>, WorkspaceError>;

    /// Write raw file bytes at `rel_path` (creating intermediate directories as needed).
    fn write_file(&mut self, rel_path: &str, bytes: &[u8]) -> Result<(), WorkspaceError>;

    /// Delete the file at `rel_path`.
    fn delete_file(&mut self, rel_path: &str) -> Result<(), WorkspaceError>;

    /// Read and validate UTF-8 text at `rel_path`.
    fn read_utf8(&self, rel_path: &str) -> Result<String, WorkspaceError> {
        let bytes = self.read_file(rel_path)?;
        String::from_utf8(bytes).map_err(|_| {
            WorkspaceError::InvalidPath(format!("file is not valid UTF-8: {rel_path}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_valid_paths_and_rejects_traversal_and_git() {
        assert_eq!(
            normalize_rel_path("./docs/index.md").unwrap(),
            "docs/index.md"
        );
        assert_eq!(normalize_rel_path("a//b/./c.xml").unwrap(), "a/b/c.xml");

        for bad in [
            "",
            ".",
            "./",
            "/etc/passwd",
            "../secret",
            "docs/../../secret",
            "docs\\file.md",
            ".git/config",
            "sub/.git/HEAD",
            "C:/windows/system32",
            "bad\0name",
        ] {
            assert!(
                normalize_rel_path(bad).is_err(),
                "expected rejection for path {bad:?}"
            );
        }
    }

    #[test]
    fn memory_backend_crud_and_prefix_filtering() {
        let mut ws = MemoryBackend::new("mem")
            .with_file("docs/a.md", b"# A".to_vec())
            .unwrap()
            .with_file("docs/b.md", b"# B".to_vec())
            .unwrap()
            .with_file("notes/c.md", b"# C".to_vec())
            .unwrap();

        assert_eq!(ws.list_entries(None).unwrap().len(), 3);
        let docs = ws.list_entries(Some("docs")).unwrap();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].path, "docs/a.md");
        assert_eq!(ws.read_utf8("./docs/a.md").unwrap(), "# A");

        ws.delete_file("docs/a.md").unwrap();
        assert!(matches!(
            ws.read_file("docs/a.md"),
            Err(WorkspaceError::NotFound(_))
        ));
    }

    #[test]
    fn cloudflare_artifacts_endpoints_and_token_redaction() {
        let target =
            CloudflareArtifactsTarget::new("acct123", "sorane", "doc-agent-run-42").unwrap();
        let endpoints = target.smart_http_endpoints().unwrap();
        assert_eq!(
            endpoints.info_refs_url("git-receive-pack").unwrap(),
            "https://acct123.artifacts.cloudflare.net/git/sorane/doc-agent-run-42.git/info/refs?service=git-receive-pack"
        );
        assert_eq!(
            endpoints.receive_pack_url(),
            "https://acct123.artifacts.cloudflare.net/git/sorane/doc-agent-run-42.git/git-receive-pack"
        );
        assert!(endpoints.info_refs_url("git-upload-pack&evil=1").is_err());

        let token = ScopedToken::new("super-secret-bearer-token", TokenScope::Write, 1800).unwrap();
        assert_eq!(token.scope(), TokenScope::Write);
        assert_eq!(token.ttl_seconds(), 1800);
        assert_eq!(token.expose_secret(), "super-secret-bearer-token");
        assert!(!format!("{token:?}").contains("super-secret-bearer-token"));

        let read_token = ScopedToken::new("read-token", TokenScope::Read, 600).unwrap();
        assert!(target.validate_for_token(&read_token).is_ok());
        assert!(target.validate_for_token(&token).is_err());

        let fork = CloudflareArtifactsTarget::new_isolated_fork(
            "acct123",
            "sorane",
            "doc-agent-run-42",
            "agent/fix-42",
        )
        .unwrap();
        assert!(fork.validate_for_token(&token).is_ok());

        for bad_ttl in [0, 1801, u64::MAX] {
            assert!(ScopedToken::new("tok", TokenScope::Write, bad_ttl).is_err());
        }
        assert!(ScopedToken::new("   ", TokenScope::Read, 60).is_err());
        assert!(ScopedToken::new("tok\r\nX-Injected: 1", TokenScope::Read, 60).is_err());

        assert!(CloudflareArtifactsTarget::new("../bad", "ns", "repo").is_err());
        assert!(CloudflareArtifactsTarget::new("acct", "ns?x=1", "repo").is_err());
        assert!(CloudflareArtifactsTarget::new("acct", "ns", "repo@evil.com").is_err());
        assert!(CloudflareArtifactsTarget::new("acct", "ns", "a..b").is_err());
        assert!(CloudflareArtifactsTarget::new("acct", "ns", "has space").is_err());

        for bad_ref in [
            "main",
            "master",
            "refs/heads/main",
            "refs/heads/MASTER",
            "--flag",
            "a..b",
            "x.lock",
        ] {
            assert!(
                CloudflareArtifactsTarget::new_isolated_fork("acct123", "sorane", "repo", bad_ref)
                    .is_err(),
                "expected rejection for fork ref {bad_ref:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn local_fs_backend_blocks_symlink_escapes_and_targets() {
        use std::os::unix::fs::symlink;

        let unique = format!(
            "sorane-workspace-symlink-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let base = std::env::temp_dir().join(unique);
        let root = base.join("ws");
        let outside = base.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let mut ws = LocalFsBackend::open(&root).unwrap();
        ws.write_file("victim.txt", b"keep").unwrap();

        // 1. Escaping parent symlink with non-existent subdirectory.
        symlink(&outside, root.join("escape")).unwrap();
        assert!(ws.write_file("escape/newdir/pwn.txt", b"x").is_err());
        assert!(!outside.join("newdir").exists());

        // 2. Dangling target symlink pointing outside root.
        symlink(outside.join("pwn.txt"), root.join("dangling")).unwrap();
        assert!(ws.write_file("dangling", b"x").is_err());
        assert!(!outside.join("pwn.txt").exists());

        // 3. In-workspace symlink targeting a regular file.
        symlink(root.join("victim.txt"), root.join("link")).unwrap();
        assert!(ws.read_file("link").is_err());
        assert!(ws.write_file("link", b"overwrite").is_err());
        assert!(ws.delete_file("link").is_err());
        assert_eq!(ws.read_file("victim.txt").unwrap(), b"keep");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn local_fs_backend_crud_and_traversal_rejection() {
        let unique = format!(
            "sorane-workspace-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&dir).unwrap();

        let mut ws = LocalFsBackend::open(&dir).unwrap();
        ws.write_file("chapters/01.md", b"# Ch 1").unwrap();
        ws.write_file("README.md", b"# Root").unwrap();
        assert_eq!(ws.list_entries(None).unwrap().len(), 2);
        assert_eq!(ws.list_entries(Some("chapters")).unwrap().len(), 1);
        assert_eq!(ws.read_utf8("chapters/01.md").unwrap(), "# Ch 1");
        assert!(ws.read_file("../escape").is_err());
        assert!(ws.write_file(".git/config", b"bad").is_err());
        ws.delete_file("chapters/01.md").unwrap();
        assert_eq!(ws.list_entries(None).unwrap().len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
