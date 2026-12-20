//! Command-line interface definition.
//!
//! This module only describes the arguments; it contains no logic.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Organize files and directories with configurable rules.
#[derive(Debug, Parser)]
#[command(name = "fileflow", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Available subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// List the files in a directory with their metadata.
    Scan {
        /// Directory to scan.
        path: PathBuf,
        /// Descend into subdirectories.
        #[arg(short, long)]
        recursive: bool,
    },
    /// Organize the files in a directory.
    Organize {
        /// Directory to organize.
        path: PathBuf,
        /// Print the plan without touching any file.
        #[arg(long)]
        dry_run: bool,
    },
    /// Revert a previous organization.
    Undo {
        /// Revert the most recent session.
        #[arg(long)]
        last: bool,
    },
    /// Find duplicate files.
    Duplicates {
        /// Directory to search.
        path: PathBuf,
    },
    /// Watch a directory and organize new files as they arrive.
    Watch {
        /// Directory to watch.
        path: PathBuf,
    },
    /// Show storage statistics by category.
    Stats {
        /// Directory to analyze.
        path: PathBuf,
    },
}

impl Command {
    /// Subcommand name as typed by the user.
    pub fn name(&self) -> &'static str {
        match self {
            Command::Scan { .. } => "scan",
            Command::Organize { .. } => "organize",
            Command::Undo { .. } => "undo",
            Command::Duplicates { .. } => "duplicates",
            Command::Watch { .. } => "watch",
            Command::Stats { .. } => "stats",
        }
    }
}
