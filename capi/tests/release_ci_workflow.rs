//! Static checks for `.github/workflows/release-ci.yml`: each job tests the unpacked crate package.

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(".github/workflows/release-ci.yml");
    fs::read_to_string(p).unwrap_or_default()
}

/// The text of one job: from `  name:` to the next job or the end.
fn job<'a>(w: &'a str, name: &str) -> &'a str {
    let start = w.find(&format!("\n  {name}:\n")).unwrap_or(w.len());
    let rest = &w[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| {
            let l = &rest[i + 1..];
            !l.starts_with("   ") && l.find(':').is_some_and(|c| !l[2..c].contains(' '))
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let w = workflow();
    for name in ["native", "musl", "emulated"] {
        let j = job(&w, name);
        assert!(!j.is_empty(), "job {name} missing");
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package"
        );
        assert!(j.contains("tar -xzf"), "{name}: no unpack");
        assert!(j.contains("unpacked"), "{name}: no unpacked folder");
    }
    assert!(job(&w, "native").contains("cargo test --release)"));
    assert!(job(&w, "musl").contains("cargo test --release)"));
    assert!(job(&w, "emulated").contains("cross test --release --target"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let w = workflow();
    for name in ["native", "musl"] {
        let j = job(&w, name);
        assert!(j.contains("expected exactly one .crate file"), "{name}");
        assert!(j.contains("! -f"), "{name}");
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let j = workflow();
    let native = job(&j, "native");
    assert!(
        native.contains(
            r#"if [ "$RUNNER_OS" = Windows ]; then pkg_dir="$(cygpath -u "$pkg_dir")"; fi"#
        )
    );
}
