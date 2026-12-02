This attempt fixes the reported unresolved imports in the Gell-Mann oracle generator.
I will inspect existing import conventions and keep changes within the assigned file set.
I will run the focused Rust tests and the project gate, and record the validation results.
The checkout already contains the implementation and data. CodeGraph has an empty index, so I inspected the named generator directly.
Changed the two oracle-only imports to importlib loading, matching the existing dynamic mirror import without disabling diagnostics.
