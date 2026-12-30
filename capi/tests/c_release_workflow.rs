//! Static checks for `.github/workflows/c-release.yml` and the docs section.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(rel);
    // A missing file gives an empty text, and each check then fails.
    fs::read_to_string(p).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w.lines().filter(|l| l.trim_start().contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(t) {
            return Err(format!("missing target {t}"));
        }
    }
    if !w.contains("SHA256SUMS.txt") {
        return Err("no SHA256SUMS.txt".into());
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("no release if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release job not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")),
        Ok(())
    );
}

#[test]
fn workflow_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_with_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-qinfo/releases"));
    assert!(d.contains("ricemath-qinfo-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}

fn matrix_entries(w: &str) -> Vec<(String, String)> {
    let m = w.split("include:\n").nth(1).unwrap_or("");
    let m = m.split("    runs-on:").next().unwrap_or("");
    let mut out = Vec::new();
    for block in m.split("          - target: ").skip(1) {
        let target = block.lines().next().unwrap_or("").trim().to_string();
        let level = block
            .lines()
            .find_map(|l| l.trim().strip_prefix("level: "))
            .unwrap_or("")
            .to_string();
        out.push((target, level));
    }
    out
}

#[test]
fn matrix_has_ten_entries() {
    let e = matrix_entries(&read(".github/workflows/c-release.yml"));
    assert_eq!(e.len(), 10);
    let base = e.iter().filter(|x| x.1 == "baseline").count();
    assert_eq!(base, 6);
    assert!(e.contains(&("aarch64-pc-windows-msvc".into(), "baseline".into())));
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert!(e.contains(&(t.into(), l.into())), "{t} {l}");
        }
    }
}

#[test]
fn level_builds_have_no_fma_and_no_native() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("RICEMATH_QINFO_LIB"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
}

#[test]
fn docs_table_has_normal_archive_first() {
    let d = read("docs/c-api.md");
    let a = d.find("| `ricemath-qinfo-capi-<version>-x86_64-unknown-linux-gnu` |");
    let b = d.find("x86_64-unknown-linux-gnu-x86-64-v3` |");
    assert!(a.is_some() && b.is_some() && a < b);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}

/// Names of the `LIB_...` variables that the workflow reads (`$LIB_X`, `${LIB_X}`,
/// `$env:LIB_X`) and that the `env:` block at the top of the file does not define.
fn undefined_lib_names(w: &str) -> Vec<String> {
    let (head, _) = w.split_once("\nconcurrency:").unwrap_or((w, ""));
    let env_block = head.split_once("\nenv:\n").map(|x| x.1).unwrap_or("");
    // Each definition is one line `  LIB_NAME: value` at the two-space indent of the block.
    let defined: Vec<&str> = env_block
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter(|l| l.starts_with("LIB_"))
        .filter_map(|l| l.split(':').next())
        .collect();
    let mut missing = Vec::new();
    let mut rest = w;
    while let Some(i) = rest.find("LIB_") {
        let before = &rest[..i];
        let used = before.ends_with('$') || before.ends_with('{') || before.ends_with("env:");
        let name: String = rest[i..]
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if used && !defined.contains(&name.as_str()) && !missing.contains(&name) {
            missing.push(name.clone());
        }
        rest = &rest[i + name.len()..];
    }
    missing
}

#[test]
fn every_lib_name_used_is_defined() {
    let w = read(".github/workflows/c-release.yml");
    assert_eq!(undefined_lib_names(&w), Vec::<String>::new());
}

#[test]
fn lib_check_fails_when_a_name_is_not_defined() {
    let w = read(".github/workflows/c-release.yml")
        .replace("  LIB_WASM_PACKAGE: ricemath-qinfo-wasm\n", "");
    assert_eq!(
        undefined_lib_names(&w),
        vec!["LIB_WASM_PACKAGE".to_string()]
    );
}
