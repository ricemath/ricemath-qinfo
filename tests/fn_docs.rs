//! Given Rust sources, when the documentation lint runs, then missing sections fail.

#[cfg(test)]
mod common;
mod tool_present;

use std::process::Command;
use tool_present::tool_present;

fn check(source: &str) -> std::process::Output {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join(format!("target/fn-docs-{}.rs", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    output
}

#[test]
fn missing_sections_fail_and_complete_docs_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given an undocumented public function, when checked, then all missing headings are named.
    let output = check("pub fn absent() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout).unwrap();
    assert!(message.contains(".rs:1: absent: missing # Usage, # Examples, # See also"));
    let docs = "/// # Usage\n/// Call it.\n/// # Examples\n/// ```\n/// # Errors\n/// ```\n/// # See also\n/// Related.\n";
    // Given complete headings, attributes and a const method, then the check passes.
    assert!(
        check(&format!("{docs}#[must_use]\npub const fn ok() {{}}"))
            .status
            .success()
    );
    // Given a multiline Result return, then a heading inside an example cannot satisfy Errors.
    let result = format!("{docs}pub fn fallible<T>()\n -> core::result::Result<T, ()> {{}}\n");
    let output = check(&result);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
    assert!(check(&format!("/// # Errors\n{result}")).status.success());
    // Given a callback returning Result, then the enclosing unit function needs no Errors.
    assert!(
        check(&format!(
            "{docs}pub fn callback(f: fn() -> Result<(), ()>) {{}}"
        ))
        .status
        .success()
    );
    // Given headings hidden inside a block comment, then they cannot document a function.
    assert_eq!(
        check(&format!("/*\n{docs}*/\npub fn absent() {{}}"))
            .status
            .code(),
        Some(1)
    );
    // Given private items and function text in comments or strings, then they are ignored.
    assert!(
        check(
            "pub(crate) fn private() {}\n// pub fn comment() {}\n\
        /* pub fn block() {} */\nconst S: &str = r#\"pub fn string() {}\"#;\n"
        )
        .status
        .success()
    );
}

#[test]
fn crate_public_functions_have_required_sections() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the crate sources, when checked recursively, then every public function passes.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
