// SPDX-License-Identifier: MIT OR Apache-2.0

//! Strict workspace-relative path normalization preventing traversal and `.git` access.

use crate::WorkspaceError;

/// Normalize a workspace-relative slash-separated path.
///
/// Strips leading `./` segments and rejects:
/// - empty paths
/// - NUL bytes or backslashes
/// - leading `/` (absolute paths)
/// - Windows drive prefixes (e.g. `C:`)
/// - `..` parent traversal segments
/// - `.git` segments (internal Git metadata must never be exposed or mutated directly)
pub fn normalize_rel_path(input: &str) -> Result<String, WorkspaceError> {
    if input.contains('\0') {
        return Err(WorkspaceError::InvalidPath(
            "path must not contain NUL bytes".into(),
        ));
    }
    if input.contains('\\') {
        return Err(WorkspaceError::InvalidPath(
            "path must use forward slashes ('/'), not backslashes".into(),
        ));
    }
    if input.starts_with('/') {
        return Err(WorkspaceError::InvalidPath(
            "path must be relative to the workspace root".into(),
        ));
    }

    let mut segments = Vec::new();
    for raw in input.split('/') {
        if raw.is_empty() || raw == "." {
            continue;
        }
        if raw == ".." {
            return Err(WorkspaceError::InvalidPath(
                "path must not contain parent traversal ('..')".into(),
            ));
        }
        if raw == ".git" {
            return Err(WorkspaceError::InvalidPath(
                "path must not reference '.git' internals".into(),
            ));
        }
        if segments.is_empty() && raw.len() == 2 {
            let bytes = raw.as_bytes();
            if bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
                return Err(WorkspaceError::InvalidPath(
                    "path must not contain a Windows drive prefix".into(),
                ));
            }
        }
        segments.push(raw);
    }

    if segments.is_empty() {
        return Err(WorkspaceError::InvalidPath(
            "path must not be empty or refer to the root directory".into(),
        ));
    }
    Ok(segments.join("/"))
}

/// Normalize an optional listing prefix (returning `None` for empty / `"."`).
pub fn normalize_prefix(input: Option<&str>) -> Result<Option<String>, WorkspaceError> {
    let Some(raw) = input else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == "./" {
        return Ok(None);
    }
    normalize_rel_path(trimmed).map(Some)
}
