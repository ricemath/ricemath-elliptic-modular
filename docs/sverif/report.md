# SVERIF-2 report

Base commit: abb3bf0 (seed) plus SVERIF-1; checked at the head of this row, 2026-12-06.

Route O: mpmath 1.3.0 (venv under target/). Route X: SKIPPED: scipy not installed and no local copy; no network download tried for scipy (one 60 s attempt was used for mpmath). All `x` columns are `-`.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | dedekind_eta exported; fresh_dedekind_eta passes |
| D1.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.4 | yes | ellipe exported (src/lib.rs); fresh_ellipe passes f64+f32 |
| D1.5 | yes | ellipk exported; fresh_ellipk passes f64+f32 |
| D1.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.7 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.8 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.9 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.10 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.11 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.12 | yes | klein_j exported; fresh_klein_j passes |
| D1.13 | yes | nome exported; fresh_nome passes |
| D1.14 | yes | parameter_from_nome exported; fresh_parameter_from_nome passes |
| D1.15 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.16 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.17 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.18 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.19 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.20 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.21 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.22 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.23 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.24 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.25 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D1.26 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` finds no code hit |
| D2.1 | yes | fresh_dedekind_eta (tests/sverif.rs), 5 fresh rows, bound 64 eps scale |
| D2.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.4 | yes | fresh_ellipe, 4 fresh rows |
| D2.5 | yes | fresh_ellipk, 4 fresh rows |
| D2.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.7 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.8 | yes | fresh_jacobi_am, 6 fresh rows |
| D2.9 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.10 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.11 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.12 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.13 | yes | fresh_nome, 3 fresh rows |
| D2.14 | yes | fresh_parameter_from_nome, 3 fresh rows |
| D2.15 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.16 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.17 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.18 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.19 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.20 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.21 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.22 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D2.23 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.1 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.4 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.5 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.7 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.8 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.9 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.10 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.11 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.12 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.13 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.14 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.15 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.16 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.17 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D3.18 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.1 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.3 | yes | properties test: parameter_from_nome(nome(m)) = m for 49 grid points (real m only) |
| D4.4 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.5 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.7 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.8 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.9 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.10 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.11 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.12 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.13 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.14 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.15 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.16 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.17 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.18 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.19 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D4.20 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.1 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.4 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.5 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.7 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.8 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.9 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.10 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.11 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D5.12 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D6.1 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D6.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D6.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D6.4 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D6.5 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.1 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.2 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.3 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.4 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.5 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |
| D7.6 | SKIPPED | not checked in this session (40-minute, 30-turn limit); see finding F1 |

## Checks run

- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds no code line.
- Docs lint: `python3 -I tools/lint/check_fn_docs.py` exits 0 (no output). A read of each public doc was not done (see F1).
- API list: `cargo public-api` is not installed; the `pub use` lines of src/lib.rs show Complex, Error, Float, ellipk, ellipe, dedekind_eta, jacobi_{am,cn,dn,sn,sn_cn_dn}, the complex Jacobi group, eisenstein_e4/e6, klein_j, modular_discriminant, reduce_tau, nome, parameter_from_nome, THETA_Q_MAX, theta1-4.
- Coverage: `cargo llvm-cov --summary-only` total 96.29% regions, 100% functions, 96.59% lines (not correctness evidence).
- Bindings (D5), name level only: every original-scope function name occurs in capi/tests/replay.rs, capi/tests/smoke.c, go/*_test.go, go/cgo/*_test.go and python/ricemath_elliptic_modular. wasm/ and python/tests/ exist on the base; their coverage and the error variants of each binding were not read (F1).
- Bindings (D5) read in SVERIF-FIX-2: capi/tests/smoke.c calls every exported function in f64 and f32 and checks the names of all eight error codes. It had no check of rm_elliptic_error_kind on a full code from a real call. A new `kinds()` check covers invalid_input, no_value, null_pointer and unsupported from real calls, and the low byte rule. no_convergence, panic and unknown_error come from fixture replay in capi/tests/replay.rs and the name loop only. wasm/, go/ and python/ test files were not changed in this row.
- Fresh points: tests/sverif/generated/fresh_points.tsv, 48 rows, 10 functions; all pass in f64 and f32 at 64 eps scale. No ignored test: no finding of grade C, D or F was found, so `cargo test --offline --test sverif -- --ignored` runs 0 tests.
- Gate: see the last section.

## Findings

F1 (grade B): SKIPPED statements. Every statement marked SKIPPED above was not checked: the fresh points cover 10 of the public functions (ellipk, ellipe, nome, parameter_from_nome, jacobi_sn/cn/dn/am, dedekind_eta, klein_j); theta, E4/E6, discriminant, complex Jacobi, reduce_tau and the spec-defined extensions have no fresh points; route X (scipy) and per-binding error-variant coverage (D5), the doc read (D6) and the edge-case grids (D3) were not done.

## Tools that were missing

- scipy (route X): SKIPPED.
- cargo public-api: SKIPPED.

SVERIF: B 2026-12-06 abb3bf0
