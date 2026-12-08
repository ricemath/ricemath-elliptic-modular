Feature: functions of pyrmathellipticmodular._native_pyo3
  The pyo3 functions give the ctypes results. The ctypes layer has no slice function, so the
  slice scenarios check that the pyo3 module has no slice function either and that a buffer
  argument gets the same error class in both layers.

  Scenario: buffer protocol inputs
    Given f64 and f32 slice inputs as bytes, array.array and memoryview
    When a slice function of the pyo3 module is called
    Then the result is equal to the ctypes result

  Scenario: slice edge cases
    Given an empty slice, a non-contiguous buffer and a buffer of the wrong item type
    When a slice function is called
    Then the result or the error class is the same as in the ctypes layer
