#![cfg(unix)]

//! tools/lint.sh in a temporary git repository, with a false linter on its own PATH.
//! The unpacked crate has no tools/ folder: the test then prints a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

struct Fixture {
    repo: PathBuf,
    bin: PathBuf,
}

fn fixture(name: &str, script: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let bin = root.join("bin");
    fs::create_dir_all(&bin).expect("mkdir");
    // A false linter: it fails when the last argument names a file with the word FINDING.
    let fake = "#!/bin/sh\nfor a; do last=$a; done\n[ -f \"$last\" ] && grep -q FINDING \"$last\" && exit 1\nexit 0\n";
    for tool in ["cc", "c++", "node", "tsc"] {
        let path = bin.join(tool);
        write(&path, fake);
        let _ = Command::new("chmod").arg("+x").arg(&path).status();
    }
    write(&repo.join("tools/lint.sh"), script);
    write(&repo.join("capi/a.c"), "int a;\n");
    write(&repo.join("wasm/b.js"), "var b;\n");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "base"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Fixture { repo, bin }
}

fn run(f: &Fixture, args: &[&str]) -> Output {
    // Only the tools that the script itself needs, as links: no real linter is visible.
    let sys = f.bin.join("sys");
    if !sys.is_dir() {
        fs::create_dir_all(&sys).expect("mkdir");
        for tool in [
            "sh", "git", "mktemp", "rm", "cut", "sort", "grep", "dirname", "tee", "touch", "cat",
            "sed", "test", "echo", "printf",
        ] {
            for dir in ["/usr/bin", "/bin"] {
                let from = Path::new(dir).join(tool);
                if from.exists() {
                    let _ = std::os::unix::fs::symlink(&from, sys.join(tool));
                    break;
                }
            }
        }
    }
    let path = format!("{}:{}", f.bin.display(), sys.display());
    Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&f.repo)
        .env("PATH", path)
        .env("HOME", &f.repo)
        .env("RICEMATH_JS_TOOLS", &f.repo)
        .output()
        .expect("sh runs")
}

fn script_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate): test skipped");
        return None;
    }
    Some(fs::read_to_string(root.join("tools/lint.sh")).expect("tools/lint.sh is present"))
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some(script) = script_text() else { return };
    let f = fixture("clean", &script);
    let out = run(&f, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint: capi"), "{}", text(&out));
    assert!(!text(&out).contains("lint: wasm"), "{}", text(&out));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(script) = script_text() else { return };
    let f = fixture("new", &script);
    write(&f.repo.join("capi/new.c"), "int n;\n");
    let out = run(&f, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: capi is done"), "{}", text(&out));
    assert!(!text(&out).contains("lint: wasm"), "{}", text(&out));
}

#[test]
fn finding_exits_1_and_names_language() {
    let Some(script) = script_text() else { return };
    let f = fixture("finding", &script);
    write(&f.repo.join("capi/bad.c"), "int FINDING;\n");
    git(&f.repo, &["add", "-A"]);
    let out = run(&f, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: capi has findings"),
        "{}",
        text(&out)
    );
}

#[test]
fn missing_tool_fails() {
    let Some(script) = script_text() else { return };
    let f = fixture("missing", &script);
    let _ = fs::remove_file(f.bin.join("c++"));
    let out = run(&f, &["capi"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: capi has findings"),
        "{}",
        text(&out)
    );
}
