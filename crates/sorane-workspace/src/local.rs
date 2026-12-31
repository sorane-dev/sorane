// SPDX-License-Identifier: MIT OR Apache-2.0

//! Local filesystem [`WorkspaceBackend`] implementation (non-Wasm targets).

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use crate::{
    MAX_WORKSPACE_FILE_BYTES, WorkspaceBackend, WorkspaceCapabilities, WorkspaceEntry,
    WorkspaceError, WorkspaceKind, WorkspaceMetadata,
    path::{normalize_prefix, normalize_rel_path},
};

const IGNORED_DIRS: &[&str] = &[".git", "target", "node_modules"];

/// Workspace backend rooted at a canonicalized local directory.
#[derive(Clone, Debug)]
pub struct LocalFsBackend {
    root: PathBuf,
    name: String,
}

impl LocalFsBackend {
    /// Open an existing directory as a local workspace backend.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let canonical = root.as_ref().canonicalize().map_err(|e| {
            WorkspaceError::Io(format!(
                "failed to open workspace root '{}': {e}",
                root.as_ref().display()
            ))
        })?;
        if !canonical.is_dir() {
            return Err(WorkspaceError::InvalidPath(format!(
                "workspace root is not a directory: {}",
                canonical.display()
            )));
        }
        let name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
            .to_owned();
        Ok(Self {
            root: canonical,
            name,
        })
    }

    /// Return the canonical root directory path.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve_existing(&self, rel_path: &str) -> Result<PathBuf, WorkspaceError> {
        let norm = normalize_rel_path(rel_path)?;
        let mut cur = self.root.clone();
        for comp in Path::new(&norm).components() {
            let Component::Normal(seg) = comp else {
                return Err(WorkspaceError::InvalidPath(format!(
                    "invalid path component in '{norm}'"
                )));
            };
            cur.push(seg);
            let meta = fs::symlink_metadata(&cur).map_err(|e| {
                if e.kind() == ErrorKind::NotFound {
                    WorkspaceError::NotFound(format!("file not found: {norm}"))
                } else {
                    WorkspaceError::Io(format!("failed to stat '{norm}': {e}"))
                }
            })?;
            if meta.file_type().is_symlink() {
                return Err(WorkspaceError::InvalidPath(format!(
                    "path traverses or targets symlink: {norm}"
                )));
            }
        }
        let canonical = cur.canonicalize().map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                WorkspaceError::NotFound(format!("file not found: {norm}"))
            } else {
                WorkspaceError::Io(format!("failed to resolve '{norm}': {e}"))
            }
        })?;
        if !canonical.starts_with(&self.root) {
            return Err(WorkspaceError::InvalidPath(format!(
                "path escapes workspace root via symlink: {norm}"
            )));
        }
        Ok(canonical)
    }

    fn resolve_for_write(&self, rel_path: &str) -> Result<PathBuf, WorkspaceError> {
        let norm = normalize_rel_path(rel_path)?;
        let mut segs: Vec<&OsStr> = Vec::new();
        for comp in Path::new(&norm).components() {
            if let Component::Normal(seg) = comp {
                segs.push(seg);
            } else {
                return Err(WorkspaceError::InvalidPath(format!(
                    "invalid path component in '{norm}'"
                )));
            }
        }
        let mut cur = self.root.clone();
        let mut missing_seen = false;
        let len = segs.len();
        for (idx, seg) in segs.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            cur.push(seg);
            if missing_seen {
                continue;
            }
            match fs::symlink_metadata(&cur) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() {
                        return Err(WorkspaceError::InvalidPath(format!(
                            "path traverses or targets symlink: {norm}"
                        )));
                    }
                    if !is_last && !meta.is_dir() {
                        return Err(WorkspaceError::InvalidPath(format!(
                            "ancestor is not a directory: {norm}"
                        )));
                    }
                    if is_last && meta.is_dir() {
                        return Err(WorkspaceError::InvalidPath(format!(
                            "target path is a directory: {norm}"
                        )));
                    }
                    let canon = cur.canonicalize().map_err(|e| {
                        WorkspaceError::Io(format!("failed to resolve '{norm}': {e}"))
                    })?;
                    if !canon.starts_with(&self.root) {
                        return Err(WorkspaceError::InvalidPath(format!(
                            "path escapes workspace root via symlink: {norm}"
                        )));
                    }
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    missing_seen = true;
                }
                Err(e) => {
                    return Err(WorkspaceError::Io(format!("failed to stat '{norm}': {e}")));
                }
            }
        }
        Ok(cur)
    }

    fn walk_dir(
        &self,
        dir: &Path,
        norm_prefix: Option<&str>,
        prefix_dir: Option<&str>,
        out: &mut Vec<WorkspaceEntry>,
    ) -> Result<(), WorkspaceError> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .map_err(|e| WorkspaceError::Io(format!("failed to read '{}': {e}", dir.display())))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| WorkspaceError::Io(format!("failed to iterate dir: {e}")))?;
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let file_name = entry.file_name();
            let Some(name_str) = file_name.to_str() else {
                continue;
            };
            let file_type = entry
                .file_type()
                .map_err(|e| WorkspaceError::Io(format!("failed to stat '{name_str}': {e}")))?;
            if file_type.is_symlink() {
                continue;
            }
            let full = entry.path();
            if file_type.is_dir() {
                if IGNORED_DIRS.contains(&name_str) {
                    continue;
                }
                self.walk_dir(&full, norm_prefix, prefix_dir, out)?;
            } else if file_type.is_file() {
                let Ok(rel) = full.strip_prefix(&self.root) else {
                    continue;
                };
                let rel_str = rel
                    .components()
                    .filter_map(|c| match c {
                        Component::Normal(s) => s.to_str(),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("/");
                if let Some(p) = norm_prefix
                    && rel_str != p
                    && !prefix_dir.is_some_and(|pd| rel_str.starts_with(pd))
                {
                    continue;
                }
                let meta = entry
                    .metadata()
                    .map_err(|e| WorkspaceError::Io(format!("failed to stat '{rel_str}': {e}")))?;
                out.push(WorkspaceEntry {
                    path: rel_str,
                    is_dir: false,
                    byte_size: meta.len(),
                });
            }
        }
        Ok(())
    }
}

impl WorkspaceBackend for LocalFsBackend {
    fn metadata(&self) -> WorkspaceMetadata {
        WorkspaceMetadata {
            kind: WorkspaceKind::LocalFs,
            name: self.name.clone(),
            capabilities: WorkspaceCapabilities {
                writable: true,
                git_backed: self.root.join(".git").exists(),
            },
        }
    }

    fn list_entries(&self, prefix: Option<&str>) -> Result<Vec<WorkspaceEntry>, WorkspaceError> {
        let norm_prefix = normalize_prefix(prefix)?;
        let prefix_dir = norm_prefix.as_deref().map(|p| format!("{p}/"));
        let mut out = Vec::new();
        self.walk_dir(
            &self.root,
            norm_prefix.as_deref(),
            prefix_dir.as_deref(),
            &mut out,
        )?;
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    fn read_file(&self, rel_path: &str) -> Result<Vec<u8>, WorkspaceError> {
        let path = self.resolve_existing(rel_path)?;
        let meta = fs::metadata(&path)
            .map_err(|e| WorkspaceError::Io(format!("failed to stat '{rel_path}': {e}")))?;
        if !meta.is_file() {
            return Err(WorkspaceError::InvalidPath(format!(
                "path is not a regular file: {rel_path}"
            )));
        }
        if meta.len() > MAX_WORKSPACE_FILE_BYTES as u64 {
            return Err(WorkspaceError::LimitExceeded(
                "file exceeds 32 MiB workspace limit",
            ));
        }
        fs::read(&path).map_err(|e| WorkspaceError::Io(format!("failed to read '{rel_path}': {e}")))
    }

    fn write_file(&mut self, rel_path: &str, bytes: &[u8]) -> Result<(), WorkspaceError> {
        if bytes.len() > MAX_WORKSPACE_FILE_BYTES {
            return Err(WorkspaceError::LimitExceeded(
                "file exceeds 32 MiB workspace limit",
            ));
        }
        let target = self.resolve_for_write(rel_path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                WorkspaceError::Io(format!(
                    "failed to create parent directory '{}': {e}",
                    parent.display()
                ))
            })?;
        }
        fs::write(&target, bytes)
            .map_err(|e| WorkspaceError::Io(format!("failed to write '{rel_path}': {e}")))
    }

    fn delete_file(&mut self, rel_path: &str) -> Result<(), WorkspaceError> {
        let target = self.resolve_existing(rel_path)?;
        let meta = fs::symlink_metadata(&target)
            .map_err(|e| WorkspaceError::Io(format!("failed to stat '{rel_path}': {e}")))?;
        if !meta.file_type().is_file() {
            return Err(WorkspaceError::InvalidPath(format!(
                "path is not a regular file: {rel_path}"
            )));
        }
        fs::remove_file(&target)
            .map_err(|e| WorkspaceError::Io(format!("failed to delete '{rel_path}': {e}")))
    }
}
