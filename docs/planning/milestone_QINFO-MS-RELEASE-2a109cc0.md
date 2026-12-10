# Milestone QINFO-MS-RELEASE-2a109cc0: Release: the next version

- QINFO-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | c3facf16a10d84a8a70ff7e99143463ac25056b6
- QINFO-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-qinfo: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | 399069bbbab2db2bf5f970554e4f3ac3300dc4c0
- QINFO-PYTHON-PYO3-PYRMQINFO | Python pyrmqinfo by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - QINFO-PYTHON-PYO3-PYRMQINFO-1 | pyrmqinfo pyo3 (a): Cargo package python/pyo3 and exception classes | bedfc57b8fe86bade9edb4c7698e2395c4cc621f
  - QINFO-PYTHON-PYO3-PYRMQINFO-2 | pyrmqinfo pyo3 (b): public functions by source module, import selection and signature parity | 9a614e22e0e6975d0adae7080bfbd017b55db920
  - QINFO-PYTHON-PYO3-PYRMQINFO-3 | pyrmqinfo pyo3 (c): replay through pyo3, maturin wheel, wheels workflow, gate wheel step and docs | 0e152a86fe9ed4329f5c83edd6541d86d35d2085
  - QINFO-PYTHON-WHEEL-PYRMQINFO | Python wheel pyrmqinfo: the Rust C library inside a platform wheel, import package pyrmqinfo, gate step, wheel workflow | f64064efd61537ced774933c2fd46a38a7b280de
- QINFO-SVERIF-4-RECHECK-2 | Qinfo SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | eb7688f720aec704d72803f943eb41067fafc591
  - QINFO-SVERIF-FIX-R2-1-ERROR-PROBES-D3 | Qinfo SVERIF fix R2 1: probe the error variants that are still unchecked (F2) | b983f132a7fa6c398afcf0c0008b4aa65eabeb1a
  - QINFO-SVERIF-FIX-R2-2-MODULE-LISTS-D1-D6 | Qinfo SVERIF fix R2 2: compare item lists, spec modules and docs (F2) | 6cf962eb350b44be96ede478a230ca65b402e9b6
  - QINFO-SVERIF-FIX-R2-3-BINDING-REPLAY-D5 | Qinfo SVERIF fix R2 3: check the binding replay tests D5 (F2) | b744805f63975fee046e0f3d0bdecc8b3f0ff988
  - QINFO-SVERIF-FIX-R2-4-ROUTE-X-AND-WINE | Qinfo SVERIF fix R2 4: route X oracle and the XLL Wine harness (F2) | 966a9e3ded553faadccd9e76cce01f35365c9935
