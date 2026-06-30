// File: src\diff.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

use similar::{ChangeTag, TextDiff};
use colored::*;

pub fn print_diff(old: &str, new: &str, context: usize) {
    let diff = TextDiff::from_lines(old, new);
    let mut has_changes = false;

    for group in diff.grouped_ops(context) {
        for op in &group {
            for change in diff.iter_changes(op) {
                has_changes = true;
                let line = change.value().trim_end_matches('\n');
                match change.tag() {
                    ChangeTag::Insert => println!("{}{}", "+".green().bold(), line.green()),
                    ChangeTag::Delete => println!("{}{}", "-".red().bold(), line.red()),
                    ChangeTag::Equal  => println!("{}{}", " ".dimmed(), line.dimmed()),
                }
            }
        }
        println!("{}", "---".dimmed());
    }

    if !has_changes {
        println!("{}", "No differences".dimmed());
    }
}
