Fix attempt: inspect the generator and existing implementation against repository rules.
Resolve the reported Python typing errors and reduce the function count through existing oracle helpers.
Run focused Rust tests and the declared gate; preserve the authorized file set.
Replaced duplicate high-precision entropy with formulas.ent; validated optional module specs and deferred scipy loading to the oracle runtime.
Pyright and Ruff pass; focused Rust tests pass (4 tests); regeneration preserved both data files byte for byte. Running the full project gate.
The gate caught exception-message lint rules missed by default Ruff; moved the message into a variable and rerun the gate without lint exceptions.
