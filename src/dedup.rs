// File: src\dedup.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

//! Duplicate detection and removal — usable on .gitignore entries,
//! arbitrary files, stdin, or inline values.

use crate::output::*;
use colored::*;
use indexmap::IndexMap;
use std::io::{self, BufRead};
use std::path::PathBuf;

// ── Public types ─────────────────────────────────────────────────────────────

pub struct Opts {
    pub ignore_case: bool,
    pub trim: bool,
    pub skip_blank: bool,
}

pub struct DedupResult {
    pub total: usize,
    pub unique: Vec<String>,
    pub removed_count: usize,
    /// canonical key → positions (0-based line indices)
    pub positions: IndexMap<String, Vec<usize>>,
    /// key → first-seen original value
    pub canonical: IndexMap<String, String>,
}

// ── Core logic ───────────────────────────────────────────────────────────────

fn normalize(s: &str, opts: &Opts) -> String {
    let s = if opts.trim { s.trim() } else { s };
    if opts.ignore_case { s.to_lowercase() } else { s.to_string() }
}

pub fn deduplicate(lines: &[String], opts: &Opts) -> DedupResult {
    let mut positions: IndexMap<String, Vec<usize>> = IndexMap::new();
    let mut canonical: IndexMap<String, String> = IndexMap::new();

    for (i, line) in lines.iter().enumerate() {
        if opts.skip_blank && line.trim().is_empty() {
            continue;
        }
        let key = normalize(line, opts);
        positions.entry(key.clone()).or_default().push(i);
        canonical.entry(key).or_insert_with(|| line.clone());
    }

    let total = lines.len();
    let removed_count: usize = positions.values().map(|v| v.len().saturating_sub(1)).sum();
    let unique: Vec<String> = positions.keys().map(|k| canonical[k].clone()).collect();

    DedupResult { total, unique, removed_count, positions, canonical }
}

pub fn keep_nth(lines: &[String], opts: &Opts, nth: i32) -> Vec<String> {
    let mut counts: IndexMap<String, usize> = IndexMap::new();
    for line in lines {
        *counts.entry(normalize(line, opts)).or_default() += 1;
    }
    let mut seen: IndexMap<String, usize> = IndexMap::new();
    let mut result = Vec::new();
    for line in lines {
        let key = normalize(line, opts);
        let occ = seen.entry(key.clone()).or_default();
        *occ += 1;
        let total = counts[&key];
        let keep = if nth >= 0 { nth as usize } else {
            (total as i32 + nth + 1).max(1) as usize
        };
        if *occ == keep {
            result.push(line.clone());
        }
    }
    result
}

// ── Input collection ─────────────────────────────────────────────────────────

pub fn collect_input(
    files: &[PathBuf],
    values: &[String],
    sep: &str,
) -> anyhow::Result<Vec<String>> {
    let real_sep = if sep == r"\n" || sep == "\n" { "\n" } else { sep };

    if !values.is_empty() {
        // If sep is not newline and we have a single value, split it
        if real_sep != "\n" && values.len() == 1 {
            return Ok(values[0].split(real_sep).map(|s| s.to_string()).collect());
        }
        return Ok(values.to_vec());
    }

    if files.is_empty() {
        let stdin = io::stdin();
        let mut lines = Vec::new();
        for line in stdin.lock().lines() {
            let line = line?;
            if real_sep == "\n" {
                lines.push(line);
            } else {
                lines.extend(line.split(real_sep).map(|s| s.to_string()));
            }
        }
        return Ok(lines);
    }

    let mut all = Vec::new();
    for f in files {
        let content = std::fs::read_to_string(f)
            .map_err(|e| anyhow::anyhow!("{}: {}", f.display(), e))?;
        if real_sep == "\n" {
            all.extend(content.lines().map(|s| s.to_string()));
        } else {
            all.extend(content.split(real_sep).map(|s| s.to_string()));
        }
    }
    Ok(all)
}

// ── Output helpers ────────────────────────────────────────────────────────────

pub fn format_output(lines: &[&str], sep: &str, fmt: &OutputFmt) -> String {
    let real_sep = if sep == r"\n" || sep == "\n" { "\n" } else { sep };
    match fmt {
        OutputFmt::Plain => lines.join(real_sep) + "\n",
        OutputFmt::Csv   => lines.join(",") + "\n",
        OutputFmt::Json  => {
            let items: Vec<String> = lines.iter()
                .map(|s| format!("\"{}\"", s.replace('"', "\\\"")))
                .collect();
            format!("[{}]\n", items.join(", "))
        }
    }
}

#[derive(Clone, PartialEq, clap::ValueEnum)]
pub enum OutputFmt {
    Plain,
    Csv,
    Json,
}

// ── Print functions ───────────────────────────────────────────────────────────

pub fn print_analyze(result: &DedupResult, show_count: bool, source_label: &str) {
    let border = "─".repeat(42);
    println!("{}", format!("┌{}┐", border).cyan());
    println!("{}", format!("│  Duplicate Analysis — {:<18}│", source_label).cyan());
    println!("{}", format!("└{}┘", border).cyan());
    println!("  {:<16}: {}", "Total values".bold(),   result.total.to_string().yellow());
    println!("  {:<16}: {}", "Unique values".bold(),  result.unique.len().to_string().green().bold());
    println!("  {:<16}: {}", "Duplicates".bold(),
        if result.removed_count > 0 {
            result.removed_count.to_string().red().bold()
        } else {
            "0 ✓".green().bold()
        }
    );

    if result.removed_count == 0 {
        println!("\n  {} No duplicates found", "✓".green().bold());
        return;
    }

    println!("\n{}", "Duplicate entries:".bold());
    let mut dupes: Vec<(&String, &Vec<usize>)> = result.positions.iter()
        .filter(|(_, p)| p.len() > 1)
        .collect();
    dupes.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

    for (val, positions) in &dupes {
        let lines: Vec<String> = positions.iter().map(|p| (p + 1).to_string()).collect();
        println!("  {} {:>4}×  {}  {}",
            "●".red(),
            positions.len().to_string().red().bold(),
            val.yellow(),
            format!("(lines: {})", lines.join(", ")).dimmed()
        );
    }

    if show_count {
        println!("\n{}", "All values with count:".bold());
        let mut all: Vec<(&String, &Vec<usize>)> = result.positions.iter().collect();
        all.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
        for (val, positions) in &all {
            let mark = if positions.len() > 1 { "●".red() } else { "·".dimmed() };
            println!("  {} {:>4}  {}", mark, positions.len().to_string().yellow(), val);
        }
    }
}

pub fn print_count(result: &DedupResult, sort: bool, min: usize) {
    let mut counts: Vec<(&String, usize)> = result.positions.iter()
        .map(|(k, v)| (k, v.len()))
        .filter(|(_, c)| *c >= min)
        .collect();

    if sort {
        counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    }

    let max_count = counts.iter().map(|(_, c)| *c).max().unwrap_or(1);
    let bar_w = 24usize;

    for (val, count) in &counts {
        let filled = ((*count as f64 / max_count as f64) * bar_w as f64) as usize;
        let bar = format!("{}{}", "█".repeat(filled), "░".repeat(bar_w - filled));
        let bar = if *count > 1 { bar.red().to_string() } else { bar.dimmed().to_string() };
        println!("  {:>4}  {}  {}", count.to_string().yellow().bold(), bar, val);
    }
    println!("\n  {} unique value(s)", counts.len().to_string().bold());
}
