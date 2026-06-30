// File: src\commands.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

use std::path::Path;
use colored::*;
use crate::{
    gitignore::{GitIgnore, backup, backup_latest, backup_dir, list_backups},
    fetch,
    output::*,
    diff as diffmod,
    cli::SectionCommands,
};

pub fn init(gi_path: &Path, force: bool, no_defaults: bool, templates: &[String]) -> anyhow::Result<()> {
    if gi_path.exists() && !force {
        let answer = prompt_confirm(&format!(
            "{} already exists. Overwrite?",
            gi_path.display().to_string().yellow()
        ))?;
        if !answer { return Ok(()); }
    }

    let mut gi = if no_defaults { GitIgnore::empty() } else { GitIgnore::with_defaults() };

    for tpl in templates {
        print_info(&format!("Fetching template: {}", tpl.cyan()));
        match fetch::fetch_template(tpl) {
            Ok(content) => gi.merge_template(tpl, &content),
            Err(e) => print_warn(&format!("Failed to fetch '{}': {}", tpl, e)),
        }
    }

    gi.write(gi_path)?;
    print_success(&format!("Created {} ({} entries)", gi_path.display(), gi.entry_count()));
    Ok(())
}

pub fn add(gi_path: &Path, entries: &[String], section: Option<&str>, dry_run: bool, no_backup: bool) -> anyhow::Result<()> {
    let mut gi = GitIgnore::load_or_empty(gi_path);
    let mut added = 0;
    let mut skipped = 0;

    for entry in entries {
        let entry = entry.trim();
        if entry.is_empty() { continue; }
        if gi.contains(entry) {
            print_warn(&format!("  {} (already exists, skipped)", entry));
            skipped += 1;
        } else {
            if dry_run {
                println!("  {} {}", "+".green().bold(), entry.green());
            } else {
                gi.add_entry(entry, section);
            }
            added += 1;
        }
    }

    if !dry_run {
        if added > 0 {
            if !no_backup && gi_path.exists() { backup(gi_path)?; }
            gi.write(gi_path)?;
        }
        print_success(&format!("Added {} entries, skipped {} duplicates", added, skipped));
    } else {
        println!("{}", format!("[dry-run] Would add {} entries, skip {}", added, skipped).dimmed());
    }
    Ok(())
}

pub fn remove(gi_path: &Path, entries: &[String], section: Option<&str>, dry_run: bool, no_backup: bool) -> anyhow::Result<()> {
    let mut gi = GitIgnore::load(gi_path)?;
    let mut removed = 0;

    for entry in entries {
        if gi.remove_entry(entry.trim(), section) {
            if dry_run {
                println!("  {} {}", "-".red().bold(), entry.red());
            }
            removed += 1;
        } else {
            print_warn(&format!("  '{}' not found", entry));
        }
    }

    if !dry_run {
        if removed > 0 {
            if !no_backup { backup(gi_path)?; }
            gi.write(gi_path)?;
        }
        print_success(&format!("Removed {} entries", removed));
    } else {
        println!("{}", format!("[dry-run] Would remove {} entries", removed).dimmed());
    }
    Ok(())
}

pub fn list(gi_path: &Path, section: Option<&str>, show_sections: bool, raw: bool) -> anyhow::Result<()> {
    let gi = GitIgnore::load(gi_path)?;
    if raw {
        println!("{}", gi.raw_content());
        return Ok(());
    }
    if show_sections || section.is_some() {
        gi.print_sections(section);
    } else {
        gi.print_all();
    }
    Ok(())
}

pub fn clean(gi_path: &Path, dry_run: bool, no_backup: bool, aggressive: bool) -> anyhow::Result<()> {
    let gi = GitIgnore::load(gi_path)?;
    let (cleaned, report) = gi.clean(aggressive);

    if report.duplicates_removed == 0 && report.blanks_removed == 0 && report.comments_normalized == 0 {
        print_success("Already clean — nothing to do");
        return Ok(());
    }

    println!("{}", "Clean report:".bold());
    if report.duplicates_removed > 0 {
        println!("  {} duplicate entries removed", report.duplicates_removed.to_string().yellow());
    }
    if report.blanks_removed > 0 {
        println!("  {} excess blank lines removed", report.blanks_removed.to_string().yellow());
    }
    if report.comments_normalized > 0 {
        println!("  {} comment lines removed (aggressive mode)", report.comments_normalized.to_string().yellow());
    }

    if dry_run {
        println!("{}", "[dry-run] No changes written".dimmed());
        let orig = gi.raw_content();
        let new = cleaned.raw_content();
        diffmod::print_diff(&orig, &new, 3);
    } else {
        if !no_backup { backup(gi_path)?; }
        cleaned.write(gi_path)?;
        print_success("Cleaned successfully");
    }
    Ok(())
}

pub fn fetch(gi_path: &Path, templates: &[String], append: bool, dry_run: bool, no_backup: bool) -> anyhow::Result<()> {
    if templates.is_empty() {
        anyhow::bail!("Specify at least one template. Use `gig fetch --list` to see available templates.");
    }

    if dry_run {
        for tpl in templates {
            print_info(&format!("[dry-run] Would fetch: {}", tpl.cyan()));
        }
        return Ok(());
    }

    if append && gi_path.exists() {
        let mut gi = GitIgnore::load(gi_path)?;
        if !no_backup { backup(gi_path)?; }
        for tpl in templates {
            print_info(&format!("Fetching: {}", tpl.cyan()));
            let content = fetch::fetch_template(tpl)?;
            gi.merge_template(tpl, &content);
        }
        gi.write(gi_path)?;
    } else {
        let mut gi = GitIgnore::empty();
        if gi_path.exists() && !no_backup { backup(gi_path)?; }
        for tpl in templates {
            print_info(&format!("Fetching: {}", tpl.cyan()));
            let content = fetch::fetch_template(tpl)?;
            gi.merge_template(tpl, &content);
        }
        gi.write(gi_path)?;
    }
    print_success(&format!("Fetched {} template(s) → {}", templates.len(), gi_path.display()));
    Ok(())
}

pub fn fetch_list() -> anyhow::Result<()> {
    print_info("Fetching available templates from gitignore.io...");
    let list = fetch::fetch_list()?;
    let cols = 6usize;
    let col_w = list.iter().map(|s| s.len()).max().unwrap_or(10) + 2;
    let per_col = (list.len() + cols - 1) / cols;
    for row in 0..per_col {
        let mut line = String::new();
        for col in 0..cols {
            let idx = col * per_col + row;
            if idx < list.len() {
                // manual padding (no colored width)
                line.push_str(&format!("{}", list[idx].cyan()));
                let pad = col_w.saturating_sub(list[idx].len());
                for _ in 0..pad { line.push(' '); }
            }
        }
        println!("{}", line);
    }
    println!("\n  {} templates available", list.len().to_string().bold());
    Ok(())
}

pub fn search(gi_path: &Path, query: &str) -> anyhow::Result<()> {
    let gi = GitIgnore::load(gi_path)?;
    let results = gi.search(query);
    if results.is_empty() {
        print_warn(&format!("No entries matching '{}'", query));
    } else {
        println!("{}", format!("Matches for '{}':", query).bold());
        for (line_no, entry) in results {
            println!("  {:>4}  {}", line_no.to_string().dimmed(), highlight(entry, query));
        }
    }
    Ok(())
}

pub fn diff(gi_path: &Path, other: Option<&Path>, unified: usize) -> anyhow::Result<()> {
    let current = std::fs::read_to_string(gi_path)
        .map_err(|_| anyhow::anyhow!(".gitignore not found: {}", gi_path.display()))?;

    let (label_old, other_content) = if let Some(p) = other {
        (p.display().to_string(), std::fs::read_to_string(p)?)
    } else {
        let bp = backup_latest(gi_path)
            .ok_or_else(|| anyhow::anyhow!(
                "No backups found in gitignore_backup/. Run `gig backup` first, or pass a file: `gig diff <FILE>`"
            ))?;
        let name = bp.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let content = std::fs::read_to_string(&bp)?;
        (format!("gitignore_backup/{}", name), content)
    };

    println!("{} {}", "---".red(), label_old.red());
    println!("{} {}", "+++".green(), gi_path.display().to_string().green());
    diffmod::print_diff(&other_content, &current, unified);
    Ok(())
}

pub fn edit(gi_path: &Path, editor: Option<&str>) -> anyhow::Result<()> {
    let editor = editor
        .map(|s| s.to_string())
        .or_else(|| std::env::var("VISUAL").ok())
        .or_else(|| std::env::var("EDITOR").ok())
        .unwrap_or_else(|| {
            if cfg!(windows) { "notepad".to_string() } else { "nano".to_string() }
        });

    if !gi_path.exists() {
        GitIgnore::empty().write(gi_path)?;
    }
    backup(gi_path)?;
    let status = std::process::Command::new(&editor).arg(gi_path).status()
        .map_err(|e| anyhow::anyhow!("Failed to launch '{}': {}", editor, e))?;
    if status.success() {
        print_success(&format!("Saved via {}", editor));
    } else {
        print_warn("Editor exited with non-zero status");
    }
    Ok(())
}

pub fn section_cmd(gi_path: &Path, sub: SectionCommands) -> anyhow::Result<()> {
    match sub {
        SectionCommands::List => {
            let gi = GitIgnore::load(gi_path)?;
            let sections = gi.sections();
            if sections.is_empty() {
                print_warn("No named sections found. Add one with: gig section add <NAME>");
                print_info("Sections use the format: # === Name ===");
            } else {
                println!("{}", "Sections:".bold());
                for s in &sections {
                    println!("  {} {}", "§".cyan().bold(), s.bold());
                }
                println!("  {} total", sections.len());
            }
        }
        SectionCommands::Add { name } => {
            let mut gi = GitIgnore::load_or_empty(gi_path);
            backup(gi_path)?;
            gi.add_section(&name);
            gi.write(gi_path)?;
            print_success(&format!("Section '{}' added", name));
        }
        SectionCommands::Remove { name, keep_entries } => {
            let mut gi = GitIgnore::load(gi_path)?;
            backup(gi_path)?;
            gi.remove_section(&name, keep_entries);
            gi.write(gi_path)?;
            let note = if keep_entries { " (entries kept)" } else { "" };
            print_success(&format!("Section '{}' removed{}", name, note));
        }
    }
    Ok(())
}

pub fn backup_cmd(gi_path: &Path, restore: bool, list: bool) -> anyhow::Result<()> {
    let bdir = backup_dir(gi_path);

    if list {
        let backups = list_backups(gi_path);
        println!("{} {}", "Backup dir:".bold(), bdir.display().to_string().cyan());
        if backups.is_empty() {
            print_warn("No backups found");
        } else {
            println!("{}", format!("Backups (newest first) — {} total:", backups.len()).bold());
            for b in &backups {
                let meta = std::fs::metadata(b).ok();
                let size = meta.map(|m| format!("{} B", m.len())).unwrap_or_default();
                let name = b.file_name().and_then(|n| n.to_str()).unwrap_or("");
                println!("  {}  {}", name.cyan(), size.dimmed());
            }
        }
    } else if restore {
        let backups = list_backups(gi_path);
        if backups.is_empty() {
            anyhow::bail!("No backups found in {}", bdir.display());
        }
        let latest = &backups[0];
        std::fs::copy(latest, gi_path)?;
        let name = latest.file_name().and_then(|n| n.to_str()).unwrap_or("");
        print_success(&format!("Restored from gitignore_backup/{}", name));
    } else {
        let dest = backup(gi_path)?;
        let name = dest.file_name().and_then(|n| n.to_str()).unwrap_or("");
        print_success(&format!("Backed up → gitignore_backup/{}", name));
    }
    Ok(())
}

pub fn status(gi_path: &Path) -> anyhow::Result<()> {
    let border = "─".repeat(40);
    println!("{}", format!("┌{}┐", border).cyan());
    println!("{}", format!("│  gig status — .gitignore{:<15}│", "").cyan());
    println!("{}", format!("└{}┘", border).cyan());

    if !gi_path.exists() {
        print_warn(&format!("{} does not exist", gi_path.display()));
        println!("  Run `{}` to create one", "gig init".cyan().bold());
        return Ok(());
    }
    let gi = GitIgnore::load(gi_path)?;
    let stat = gi.stats();
    let meta = std::fs::metadata(gi_path)?;

    println!("  {:<14}: {}", "Path".bold(), gi_path.display().to_string().cyan());
    println!("  {:<14}: {} bytes", "Size".bold(), meta.len().to_string().yellow());
    println!("  {:<14}: {}", "Entries".bold(), stat.entries.to_string().green().bold());
    println!("  {:<14}: {}", "Comments".bold(), stat.comments.to_string().dimmed());
    println!("  {:<14}: {}", "Blank lines".bold(), stat.blanks.to_string().dimmed());
    println!("  {:<14}: {}", "Sections".bold(), stat.sections.to_string().blue().bold());
    println!("  {:<14}: {}", "Duplicates".bold(), if stat.duplicates > 0 {
        format!("{} ← run `gig clean`", stat.duplicates).red().bold().to_string()
    } else {
        "none ✓".green().to_string()
    });

    let bdir = backup_dir(gi_path);
    let backups = list_backups(gi_path);
    println!("  {:<14}: {}  ({})",
        "Backups".bold(),
        backups.len().to_string().yellow(),
        bdir.display().to_string().dimmed()
    );
    Ok(())
}

pub fn sort(gi_path: &Path, dry_run: bool, no_backup: bool) -> anyhow::Result<()> {
    let gi = GitIgnore::load(gi_path)?;
    let sorted = gi.sorted();
    if dry_run {
        println!("{}", "[dry-run] Would sort entries alphabetically within sections:".dimmed());
        let orig = gi.raw_content();
        let new = sorted.raw_content();
        diffmod::print_diff(&orig, &new, 3);
    } else {
        if !no_backup { backup(gi_path)?; }
        sorted.write(gi_path)?;
        print_success("Sorted entries alphabetically within sections");
    }
    Ok(())
}

pub fn check(gi_path: &Path, patterns: &[String]) -> anyhow::Result<()> {
    let gi = GitIgnore::load(gi_path)?;
    println!("{}", "Pattern match check:".bold());
    let mut ignored = 0;
    let mut not_ignored = 0;
    for pattern in patterns {
        let matched = gi.would_match(pattern);
        if matched {
            println!("  {} {:<40} {}", "✓".green().bold(), pattern.green(), "would be ignored".green().dimmed());
            ignored += 1;
        } else {
            println!("  {} {:<40} {}", "✗".red().bold(), pattern.red(), "NOT ignored".red().dimmed());
            not_ignored += 1;
        }
    }
    println!("\n  {} ignored, {} not ignored", ignored.to_string().green(), not_ignored.to_string().red());
    Ok(())
}

fn highlight(s: &str, query: &str) -> String {
    let lower = s.to_lowercase();
    let q = query.to_lowercase();
    if let Some(pos) = lower.find(&q) {
        let end = pos + q.len();
        if end <= s.len() {
            return format!("{}{}{}", &s[..pos], s[pos..end].yellow().bold(), &s[end..]);
        }
    }
    s.green().to_string()
}

// ── Dedup command ─────────────────────────────────────────────────────────────

pub fn dedup_cmd(
    gi_path: &Path,
    sub: Option<crate::cli::DedupCommands>,
    files: Vec<std::path::PathBuf>,
    values: Vec<String>,
    sep: String,
    ignore_case: bool,
    trim: bool,
    skip_blank: bool,
    dupes_only: bool,
    stats: bool,
    write: bool,
    sort: bool,
    format: crate::dedup::OutputFmt,
    dry_run: bool,
) -> anyhow::Result<()> {
    use crate::cli::DedupCommands;
    use crate::dedup::{self, Opts, OutputFmt};
    use colored::*;

    // ── Subcommands ──────────────────────────────────────────────────────────
    if let Some(sub) = sub {
        return match sub {
            DedupCommands::Analyze { files, values, sep, ignore_case, trim, skip_blank, count } => {
                let (input, label) = resolve_input(gi_path, &files, &values, &sep)?;
                let opts = Opts { ignore_case, trim, skip_blank };
                let result = dedup::deduplicate(&input, &opts);
                dedup::print_analyze(&result, count, &label);
                Ok(())
            }
            DedupCommands::Count { files, values, sep, ignore_case, trim, sort, min } => {
                let (input, _) = resolve_input(gi_path, &files, &values, &sep)?;
                let opts = Opts { ignore_case, trim, skip_blank: false };
                let result = dedup::deduplicate(&input, &opts);
                dedup::print_count(&result, sort, min);
                Ok(())
            }
            DedupCommands::Keep { files, values, sep, ignore_case, trim, nth, write, dry_run } => {
                let (input, label) = resolve_input(gi_path, &files, &values, &sep)?;
                let opts = Opts { ignore_case, trim, skip_blank: false };
                let out = dedup::keep_nth(&input, &opts, nth);

                if dry_run {
                    println!("{}", format!("[dry-run] Would keep occurrence #{} from {}", nth, label).dimmed());
                    for line in &out { println!("  {}", line.green()); }
                } else if write {
                    write_result(gi_path, &files, &values, &out, &sep)?;
                    print_success(&format!("Kept occurrence #{} — wrote {} lines", nth, out.len()));
                } else {
                    for line in &out { println!("{}", line); }
                }
                Ok(())
            }
        };
    }

    // ── Default: deduplicate and output / write ───────────────────────────────
    let (input, label) = resolve_input(gi_path, &files, &values, &sep)?;
    let opts = Opts { ignore_case, trim, skip_blank };
    let result = dedup::deduplicate(&input, &opts);

    if dupes_only {
        let dupes: Vec<&String> = result.positions.iter()
            .filter(|(_, v)| v.len() > 1)
            .map(|(k, _)| k)
            .collect();
        for d in &dupes { println!("{}", d.red()); }
        return Ok(());
    }

    if stats {
        eprintln!("{} source={} total={} unique={} removed={}",
            "◆".cyan(),
            label.cyan(),
            result.total.to_string().yellow(),
            result.unique.len().to_string().green(),
            result.removed_count.to_string().red().bold()
        );
    }

    let mut out: Vec<String> = result.unique.clone();
    if sort { out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase())); }

    let refs: Vec<&str> = out.iter().map(|s| s.as_str()).collect();
    let content = dedup::format_output(&refs, &sep, &format);

    if write || (files.is_empty() && values.is_empty()) {
        // write mode: either explicit --write, or default to .gitignore when no other input
        if dry_run {
            println!("{}", format!("[dry-run] Would write {} unique lines to {}", out.len(), label).dimmed());
            for line in &out { println!("  {}", line.green()); }
        } else {
            write_result(gi_path, &files, &values, &out, &sep)?;
            if result.removed_count > 0 {
                print_success(&format!("Removed {} duplicate(s) from {} — {} unique entries remain",
                    result.removed_count, label, out.len()));
            } else {
                print_success(&format!("{} is already clean — no duplicates found", label));
            }
        }
    } else {
        print!("{}", content);
        if !content.ends_with('\n') { println!(); }
    }

    Ok(())
}

/// Resolve input: if no files/values given, use .gitignore as source.
fn resolve_input(
    gi_path: &Path,
    files: &[std::path::PathBuf],
    values: &[String],
    sep: &str,
) -> anyhow::Result<(Vec<String>, String)> {
    use crate::dedup;
    if files.is_empty() && values.is_empty() {
        // Default: use .gitignore
        let content = std::fs::read_to_string(gi_path)
            .map_err(|_| anyhow::anyhow!(".gitignore not found at {}", gi_path.display()))?;
        let lines = content.lines().map(|s| s.to_string()).collect();
        let label = gi_path.display().to_string();
        return Ok((lines, label));
    }
    let label = if !files.is_empty() {
        files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join(", ")
    } else {
        "inline values".to_string()
    };
    let lines = dedup::collect_input(files, values, sep)?;
    Ok((lines, label))
}

/// Write deduplicated output back to the right target.
fn write_result(
    gi_path: &Path,
    files: &[std::path::PathBuf],
    values: &[String],
    out: &[String],
    _sep: &str,
) -> anyhow::Result<()> {
    use crate::gitignore::backup;
    let content = out.join("\n") + "\n";

    if files.is_empty() && values.is_empty() {
        // Write back to .gitignore
        backup(gi_path)?;
        std::fs::write(gi_path, &content)?;
    } else {
        for f in files {
            backup(f)?;
            std::fs::write(f, &content)?;
        }
    }
    Ok(())
}
