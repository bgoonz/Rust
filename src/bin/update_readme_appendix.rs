use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const README_PATH: &str = "Readme.md";
const DOCS_DIR: &str = "docs";
const START_MARKER: &str = "<!-- DOCS_APPENDIX_START -->";
const END_MARKER: &str = "<!-- DOCS_APPENDIX_END -->";

fn main() -> io::Result<()> {
    let docs = collect_docs(Path::new(DOCS_DIR))?;
    let appendix = build_appendix(&docs);

    let readme_path = Path::new(README_PATH);
    let content = if readme_path.exists() {
        fs::read_to_string(readme_path)?
    } else {
        base_readme()
    };

    let updated = upsert_appendix(&content, &appendix);
    fs::write(readme_path, updated)?;

    println!("Updated {} with {} docs entry(ies).", README_PATH, docs.len());
    Ok(())
}

fn collect_docs(docs_dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut docs = Vec::new();

    if !docs_dir.exists() {
        return Ok(docs);
    }

    for entry in fs::read_dir(docs_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            docs.push(path);
        }
    }

    docs.sort();
    Ok(docs)
}

fn build_appendix(docs: &[PathBuf]) -> String {
    let mut out = String::new();
    out.push_str(START_MARKER);
    out.push('\n');

    if docs.is_empty() {
        out.push_str("- _No docs found in `docs/`._\n");
    } else {
        for path in docs {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown.md");
            let title = read_title(path).unwrap_or_else(|| humanize_file_stem(path));
            out.push_str(&format!("- [{title}](docs/{file_name})\n"));
        }
    }

    out.push_str(END_MARKER);
    out.push('\n');
    out
}

fn read_title(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# ") {
            let heading = rest.trim();
            if !heading.is_empty() {
                return Some(heading.to_string());
            }
        }
    }
    None
}

fn humanize_file_stem(path: &Path) -> String {
    let stem = path.file_stem().and_then(|n| n.to_str()).unwrap_or("Document");
    stem.split(['-', '_'])
        .filter(|s| !s.is_empty())
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    let first = chars.next();
    match first {
        Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn upsert_appendix(existing: &str, appendix: &str) -> String {
    if let (Some(start), Some(end)) = (existing.find(START_MARKER), existing.find(END_MARKER)) {
        let end_after_marker = end + END_MARKER.len();
        let mut out = String::new();
        out.push_str(existing[..start].trim_end());
        out.push_str("\n\n");
        out.push_str(appendix.trim_end());
        out.push('\n');

        if end_after_marker < existing.len() {
            let tail = existing[end_after_marker..].trim_start();
            if !tail.is_empty() {
                out.push('\n');
                out.push_str(tail);
                out.push('\n');
            }
        }
        return out;
    }

    let mut out = existing.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str("## Docs Appendix\n\n");
    out.push_str(appendix.trim_end());
    out.push('\n');
    out
}

fn base_readme() -> String {
    [
        "# Rust Notes",
        "",
        "This repository contains study notes and small Rust examples based on",
        "the official Rust Programming Language documentation/book.",
        "",
        "Run the appendix generator with:",
        "",
        "`cargo run --bin update_readme_appendix`",
    ]
    .join("\n")
}
