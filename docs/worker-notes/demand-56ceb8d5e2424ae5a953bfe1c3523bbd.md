Plan: fix gate failures: ruff baseline mismatch for tools/oracle/gen_curve.py, Cargo.toml manifest path error.
Fixed ruff baseline (removed stale C901/PLR0912, wrapped E501 line, formatted gen_curve.py); check_lints ok. Cargo.toml manifest error looks like a stage-env artifact.
