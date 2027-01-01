//! Every package file of the repository names the same version.

use std::fs;

fn read(path: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    // A joined file (CHANGELOG.md) is not in git: its text comes from `tools/parts.py --show`.
    let (stem, ext) = path.rsplit_once('.').unwrap_or((path, ""));
    if std::path::Path::new(&format!("{root}/{stem}.d/_frame.{ext}")).is_file() {
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", path])
            .current_dir(root)
            .output()
            .expect("python3 runs");
        return String::from_utf8_lossy(&out.stdout).into_owned();
    }
    fs::read_to_string(format!("{root}/{path}")).unwrap_or_default()
}

/// The value after `key` on the first line that starts with `key`, without quotes and tags.
fn after(path: &str, key: &str) -> String {
    let text = read(path);
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix(key))
        .map(|v| {
            v.trim()
                .trim_matches(|c| c == '"' || c == ',' || c == '\'' || c == ';')
                .trim_start_matches('v')
                .to_string()
        })
        .unwrap_or_default()
}

/// The text between `open` and `close` on the first occurrence.
fn between(path: &str, open: &str, close: &str) -> String {
    let text = read(path);
    text.split_once(open)
        .and_then(|(_, rest)| rest.split_once(close))
        .map(|(v, _)| v.to_string())
        .unwrap_or_default()
}

#[test]
fn given_package_files_when_versions_read_then_all_equal_the_crate_version() {
    let want = env!("CARGO_PKG_VERSION");
    let found = [
        ("Cargo.toml", after("Cargo.toml", "version =")),
        ("capi/Cargo.toml", after("capi/Cargo.toml", "version =")),
        ("wasm/Cargo.toml", after("wasm/Cargo.toml", "version =")),
        (
            "python/pyo3/Cargo.toml",
            after("python/pyo3/Cargo.toml", "version ="),
        ),
        (
            "python/pyproject.toml",
            after("python/pyproject.toml", "version ="),
        ),
        (
            "wasm/js/package.json",
            after("wasm/js/package.json", "\"version\":"),
        ),
        (
            "excel/package.json",
            after("excel/package.json", "\"version\":"),
        ),
        ("go/qinfo.go", after("go/qinfo.go", "const Version =")),
        (
            "matlab/pkg/DESCRIPTION",
            after("matlab/pkg/DESCRIPTION", "Version:"),
        ),
        ("r/DESCRIPTION", after("r/DESCRIPTION", "Version:")),
        ("fortran/fpm.toml", after("fortran/fpm.toml", "version =")),
        (
            "perl Qinfo.pm",
            after("perl/lib/Math/RiceMath/Qinfo.pm", "our $VERSION   ="),
        ),
        (
            "perl Error.pm",
            after("perl/lib/Math/RiceMath/Qinfo/Error.pm", "our $VERSION ="),
        ),
        (
            "perl FFI.pm",
            after("perl/lib/Math/RiceMath/Qinfo/FFI.pm", "our $VERSION ="),
        ),
        (
            "java/pom.xml",
            between("java/pom.xml", "<version>", "</version>"),
        ),
        (
            "csharp csproj",
            between(
                "csharp/src/RiceMath.Qinfo.csproj",
                "<Version>",
                "</Version>",
            ),
        ),
        (
            "excel manifest (four parts)",
            between("excel/manifest.xml", "<Version>", ".0</Version>"),
        ),
        (
            "capi CORE_VERSION",
            between(
                "capi/src/lib.rs",
                "CORE_VERSION: &core::ffi::CStr = c\"",
                "\"",
            ),
        ),
    ];
    for (file, version) in &found {
        assert_eq!(
            version, want,
            "{file} names version {version:?}, not {want}"
        );
    }
}

#[test]
fn given_lock_files_when_read_then_workspace_packages_have_the_crate_version() {
    let want = env!("CARGO_PKG_VERSION");
    for lock in ["Cargo.lock", "python/pyo3/Cargo.lock"] {
        let text = read(lock);
        for name in [
            "ricemath-qinfo",
            "ricemath-qinfo-capi",
            "ricemath-qinfo-wasm",
            "pyrmathqinfo-pyo3",
        ] {
            let head = format!("name = \"{name}\"\nversion = \"");
            if let Some((_, rest)) = text.split_once(&head) {
                let version = rest.split('"').next().unwrap_or_default();
                assert_eq!(version, want, "{lock}: {name}");
            }
        }
    }
}

#[test]
fn given_changelog_when_read_then_it_has_the_section_0_2_0_with_breaking_changes() {
    let text = read("CHANGELOG.md");
    assert!(text.contains("\n## 0.2.0\n"));
    assert!(text.contains("### Breaking changes"));
}

#[test]
fn given_changelog_when_read_then_task_additions_are_unreleased() {
    let text = read("CHANGELOG.md");
    let (_, after_unreleased) = text.split_once("\n## Unreleased\n").unwrap_or_default();
    let (unreleased, rest) = after_unreleased.split_once("\n## ").unwrap_or_default();
    // Task parts add unreleased notes; older notes must stay in the release below.
    let assistant = read("CHANGELOG.d/70-assistant-descriptions.md");
    assert!(
        !assistant.trim().is_empty(),
        "assistant changelog part is missing"
    );
    let mut parts: Vec<_> = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/CHANGELOG.d"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .filter(|path| path.file_name().is_some_and(|name| name != "_frame.md"))
        .collect();
    parts.sort();
    let additions = parts
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect::<String>();
    // Empty task parts add separator whitespace when the page join runs.
    let compact = |text: &str| {
        let mut out = text.trim().to_string();
        while out.contains("\n\n\n") {
            out = out.replace("\n\n\n", "\n\n");
        }
        out
    };
    assert_eq!(
        compact(unreleased),
        compact(&additions),
        "Unreleased must contain exactly the current task parts"
    );
    let (release, _) = rest.split_once("\n## ").unwrap_or_default();
    assert!(release.starts_with("0.2.0\n"));
    for line in [
        "- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation",
        "- The COBOL page: its program changes the NUL bytes",
        "- R package: `r/src/Makevars` links the static C library",
        "- Licence: the Perl distribution `perl/LICENSE` holds the full text",
        "- The C shared library names itself",
        "- Licence: `NOTICE` holds the licence texts",
        "- The replay tests read seeds as `u64`",
        "- CI: the `gate` workflow runs on pushes",
        "- Tests: the replay helpers read every integer",
        "- Tests: the gate and the platform run test the unpacked crate package",
    ] {
        assert!(release.contains(line), "0.2.0 lacks: {line}");
    }
}

#[test]
fn given_cpan_workflow_when_read_then_each_job_installs_cpanm_before_its_first_call() {
    let text = read(".github/workflows/cpan.yml");
    let mut calling_jobs = 0;
    for job in text.split("runs-on:").skip(1) {
        let Some(call) = job.find("cpanm --notest") else {
            continue;
        };
        calling_jobs += 1;
        let install = job.find("name: Install cpanm");
        assert!(
            install.is_some(),
            "a job calls cpanm but has no Install cpanm step"
        );
        assert!(
            install < Some(call),
            "cpanm is called before its install step"
        );
    }
    assert_eq!(calling_jobs, 2);
}
