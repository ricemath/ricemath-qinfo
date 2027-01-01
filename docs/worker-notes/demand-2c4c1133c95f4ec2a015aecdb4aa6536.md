I will inspect the retained version-consistency failure and the existing language coverage work.
I will preserve the packet scope and repair the focused test without weakening its release checks.
I will run focused Rust and language/document generator checks; the full gate is reserved for the factory.
The focused version_consistency suite passes all five tests; the merged head already accepts every current changelog part. I am checking the retained wrappers and generated coverage before deciding whether a further repair is necessary.
Language parity, page checks, all gate generator checks and parts checks pass. The base comparison removes only version: excel-xll r. Native and Windows C libraries build. mw-test needs --full here because its affected-test path passed pytest's --collect-only to cargo; direct cargo already passed.
The complete R folder tests pass, including the new version test, and mw-test --full passes all five version consistency tests. The first manual XLL link omitted Rust's synchronization native libraries; I am retrying with cargo's native-static-libs exactly as the gate does.
