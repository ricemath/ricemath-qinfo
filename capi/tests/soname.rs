//! Checks the SONAME of the shared library on Linux, and that a program linked with its full path
//! records only the short name. The test builds the library itself, so an old file in target/ is not used.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = env!("CARGO_PKG_NAME");
const SONAME: &str = "libricemath_qinfo_capi.so";

type TestResult = Result<(), String>;

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

fn build_library() -> Result<PathBuf, String> {
    let status = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["build", "--offline", "-p", CRATE])
        .status()
        .map_err(|e| format!("cargo build could not start: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build -p {CRATE} failed"));
    }
    Ok(target_dir().join("debug").join(SONAME))
}

/// The text of `readelf -d` for one file.
fn readelf_d(file: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("readelf could not start: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The value of `Library soname` in `readelf -d` of one file, or an empty text.
fn soname(file: &Path) -> Result<String, String> {
    Ok(readelf_d(file)?
        .lines()
        .find_map(|l| {
            l.split_once("Library soname: [")
                .and_then(|(_, rest)| rest.strip_suffix(']'))
                .map(str::to_owned)
        })
        .unwrap_or_default())
}

/// The `NEEDED` entries in `readelf -d` of one file.
fn needed(file: &Path) -> Result<Vec<String>, String> {
    Ok(readelf_d(file)?
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            l.split_once("Shared library: [")
                .and_then(|(_, rest)| rest.strip_suffix(']'))
                .map(str::to_owned)
        })
        .collect())
}

#[test]
fn shared_library_has_short_soname() -> TestResult {
    let lib = build_library()?;
    if !lib.is_file() {
        return Err(format!("missing {}", lib.display()));
    }
    let name = soname(&lib)?;
    if name != SONAME {
        return Err(format!("SONAME is {name:?}, expected {SONAME}"));
    }
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> TestResult {
    let lib = build_library()?;
    let dir = target_dir().join("soname-test");
    fs::create_dir_all(&dir).map_err(|e| format!("create the test folder: {e}"))?;
    let src = dir.join("main.c");
    fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write the test program: {e}"))?;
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
        .map_err(|e| format!("cc could not start: {e}"))?;
    if !status.success() {
        return Err("linking by full path failed".to_owned());
    }
    let names = needed(&exe)?;
    if !names.iter().any(|n| n == SONAME) {
        return Err(format!("NEEDED is {names:?}"));
    }
    if names.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED has a path: {names:?}"));
    }
    Ok(())
}
