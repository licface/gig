# gig — Advanced .gitignore Manager

[![Release](https://github.com/cumulus13/gig/actions/workflows/release.yml/badge.svg)](https://github.com/cumulus13/gig/releases)

A CLI tool for managing `.gitignore` files with rich terminal output, smart deduplication, named sections, template fetching, and more.

## Features

- **15 subcommands** — `init`, `add`, `remove`, `list`, `clean`, `fetch`, `search`, `diff`, `edit`, `section`, `backup`, `status`, `sort`, `check`
- **Named sections** — group entries with `# === SectionName ===` headers
- **Smart deduplication** — exact match + report, not just silent skip
- **Template fetching** — pull any language template from [gitignore.io](https://www.toptal.com/developers/gitignore)
- **Diff view** — compare against backups or arbitrary files
- **Auto-backup** — timestamped `.gitignore.bak.YYYYMMDD_HHMMSS` before every write then save to `gitignore_backup`
- **Dry-run everywhere** — preview changes with `--dry-run` on any destructive command
- **Pattern check** — test whether file paths would actually be ignored
- **Rich colors** — green/red/cyan output with dimmed metadata
- **Cross-platform** — Linux x86_64/aarch64, Windows, macOS (x86_64 + ARM + universal)

## Install

```bash
# From crates.io

cargo install gig-rs
```

```bash
# From GitHub Releases
curl -L https://github.com/cumulus13/gig/releases/latest/download/gig-x86_64-unknown-linux-gnu.tar.gz | tar xz
sudo mv gig-x86_64-unknown-linux-gnu/gig /usr/local/bin/

# From source
cargo install --git https://github.com/cumulus13/gig
```

## Quick Start

```bash
# Create a new .gitignore with sensible defaults
gig init

# Init with gitignore.io templates
gig init --templates python node rust

# View status summary
gig status

# Add entries (with optional section grouping)
gig add "*.log" "dist/" --section "Build"
gig add ".env" --section "Secrets"

# Remove entries
gig remove "*.log"

# List all entries
gig list

# List by sections
gig list --show-sections

# Show only one section
gig list --section "Build"

# Search
gig search "node"

# Deduplicate and clean
gig clean
gig clean --dry-run          # preview first
gig clean --aggressive       # also remove plain comments

# Sort entries alphabetically within sections
gig sort
gig sort --dry-run

# Check if paths would be ignored
gig check "dist/app.js" ".env" "src/main.rs"

# Fetch templates from gitignore.io
gig fetch python
gig fetch rust go node --append   # append to existing

# List all available templates
gig fetch --list

# Diff against last backup
gig diff
gig diff other.gitignore          # compare two files

# Edit in your $EDITOR
gig edit
gig edit --editor vim

# Section management
gig section list
gig section add "Docker"
gig section remove "Docker"
gig section remove "Docker" --keep-entries

# Backup management
gig backup          # manual backup now
gig backup --list   # list all backups
gig backup --restore  # restore from latest backup
```

## Sections

`gig` uses `# === Name ===` headers to group entries into named sections:

```gitignore
# === Common ===
.DS_Store
*.swp

# === Python ===
__pycache__/
*.pyc
.pytest_cache/

# === Node ===
node_modules/
npm-debug.log*
```

Use `--section` on `add` and `remove` to target a specific group.

## License

[MIT](LICENSE) — Hadi Cahyadi <cumulus13@gmail.com>

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)