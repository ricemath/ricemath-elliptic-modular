Inspect the assistant checker and repository rules for the reported pyright errors.
Make the smallest type-safe correction while preserving record serialization.
Run focused assistant and lint checks; leave the full gate to factory validation.
Reproduced both pyright errors; changed the guarded record-method access to getattr and added nested named-tuple coverage.
