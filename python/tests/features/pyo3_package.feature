Feature: pyo3 Cargo package python/pyo3
  The package python/pyo3 builds the module pyrmathellipticmodular._native_pyo3 outside the root workspace.

  Scenario: package is excluded from the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the root
    Then python/pyo3 is not a workspace member and the root workspace has exclude = ["python/pyo3"]

  Scenario: package manifest matches the rules
    Given python/pyo3/Cargo.toml
    When it is parsed
    Then it has crate-type cdylib, a path dependency on the crate, pyo3 pinned to one exact version with feature extension-module (abi3-py311 comes from the default feature abi3), and the same lint tables as the root

  Scenario: native module imports
    Given the package built by the gate
    When import pyrmathellipticmodular._native_pyo3 runs
    Then the import succeeds
