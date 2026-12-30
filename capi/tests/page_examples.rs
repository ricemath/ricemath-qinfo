//! Compile and run each C example of docs/c-api.md and compare its output with the block after it.
#[cfg(unix)]
mod tool_present;

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use tool_present::tool_present;

/// Returns the pairs (C source, expected output) of the page: a `c` block, a blank line, a `text` block.
fn examples(page: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines.get(i) != Some(&"```c") {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while lines.get(end).is_some_and(|l| *l != "```") {
            end += 1;
        }
        let text_at = end + 2;
        if lines.get(end + 1) == Some(&"") && lines.get(text_at) == Some(&"```text") {
            let mut stop = text_at + 1;
            while lines.get(stop).is_some_and(|l| *l != "```") {
                stop += 1;
            }
            let code = lines.get(start..end).unwrap_or_default().join("\n");
            let want = lines.get(text_at + 1..stop).unwrap_or_default().join("\n");
            found.push((code, want));
            end = stop;
        }
        i = end + 1;
    }
    found
}

/// Returns the static library of the C layer, and builds it when it is missing.
#[cfg(unix)]
fn library(root: &Path) -> Result<PathBuf, Box<dyn core::error::Error>> {
    let name = "libricemath_qinfo_capi.a";
    for profile in ["release", "debug"] {
        let path = root.join("target").join(profile).join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-qinfo-capi"])
        .current_dir(root)
        .status()?;
    assert!(status.success(), "cargo build failed");
    Ok(root.join("target").join("debug").join(name))
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_examples_print_what_the_page_shows() -> Result<(), Box<dyn core::error::Error>> {
    // Given each example of docs/c-api.md, when it is compiled and run, then its output is the block after it.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let list = examples(&page);
    assert!(list.len() >= 56, "found {} examples", list.len());
    let lib = library(&root)?;
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("rm_qinfo_page_{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    for (n, (code, want)) in list.iter().enumerate() {
        let src = dir.join(format!("ex{n}.c"));
        let exe = dir.join(format!("ex{n}"));
        std::fs::write(&src, format!("{code}\n"))?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&src)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            build.status.success(),
            "example {n} does not compile:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output()?;
        let got = String::from_utf8_lossy(&run.stdout);
        assert_eq!(got.trim_end(), want.trim_end(), "example {n}:\n{code}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn page_example_reader_finds_pairs() {
    // Given a small page, when read, then only a c block followed by a text block is an example.
    let page = "```c\nint a;\n```\n\n```text\nx\n```\n\n```c\nint b;\n```\n\ntext\n";
    let list = examples(page);
    assert_eq!(list, vec![("int a;".to_string(), "x".to_string())]);
}
