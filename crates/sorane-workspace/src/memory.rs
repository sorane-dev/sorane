// SPDX-License-Identifier: MIT OR Apache-2.0

//! In-memory [`WorkspaceBackend`] implementation for tests, ephemeral previews, and Wasm sandboxes.

use std::collections::BTreeMap;

use crate::{
    MAX_WORKSPACE_FILE_BYTES, WorkspaceBackend, WorkspaceCapabilities, WorkspaceEntry,
    WorkspaceError, WorkspaceKind, WorkspaceMetadata,
    path::{normalize_prefix, normalize_rel_path},
};

/// Deterministic in-memory workspace backed by a sorted `BTreeMap`.
#[derive(Clone, Debug, Default)]
pub struct MemoryBackend {
    name: String,
    files: BTreeMap<String, Vec<u8>>,
}

impl MemoryBackend {
    /// Create a new empty in-memory workspace with the given display name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            files: BTreeMap::new(),
        }
    }

    /// Builder-style helper to insert an initial file payload (returns error on invalid path or size).
    pub fn with_file(
        mut self,
        rel_path: &str,
        bytes: impl Into<Vec<u8>>,
    ) -> Result<Self, WorkspaceError> {
        let data = bytes.into();
        self.write_file(rel_path, &data)?;
        Ok(self)
    }
}

impl WorkspaceBackend for MemoryBackend {
    fn metadata(&self) -> WorkspaceMetadata {
        WorkspaceMetadata {
            kind: WorkspaceKind::Memory,
            name: self.name.clone(),
            capabilities: WorkspaceCapabilities {
                writable: true,
                git_backed: false,
            },
        }
    }

    fn list_entries(&self, prefix: Option<&str>) -> Result<Vec<WorkspaceEntry>, WorkspaceError> {
        let norm_prefix = normalize_prefix(prefix)?;
        let prefix_dir = norm_prefix.as_deref().map(|p| format!("{p}/"));
        let mut out = Vec::new();
        for (path, data) in &self.files {
            if let Some(p) = norm_prefix.as_deref()
                && path != p
                && !prefix_dir
                    .as_deref()
                    .is_some_and(|dir| path.starts_with(dir))
            {
                continue;
            }
            out.push(WorkspaceEntry {
                path: path.clone(),
                is_dir: false,
                byte_size: data.len() as u64,
            });
        }
        Ok(out)
    }

    fn read_file(&self, rel_path: &str) -> Result<Vec<u8>, WorkspaceError> {
        let key = normalize_rel_path(rel_path)?;
        self.files
            .get(&key)
            .cloned()
            .ok_or_else(|| WorkspaceError::NotFound(format!("file not found: {key}")))
    }

    fn write_file(&mut self, rel_path: &str, bytes: &[u8]) -> Result<(), WorkspaceError> {
        if bytes.len() > MAX_WORKSPACE_FILE_BYTES {
            return Err(WorkspaceError::LimitExceeded(
                "file exceeds 32 MiB workspace limit",
            ));
        }
        let key = normalize_rel_path(rel_path)?;
        self.files.insert(key, bytes.to_vec());
        Ok(())
    }

    fn delete_file(&mut self, rel_path: &str) -> Result<(), WorkspaceError> {
        let key = normalize_rel_path(rel_path)?;
        self.files
            .remove(&key)
            .map(|_| ())
            .ok_or_else(|| WorkspaceError::NotFound(format!("file not found: {key}")))
    }
}
