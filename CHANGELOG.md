# Changelog

## Unreleased

- Curves over prime fields in Go (`go/curve.go`) and Ada (`Ricemath_Elliptic_Modular.Curve`) with tests against `tests/data/curve.tsv`; WebAssembly, JavaScript and Excel follow in a later task.
- C#: a method with the same name takes a `Measured` for each real argument and returns an `Uncertain` (value, standard deviation, `Warnings`, `Gradient`; `IsAvailable` and a `Value` that throws when an output is unavailable), for the 27 real functions in scope. The methods with the ending `Propagate` take spans and a correlation matrix and call the C functions `_propagate`. New error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain methods do not change. Test: `csharp/tests/UncertainTest.cs` (replays `tests/data/uncertain_reference.tsv`). New page `docs/guide/numbers-with-an-uncertainty.md`.
- Python and R: the 27 real-input functions of `docs/uncertainty-scope.md` accept numbers with an uncertainty under the same name. Python takes any object with the attributes `nominal` and `std_dev` (no import, no dependency); R takes the S3 class `uncertain` (no new Imports). The value has the bits of the plain call; the result is `value + sum(g[i] * (x[i] - nominal))` with the operators of the caller's objects, and the gradient, the `near_limit` warning (`NearLimitWarning` in Python, class `near_limit` in R) and the unavailable outputs come from the C `_propagate` functions. Tests: `python/tests/test_uncertain.py`, `r/tests/testthat/test-uncertain.R`. The plain calls do not change.
- Python (ctypes layer): the curve functions (`curve_*`, `frobenius_trace`, `sato_tate_angle`, `euler_factor`, `l_coefficients`, `l_series`, `l_value_at_1`), test `python/tests/test_curve.py`
- C library: exports for the curve functions (`rm_elliptic_curve_*`, `rm_elliptic_frobenius_trace`, `rm_elliptic_sato_tate_angle`, `rm_elliptic_euler_factor`, `rm_elliptic_l_coefficients`, `rm_elliptic_l_series`, `rm_elliptic_l_value_at_1`), `double` only; `tools/gen_capi.py` writes them to the header. Other languages follow in later tasks.
- C library: new C99 test `capi/tests/uncertain/calls.c` (reference replay in the `_u` and `_propagate` forms, NULL pointers, near_limit, corner, jump, errors and 4 threads; run by `tools/gate.sh`). `docs/c-api.md` has a new later section "Numbers with an uncertainty". The plain part of the page does not change.
- C library: `_u`, `_f32_u` and `_propagate` exports for the 27 in-scope functions (declared in `ricemath_elliptic_uncertain.h`). `_u` takes `rm_measured` inputs and writes an `rm_measured_out` (or `rm_elliptic_sn_cn_dn_measured`); `_propagate` takes arrays, an optional `corr` matrix and an optional `out_grad`. New error kinds: `bad_std_dev` (8), `bad_correlation` (9), `unavailable` (10). Existing kinds, plain functions and the plain header do not change. Tests: `capi/tests/uncertain_calls.rs`.
- C library: new optional header `capi/include/ricemath_elliptic_uncertain.h` with the guarded types `rm_measured`, `rm_measured_out` and their `f32` forms (frozen layout), the note kinds `near_limit` and `unavailable`, and `rm_elliptic_note_text`. The release archive ships it. The plain header does not change.
- Go: functions with the ending `U` (for example `EllipkU`, `JacobiSnU`, `CarlsonRgU`, `NomeU`) take `Measured` inputs and return `Uncertain` results, with a `Propagate` form that takes slices and a correlation matrix. It is a native port of `src/uncertain.rs` for the 27 real functions in scope; errors are `*BadStdDevError`, `*BadCorrelationError` and `*UnavailableError`. `go/testdata/uncertain_reference.tsv` is a replayed copy of the reference table. No plain function changes.
- Gate: when the Ada gnatcheck step fails, `tools/gate.sh` prints each finding (file, line, column and rule text) from `gnatcheck.out`, and removes an old `gnatcheck.out` before the step, so the gate no longer stops with no reason.
- Ada: `Theta.Theta_Tau`, `Weierstrass.Zeta`, `Weierstrass.Sigma` and `Weierstrass.P_Prime` are documented in `docs/ada.md` and removed from its "Not in this language" list. `tests/ada_coverage.rs` checks that `ada/src` declares them.
- Curves over prime fields: new module `curve` (`no_std`, no allocation) with `Curve`, `CurveFp`, `Point`, point counts (Legendre sum, and baby steps and giant steps with a fixed seed up to p < 2^62), `frobenius_trace`, `sato_tate_angle`, `euler_factor`, `l_coefficients`, `l_series` and `l_value_at_1`. New oracle `tools/oracle/gen_curve.py` and data `tests/data/curve.tsv`; see `docs/expansion/curves-over-prime-fields.md`. No present function changes.
- Uncertain numbers: `_u` and `_propagate` forms of `nome` and `parameter_from_nome` (f64 and f32), with exact slopes (`pi^2 q / (4 m (1 - m) K(m)^2)` and `16 s2^4 (s4 / s3)^4`), a `near_limit` corner at `m = 1/2` and `q = 0.9`, and `m = 1` unavailable for `nome`. The row now has a `_u` and a `_propagate` form for each of its 16 functions, a Monte Carlo test of five functions (one with correlated inputs) and reference rows for `nome` and `parameter_from_nome`. No plain function changed.
- Uncertain numbers: `_u` and `_propagate` forms of `jacobi_sn_cn_dn_any_m`, `jacobi_sn_any_m`, `jacobi_cn_any_m`, `jacobi_dn_any_m`, `jacobi_arcsn`, `jacobi_arccn` and `jacobi_arcdn` (f64 and f32), with exact partial derivatives (chain rule over the transformations for `m` outside `[0, 1]`, closed forms for the inverse functions), corner handling at the seams `m = 0` and `m = 1`, `near_limit` warnings, and `Unavailable` where the slope in `x` is infinite. The reference table `tests/data/uncertain_reference.tsv` has 36 new rows. The plain functions do not change.
- Uncertain numbers: `_u` and `_propagate` forms of `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am`, `jacobi_epsilon` and `jacobi_zeta` (f64 and f32), with exact partial derivatives (implicit derivative of the amplitude, Carlson forms for the parameter), `near_limit` warnings for `m`, and `Unavailable` for `jacobi_zeta` at `m = 1`. The reference table `tests/data/uncertain_reference.tsv` has 42 new rows. The plain functions do not change.
- Uncertain numbers: `_u` and `_propagate` forms of `carlson_rf`, `carlson_rd`, `carlson_rc`, `carlson_rj` and `carlson_rg` (f64 and f32), with closed-form derivatives from the Carlson integrals, `near_limit` warnings and `Unavailable` where a slope is infinite. New reference `tests/data/uncertain_reference.tsv` from `tools/oracle/uncertain_reference.py` (eleven functions, 50 digits) and a fixed-seed Monte Carlo test. The plain functions do not change.
- Uncertain numbers: `_u` and `_propagate` forms of `ellipk`, `ellipe`, `ellipf`, `ellipe_incomplete`, `ellippi` and `ellippi_incomplete` in `complete` (f64 and f32), with exact partial derivatives, `near_limit` warnings, `Unavailable` where a slope is infinite, and corner handling at `phi = pi/2 + k pi` and `m = 0`. The plain functions do not change. `docs/uncertainty-scope.md` now lists the `phi` seam of `ellippi_incomplete`.
- Excel XLL: `ELLIPTIC.EISENSTEIN_E2` is a function of the add-in (over `rm_elliptic_eisenstein_e2`). `automorphy_factor` is not in the XLL or the Office.js add-in: it needs a `Reduced` value from `reduce_tau`, which a cell cannot hold. `tests/folder_coverage.rs` checks each folder against the C header.
- Uncertain numbers: new `no_std` module `uncertain` with `Measured`, `Uncertain`, `Warning`, `UncertainError`, `Propagated`, and the helpers `propagate_std_dev`, `check_correlation`, `near_limit`, `seam`, `require_slope` and `round_once`. No plain function changes.
- Uncertain numbers (preparation, no change to any function or result): `tests/plain_api_unchanged.rs` pins every public Rust signature, every C function and the result bits of the real scalar functions; `benches/plain_calls.rs` times the three most used calls (numbers in `docs/benchmarks.md`); `docs/uncertainty-scope.md` lists each function with its decision, limits and seams.
- Java: the methods `errorKind` and `errorKindName` give the kind of a status code and its name. The language line of each README and the pages now link Java to `java/README.md`, and the Java part is gone from `docs/pages/under-construction.md`.
- Python: `wheels.yml` builds a source package (no built C library; the C functions come from the pyo3 module file) and wheels for free-threaded Python 3.14t. Both are artifacts named `extra-...` and are not on PyPI yet.
- C: the release has archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for `x86-64-v3` and `x86-64-v4` on Linux and Windows x86_64. The normal archives stay baseline.
- Provenance: DLMF is listed as a source of definitions. The 21 spec citations are not yet checked at the source and stay `read: none`; they are listed in `PROVENANCE.md`.
- C# and .NET: the NuGet package `RiceMath.EllipticModular` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The workflow `nuget.yml` builds and tests it, and publishes on a `v*` tag from the environment `nuget`. Nothing is published yet.
- Ada: `Float_Ops.Epsilon` and the stop rules now use `Real'Model_Epsilon` (the machine epsilon, as in Rust) instead of `Real'Epsilon`. For `Float` the value is 2**-23 instead of 2**-20, and for `Long_Float` it is 2**-52 instead of 2**-50, so a series or a limit can stop a few steps later and results can change in the last digits.

## 0.1.2 (2026-12-14)

- New plain-language page for each function: what it answers, its inputs and limits, its result and when it fails.
- New page for the languages that are under construction: R, Java, Ada, Kotlin, Fortran, C# and .NET, PHP, Swift and Visual Basic.
- The Go module, the C library, the Perl module, the MATLAB and Octave package and the Excel add-ins are in this repository. They are in no package registry. Build them from a checkout, as the page of each language says.
- No change to the functions or their results. The Rust crate and the Python package `pyrmathellipticmodular` have version 0.1.2.

## 0.1.1 (2026-12-08 on crates.io, 2026-12-09 on PyPI, 2026-12-12 on npm)

- Rust: a new README for users of the crate, with an install step, an example and a list of the functions.
- Python: the package `pyrmathellipticmodular` 0.1.1 on PyPI. It works in `f64` and `f32` and has a checked example.
- JavaScript and TypeScript: the package `@ricemath/elliptic-modular` 0.1.1 on npm. It runs the WebAssembly module in `f64` and `f32`.

## 0.1.0 (2026-12-07)

- Complete elliptic integrals: `ellipk`, `ellipe` for finite `m <= 1`.
- Nome and inverse: `nome`, `parameter_from_nome`.
- Real Jacobi functions: `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am`.
- Complex Jacobi functions: `jacobi_sn_cn_dn_complex`, `jacobi_sn_complex`,
  `jacobi_cn_complex`, `jacobi_dn_complex`.
- Theta functions: `theta1`, `theta2`, `theta3`, `theta4` for complex arguments and `abs(q) <= 0.6`.
- Modular functions: `reduce_tau`, `dedekind_eta`, `eisenstein_e4`, `eisenstein_e6`,
  `modular_discriminant`, `klein_j`.
- All 23 functions are at the crate root and in their modules. The crate has the `Float` trait,
  `Complex`, `Error` and `THETA_Q_MAX`. It works with `f32` and `f64`, needs no allocation, uses `libm` and supports `no_std`.
- A [validation report](docs/validation-report.json) lists the measured errors of each function against high-precision reference values.
