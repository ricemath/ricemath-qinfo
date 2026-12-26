//! Static checks for `.github/cross.toml` and the job `emulated` of `.github/workflows/release-ci.yml`:
//! s390x and powerpc64le run on the native runner, each job target has a table, and the job sets `CROSS_CONFIG`.

use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), String>;

fn repo_file(rel: &str) -> Result<String, String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(rel);
    fs::read_to_string(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))
}

/// Lines of the table `[target.<target>]` up to the next table header.
fn table<'a>(toml: &'a str, target: &str) -> Option<Vec<&'a str>> {
    let header = format!("[target.{target}]");
    let mut lines = toml.lines().map(str::trim);
    lines.find(|l| *l == header)?;
    Some(
        lines
            .take_while(|l| !l.starts_with('['))
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect(),
    )
}

/// The text of the job `emulated`: from its header to the next job header or the end.
fn emulated_job() -> Result<String, String> {
    let w = repo_file(".github/workflows/release-ci.yml")?;
    let start = w
        .find("\n  emulated:\n")
        .ok_or("job emulated does not exist")?;
    let rest = &w[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| {
            let line = &rest[i + 1..];
            let line = line.split('\n').next().unwrap_or("");
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':')
        })
        .unwrap_or(rest.len());
    Ok(rest[..end].to_string())
}

const TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];

#[test]
fn s390x_and_powerpc64le_run_on_the_native_runner() -> TestResult {
    let toml = repo_file(".github/cross.toml")?;
    for t in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let body = table(&toml, t).ok_or(format!("no table for {t}"))?;
        if !body.contains(&"runner = \"native\"") {
            return Err(format!("{t} lost runner = \"native\": {body:?}"));
        }
    }
    Ok(())
}

#[test]
fn every_job_target_has_a_table() -> TestResult {
    let toml = repo_file(".github/cross.toml")?;
    for t in TARGETS {
        if table(&toml, t).is_none() {
            return Err(format!("no [target.{t}] table in cross.toml"));
        }
    }
    Ok(())
}

#[test]
fn job_emulated_sets_cross_config_to_the_file() -> TestResult {
    let job = emulated_job()?;
    if !(job.contains("CROSS_CONFIG") && job.contains("$GITHUB_WORKSPACE/.github/cross.toml")) {
        return Err("job emulated does not set CROSS_CONFIG to .github/cross.toml".into());
    }
    let qemu = job
        .find("Install QEMU handlers")
        .ok_or("QEMU step does not exist")?;
    let cross = job
        .find("cross test")
        .ok_or("cross test step does not exist")?;
    if qemu >= cross {
        return Err("QEMU handler step must come before cross test".into());
    }
    Ok(())
}
