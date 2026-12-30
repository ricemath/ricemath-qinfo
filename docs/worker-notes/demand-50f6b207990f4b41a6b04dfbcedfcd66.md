Plan: add cpanm+PERL5LIB step to each cpanm job in cpan.yml, add a test in tests/ reading the YAML, add CHANGELOG line under 0.2.0, run gate.
Edited cpan.yml both jobs; test file tests/cpan_workflow.rs written, failed on base as expected. Next: changelog line, gate.
Changelog added; test rerun. Next: gate.
Gate failed in unpacked crate (no .github): made test read file at run time, return early when absent. Rerunning gate.
