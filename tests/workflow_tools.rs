//! Release workflows: each `$LIB_` name is defined, each job installs the tools it calls, and each
//! Java job has the setup-java step. The `.github/` folder is absent in an unpacked crate file: then
//! the tests print a message and pass.

use std::path::PathBuf;

/// The workflow folder, or None (with a message) when `.github/` is not there.
fn folder() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        println!("no .github/ folder here (unpacked crate file): workflow checks skipped");
        return None;
    }
    Some(root.join(".github/workflows"))
}

/// All workflow files as (name, text). A present folder with no workflow is a failure.
fn workflows() -> Option<Vec<(String, String)>> {
    let dir = folder()?;
    let mut out = Vec::new();
    for name in [
        "maven.yml",
        "c-release.yml",
        "release.yml",
        "npm.yml",
        "wheels.yml",
        "nuget.yml",
        "cpan.yml",
    ] {
        let text = std::fs::read_to_string(dir.join(name))
            .unwrap_or_else(|e| panic!("workflow {name} is not readable: {e}"));
        out.push((name.to_string(), text));
    }
    Some(out)
}

/// Splits a workflow into (job name, job text) pairs under the `jobs:` key.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let header = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if header {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// Names `LIB_[A-Z0-9_]+` that occur in the text.
fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let start_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if start_ok && text[i..].starts_with("LIB_") {
            let mut j = i + 4;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            out.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// The `$LIB_` names that the text uses but never defines as `NAME:` in an env block.
fn undefined_libs(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = Vec::new();
    for name in lib_names(text) {
        let defined = text.lines().any(|l| {
            let t = l.trim_start();
            t.strip_prefix(name.as_str())
                .is_some_and(|r| r.starts_with(':'))
        });
        if !defined && !bad.contains(&name) {
            bad.push(name);
        }
    }
    bad
}

/// True when the line calls `tool` at a command position.
fn calls(line: &str, tool: &str) -> bool {
    let t = line.trim();
    if t.starts_with('#') {
        return false;
    }
    let t = t.trim_start_matches("run:").trim_start_matches('|').trim();
    let first = t.split_whitespace().next().unwrap_or("");
    first == tool
        || t.contains(&format!(" {tool} "))
        || t.contains(&format!("&& {tool} "))
        || t.contains(&format!("; {tool} "))
}

/// Calls of `pytest` as a module or a command (not the word in `pip install`).
fn calls_pytest(line: &str) -> bool {
    let t = line.trim();
    !t.starts_with('#') && (t.contains("-m pytest") || calls(t, "pytest"))
}

fn installs_pytest(line: &str) -> bool {
    line.contains("pip install") && line.contains("pytest")
}

fn installs_cpanm(line: &str) -> bool {
    (line.contains("install") && line.contains("cpanminus")) || line.contains("App::cpanminus")
}

/// The problems of one job: a list of messages.
fn job_problems(name: &str, job: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lines: Vec<&str> = job.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if calls_pytest(line) && !lines[..i].iter().any(|l| installs_pytest(l)) {
            out.push(format!("job `{name}` calls pytest with no earlier install"));
        }
        if calls(line, "cpanm") && !lines[..i].iter().any(|l| installs_cpanm(l)) {
            out.push(format!("job `{name}` calls cpanm with no earlier install"));
        }
    }
    if job.contains("cpanm --") || lines.iter().any(|l| calls(l, "cpanm")) {
        let env = job
            .lines()
            .any(|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
        if !env {
            out.push(format!(
                "job `{name}` calls cpanm but PERL5LIB is not in GITHUB_ENV"
            ));
        }
    }
    let java = lines
        .iter()
        .any(|l| calls(l, "javac") || calls(l, "java") || calls(l, "mvn"));
    if java && !job.contains("actions/setup-java@") {
        out.push(format!(
            "job `{name}` uses java, javac or mvn with no setup-java step"
        ));
    }
    out
}

#[test]
fn every_lib_name_is_defined() {
    let Some(all) = workflows() else { return };
    for (file, text) in &all {
        let bad = undefined_libs(text);
        assert!(bad.is_empty(), "{file}: undefined names {bad:?}");
    }
}

#[test]
fn every_job_installs_what_it_calls() {
    let Some(all) = workflows() else { return };
    let mut problems = Vec::new();
    for (file, text) in &all {
        for (name, body) in jobs(text) {
            for p in job_problems(&name, &body) {
                problems.push(format!("{file}: {p}"));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn java_jobs_use_only_the_setup_java_home() {
    let Some(all) = workflows() else { return };
    let text = &all
        .iter()
        .find(|(n, _)| n == "maven.yml")
        .expect("maven.yml")
        .1;
    assert!(
        !text.contains("JAVA_HOME_"),
        "maven.yml names a runner JDK variable"
    );
    assert!(text.contains("java-version: '25'") && text.contains("distribution: temurin"));
}

#[test]
fn c_release_makes_target_before_cpu_level() {
    let Some(all) = workflows() else { return };
    let text = &all
        .iter()
        .find(|(n, _)| n == "c-release.yml")
        .expect("c-release.yml")
        .1;
    let mk = text.find("mkdir -p target\n").expect("mkdir -p target");
    let rc = text.find("-o target/cpu-level").expect("cpu-level build");
    assert!(mk < rc);
}

#[test]
fn an_undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_libs(text), vec!["LIB_B".to_string()]);
}

#[test]
fn a_missing_install_is_found() {
    let job = "    steps:\n      - run: python -m pytest -q\n      - run: javac A.java\n      - run: cpanm X\n";
    assert_eq!(job_problems("j", job).len(), 4);
}
