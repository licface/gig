//! File: src\main.rs
//! Author: Hadi Cahyadi <cumulus13@gmail.com>
//! Date: 2026-06-25
//! Description: A CLI tool for managing .gitignore files with rich terminal output, smart deduplication, named sections, template fetching, and more.
//! License: MIT

mod cli;
mod gitignore;
mod fetch;
mod config;
mod output;
mod diff;
mod commands;
mod dedup;

use clap::Parser;
use clap_version_flag::colorful_version;
use cli::{Cli, Commands};
use output::print_error;
use std::process;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && (args[1] == "-V" || args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }

    let cli = Cli::parse();
    let path = cli.path.unwrap_or_else(|| std::env::current_dir().unwrap());
    let gi_path = path.join(".gitignore");

    let result = match cli.command {
        Commands::Init { force, no_defaults, templates } =>
            commands::init(&gi_path, force, no_defaults, &templates),
        Commands::Add { entries, section, dry_run, no_backup } =>
            commands::add(&gi_path, &entries, section.as_deref(), dry_run, no_backup),
        Commands::Remove { entries, section, dry_run, no_backup } =>
            commands::remove(&gi_path, &entries, section.as_deref(), dry_run, no_backup),
        Commands::List { section, show_sections, raw } =>
            commands::list(&gi_path, section.as_deref(), show_sections, raw),
        Commands::Clean { dry_run, no_backup, aggressive } =>
            commands::clean(&gi_path, dry_run, no_backup, aggressive),
        Commands::Fetch { templates, append, dry_run, no_backup, list_available } => {
            if list_available { commands::fetch_list() }
            else { commands::fetch(&gi_path, &templates, append, dry_run, no_backup) }
        }
        Commands::Search { query } =>
            commands::search(&gi_path, &query),
        Commands::Diff { other, unified } =>
            commands::diff(&gi_path, other.as_deref(), unified),
        Commands::Edit { editor } =>
            commands::edit(&gi_path, editor.as_deref()),
        Commands::Section { sub } =>
            commands::section_cmd(&gi_path, sub),
        Commands::Backup { restore, list } =>
            commands::backup_cmd(&gi_path, restore, list),
        Commands::Status =>
            commands::status(&gi_path),
        Commands::Sort { dry_run, no_backup } =>
            commands::sort(&gi_path, dry_run, no_backup),
        Commands::Check { patterns } =>
            commands::check(&gi_path, &patterns),
        Commands::Dedup { sub, files, values, sep, ignore_case, trim, skip_blank,
                          dupes_only, stats, write, sort, format, dry_run } =>
            commands::dedup_cmd(
                &gi_path, sub, files, values, sep,
                ignore_case, trim, skip_blank,
                dupes_only, stats, write, sort, format, dry_run,
            ),
    };

    if let Err(e) = result {
        print_error(&e.to_string());
        process::exit(1);
    }
}
