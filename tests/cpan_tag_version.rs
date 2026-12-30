//! CPAN workflow: the step "Verify tag and distribution versions" accepts a tag whose version
//! matches the tarball version, with or without the letter v on either side.
//! The test runs the `run:` text of that step with bash in an empty folder.

use std::path::PathBuf;
use std::process::Command;

/// The `run:` text of the named step, without its indentation.
fn step_run(text: &str, step_name: &str) -> Option<String> {
    let mut lines = text.lines();
    let marker = format!("- name: {step_name}");
    lines.by_ref().find(|l| l.trim() == marker)?;
    // Find the `run: |` line of this step; stop at the next step.
    lines
        .by_ref()
        .take_while(|l| !l.trim_start().starts_with("- "))
        .find(|l| l.trim() == "run: |")?;
    let mut body = String::new();
    let mut indent: Option<usize> = None;
    for line in lines {
        if line.trim().is_empty() {
            body.push('\n');
            continue;
        }
        let width = line.len() - line.trim_start().len();
        if width <= 6 {
            break;
        }
        let base = *indent.get_or_insert(width);
        body.push_str(&line[base.min(line.len())..]);
        body.push('\n');
    }
    Some(body)
}

/// Runs the step with TAG set and a tarball named for `tarball_version`; returns true on exit 0.
fn step_accepts(script: &str, tag: &str, tarball_version: &str) -> bool {
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "cpan-tag-{}-{}-{}",
        std::process::id(),
        tag,
        tarball_version
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("dist")).expect("create dist folder");
    std::fs::write(
        dir.join("dist")
            .join(format!("Math-RiceMath-Qinfo-{tarball_version}.tar.gz")),
        b"",
    )
    .expect("write empty tarball");
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("TAG", tag)
        .status()
        .expect("run bash");
    let _ = std::fs::remove_dir_all(&dir);
    status.success()
}

#[test]
fn verify_step_accepts_matching_tags_and_rejects_other_versions() {
    // An unpacked .crate has no `.github/` folder: there is no workflow to test.
    let Ok(text) = std::fs::read_to_string(format!(
        "{}/.github/workflows/cpan.yml",
        env!("CARGO_MANIFEST_DIR")
    )) else {
        eprintln!("SKIP: no .github/workflows/cpan.yml in this package");
        return;
    };
    let has_bash = Command::new("bash")
        .arg("-c")
        .arg("true")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !has_bash {
        if std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1") {
            panic!("bash is required when RICEMATH_REPO_TESTS=1");
        }
        eprintln!("SKIP: bash is missing; cpan tag version test not run");
        return;
    }
    let script =
        step_run(&text, "Verify tag and distribution versions").expect("step has a run: text");
    assert!(
        step_accepts(&script, "v0.2.0", "v0.2.0"),
        "tag v0.2.0 must pass"
    );
    assert!(
        step_accepts(&script, "perl-v0.2.0", "v0.2.0"),
        "tag perl-v0.2.0 must pass"
    );
    assert!(
        !step_accepts(&script, "v0.2.1", "v0.2.0"),
        "tag v0.2.1 must fail"
    );
}
