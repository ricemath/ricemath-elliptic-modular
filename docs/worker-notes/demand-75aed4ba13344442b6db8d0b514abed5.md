Inspect the assistant checker and repository rules for the reported pyright errors.
Make the smallest type-safe correction while preserving record serialization.
Run focused assistant and lint checks; leave the full gate to factory validation.
Reproduced both pyright errors; changed the guarded record-method access to getattr and added nested named-tuple coverage.
Focused catalog and self-test passed: 72 functions and 39 questions; installed-wheel resource equality passed.
Pyright required an explicit dictionary return type for the dynamic record method; final type check reports zero errors.
Finished the type-safe serialization fix and nested named-tuple regression check; full gate remains for factory validation as instructed.
Final rerun passed pyright (zero errors), Ruff check and format, Node rejection and record tests, installed-wheel resource equality, and both assistant checker modes (72 functions, 39 questions). No full gate was run.
