//! Library error type.
//!
//! Every fallible function in the library returns [`Result<T>`], so callers
//! deal with a single error type. New variants are added as each phase needs
//! them, never ahead of time.

use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Errors produced by the FileFlow library.
#[derive(Debug, Error)]
pub enum FileFlowError {
    /// An I/O operation failed on a specific path.
    ///
    /// `std::io::Error` alone does not say *which* file failed, so the path
    /// is kept alongside it.
    #[error("I/O error at {}: {source}", path.display())]
    Io {
        /// Path the operation was acting on.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// A path that must be a directory is not one.
    #[error("not a directory: {}", .0.display())]
    NotADirectory(PathBuf),
}

impl FileFlowError {
    /// Wrap an [`io::Error`] together with the path that caused it.
    pub fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

/// Shorthand for `std::result::Result<T, FileFlowError>`.
pub type Result<T> = std::result::Result<T, FileFlowError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_message_includes_path() {
        let err = FileFlowError::io(
            "missing.txt",
            io::Error::new(io::ErrorKind::NotFound, "not found"),
        );
        let msg = err.to_string();
        assert!(msg.contains("missing.txt"), "got: {msg}");
        assert!(msg.contains("not found"), "got: {msg}");
    }

    #[test]
    fn io_error_exposes_source() {
        use std::error::Error as _;
        let err = FileFlowError::io("a", io::Error::other("boom"));
        assert!(err.source().is_some());
    }
}
