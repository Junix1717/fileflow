//! Base domain models.
//!
//! These types are pure data: they never touch the file system, so the
//! classifier and the planner can be tested with values built in memory.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A file found while scanning a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// Full path to the file.
    pub path: PathBuf,
    /// Size in bytes.
    pub size: u64,
    /// Last modification time.
    pub modified: SystemTime,
    /// Creation time, when the platform provides it (it may be missing on
    /// some Linux file systems; use `modified` as the fallback).
    pub created: Option<SystemTime>,
    /// Lowercase extension without the leading dot, if any.
    pub extension: Option<String>,
}

impl FileEntry {
    /// Build an entry, deriving the normalized extension from `path`.
    pub fn new(
        path: impl Into<PathBuf>,
        size: u64,
        modified: SystemTime,
        created: Option<SystemTime>,
    ) -> Self {
        let path = path.into();
        let extension = normalized_extension(&path);
        Self {
            path,
            size,
            modified,
            created,
            extension,
        }
    }
}

/// Return the extension of `path` in lowercase, without the dot.
///
/// Returns `None` when there is no extension (including dotfiles such as
/// `.bashrc`) or when it is not valid UTF-8.
pub fn normalized_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
}

/// Broad file category used to group files by type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// Photos and pictures.
    Images,
    /// Text documents, PDFs, spreadsheets, presentations.
    Documents,
    /// Video files.
    Videos,
    /// Music and other audio.
    Audio,
    /// Compressed archives.
    Archives,
    /// Source code and scripts.
    Code,
    /// Programs and installers.
    Executables,
    /// Anything that fits no other category.
    Other,
}

/// A single, reversible step of a [`Plan`].
///
/// There is intentionally no `Delete` variant: deleting files requires
/// explicit user confirmation and will be modelled separately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// Create a directory (and any missing parents).
    CreateDir {
        /// Directory to create.
        path: PathBuf,
    },
    /// Move a file from one path to another. Never overwrites.
    Move {
        /// Current location.
        from: PathBuf,
        /// Destination.
        to: PathBuf,
    },
}

/// An ordered list of operations, built first and executed later.
///
/// The field is private so the plan can only change through its methods.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    operations: Vec<Operation>,
}

impl Plan {
    /// Create an empty plan.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an operation to the end of the plan.
    pub fn push(&mut self, operation: Operation) {
        self.operations.push(operation);
    }

    /// The operations, in execution order.
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// Number of operations.
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// Whether the plan has no operations.
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_is_lowercased() {
        assert_eq!(
            normalized_extension(Path::new("FOTO.JPG")),
            Some("jpg".to_string())
        );
    }

    #[test]
    fn extension_takes_last_component() {
        assert_eq!(
            normalized_extension(Path::new("backup.tar.gz")),
            Some("gz".to_string())
        );
    }

    #[test]
    fn no_extension_returns_none() {
        assert_eq!(normalized_extension(Path::new("README")), None);
    }

    #[test]
    fn dotfile_has_no_extension() {
        assert_eq!(normalized_extension(Path::new(".bashrc")), None);
    }

    #[test]
    fn file_entry_new_derives_extension() {
        let entry = FileEntry::new("dir/Report.PDF", 10, SystemTime::UNIX_EPOCH, None);
        assert_eq!(entry.extension.as_deref(), Some("pdf"));
        assert_eq!(entry.path, PathBuf::from("dir/Report.PDF"));
    }

    #[test]
    fn new_plan_is_empty() {
        let plan = Plan::new();
        assert!(plan.is_empty());
        assert_eq!(plan.len(), 0);
    }

    #[test]
    fn push_keeps_order() {
        let mut plan = Plan::new();
        let mkdir = Operation::CreateDir {
            path: PathBuf::from("Images"),
        };
        let mv = Operation::Move {
            from: PathBuf::from("a.jpg"),
            to: PathBuf::from("Images/a.jpg"),
        };
        plan.push(mkdir.clone());
        plan.push(mv.clone());

        assert_eq!(plan.len(), 2);
        assert!(!plan.is_empty());
        assert_eq!(plan.operations(), &[mkdir, mv]);
    }
}
