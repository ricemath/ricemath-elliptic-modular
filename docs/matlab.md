# MATLAB and Octave

## Status

Not published. These functions call the Rust C library through one stateless MEX
gateway. No File Exchange upload or public Octave package is available. The local
binary package targets Octave 8 or newer and the platform that built its MEX file.
The package version matches `Cargo.toml` (currently 0.1.0).

## Build with Octave

Run these commands from the checkout root. Install Rust, Python 3, Octave 8 or newer,
and the Octave development tools (`mkoctfile`) first. Python generates metadata;
it is not a runtime dependency. The gate uses these build commands on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ellipticmodular_mex.mex
```

For use directly from the checkout:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.ellipticmodular.ellipk(0.5)
```

To build and install a local binary package:

```matlab
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-ellipticmodular');
ricemath.ellipticmodular.ellipk(0.5)
```

`build_pkg` writes `ricemath-ellipticmodular-<version>.tar.gz` under `out_dir`,
which must be outside the checkout. Its staging directory is removed by
`onCleanup`, including on failure. It copies the dispatcher, generated namespace,
MEX binary, gateway sources under `doc/src`, DESCRIPTION and both licences. COPYING
contains the MIT licence; LICENSE-APACHE provides the alternative licence. INDEX
is written from `tools/matlab/gen_mex.py --list`. Installation needs neither Rust
nor Python. The binary is specific to the Octave ABI and host platform.
Use `pkg unload ricemath-ellipticmodular` and
`pkg uninstall -local ricemath-ellipticmodular` to remove the local installation.

## Build with MATLAB

Build the C archive as above. On Linux, run this command in MATLAB from the root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_elliptic_modular_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_ellipticmodular_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Create `target/matlab` first. Other platforms need their native C archive and
linker options. MATLAB is not run by the gate: no MATLAB licence is available.
MATLAB `checkcode` is an owner step (D54); no MATLAB validation result is claimed.
The Octave tarball is for Octave; use the checkout paths in MATLAB.

## API

All calls use `ricemath.ellipticmodular.<function>`. The table gives every public
wrapper. In the C column, `rm_elliptic_` is the export prefix; every numerical
export also has an `_f32` variant. Inputs are dense real `double` arrays by
default. Any `single` input or floating struct field selects f32 for the entire
call; floating outputs then have type `single`. Use a consistent precision to
avoid conversion. Integer reduction fields retain `int64` and `uint8`.

Complex inputs and outputs are scalar structs with real array fields `re, im`,
not MATLAB native complex arrays. A Jacobi tuple has fields `sn, cn, dn`;
complex tuples contain complex structs in those fields. A reduced result has
`tau` (complex struct), `a, b, c, d` (`int64` arrays) and `eta_root` (`uint8`).
`theta_tau` returns complex fields `theta1, theta2, theta3, theta4`.
Inputs and struct fields broadcast singleton dimensions; incompatible shapes
throw. Outputs have the broadcast shape, including empty dimensions.
All quantities are dimensionless; `phi` and theta arguments use radians.
The elliptic parameter is `m = k^2`. See [C API](c-api.md) for domains and conventions.

| C export (double) | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| `rm_elliptic_automorphy_factor` | `ricemath.ellipticmodular.automorphy_factor(r, tau)` | `r` reduced struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_carlson_rc` | `ricemath.ellipticmodular.carlson_rc(x, y)` | `x` real array, `y` real array | Real array |
| `rm_elliptic_carlson_rd` | `ricemath.ellipticmodular.carlson_rd(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rf` | `ricemath.ellipticmodular.carlson_rf(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rg` | `ricemath.ellipticmodular.carlson_rg(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rj` | `ricemath.ellipticmodular.carlson_rj(x, y, z, p)` | `x` real array, `y` real array, `z` complex struct, `p` real array | Real array |
| `rm_elliptic_dedekind_eta` | `ricemath.ellipticmodular.dedekind_eta(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e2` | `ricemath.ellipticmodular.eisenstein_e2(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e4` | `ricemath.ellipticmodular.eisenstein_e4(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e6` | `ricemath.ellipticmodular.eisenstein_e6(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_ellipe` | `ricemath.ellipticmodular.ellipe(m)` | `m` real array | Real array |
| `rm_elliptic_ellipe_incomplete` | `ricemath.ellipticmodular.ellipe_incomplete(phi, m)` | `phi` real array, `m` real array | Real array |
| `rm_elliptic_ellipf` | `ricemath.ellipticmodular.ellipf(phi, m)` | `phi` real array, `m` real array | Real array |
| `rm_elliptic_ellipk` | `ricemath.ellipticmodular.ellipk(m)` | `m` real array | Real array |
| `rm_elliptic_ellippi` | `ricemath.ellipticmodular.ellippi(n, m)` | `n` real array, `m` real array | Real array |
| `rm_elliptic_ellippi_incomplete` | `ricemath.ellipticmodular.ellippi_incomplete(n, phi, m)` | `n` real array, `phi` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_am` | `ricemath.ellipticmodular.jacobi_am(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arccn` | `ricemath.ellipticmodular.jacobi_arccn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arcdn` | `ricemath.ellipticmodular.jacobi_arcdn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arcsn` | `ricemath.ellipticmodular.jacobi_arcsn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn` | `ricemath.ellipticmodular.jacobi_cn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn_any_m` | `ricemath.ellipticmodular.jacobi_cn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn_complex` | `ricemath.ellipticmodular.jacobi_cn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_dn` | `ricemath.ellipticmodular.jacobi_dn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_dn_any_m` | `ricemath.ellipticmodular.jacobi_dn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_dn_complex` | `ricemath.ellipticmodular.jacobi_dn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_epsilon` | `ricemath.ellipticmodular.jacobi_epsilon(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn` | `ricemath.ellipticmodular.jacobi_sn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn_any_m` | `ricemath.ellipticmodular.jacobi_sn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn_cn_dn` | `ricemath.ellipticmodular.jacobi_sn_cn_dn(u, m)` | `u` real array, `m` real array | `sn, cn, dn` |
| `rm_elliptic_jacobi_sn_cn_dn_any_m` | `ricemath.ellipticmodular.jacobi_sn_cn_dn_any_m(u, m)` | `u` real array, `m` real array | `sn, cn, dn` |
| `rm_elliptic_jacobi_sn_cn_dn_complex` | `ricemath.ellipticmodular.jacobi_sn_cn_dn_complex(z, m)` | `z` complex struct, `m` real array | `sn, cn, dn` each with `re, im` |
| `rm_elliptic_jacobi_sn_complex` | `ricemath.ellipticmodular.jacobi_sn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_zeta` | `ricemath.ellipticmodular.jacobi_zeta(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_klein_j` | `ricemath.ellipticmodular.klein_j(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_modular_discriminant` | `ricemath.ellipticmodular.modular_discriminant(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_nome` | `ricemath.ellipticmodular.nome(m)` | `m` real array | Real array |
| `rm_elliptic_parameter_from_nome` | `ricemath.ellipticmodular.parameter_from_nome(q)` | `q` real array | Real array |
| `rm_elliptic_reduce_tau` | `ricemath.ellipticmodular.reduce_tau(tau)` | `tau` complex struct | `tau.re, tau.im, a, b, c, d, eta_root` |
| `rm_elliptic_theta1` | `ricemath.ellipticmodular.theta1(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta1_prime` | `ricemath.ellipticmodular.theta1_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta2` | `ricemath.ellipticmodular.theta2(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta2_prime` | `ricemath.ellipticmodular.theta2_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta3` | `ricemath.ellipticmodular.theta3(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta3_prime` | `ricemath.ellipticmodular.theta3_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta4` | `ricemath.ellipticmodular.theta4(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta4_prime` | `ricemath.ellipticmodular.theta4_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta_tau` | `ricemath.ellipticmodular.theta_tau(z, tau)` | `z` complex struct, `tau` complex struct | `theta1, theta2, theta3, theta4`, each with `re, im` |
| `rm_elliptic_version` | `ricemath.ellipticmodular.version()` | None | Version character vector |
| `rm_elliptic_weierstrass_g2` | `ricemath.ellipticmodular.weierstrass_g2(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_g3` | `ricemath.ellipticmodular.weierstrass_g3(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_p` | `ricemath.ellipticmodular.weierstrass_p(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_p_prime` | `ricemath.ellipticmodular.weierstrass_p_prime(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_sigma` | `ricemath.ellipticmodular.weierstrass_sigma(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_zeta` | `ricemath.ellipticmodular.weierstrass_zeta(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |

`version()` maps to the C string export and has no precision variant.
C helpers `rm_elliptic_error_kind`, `rm_elliptic_error_kind_name`,
`rm_elliptic_theta_q_max` and `rm_elliptic_reduce_max_steps` have no public wrappers.
The gateway uses the error helpers internally; its `functions` command is
introspection, not a numerical wrapper.

The one-output public form is `r = ricemath.ellipticmodular.ellipk(m)`.
On a C status it throws `ricemath:ellipticmodular:<kind_name>` with the core
field, reason and full numeric code in its message. Kind names include
`invalid_input`, `unsupported`, `no_value`, `no_convergence`, `null_pointer`,
`panic` and `unknown_error`. A C error rejects the entire array call.

The two-output form uses the dispatcher:
`[r, err] = ricemath_ellipticmodular_call('ellipk', m)`.
On success `err = []`; on a C status `r = []` and `err` has fields
`status, kind_name, message, field, reason`. The generated namespace wrappers
accept one output only. Shape, type, unknown-name and argument-count errors
still throw in either form, with identifier `ricemath:ellipticmodular:invalid_input`.
The dispatcher returns no partial result on error and stores no last-error state.

## Bits

The gateway calls the C library element by element, with the Rust result bits
in the selected precision. It performs no numerical approximation itself.
All core transcendental math uses `libm`. The gate compares every C-exported
fixture-result row in f64 and f32 with the native Rust result stream: floating
bits, status codes and detail fields. Printed decimal output is only an example,
not an accuracy bound. The fixture tolerances and [validation report](validation-report.json)
describe numerical accuracy.

## Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. MATLAB steps:

- `python3 -I tools/matlab/gen_mex.py --check` checks generated files against the header.
- `mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` check hand-written
  and generated MATLAB files with miss_hit.
- GCC warnings and analysis, clang-tidy and cppcheck lint the C MEX gateway.
- `mkoctfile --mex` builds the gateway; `matlab/tests/run_tests.m` discovers every
  `test_*.m` and runs its Octave `%!test` blocks. Native Rust fixture results supply
  the replay bits and codes through `RICEMATH_ELLIPTIC_MODULAR_RESULTS`.
- `test_docs.m` checks this script and output, reports a changed output line number,
  and checks every `--list` name. `test_pkg.m` builds and installs under temporary
  prefixes in a separate Octave process, loads the installed namespace, calls it,
  uninstalls it and removes the folders through `onCleanup`. The checkout is not
  a package build destination. Tests take less than one minute.

A justified exception uses `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`. Generated files are never
edited by hand. Regenerate them with the generator when the C header changes.

## Example

Run `matlab/examples/example.m` after adding the checkout paths or loading the
installed package. The following script and its output are checked together:

```matlab
% Typical calls through the MATLAB/Octave C-library binding.
% Copyright (c) 2026 Kevin J. Rice
fprintf('ellipk: %.12g\n', ricemath.ellipticmodular.ellipk(0.5));
fprintf('nome: %.12g\n', ricemath.ellipticmodular.nome(0.5));
values = ricemath.ellipticmodular.jacobi_sn_cn_dn(0.3, 0.5);
fprintf('jacobi_sn_cn_dn: %.12g %.12g %.12g\n', values.sn, values.cn, values.dn);
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0);
value = ricemath.ellipticmodular.theta3(z, q);
fprintf('theta3: %.12g %.12g\n', value.re, value.im);
value = ricemath.ellipticmodular.klein_j(struct('re', 0, 'im', 1));
fprintf('klein_j: %.12g %.12g\n', value.re, value.im);
[result, err] = ricemath_ellipticmodular_call('ellipk', 1);
assert(isempty(result));
fprintf('ellipk error: %.12g %s\n', err.status, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
ellipk: 1.8540746773
nome: 0.0432139182638
jacobi_sn_cn_dn: 0.293412733168 0.955985861828 0.978240504174
theta3: 1.18805937891 -0.0157397187946
klein_j: 1728 0
ellipk error: 3 no_value
```
