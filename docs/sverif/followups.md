KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-REST
TITLE: Elliptic SVERIF fix 1: add fresh oracle points and edge tests for the unchecked functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1. Extend tools/sverif/fresh_points.py and tests/sverif.rs with fresh points and edge cases for theta1-4, eisenstein_e4/e6, modular_discriminant, reduce_tau and the complex Jacobi functions, and check every SKIPPED statement of docs/sverif/report.md that these functions own. No ignored test is turned on. Files: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is read, then it holds fresh rows for theta1-4, E4, E6, discriminant and complex Jacobi.
2. Given `cargo test --offline --test sverif`, when it runs, then each new fresh-point test passes in f64 and f32.

KEY_TAIL: SVERIF-FIX-2-BINDING-COVERAGE
TITLE: Elliptic SVERIF fix 2: read binding tests for missing functions and error variants
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D5.1-D5.12). Read capi/tests/replay.rs, capi/tests/smoke.c, wasm/, go/*_test.go, go/cgo/ and python/tests/ and name each function or error variant that a binding test does not cover; add the missing tests. Files: capi/tests/replay.rs, capi/tests/smoke.c, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding present on the base, when its test files are read, then every original-scope function and each of the four error kinds has a test.
2. Given a function or variant without a test, when the row ends, then a test for it passes in the gate.
