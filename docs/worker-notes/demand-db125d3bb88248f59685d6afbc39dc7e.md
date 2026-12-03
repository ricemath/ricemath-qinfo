I will document the Perl binding and provide a checked example and isolated distribution test.
I will inspect the existing Perl API and document conventions, then start with failing documentation tests.
I will limit changes to the named task files and necessary explicitly permitted gate fixes.
I will run focused Perl checks and tools/gate.sh, recording outcomes here.
The new tests fail on the base: the document/example are absent and the distribution lacks the three new manifest entries. I am adding the example and full API table before rerunning them.
The example runs successfully against the release C library; its output was captured directly into docs/perl.md. The document now covers all 108 exports, storage conventions, errors, setup, and gate checks; focused docs/dist tests and lint are running.
Focused tests pass (134 assertions, about two seconds), all three new Perl files pass perlcritic, and the deliberate document-output mutation fails at the named output line. The README change adds only the Perl binding sentence relative to the starting checkout; the full gate has passed Rust formatting and clippy so far.
The mutation check restored the document, and the docs/dist tests pass again. Distribution work stays in File::Temp outside the checkout; no generated files appeared in perl/. The gate is now building/running the full Rust suite after successful C, JavaScript, Python, and shell lint steps.
The full Rust workspace tests and doctests pass, including README checks; the no_std suite is building. A README comparison is being checked against the dependency base to confirm that only the required sentence changed.
Rust tests pass in std and no_std modes; rustdoc and the microcontroller build pass, and the C smoke test reports 898 checks. Git diff against the dependency base shows exactly one added README sentence; a direct git-show comparison was inconclusive because that command returned shortened content.
