// SPDX-License-Identifier: MIT OR Apache-2.0

//! Shared metadata and entry types for [`crate::WorkspaceBackend`] implementations.

use serde::{Deserialize, Serialize};

/// Maximum single-file payload size accepted by workspace backends (32 MiB).
pub const MAX_WORKSPACE_FILE_BYTES: usize = 32 * 1024 * 1024;

/// Backing storage flavor of a workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceKind {
    /// In-memory workspace (tests, ephemeral previews, Wasm sandboxes).
    Memory,
    /// Local filesystem directory or Git working tree.
    LocalFs,
    /// Browser Origin Private File System (OPFS) / File System Access API.
    BrowserOpfs,
    /// Cloudflare Artifacts Git repository binding (`env.ARTIFACTS`).
    CloudflareArtifacts,
}

/// Capabilities exposed by a workspace backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceCapabilities {
    /// True if `write_file` and `delete_file` are supported.
    pub writable: bool,
    /// True if the backend is backed by a Git repository (history/branching).
    pub git_backed: bool,
}

/// Descriptive metadata returned by [`crate::WorkspaceBackend::metadata`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceMetadata {
    /// Storage flavor.
    pub kind: WorkspaceKind,
    /// Human-readable workspace label.
    pub name: String,
    /// Supported capabilities.
    pub capabilities: WorkspaceCapabilities,
}

/// Single entry returned by [`crate::WorkspaceBackend::list_entries`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceEntry {
    /// Normalized slash-separated relative path.
    pub path: String,
    /// True when the entry represents a directory.
    pub is_dir: bool,
    /// Byte length for files (`0` for directories).
    pub byte_size: u64,
}
