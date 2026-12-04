I will inspect the existing MATLAB documentation and package changes and reduce their line count to the 400-line budget.
I will preserve the documented API, example checks, package install coverage, and allowed file scope.
I will run focused Octave tests and the configured project gate, then report the results.
Confirmed the reported 487-line count; shortened prose while retaining the full API table, commands, example and validation details.
Focused test_docs and test_pkg passed; total task files plus README are now 388 lines. The full project gate is running.
The gate stopped at staticcheck because its default cache is read-only; retrying with XDG_CACHE_HOME in /tmp, without changing project configuration.
