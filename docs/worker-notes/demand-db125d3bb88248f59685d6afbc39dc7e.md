I will document the Perl binding and provide a checked example and isolated distribution test.
I will inspect the existing Perl API and document conventions, then start with failing documentation tests.
I will limit changes to the named task files and necessary explicitly permitted gate fixes.
I will run focused Perl checks and tools/gate.sh, recording outcomes here.
The new tests fail on the base: the document/example are absent and the distribution lacks the three new manifest entries. I am adding the example and full API table before rerunning them.
The example runs successfully against the release C library; its output was captured directly into docs/perl.md. The document now covers all 108 exports, storage conventions, errors, setup, and gate checks; focused docs/dist tests and lint are running.
