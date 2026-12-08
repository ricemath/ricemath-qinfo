Feature: pyo3 exception classes of pyrmathqinfo
  The pyo3 module pyrmathqinfo._native_pyo3 raises the same exception classes as the ctypes layer.
  python/tests/test_bdd_pyo3_errors.py proves each scenario with the test of the same name.

  Scenario: pyo3 package is excluded from the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the root
    Then python/pyo3 is not a workspace member
    And the only exclude line of the root Cargo.toml is exclude = ["python/pyo3"]

  Scenario: pyo3 package manifest is correct
    Given python/pyo3/Cargo.toml
    When it is read
    Then crate-type is ["cdylib"]
    And pyo3 is pinned to one exact version with the features abi3-py311 and extension-module
    And the ricemath-qinfo dependency is a path dependency
    And the lint tables are equal to the lint tables of the root Cargo.toml

  Scenario: pyo3 exception classes match the ctypes error classes
    Given the pyo3 module built in a development install
    When pyrmathqinfo._native_pyo3 is imported
    Then each exception class of the ctypes layer exists in it
    And it has the same name, the same base classes and the same fields

  Scenario: each status maps to the same class
    Given each C status number that the ctypes layer names
    When the pyo3 module raises the error for that status
    Then the raised class is the class that the ctypes layer raises for the same status
    And the status field is equal

  Scenario: unknown status uses the fallback class
    Given an unknown status number
    When the pyo3 error mapping receives it
    Then it raises the same fallback class as the ctypes layer
