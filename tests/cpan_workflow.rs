//! CPAN workflow: every job that calls `cpanm` must put its user-local library on PERL5LIB
//! through `GITHUB_ENV`, because `cpanm` installs in ~/perl5 when it is not root.

/// The workflow text, or None in an unpacked .crate, which has no `.github/` folder.
fn workflow() -> Option<String> {
    std::fs::read_to_string(format!(
        "{}/.github/workflows/cpan.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .ok()
}

/// Splits the workflow into (job name, job text) pairs under the `jobs:` key.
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
        let is_job_header = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().is_empty();
        if is_job_header {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// A job calls cpanm when one of its `run:` lines or continuation lines runs `cpanm `.
fn calls_cpanm(job: &str) -> bool {
    job.lines().any(|line| {
        let t = line.trim();
        !t.starts_with('#') && (t.starts_with("cpanm ") || t.contains(" cpanm "))
    })
}

/// A job writes `PERL5LIB` to `GITHUB_ENV` when a line writes `PERL5LIB` into that file.
fn writes_perl5lib_to_github_env(job: &str) -> bool {
    job.lines()
        .any(|line| line.contains("PERL5LIB=") && line.contains("GITHUB_ENV"))
}

#[test]
fn every_job_that_calls_cpanm_writes_perl5lib_to_github_env() {
    let Some(text) = workflow() else {
        return;
    };
    let all = jobs(&text);
    assert!(!all.is_empty(), "no jobs found in cpan.yml");
    let mut callers = 0;
    for (name, body) in &all {
        if calls_cpanm(body) {
            callers += 1;
            assert!(
                writes_perl5lib_to_github_env(body),
                "job `{name}` calls cpanm but does not write PERL5LIB to GITHUB_ENV"
            );
        }
    }
    assert!(callers > 0, "no job of cpan.yml calls cpanm");
}

#[test]
fn install_cpanm_step_adds_user_local_paths() {
    let Some(text) = workflow() else {
        return;
    };
    assert!(text.contains("echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""));
    assert!(text.contains("echo \"$HOME/perl5/bin\" >> \"$GITHUB_PATH\""));
}

#[test]
fn a_job_without_the_env_write_is_detected() {
    let job = "    steps:\n      - name: Install cpanm\n        run: sudo apt-get install -y cpanminus\n      - run: cpanm --notest Test2::V0\n";
    assert!(calls_cpanm(job));
    assert!(!writes_perl5lib_to_github_env(job));
}
