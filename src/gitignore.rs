// File: src\gitignore.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use colored::*;
use chrono::Local;

/// A single logical line in a .gitignore file
#[derive(Debug, Clone)]
pub enum Line {
    /// A real ignore pattern (non-empty, non-comment)
    Entry(String),
    /// A comment line (starts with #)
    Comment(String),
    /// A blank line
    Blank,
    /// A section header comment  `# === Name ===`
    SectionHeader(String),
}

impl Line {
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Line::Blank;
        }
        if trimmed.starts_with('#') {
            let inner = trimmed.trim_start_matches('#').trim();
            if inner.starts_with("===") && inner.ends_with("===") {
                let name = inner.trim_matches('=').trim().to_string();
                return Line::SectionHeader(name);
            }
            return Line::Comment(trimmed.to_string());
        }
        Line::Entry(trimmed.to_string())
    }

    pub fn to_raw(&self) -> String {
        match self {
            Line::Entry(s) => s.clone(),
            Line::Comment(s) => s.clone(),
            Line::Blank => String::new(),
            Line::SectionHeader(name) => format!("# === {} ===", name),
        }
    }

    pub fn is_entry(&self) -> bool { matches!(self, Line::Entry(_)) }
    pub fn entry_value(&self) -> Option<&str> {
        if let Line::Entry(s) = self { Some(s) } else { None }
    }
    pub fn is_blank(&self) -> bool { matches!(self, Line::Blank) }
    pub fn is_section_header(&self) -> bool { matches!(self, Line::SectionHeader(_)) }
    pub fn section_name(&self) -> Option<&str> {
        if let Line::SectionHeader(n) = self { Some(n) } else { None }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GitIgnore {
    lines: Vec<Line>,
}

#[derive(Debug, Default)]
pub struct CleanReport {
    pub duplicates_removed: usize,
    pub blanks_removed: usize,
    pub comments_normalized: usize,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub entries: usize,
    pub comments: usize,
    pub blanks: usize,
    pub sections: usize,
    pub duplicates: usize,
}

impl GitIgnore {
    pub fn empty() -> Self { Self::default() }

    pub fn with_defaults() -> Self {
        let defaults = vec![
            "# === Common ===",
            "# OS / editor junk",
            ".DS_Store",
            "Thumbs.db",
            "desktop.ini",
            ".idea/",
            ".vscode/",
            "*.swp",
            "*.swo",
            "*~",
            "",
            "# === Logs & temps ===",
            "*.log",
            "*.tmp",
            "*.temp",
            "",
            "# === Build outputs ===",
            "dist/",
            "build/",
            "out/",
            "target/",
            "",
            "# === Environment ===",
            ".env",
            ".env.local",
            ".env.*.local",
        ];
        Self::from_lines(&defaults.join("\n"))
    }

    pub fn from_lines(content: &str) -> Self {
        let lines = content.lines().map(Line::parse).collect();
        Self { lines }
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|_| anyhow::anyhow!(".gitignore not found at {}", path.display()))?;
        Ok(Self::from_lines(&content))
    }

    pub fn load_or_empty(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .map(|c| Self::from_lines(&c))
            .unwrap_or_default()
    }

    pub fn write(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.raw_content())?;
        Ok(())
    }

    pub fn raw_content(&self) -> String {
        let mut out: Vec<String> = self.lines.iter().map(|l| l.to_raw()).collect();
        // Ensure trailing newline
        if out.last().map(|l| !l.is_empty()).unwrap_or(false) {
            out.push(String::new());
        }
        out.join("\n")
    }

    pub fn entry_count(&self) -> usize {
        self.lines.iter().filter(|l| l.is_entry()).count()
    }

    pub fn contains(&self, entry: &str) -> bool {
        self.lines.iter().any(|l| l.entry_value() == Some(entry))
    }

    /// Add an entry, optionally under a named section
    pub fn add_entry(&mut self, entry: &str, section: Option<&str>) {
        if self.contains(entry) { return; }
        if let Some(sec) = section {
            // Find the section header; insert after it (before next section or EOF)
            let pos = self.lines.iter().position(|l| l.section_name() == Some(sec));
            if let Some(start) = pos {
                // Find next section header or end
                let end = self.lines[start+1..].iter().position(|l| l.is_section_header())
                    .map(|p| start + 1 + p)
                    .unwrap_or(self.lines.len());
                // Insert before any trailing blank at end of section
                let insert_at = if end > 0 && self.lines[end-1].is_blank() { end - 1 } else { end };
                self.lines.insert(insert_at, Line::Entry(entry.to_string()));
                return;
            }
            // Section not found — create it
            if !self.lines.is_empty() && !self.lines.last().unwrap().is_blank() {
                self.lines.push(Line::Blank);
            }
            self.lines.push(Line::SectionHeader(sec.to_string()));
            self.lines.push(Line::Entry(entry.to_string()));
            self.lines.push(Line::Blank);
            return;
        }
        // Append to end
        if !self.lines.is_empty() && !self.lines.last().unwrap().is_blank() {
            self.lines.push(Line::Blank);
        }
        self.lines.push(Line::Entry(entry.to_string()));
    }

    /// Remove an entry, optionally restricting to a section. Returns true if removed.
    pub fn remove_entry(&mut self, entry: &str, section: Option<&str>) -> bool {
        let before = self.lines.len();
        if let Some(sec) = section {
            let mut in_section = false;
            self.lines.retain(|l| {
                if let Some(n) = l.section_name() {
                    in_section = n == sec;
                }
                !(in_section && l.entry_value() == Some(entry))
            });
        } else {
            self.lines.retain(|l| l.entry_value() != Some(entry));
        }
        self.lines.len() < before
    }

    pub fn clean(&self, aggressive: bool) -> (Self, CleanReport) {
        let mut seen: HashSet<String> = HashSet::new();
        let mut report = CleanReport::default();
        let mut result: Vec<Line> = Vec::new();
        let mut consecutive_blanks = 0usize;

        for line in &self.lines {
            match line {
                Line::Entry(e) => {
                    if seen.contains(e.as_str()) {
                        report.duplicates_removed += 1;
                        continue;
                    }
                    seen.insert(e.clone());
                    result.push(line.clone());
                    consecutive_blanks = 0;
                }
                Line::Blank => {
                    consecutive_blanks += 1;
                    if consecutive_blanks <= 1 {
                        result.push(Line::Blank);
                    } else {
                        report.blanks_removed += 1;
                    }
                }
                Line::Comment(c) => {
                    if aggressive && !c.contains("===") {
                        report.comments_normalized += 1;
                        continue;
                    }
                    result.push(line.clone());
                    consecutive_blanks = 0;
                }
                Line::SectionHeader(_) => {
                    result.push(line.clone());
                    consecutive_blanks = 0;
                }
            }
        }

        // Strip trailing blanks
        while result.last().map(|l| l.is_blank()).unwrap_or(false) {
            result.pop();
        }

        (Self { lines: result }, report)
    }

    pub fn sections(&self) -> Vec<String> {
        self.lines.iter()
            .filter_map(|l| l.section_name())
            .map(|s| s.to_string())
            .collect()
    }

    pub fn add_section(&mut self, name: &str) {
        if !self.lines.is_empty() && !self.lines.last().unwrap().is_blank() {
            self.lines.push(Line::Blank);
        }
        self.lines.push(Line::SectionHeader(name.to_string()));
        self.lines.push(Line::Blank);
    }

    pub fn remove_section(&mut self, name: &str, keep_entries: bool) {
        let mut in_section = false;
        let mut result = Vec::new();
        for line in &self.lines {
            if let Some(n) = line.section_name() {
                if n == name {
                    in_section = true;
                    continue; // drop the header
                } else {
                    in_section = false;
                }
            }
            if in_section {
                if keep_entries && line.is_entry() {
                    result.push(line.clone());
                }
                // drop non-entry lines in section when not keeping
            } else {
                result.push(line.clone());
            }
        }
        self.lines = result;
    }

    pub fn merge_template(&mut self, name: &str, content: &str) {
        if !self.lines.is_empty() && !self.lines.last().unwrap().is_blank() {
            self.lines.push(Line::Blank);
        }
        self.lines.push(Line::SectionHeader(format!("{} (gitignore.io)", name)));
        for line in content.lines() {
            let l = Line::parse(line);
            match &l {
                Line::Entry(e) if !self.contains(e) => self.lines.push(l),
                Line::Comment(_) | Line::Blank => self.lines.push(l),
                _ => {}
            }
        }
        self.lines.push(Line::Blank);
    }

    pub fn search(&self, query: &str) -> Vec<(usize, &str)> {
        let q = query.to_lowercase();
        self.lines.iter().enumerate()
            .filter_map(|(i, l)| l.entry_value().filter(|e| e.to_lowercase().contains(&q)).map(|e| (i + 1, e)))
            .collect()
    }

    pub fn stats(&self) -> Stats {
        let mut s = Stats::default();
        let mut seen: HashSet<&str> = HashSet::new();
        for line in &self.lines {
            match line {
                Line::Entry(e) => {
                    s.entries += 1;
                    if !seen.insert(e.as_str()) { s.duplicates += 1; }
                }
                Line::Comment(_) => s.comments += 1,
                Line::Blank => s.blanks += 1,
                Line::SectionHeader(_) => s.sections += 1,
            }
        }
        s
    }

    pub fn sorted(&self) -> Self {
        let mut result: Vec<Line> = Vec::new();
        let mut i = 0;
        let lines = &self.lines;
        while i < lines.len() {
            match &lines[i] {
                Line::SectionHeader(_) | Line::Comment(_) => {
                    result.push(lines[i].clone());
                    i += 1;
                    // Collect entries in this section until next header
                    let mut entries: Vec<String> = Vec::new();
                    let mut others: Vec<Line> = Vec::new();
                    while i < lines.len() && !lines[i].is_section_header() {
                        match &lines[i] {
                            Line::Entry(e) => entries.push(e.clone()),
                            l => others.push(l.clone()),
                        }
                        i += 1;
                    }
                    entries.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
                    for e in entries { result.push(Line::Entry(e)); }
                    result.extend(others);
                }
                Line::Entry(e) => {
                    result.push(Line::Entry(e.clone()));
                    i += 1;
                }
                Line::Blank => {
                    result.push(Line::Blank);
                    i += 1;
                }
            }
        }
        Self { lines: result }
    }

    pub fn would_match(&self, path: &str) -> bool {
        use glob::Pattern;
        for line in &self.lines {
            if let Some(pat_str) = line.entry_value() {
                let negated = pat_str.starts_with('!');
                let pat = if negated { &pat_str[1..] } else { pat_str };
                let pat = pat.trim_start_matches('/');
                // Try glob match against the path and its basename
                let basename = std::path::Path::new(path).file_name()
                    .and_then(|n| n.to_str()).unwrap_or(path);
                let matched = Pattern::new(pat).map(|p| p.matches(path) || p.matches(basename)).unwrap_or(false)
                    || (pat.ends_with('/') && path.starts_with(pat.trim_end_matches('/')));
                if matched {
                    if negated { return false; }
                    return true;
                }
            }
        }
        false
    }

    pub fn print_all(&self) {
        let mut line_no = 0usize;
        for line in &self.lines {
            line_no += 1;
            match line {
                Line::SectionHeader(name) => {
                    println!("\n  {} {}", "§".cyan().bold(), name.cyan().bold().underline());
                }
                Line::Entry(e) => {
                    println!("  {:>4}  {}", line_no.to_string().dimmed(), e.green());
                }
                Line::Comment(c) => {
                    println!("  {:>4}  {}", line_no.to_string().dimmed(), c.dimmed());
                }
                Line::Blank => {}
            }
        }
        println!("\n  {} entries total", self.entry_count().to_string().bold());
    }

    pub fn print_sections(&self, filter: Option<&str>) {
        let mut current_section: Option<String> = None;
        let mut section_entries: Vec<String> = Vec::new();

        let flush = |sec: &Option<String>, entries: &Vec<String>| {
            if let Some(name) = sec {
                if filter.map(|f| name.to_lowercase().contains(&f.to_lowercase())).unwrap_or(true) {
                    println!("\n  {} {}", "§".cyan().bold(), name.cyan().bold().underline());
                    for e in entries { println!("    {}", e.green()); }
                }
            } else if filter.is_none() {
                println!("\n  {} {}", "§".dimmed(), "(no section)".dimmed());
                for e in entries { println!("    {}", e.green()); }
            }
        };

        for line in &self.lines {
            match line {
                Line::SectionHeader(name) => {
                    flush(&current_section, &section_entries);
                    current_section = Some(name.clone());
                    section_entries.clear();
                }
                Line::Entry(e) => section_entries.push(e.clone()),
                _ => {}
            }
        }
        flush(&current_section, &section_entries);
    }
}

// ── Backup helpers ────────────────────────────────────────────────────────────

/// Returns the backup directory: `<parent_of_.gitignore>/gitignore_backup/`
pub fn backup_dir(path: &Path) -> PathBuf {
    path.parent().unwrap_or(Path::new(".")).join("gitignore_backup")
}

pub fn backup(path: &Path) -> anyhow::Result<PathBuf> {
    if !path.exists() { return Ok(path.to_path_buf()); }
    let dir = backup_dir(path);
    std::fs::create_dir_all(&dir)?;
    let ts = Local::now().format("%Y%m%d_%H%M%S");
    let dest = dir.join(format!("gitignore.{}.bak", ts));
    std::fs::copy(path, &dest)?;
    Ok(dest)
}

pub fn backup_latest(path: &Path) -> Option<PathBuf> {
    list_backups(path).into_iter().next()
}

pub fn list_backups(path: &Path) -> Vec<PathBuf> {
    let dir = backup_dir(path);
    let mut backups: Vec<PathBuf> = std::fs::read_dir(&dir).ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str())
                .map(|n| n.starts_with("gitignore.") && n.ends_with(".bak"))
                .unwrap_or(false)
        })
        .collect();
    backups.sort_by(|a, b| b.cmp(a)); // newest first
    backups
}
