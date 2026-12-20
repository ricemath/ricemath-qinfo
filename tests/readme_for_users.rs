//! Checks that README.md, the crates.io page, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Byte offset of a heading line, or `None` when the README has no such line.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when read, then the first line is the crate name and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-qinfo"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(languages.starts_with("**Languages:**"), "{languages}");
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(intro.contains("ready-made calculations"), "{intro}");
}

#[test]
fn readme_user_headings_are_in_order() {
    // Given the README, when scanned, then the sections come in the documented order.
    let languages = README.find("**Languages:**").expect("Languages line");
    let mut last = languages;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(name).unwrap_or_else(|| panic!("{name}"));
        assert!(at > last, "{name} out of order");
        last = at;
    }
    let install = heading("## Install").expect("## Install");
    let add = README
        .find("cargo add ricemath-qinfo")
        .expect("cargo add line");
    assert!(languages < install && install < add);
    assert!(heading("## Other languages").is_none());
    assert!(README.contains("<!-- user-page -->"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    // Given the README, when searched, then it has dated release notes and the footer, and no status table.
    assert!(README.contains("Rust 0.1.2 (2026-12-14)"));
    assert!(README.contains("Rust 0.1.1 (2026-12-08)"));
    assert!(README.contains("Rust 0.1.0 (2026-12-08)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("LICENSE-MIT"));
    assert!(!README.contains("Status:"));
    assert!(!README.contains("not yet published"));
}

#[test]
fn readme_tables_have_at_most_three_columns() {
    // Given the README, when its table lines are counted, then no table has four or more columns.
    let mut fenced = false;
    for line in README.lines() {
        fenced ^= line.starts_with("```");
        if !fenced && line.starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table: {line}");
        }
    }
}

#[test]
fn readme_rust_code_lines_fit_a_narrow_column() {
    // Given each Rust block of the README, when measured, then no line exceeds 72 characters.
    let mut rust = false;
    for line in README.lines() {
        if line.starts_with("```") {
            rust = line == "```rust";
        } else if rust {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
}
