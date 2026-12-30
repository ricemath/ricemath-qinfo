//! Each function with a section in `docs/pages/functions.md` is in the validation report or in `NOT_IN_REPORT`.
use std::{collections::BTreeSet, fs, path::Path};

/// Functions without reference rows: name and the reason. A name here must not be in the report.
const NOT_IN_REPORT: &[(&str, &str)] = &[];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap_or_default()
}

fn documented(text: &str) -> BTreeSet<String> {
    let names = text.lines().filter_map(|l| l.strip_prefix("### "));
    names
        .filter(|n| {
            n.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_string)
        .collect()
}

fn reported(text: &str) -> BTreeSet<String> {
    let keys = text.lines().filter_map(|l| l.strip_prefix("  \""));
    keys.filter_map(|l| l.split_once('"').map(|(k, _)| k.to_string()))
        .collect()
}

fn missing(
    docs: &BTreeSet<String>,
    report: &BTreeSet<String>,
    skip: &[(&str, &str)],
) -> Vec<String> {
    let listed = |n: &str| skip.iter().any(|(s, _)| *s == n);
    docs.iter()
        .filter(|n| !report.contains(*n) && !listed(n))
        .cloned()
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (docs, report) = (
        documented(&read("docs/pages/functions.md")),
        reported(&read("docs/validation-report.json")),
    );
    assert!(docs.len() >= 54, "functions page not read: {}", docs.len());
    assert_eq!(missing(&docs, &report, NOT_IN_REPORT), Vec::<String>::new());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: reason missing");
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_function_in_neither_place_is_found() {
    let docs = documented("### alpha\n### beta\n### Not a name\n");
    let report = reported("{\n  \"alpha\": {}\n}\n");
    assert_eq!(missing(&docs, &report, &[]), ["beta"]);
    assert_eq!(
        missing(&docs, &report, &[("beta", "helper")]),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_has_both_precisions_for_each_entry() {
    let text = read("docs/validation-report.json");
    let lines = text.lines().filter(|l| l.starts_with("  \""));
    for l in lines {
        assert!(l.contains("\"f32\": {") && l.contains("\"f64\": {"), "{l}");
    }
}

#[test]
fn page_sentences_do_not_give_a_wrong_report_count() {
    let report = reported(&read("docs/validation-report.json")).len();
    assert!(report >= 54);
    assert!(!read("README.md").contains("comparison covers all 31 functions"));
}

/// The functions of the register of the sources (`docs/bibliography/functions.d/`), as written in the register.
fn registered(folder: &str) -> BTreeSet<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let files = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|f| Some(f.ok()?.path()));
    let text: String = files.filter_map(|f| fs::read_to_string(f).ok()).collect();
    let names = text
        .lines()
        .filter_map(|l| l.strip_prefix("[\"")?.strip_suffix("\"]"));
    names.map(str::to_string).collect()
}

/// The rows of `docs/validation-gaps.tsv`: the function, a tab and the reason. The first line is a comment.
fn gaps(text: &str) -> Vec<(String, String)> {
    let rows = text.lines().skip(1).filter_map(|l| l.split_once('\t'));
    rows.map(|(f, r)| (f.to_string(), r.to_string())).collect()
}

#[test]
fn every_registered_function_is_in_the_report_or_the_gaps() {
    let report = reported(&read("docs/validation-report.json"));
    let rows = gaps(&read("docs/validation-gaps.tsv"));
    let register = registered("docs/bibliography/functions.d");
    assert!(
        register.len() >= 54,
        "register not read: {}",
        register.len()
    );
    for (name, reason) in &rows {
        assert!(!reason.trim().is_empty(), "{name}: reason missing");
        assert!(
            !report.contains(name),
            "{name} is in the report and in the gaps"
        );
        assert!(
            register.contains(name),
            "{name} is in the gaps but not in the register"
        );
    }
    let listed: Vec<&str> = rows.iter().map(|(n, _)| n.as_str()).collect();
    let lost: Vec<&String> = register
        .iter()
        .filter(|n| !report.contains(*n) && !listed.contains(&n.as_str()))
        .collect();
    assert!(
        lost.is_empty(),
        "not in the report and not in the gaps: {lost:?}"
    );
}

#[test]
fn a_function_in_neither_the_report_nor_the_gaps_is_named() {
    let text = "# comment\nalpha\tbecause\n";
    assert_eq!(gaps(text), [("alpha".to_string(), "because".to_string())]);
    assert_eq!(gaps("# comment only\n"), []);
}
