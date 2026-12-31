// SPDX-License-Identifier: MIT OR Apache-2.0

//! Error type returned by [`crate::WorkspaceBackend`] operations.

use std::fmt;

/// Error produced by workspace path validation or backend I/O.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceError {
    /// Path was empty, absolute, escaped the workspace root, or targeted `.git`.
    InvalidPath(String),
    /// Requested entry does not exist in the workspace.
    NotFound(String),
    /// Input or file exceeded [`crate::MAX_WORKSPACE_FILE_BYTES`].
    LimitExceeded(&'static str),
    /// Backend does not allow mutating operations.
    ReadOnly(&'static str),
    /// Configuration, token lifetime, or target descriptor failed validation.
    InvalidConfig(String),
    /// Underlying filesystem or transport failure.
    Io(String),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath(msg)
            | Self::NotFound(msg)
            | Self::InvalidConfig(msg)
            | Self::Io(msg) => f.write_str(msg),
            Self::LimitExceeded(msg) | Self::ReadOnly(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for WorkspaceError {}
