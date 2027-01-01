# Excel XLL

The main page with every function, its inputs, errors and examples is the
[Excel page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md).
This page keeps the install steps and the technical text of the native XLL.

## Install

The native add-in supports **64-bit Excel for Windows desktop only**. It is
not signed and not published. This XLL is never code-signed.
The C layer calls the Rust library in double precision (`f64`).

1. Copy the built XLL to a trusted folder on the Windows machine running
   64-bit Excel. Keep that location stable for Excel to load it on later starts.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock** if present, and select **Apply**, then **OK**, before adding it.
3. In Excel, use **File > Options > Add-ins**, select **Excel Add-ins** in
   **Manage**, select **Go**, then **Browse**. Choose the XLL and enable it.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. This XLL is
   never signed; review the file's origin and follow your organization's
   add-in policy. Unblocking does not sign the file or override that policy.

Do not load the Office.js route at the same time. Uncheck the XLL in the
Excel Add-ins dialog before changing routes or replacing the binary.

## Which route

Use the [Office.js add-in](excel.md) on Excel web, Mac and Windows where Office.js
custom functions are available. It needs the add-in web assets to be served.
Use this XLL for Windows desktop without a web server; native calls avoid the
Office.js/wasm dispatch and are the faster route intended for large sheets.
No timing benchmark is claimed here. Both routes register the same
`ELLIPTIC.<ID>` names: load only one route in an Excel session.
The routes have different complex-input conventions and function coverage;
use the table for the route you load.

## Functions

Enter `=ELLIPTIC.<ID>(arguments)` in a cell. The 52 rows below correspond to
`excel-xll/src/udf_list.h`. Each C name has the `rm_elliptic_` prefix and uses
its f64 entry point from [the C interface](c-api.md). All inputs must be finite.
All quantities are dimensionless unless stated otherwise. The parameter is
`m = k^2`, rather than the modulus k. `phi` and theta arguments `z` are in radians;
Jacobi arguments `u` and `z` are dimensionless elliptic arguments. `tau` is the
dimensionless period ratio with positive imaginary part. Weierstrass uses
periods 1 and tau, with `z` in those lattice units.

A complex argument is a numeric two-cell row or column, ordered real then
imaginary; Excel complex strings are not accepted. Pass a range such as A1:B1,
not two separate scalar arguments. Complex results occupy a two-cell row.
Real Jacobi tuples return `[sn, cn, dn]`; complex tuples return
`[sn.re, sn.im, cn.re, cn.im, dn.re, dn.im]`. `THETA_TAU` returns
`[theta1.re, theta1.im, theta2.re, theta2.im, theta3.re, theta3.im, theta4.re, theta4.im]`.
`REDUCE_TAU` returns `[tau.re, tau.im, a, b, c, d, eta_root]` with
`eta_root` an integer residue modulo 24. Leave adjacent cells empty for these
row results (use an array formula on Excel versions without dynamic arrays).

| Excel name | Arguments, in order (units) | C function |
|---|---|---|
| `ELLIPTIC.ELLIPK` | `m` (dimensionless) | `rm_elliptic_ellipk` |
| `ELLIPTIC.THETA_Q_MAX` | None; direct theta-series nome modulus limit | `rm_elliptic_theta_q_max` |
| `ELLIPTIC.REDUCE_MAX_STEPS` | None; modular reduction iteration limit | `rm_elliptic_reduce_max_steps` |
| `ELLIPTIC.VERSION` | None; version as text | `rm_elliptic_version` |
| `ELLIPTIC.ELLIPE` | `m` (dimensionless) | `rm_elliptic_ellipe` |
| `ELLIPTIC.CARLSON_RF` | `x` (dimensionless), `y` (dimensionless), `z` (dimensionless) | `rm_elliptic_carlson_rf` |
| `ELLIPTIC.CARLSON_RD` | `x` (dimensionless), `y` (dimensionless), `z` (dimensionless) | `rm_elliptic_carlson_rd` |
| `ELLIPTIC.NOME` | `m` (dimensionless) | `rm_elliptic_nome` |
| `ELLIPTIC.PARAMETER_FROM_NOME` | `q` (dimensionless) | `rm_elliptic_parameter_from_nome` |
| `ELLIPTIC.JACOBI_SN` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn` |
| `ELLIPTIC.JACOBI_CN` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_cn` |
| `ELLIPTIC.JACOBI_DN` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_dn` |
| `ELLIPTIC.JACOBI_AM` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_am` |
| `ELLIPTIC.JACOBI_SN_CN_DN` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn_cn_dn` |
| `ELLIPTIC.JACOBI_SN_COMPLEX` | `z` (complex pair; dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn_complex` |
| `ELLIPTIC.JACOBI_CN_COMPLEX` | `z` (complex pair; dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_cn_complex` |
| `ELLIPTIC.JACOBI_DN_COMPLEX` | `z` (complex pair; dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_dn_complex` |
| `ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX` | `z` (complex pair; dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn_cn_dn_complex` |
| `ELLIPTIC.THETA1` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta1` |
| `ELLIPTIC.THETA2` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta2` |
| `ELLIPTIC.THETA3` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta3` |
| `ELLIPTIC.THETA4` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta4` |
| `ELLIPTIC.DEDEKIND_ETA` | `tau` (complex pair; dimensionless) | `rm_elliptic_dedekind_eta` |
| `ELLIPTIC.EISENSTEIN_E4` | `tau` (complex pair; dimensionless) | `rm_elliptic_eisenstein_e4` |
| `ELLIPTIC.EISENSTEIN_E6` | `tau` (complex pair; dimensionless) | `rm_elliptic_eisenstein_e6` |
| `ELLIPTIC.EISENSTEIN_E2` | `tau` (complex pair; dimensionless) | `rm_elliptic_eisenstein_e2` |
| `ELLIPTIC.MODULAR_DISCRIMINANT` | `tau` (complex pair; dimensionless) | `rm_elliptic_modular_discriminant` |
| `ELLIPTIC.KLEIN_J` | `tau` (complex pair; dimensionless) | `rm_elliptic_klein_j` |
| `ELLIPTIC.WEIERSTRASS_G2` | `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_g2` |
| `ELLIPTIC.WEIERSTRASS_G3` | `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_g3` |
| `ELLIPTIC.WEIERSTRASS_P` | `z` (complex pair; lattice units), `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_p` |
| `ELLIPTIC.WEIERSTRASS_P_PRIME` | `z` (complex pair; lattice units), `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_p_prime` |
| `ELLIPTIC.REDUCE_TAU` | `tau` (complex pair; dimensionless) | `rm_elliptic_reduce_tau` |
| `ELLIPTIC.CARLSON_RC` | `x` (dimensionless), `y` (dimensionless) | `rm_elliptic_carlson_rc` |
| `ELLIPTIC.ELLIPF` | `phi` (radians), `m` (dimensionless) | `rm_elliptic_ellipf` |
| `ELLIPTIC.ELLIPE_INCOMPLETE` | `phi` (radians), `m` (dimensionless) | `rm_elliptic_ellipe_incomplete` |
| `ELLIPTIC.CARLSON_RJ` | `x` (dimensionless), `y` (dimensionless), `z` (dimensionless), `p` (dimensionless) | `rm_elliptic_carlson_rj` |
| `ELLIPTIC.CARLSON_RG` | `x` (dimensionless), `y` (dimensionless), `z` (dimensionless) | `rm_elliptic_carlson_rg` |
| `ELLIPTIC.ELLIPPI` | `n` (dimensionless), `m` (dimensionless) | `rm_elliptic_ellippi` |
| `ELLIPTIC.ELLIPPI_INCOMPLETE` | `n` (dimensionless), `phi` (radians), `m` (dimensionless) | `rm_elliptic_ellippi_incomplete` |
| `ELLIPTIC.JACOBI_SN_CN_DN_ANY_M` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn_cn_dn_any_m` |
| `ELLIPTIC.JACOBI_SN_ANY_M` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_sn_any_m` |
| `ELLIPTIC.JACOBI_CN_ANY_M` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_cn_any_m` |
| `ELLIPTIC.JACOBI_DN_ANY_M` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_dn_any_m` |
| `ELLIPTIC.JACOBI_ARCSN` | `x` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_arcsn` |
| `ELLIPTIC.JACOBI_ARCCN` | `x` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_arccn` |
| `ELLIPTIC.JACOBI_ARCDN` | `x` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_arcdn` |
| `ELLIPTIC.JACOBI_EPSILON` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_epsilon` |
| `ELLIPTIC.JACOBI_ZETA` | `u` (dimensionless), `m` (dimensionless) | `rm_elliptic_jacobi_zeta` |
| `ELLIPTIC.THETA1_PRIME` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta1_prime` |
| `ELLIPTIC.THETA2_PRIME` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta2_prime` |
| `ELLIPTIC.THETA3_PRIME` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta3_prime` |
| `ELLIPTIC.THETA4_PRIME` | `z` (complex pair; radians), `q` (complex pair; dimensionless) | `rm_elliptic_theta4_prime` |
| `ELLIPTIC.THETA_TAU` | `z` (complex pair; radians), `tau` (complex pair; dimensionless) | `rm_elliptic_theta_tau` |
| `ELLIPTIC.WEIERSTRASS_ZETA` | `z` (complex pair; lattice units), `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_zeta` |
| `ELLIPTIC.WEIERSTRASS_SIGMA` | `z` (complex pair; lattice units), `tau` (complex pair; dimensionless) | `rm_elliptic_weierstrass_sigma` |

For `ELLIPK` and `ELLIPE`, m may be any finite value <= 1; K(1) has a pole.
The ordinary real and complex Jacobi functions use m in [0, 1]; the `ANY_M`
functions support every finite real m. Nome and inverse nome use [0, 1].
Theta with nome q uses q = exp(i pi tau), with modulus <= 0.6; `THETA_TAU`
takes tau directly. See the C interface and Rust function specifications for
the remaining input domains and principal inverse branches.

No worksheet UDF takes an enum. The underlying C error-kind numbers are:

| Number | C enum/macro name | Meaning |
|---|---|---|
| 0 | `RM_ELLIPTIC_OK` | Success |
| 1 | `RM_ELLIPTIC_INVALID_INPUT` | Nonfinite or out-of-domain input |
| 2 | `RM_ELLIPTIC_UNSUPPORTED` | Outside the implemented range |
| 3 | `RM_ELLIPTIC_NO_VALUE` | No finite result |
| 4 | `RM_ELLIPTIC_NO_CONVERGENCE` | Iteration limit |
| 5 | `RM_ELLIPTIC_NULL_POINTER` | Required C pointer missing |
| 6 | `RM_ELLIPTIC_PANIC` | Caught internal panic |
| 7 | `RM_ELLIPTIC_UNKNOWN_ERROR` | Unrecognized core error |

## Errors

Invalid input (kind 1) and no finite value (kind 3) become `#NUM!`, including
`ELLIPTIC.ELLIPK(2)` and the pole at m = 1. All other failing C kinds become
`#VALUE!`, including unsupported theta nomes and convergence failures. An invalid
complex range shape or nonnumeric complex cell also gives `#VALUE!`.
The XLL returns Excel error cells; it does not attach the Office.js hover text.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own minimal declarations for
the public Excel C interface. They describe the public reference layout in our
own text; no Microsoft SDK file is in the tree or fetched by the build.
No SDK code or SDK licence is bundled. The project's declarations and XLL code
use the repository's **MIT OR Apache-2.0** licence, like the C and Rust layers.
The compile-time size checks pin 64-bit pointers, two-byte XCHAR, 32-byte
XLOPER12 and its type field at offset 24. These checks pin the supported layout;
the wine harness supplies the callback and checks registration and calls, rather
than claiming to test the Excel application itself.

## Uncertain numbers

Existing formulas do not change. This section is for a person who measures the inputs and wants a standard deviation (`std_dev`) for the result.

A plain formula and the `_U` formula side by side (the standard deviation of `m` is 0.01):

```text
=ELLIPTIC.ELLIPK(0.5)           | 1.8540746773
=ELLIPTIC.ELLIPK_U(0.5,0.01)    | 1.8540746773  0.00847213085  (empty note)
```

- The same name cannot work, because a cell holds one number. The uncertain function has the suffix `_U`.
- The arguments are the inputs in the order of the plain function, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.
- The result is a row of three cells: value, `std_dev`, note. `JACOBI_SN_CN_DN_U` and `JACOBI_SN_CN_DN_ANY_M_U` give one row for each output. The value has the same bits as the plain result.
- The note cell is empty, or holds the `near_limit` warning as text. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.
- A refused call (a negative, infinite or not-a-number standard deviation, or an input outside its range) shows `#NUM!`. The XLL shows no hover text.
- Inputs count as independent. The functions that take a complex number and `REDUCE_TAU` have no `_U` form (see `docs/uncertainty-scope.md`).

Functions with a `_U` form: `ELLIPTIC.ELLIPK_U`, `ELLIPTIC.ELLIPE_U`, `ELLIPTIC.CARLSON_RF_U`, `ELLIPTIC.CARLSON_RD_U`, `ELLIPTIC.CARLSON_RC_U`, `ELLIPTIC.ELLIPF_U`, `ELLIPTIC.ELLIPE_INCOMPLETE_U`, `ELLIPTIC.CARLSON_RJ_U`, `ELLIPTIC.CARLSON_RG_U`, `ELLIPTIC.ELLIPPI_U`, `ELLIPTIC.ELLIPPI_INCOMPLETE_U`, `ELLIPTIC.JACOBI_SN_CN_DN_U`, `ELLIPTIC.JACOBI_SN_U`, `ELLIPTIC.JACOBI_CN_U`, `ELLIPTIC.JACOBI_DN_U`, `ELLIPTIC.JACOBI_SN_CN_DN_ANY_M_U`, `ELLIPTIC.JACOBI_SN_ANY_M_U`, `ELLIPTIC.JACOBI_CN_ANY_M_U`, `ELLIPTIC.JACOBI_DN_ANY_M_U`, `ELLIPTIC.JACOBI_AM_U`, `ELLIPTIC.JACOBI_ARCSN_U`, `ELLIPTIC.JACOBI_ARCCN_U`, `ELLIPTIC.JACOBI_ARCDN_U`, `ELLIPTIC.JACOBI_EPSILON_U`, `ELLIPTIC.JACOBI_ZETA_U`, `ELLIPTIC.NOME_U`, `ELLIPTIC.PARAMETER_FROM_NOME_U`.

## Functions not offered

- `AUTOMORPHY_FACTOR` is not in this XLL. It needs a `Reduced` value from `REDUCE_TAU`, and an XLL cell cannot hold that struct. Use `REDUCE_TAU` for the matrix and compute `c * tau + d` in your own cells.

## Example

The harness calls three exported UDFs from the complete-integral, Jacobi and
nome modules, plus an invalid-input case. It prints numbers with `%.12g`
(12 significant digits). These formulas also work as worksheet scalar calls;
local Excel settings may require semicolons as argument separators.

<!-- expected output of the XLL harness example -->
```text
ELLIPTIC.ELLIPK(0.5) = 1.8540746773
ELLIPTIC.JACOBI_SN(0.3,0.5) = 0.293412733168
ELLIPTIC.NOME(0.5) = 0.0432139182638
ELLIPTIC.ELLIPK(2) = #NUM!
```

## Curve functions

Curve calls require exact 64-bit integer inputs. Binary64 worksheet number cells
cannot preserve the full C integer domain, and this XLL has no integer text
encoding. The exact discriminant and fraction results also require 128-bit
integers. Use the C API or the Office.js integer interface for those calls.
[Language coverage](language-coverage.md) lists each excluded function.

The three metadata functions above take no arguments. `THETA_Q_MAX` and
`REDUCE_MAX_STEPS` return numbers; `VERSION` returns text.

## Technical notes

### Build

Run from the repository root on a host with mingw-w64, the Rust
`x86_64-pc-windows-gnu` target, wine and the other gate prerequisites:

```sh
nice -n 10 tools/gate.sh
```

The gate uses `cargo build --offline --locked -j 2 --release --target
x86_64-pc-windows-gnu -p ricemath-elliptic-modular-capi`, then links the C XLL
with `x86_64-w64-mingw32-gcc -shared` and that static library. It discovers the
native static link libraries with `cargo rustc -- --print native-static-libs`.
The output is `target/xll/ricemath_ellipticmodular.xll` and the harness is
`target/xll/harness.exe`. There is no signing step or certificate placeholder.

### Lint and tests

The gate's gcc flags are `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion
-Wvla -fanalyzer`, with `-Icapi/include -Iexcel-xll/src`.
It runs clang-tidy with `excel-xll/.clang-tidy`, target
`x86_64-w64-mingw32`, C11 and the MinGW system include directory, then cppcheck
with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11`.

Lint exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` and are counted in
`tools/lint/baseline.txt`. The XLL sources hold none now. The gate compiles the
documentation checks (`excel-xll/tests/docs.c`, declared in `docs.h`) as their
own translation unit of the harness.

The harness checks all 52 registrations once, export presence, lifecycle,
errors and exact C result bits. The gate produces native fixture results via
`fixture_results` and replays every registered f64 fixture row through the XLL;
f32 and unregistered functions are explicitly skipped. No fixture is changed.
The documentation check in `excel-xll/tests/docs.c` checks every registered id
appears once in this table and compares the example with exported UDF results,
printing the first differing document line. A missing guide also fails.

After the gate has built the binaries and fixture results, run the focused check
from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_ellipticmodular.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated wine prefix is `target/xll/wine`; the DLL overrides disable
mscoree and mshtml. To check an edited guide copy, append its path after the
`tests/fixtures` argument. A changed example line must fail and name that line.
The full gate's final line on success is `GATE GREEN`.
