// File: src\cli.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use crate::dedup::OutputFmt;

#[derive(Parser)]
#[command(
    name = "gig",
    version = "1.1.0",
    author = "Hadi Cahyadi <cumulus13@gmail.com>",
    about = "Advanced .gitignore manager + duplicate detector",
    long_about = "gig — .gitignore manager & duplicate value tool\n\n\
        Manage, edit, clean, fetch, diff and inspect .gitignore files.\n\
        Also works as a general-purpose duplicate finder/remover on any\n\
        file, stdin stream, or inline values via `gig dedup`.",
    propagate_version = true,
)]
pub struct Cli {
    /// Path to directory containing .gitignore (default: current dir)
    #[arg(short, long, global = true, value_name = "DIR")]
    pub path: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create or overwrite .gitignore (optionally with defaults + templates)
    Init {
        #[arg(short, long)]
        force: bool,
        #[arg(long)]
        no_defaults: bool,
        #[arg(short, long, value_name = "TEMPLATE", num_args = 1..)]
        templates: Vec<String>,
    },

    /// Add one or more entries to .gitignore
    Add {
        #[arg(required = true, value_name = "ENTRY")]
        entries: Vec<String>,
        #[arg(short, long, value_name = "SECTION")]
        section: Option<String>,
        #[arg(short, long)]
        dry_run: bool,
        #[arg(long)]
        no_backup: bool,
    },

    /// Remove one or more entries from .gitignore
    Remove {
        #[arg(required = true, value_name = "ENTRY")]
        entries: Vec<String>,
        #[arg(short, long, value_name = "SECTION")]
        section: Option<String>,
        #[arg(short, long)]
        dry_run: bool,
        #[arg(long)]
        no_backup: bool,
    },

    /// List entries in .gitignore
    List {
        #[arg(short, long, value_name = "SECTION")]
        section: Option<String>,
        #[arg(short = 'S', long)]
        show_sections: bool,
        #[arg(short, long)]
        raw: bool,
    },

    /// Remove duplicates, normalize blanks, and tidy comments
    Clean {
        #[arg(short, long)]
        dry_run: bool,
        #[arg(long)]
        no_backup: bool,
        #[arg(short, long)]
        aggressive: bool,
    },

    /// Fetch and apply templates from gitignore.io
    Fetch {
        #[arg(value_name = "TEMPLATE", num_args = 0..)]
        templates: Vec<String>,
        #[arg(short, long)]
        append: bool,
        #[arg(short, long)]
        dry_run: bool,
        #[arg(long)]
        no_backup: bool,
        #[arg(short, long)]
        list_available: bool,
    },

    /// Search for entries matching a pattern
    Search {
        #[arg(required = true)]
        query: String,
    },

    /// Show diff between current .gitignore and a backup or another file
    Diff {
        #[arg(value_name = "FILE")]
        other: Option<PathBuf>,
        #[arg(short = 'U', long, default_value = "3")]
        unified: usize,
    },

    /// Open .gitignore in your $EDITOR
    Edit {
        #[arg(short, long, value_name = "EDITOR")]
        editor: Option<String>,
    },

    /// Manage named sections inside .gitignore
    Section {
        #[command(subcommand)]
        sub: SectionCommands,
    },

    /// Manage .gitignore backups
    Backup {
        #[arg(short, long)]
        restore: bool,
        #[arg(short, long)]
        list: bool,
    },

    /// Print a summary of the current .gitignore
    Status,

    /// Sort entries alphabetically (within each section)
    Sort {
        #[arg(short, long)]
        dry_run: bool,
        #[arg(long)]
        no_backup: bool,
    },

    /// Check whether file paths would be ignored by the current .gitignore
    Check {
        #[arg(required = true, value_name = "PATH")]
        patterns: Vec<String>,
    },

    /// Find and remove duplicate values — files, stdin, or inline args
    ///
    /// Works on .gitignore entries when no FILE/-v given (uses current .gitignore).
    /// Or pass any file(s), pipe stdin, or supply values with -v.
    ///
    /// Examples:
    ///   gig dedup                          # dedup current .gitignore in-place
    ///   gig dedup -v a b a c b            # dedup inline values
    ///   gig dedup file.txt --write         # dedup file in-place
    ///   gig dedup analyze                  # analyze .gitignore duplicates
    ///   gig dedup analyze -v a b a c      # analyze inline values
    ///   gig dedup count --sort file.txt   # frequency count
    ///   gig dedup keep --nth -1           # keep last occurrence in .gitignore
    Dedup {
        #[command(subcommand)]
        sub: Option<DedupCommands>,

        /// Input file(s) — omit to use .gitignore (or stdin if piped)
        #[arg(value_name = "FILE", global = false)]
        files: Vec<PathBuf>,

        /// Inline values to deduplicate
        #[arg(short = 'v', long = "value", value_name = "VAL", num_args = 1.., allow_hyphen_values = true)]
        values: Vec<String>,

        /// Field separator (default: newline)
        #[arg(short = 'F', long, default_value = "\n", value_name = "SEP")]
        sep: String,

        /// Case-insensitive comparison
        #[arg(short = 'i', long)]
        ignore_case: bool,

        /// Trim whitespace before comparing
        #[arg(short = 't', long)]
        trim: bool,

        /// Skip blank lines/values
        #[arg(short = 'B', long)]
        skip_blank: bool,

        /// Print only the duplicate values (don't output cleaned list)
        #[arg(short = 'd', long)]
        dupes_only: bool,

        /// Show stats summary
        #[arg(short = 'S', long)]
        stats: bool,

        /// Write result back to file / .gitignore in-place
        #[arg(short = 'w', long)]
        write: bool,

        /// Sort output alphabetically
        #[arg(short = 's', long)]
        sort: bool,

        /// Output format
        #[arg(short = 'f', long, default_value = "plain", value_name = "FMT")]
        format: OutputFmt,

        /// Preview without writing
        #[arg(short = 'n', long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
pub enum SectionCommands {
    /// List all sections
    List,
    /// Add a new empty section
    Add {
        #[arg(required = true)]
        name: String,
    },
    /// Remove a section and optionally keep its entries
    Remove {
        #[arg(required = true)]
        name: String,
        #[arg(short, long)]
        keep_entries: bool,
    },
}

#[derive(Subcommand)]
pub enum DedupCommands {
    /// Analyze duplicates and show a report (no output rewrite)
    Analyze {
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        #[arg(short = 'v', long = "value", value_name = "VAL", num_args = 1..)]
        values: Vec<String>,
        #[arg(short = 'F', long, default_value = "\n")]
        sep: String,
        #[arg(short = 'i', long)]
        ignore_case: bool,
        #[arg(short = 't', long)]
        trim: bool,
        #[arg(short = 'B', long)]
        skip_blank: bool,
        /// Also list all values with their count
        #[arg(short = 'c', long)]
        count: bool,
    },
    /// Count occurrences of each unique value (frequency histogram)
    Count {
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        #[arg(short = 'v', long = "value", value_name = "VAL", num_args = 1..)]
        values: Vec<String>,
        #[arg(short = 'F', long, default_value = "\n")]
        sep: String,
        #[arg(short = 'i', long)]
        ignore_case: bool,
        #[arg(short = 't', long)]
        trim: bool,
        /// Sort by count descending
        #[arg(short = 's', long)]
        sort: bool,
        /// Show only values appearing at least N times
        #[arg(long, default_value = "1", value_name = "N")]
        min: usize,
    },
    /// Keep only the Nth occurrence of each value (default: first; use -1 for last)
    Keep {
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        #[arg(short = 'v', long = "value", value_name = "VAL", num_args = 1..)]
        values: Vec<String>,
        #[arg(short = 'F', long, default_value = "\n")]
        sep: String,
        #[arg(short = 'i', long)]
        ignore_case: bool,
        #[arg(short = 't', long)]
        trim: bool,
        /// Occurrence to keep (1=first, 2=second, -1=last)
        #[arg(short = 'k', long, default_value = "1", allow_hyphen_values = true)]
        nth: i32,
        #[arg(short = 'w', long)]
        write: bool,
        #[arg(short = 'n', long)]
        dry_run: bool,
    },
}
