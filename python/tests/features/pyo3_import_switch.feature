Feature: import switch of pyrmellipticmodular
  The package takes its functions from _native_pyo3 when it is present, else from ctypes.

  Scenario: import falls back to ctypes
    Given _native_pyo3 is present or not importable
    When import pyrmellipticmodular runs
    Then the public functions come from _native_pyo3, or else from the ctypes layer
