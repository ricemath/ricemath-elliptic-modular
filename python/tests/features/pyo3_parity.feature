Feature: parity of pyrmathellipticmodular._native_pyo3 with the ctypes layer
  The pyo3 module has each public function of the ctypes layer, with the same signature and errors.

  Scenario: public names and signatures match
    Given the ctypes layer and _native_pyo3
    When their public names are compared
    Then each name exists in both with the same signature, parameter names and defaults

  Scenario: same error classes on bad input
    Given each public function
    When it is called with inputs that the ctypes layer rejects
    Then the pyo3 module raises the same error class

  Scenario: stubs match the module
    Given the .pyi stubs
    When the parity test compares them with the pyo3 module
    Then each public name has a stub with the same signature
