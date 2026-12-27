//! Checks the SONAME of the shared library on Linux, and that a program linked with its full path
//! records only the short name. The test builds the library itself, so an old file in target/ is not used.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = env!("CARGO_PKG_NAME");
const SONAME: &str = "libricemath_qinfo_capi.so";

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

fn build_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["build", "--offline", "-p", CRATE])
        .status()
        .expect("cargo build could not start");
    assert!(status.success(), "cargo build -p {CRATE} failed");
    target_dir().join("debug").join(SONAME)
}

/// The value of `Library soname` from `readelf -d` of one file.
fn soname(file: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf could not start");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.lines()
        .find_map(|l| {
            l.split_once("Library soname: [")
                .and_then(|(_, rest)| rest.strip_suffix(']'))
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

/// The `NEEDED` entries from `readelf -d` of one file.
fn needed(file: &Path) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf could not start");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            l.split_once("Shared library: [")
                .and_then(|(_, rest)| rest.strip_suffix(']'))
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = build_library();
    assert!(lib.is_file(), "missing {}", lib.display());
    assert_eq!(soname(&lib), SONAME);
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = build_library();
    let dir = target_dir().join("soname-test");
    fs::create_dir_all(&dir).expect("create the test folder");
    let src = dir.join("main.c");
    fs::write(&src, "int main(void) { return 0; }\n").expect("write the test program");
    let exe = dir.join("main");
    // The program uses no symbol of the library: --no-as-needed keeps the library in NEEDED.
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc could not start");
    assert!(status.success(), "linking by full path failed");
    let names = needed(&exe);
    assert!(names.iter().any(|n| n == SONAME), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
