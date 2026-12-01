I will review the inherited Pauli channel implementation and repository rules.
I will fix the reported generator lint and function-budget findings within the assigned paths.
I will preserve generated reference values, regenerate only with the authorized command if needed, and run focused tests and the gate.
Focused Pauli tests passed; reduced generator to four functions and regenerated both data files with the authorized oracle command; generated output is unchanged.
Pyright, vulture, and refurb passed; the first gate caught one long header line, now split without changing output. Re-running the gate after regeneration.
Completed: focused tests passed, Pyright/Vulture/Refurb/Ruff passed, and tools/gate.sh ended GATE GREEN including no_std checks. Generator now has four functions (eight with the four task-added Rust functions); regenerated data is unchanged. No further work remains.
