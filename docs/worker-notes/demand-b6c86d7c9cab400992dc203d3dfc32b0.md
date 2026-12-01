I will repair the reported generator lint and complexity findings within the assigned file set.
I will preserve the numerical definitions and generated reference values unless regeneration is necessary.
I will run the bipartite entropy tests and the declared project gate to verify the repair.
The existing focused Rust tests pass. Removed the duplicate entropy helper in favor of formulas.ent, made oracle imports explicit runtime imports, initialized error-row values, and fixed the dtype and tuple findings; checking lint and regeneration next.
Pyright reports zero errors; Ruff, Vulture and Refurb pass for the generator. Oracle regeneration succeeds at 60 digits, and the full project gate is running after successful fixture, spec, formatting and Clippy checks.
Completed: generator reduced from five functions to four by reusing formulas.ent; all reported Python checks pass, regeneration succeeds, focused tests pass, and tools/gate.sh finishes with GATE GREEN, including no_std and microcontroller builds.
