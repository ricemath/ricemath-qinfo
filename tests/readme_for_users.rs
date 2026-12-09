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
    let intro = lines.next().unwrap_or_default();
    assert!(intro.contains("calculates"), "{intro}");
}

#[test]
fn readme_user_headings_are_in_order() {
    // Given the README, when scanned, then Install, Example and Citations come in this order.
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README
        .find("cargo add ricemath-qinfo")
        .expect("cargo add line");
    assert!(install < add && add < example);
    if let Some(other) = heading("## Other languages") {
        assert!(example < other);
    }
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
fn readme_other_languages_have_status_and_link() {
    // Given the README, when Other languages is read, then each language has a status and a document link.
    let start = heading("## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = section[3..].split_once("\n## ").map_or(section, |(s, _)| s);
    let mut last = 0;
    for (name, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = section.find(&format!("{name}\n")).expect(name);
        assert!(at >= last, "{name} out of order");
        last = at;
        let body = section[at + name.len()..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(body.contains(&format!("See [{doc}]({doc}).")), "{name}");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{name}"
        );
    }
}
