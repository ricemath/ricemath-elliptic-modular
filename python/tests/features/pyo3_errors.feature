Feature: exception classes of pyrmathellipticmodular._native_pyo3
  The pyo3 module raises the same exception classes as the ctypes layer (_errors.py).

  Scenario: error classes match the ctypes layer
    Given _errors.py and _native_pyo3
    When their exception classes are compared
    Then each class has the same name, the same base chain, the same fields and the same status number

  Scenario: each status maps to the same class
    Given each C status that the ctypes layer maps to an error class
    When the pyo3 module raises the Rust error for that status
    Then the raised class and its message are the same as in the ctypes layer
