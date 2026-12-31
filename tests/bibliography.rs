//! Tests of `tools/bibliography.py`: each failure of `--check` on the small sample tree of
//! `tests/bibliography/sample/`. Each test makes its own copy of the sample.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg("--root")
        .arg(root)
        .arg(flag)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Makes a written copy of the sample (the check passes on it) and returns its folder.
fn sample(name: &str) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bibliography-{name}"));
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    copy_tree(&src, &dir);
    assert!(run(&dir, "--write").0);
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "the sample must pass: {text}");
    dir
}

/// Edits one file of the copy, writes nothing else, and returns the output of `--check`.
fn broken(name: &str, file: &str, edit: impl Fn(&str) -> String) -> String {
    let dir = sample(name);
    let path = dir.join(file);
    let new = edit(&fs::read_to_string(&path).unwrap());
    fs::write(&path, new).unwrap();
    let (ok, text) = run(&dir, "--check");
    assert!(!ok, "the check must fail: {text}");
    text
}

#[test]
fn new_function_without_entry_fails_and_names_it() {
    let text = broken("new_fn", "src/lib.rs", |s| {
        format!("{s}\n/// New.\npub fn mul(a: u32) -> u32 {{\n    a\n}}\n")
    });
    assert!(text.contains("mul: has no entry"), "{text}");
}

#[test]
fn incomplete_function_must_be_in_the_gap_list() {
    let text = broken("no_gap", "docs/missing-citations.txt", |_| String::new());
    assert!(text.contains("sub: incomplete"), "{text}");
}

#[test]
fn complete_function_in_the_gap_list_fails() {
    let text = broken("complete_gap", "docs/missing-citations.txt", |s| {
        format!("{s}add\tnot needed\n")
    });
    assert!(text.contains("add: complete, remove it"), "{text}");
}

#[test]
fn gap_name_outside_first_gaps_fails() {
    let text = broken("not_first", "docs/bibliography/first-gaps.txt", |_| {
        String::new()
    });
    assert!(text.contains("sub: gap name is not in"), "{text}");
}

#[test]
fn gap_name_missing_from_src_fails() {
    let text = broken("ghost_gap", "docs/missing-citations.txt", |s| {
        format!("{s}ghost\treason\n")
    });
    assert!(
        text.contains("ghost: gap name does not exist in src/"),
        "{text}"
    );
}

#[test]
fn entry_name_missing_from_src_fails() {
    let text = broken("ghost_entry", "docs/bibliography/functions.toml", |s| {
        format!("{s}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#add\"\n")
    });
    assert!(text.contains("ghost: does not exist in src/"), "{text}");
}

#[test]
fn ref_with_unknown_work_fails() {
    let text = broken("bad_work", "docs/bibliography/functions.toml", |s| {
        s.replacen("work = \"w1\"", "work = \"w9\"", 1)
    });
    assert!(text.contains("not in works.toml"), "{text}");
}

#[test]
fn via_ref_without_via_key_fails() {
    let text = broken("no_via", "docs/bibliography/functions.toml", |s| {
        s.replacen(
            "locator = \"missing\", read = \"none\"",
            "locator = \"p. 1\", read = \"via\"",
            1,
        )
    });
    assert!(text.contains("needs `via`"), "{text}");
}

#[test]
fn direct_ref_without_locator_fails() {
    let text = broken("no_locator", "docs/bibliography/functions.toml", |s| {
        s.replacen("read = \"none\"", "read = \"direct\"", 1)
    });
    assert!(text.contains("needs a locator"), "{text}");
}

#[test]
fn missing_heading_fails() {
    let text = broken("no_heading", "docs/methods/m.md", |s| {
        s.replace("## add", "## other")
    });
    assert!(text.contains("add: method heading"), "{text}");
}

#[test]
fn written_file_that_differs_fails() {
    let text = broken("stale", "src/lib.rs", |s| {
        s.replace("/// # References", "/// # Refs")
    });
    assert!(text.contains("src/lib.rs differs"), "{text}");
}

#[test]
fn spec_read_above_the_register_fails() {
    let text = broken("spec_read", "spec/s.yaml", |s| {
        s.replace("read: none", "read: direct")
    });
    assert!(text.contains("says more than the register"), "{text}");
}

#[test]
fn spec_citation_without_work_key_fails() {
    let text = broken("spec_work", "spec/s.yaml", |s| {
        s.replace("    work: w1\n", "")
    });
    assert!(text.contains("needs `work: <key>`"), "{text}");
}

#[test]
fn paid_standard_needs_the_owner_reason() {
    let text = broken("standard", "docs/bibliography/works.toml", |s| {
        s.replace("kind = \"paper\"", "kind = \"standard\"")
    });
    assert!(text.contains("only a paid standard"), "{text}");
}

#[test]
fn generated_forms_use_the_plain_functions_citations() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        println!("citation generator is absent from the package");
        return;
    }
    let dir = sample("generated_forms");
    fs::create_dir_all(dir.join("src/generated")).unwrap();
    fs::write(
        dir.join("src/generated/forms.rs"),
        "pub fn add_ratio() {}\npub fn add_f32() {}\n",
    )
    .unwrap();
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "generated forms inherit plain citations: {text}");
}
