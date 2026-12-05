# Excel add-in

The private Office.js add-in in `excel/` exposes the Rust functions through the
[WebAssembly wrapper](wasm.md). It uses the namespace `ELLIPTIC` and double
precision (`f64`) only. No Excel installation is needed for the Node tests.

## Status

The Office.js chain is complete: custom functions, error mapping, fixture replay,
generated metadata, shared runtime, build, and this checked example. Nothing is
published to AppSource or npm. The native XLL chain follows; this add-in does not
provide an XLL.

## Functions

Enter `=ELLIPTIC.<ID>(arguments)` in a cell. The table lists every ID in
[`functions.json`](../excel/generated/functions.json), in argument order, with
its Rust function. The parameter is `m = k^2`, not the modulus `k`. Every numeric
input must be finite. Arguments and results are dimensionless unless radians or
lattice units are specified. Excel locale settings can require semicolons instead
of the commas used in the examples.

Scalar functions return one cell. Array results spill into one row; leave the
adjacent cells empty. Complex inputs use separate real and imaginary arguments,
never Excel complex strings. Complex outputs occupy two cells: real, imaginary.
The other row layouts are:

- `JACOBI_SN_CN_DN` and `JACOBI_SN_CN_DN_ANY_M`: sn, cn, dn.
- `JACOBI_SN_CN_DN_COMPLEX`: sn.re, sn.im, cn.re, cn.im, dn.re, dn.im.
- `REDUCE_TAU`: tau.re, tau.im, a, b, c, d, eta_root (an integer index 0 to 23).
- `THETA_TAU`: theta1.re, theta1.im, theta2.re, theta2.im, theta3.re,
  theta3.im, theta4.re, theta4.im.

`JACOBI_AM` returns radians. The other results are dimensionless under the
conventions above. Theta functions with nome arguments use `q = exp(i pi tau)`
and the principal nome branch; their supported range is `abs(q) <= 0.6`.
`THETA_TAU` takes tau directly with continuous tau phase. Modular series use
`exp(2 pi i tau)`. The Weierstrass lattice is `Z + Z tau`; sigma is normalized by
`sigma(z) ~ z`. `KLEIN_J` returns j, with j(i) = 1728, not j/1728.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `ELLIPTIC.ELLIPK` | `m`: Dimensionless parameter m = k^2, finite and at most 1 (negative is valid). | `ellipk` |
| `ELLIPTIC.ELLIPE` | `m`: Dimensionless parameter m = k^2, finite and at most 1 (negative is valid). | `ellipe` |
| `ELLIPTIC.CARLSON_RF` | `x`: Finite and nonnegative, dimensionless; at most one of x, y, z is zero.; `y`: Finite and nonnegative, dimensionless.; `z`: Finite and nonnegative, dimensionless. | `carlson_rf` |
| `ELLIPTIC.CARLSON_RD` | `x`: Finite and nonnegative, dimensionless; at most one of x, y is zero.; `y`: Finite and nonnegative, dimensionless.; `z`: Finite and greater than zero, dimensionless. | `carlson_rd` |
| `ELLIPTIC.CARLSON_RC` | `x`: Finite dimensionless argument, nonnegative.; `y`: Finite dimensionless argument, nonzero; negative selects principal value. | `carlson_rc` |
| `ELLIPTIC.ELLIPF` | `phi`: Finite amplitude in radians.; `m`: Dimensionless parameter m = k^2, finite; at most 1. | `ellipf` |
| `ELLIPTIC.ELLIPE_INCOMPLETE` | `phi`: Finite amplitude in radians.; `m`: Dimensionless parameter m = k^2, finite; at most 1. | `ellipe_incomplete` |
| `ELLIPTIC.CARLSON_RJ` | `x`: Finite nonnegative dimensionless argument; at most one of x, y, z is zero.; `y`: Finite nonnegative dimensionless argument.; `z`: Finite nonnegative dimensionless argument.; `p`: Finite dimensionless argument, greater than zero. | `carlson_rj` |
| `ELLIPTIC.CARLSON_RG` | `x`: Finite nonnegative dimensionless argument.; `y`: Finite nonnegative dimensionless argument.; `z`: Finite nonnegative dimensionless argument. | `carlson_rg` |
| `ELLIPTIC.ELLIPPI` | `n`: Finite dimensionless characteristic, less than 1.; `m`: Dimensionless parameter m = k^2, finite; less than 1. | `ellippi` |
| `ELLIPTIC.ELLIPPI_INCOMPLETE` | `n`: Finite dimensionless characteristic, less than 1.; `phi`: Finite amplitude in radians.; `m`: Dimensionless parameter m = k^2, finite; at most 1. | `ellippi_incomplete` |
| `ELLIPTIC.JACOBI_SN_CN_DN` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_sn_cn_dn` |
| `ELLIPTIC.JACOBI_SN` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_sn` |
| `ELLIPTIC.JACOBI_CN` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_cn` |
| `ELLIPTIC.JACOBI_DN` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_dn` |
| `ELLIPTIC.JACOBI_SN_CN_DN_ANY_M` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; any finite value. | `jacobi_sn_cn_dn_any_m` |
| `ELLIPTIC.JACOBI_SN_ANY_M` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; any finite value. | `jacobi_sn_any_m` |
| `ELLIPTIC.JACOBI_CN_ANY_M` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; any finite value. | `jacobi_cn_any_m` |
| `ELLIPTIC.JACOBI_DN_ANY_M` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; any finite value. | `jacobi_dn_any_m` |
| `ELLIPTIC.JACOBI_AM` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_am` |
| `ELLIPTIC.JACOBI_ARCSN` | `x`: Finite dimensionless value in [-1, 1].; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_arcsn` |
| `ELLIPTIC.JACOBI_ARCCN` | `x`: Finite dimensionless value in [-1, 1].; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_arccn` |
| `ELLIPTIC.JACOBI_ARCDN` | `x`: Finite dimensionless value in [sqrt(1 - m), 1].; `m`: Dimensionless parameter m = k^2, finite; (0, 1]. | `jacobi_arcdn` |
| `ELLIPTIC.JACOBI_EPSILON` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_epsilon` |
| `ELLIPTIC.JACOBI_ZETA` | `u`: Finite dimensionless real argument.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_zeta` |
| `ELLIPTIC.JACOBI_SN_CN_DN_COMPLEX` | `zRe`: Finite dimensionless real part of z.; `zIm`: Finite dimensionless imaginary part of z.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_sn_cn_dn_complex` |
| `ELLIPTIC.JACOBI_SN_COMPLEX` | `zRe`: Finite dimensionless real part of z.; `zIm`: Finite dimensionless imaginary part of z.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_sn_complex` |
| `ELLIPTIC.JACOBI_CN_COMPLEX` | `zRe`: Finite dimensionless real part of z.; `zIm`: Finite dimensionless imaginary part of z.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_cn_complex` |
| `ELLIPTIC.JACOBI_DN_COMPLEX` | `zRe`: Finite dimensionless real part of z.; `zIm`: Finite dimensionless imaginary part of z.; `m`: Dimensionless parameter m = k^2, finite; [0, 1]. | `jacobi_dn_complex` |
| `ELLIPTIC.REDUCE_TAU` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `reduce_tau` |
| `ELLIPTIC.DEDEKIND_ETA` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `dedekind_eta` |
| `ELLIPTIC.EISENSTEIN_E2` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `eisenstein_e2` |
| `ELLIPTIC.NOME` | `m`: Finite dimensionless parameter m = k^2, in [0, 1]. | `nome` |
| `ELLIPTIC.PARAMETER_FROM_NOME` | `q`: Finite dimensionless nome q, in [0, 1]. | `parameter_from_nome` |
| `ELLIPTIC.THETA1` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta1` |
| `ELLIPTIC.THETA2` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta2` |
| `ELLIPTIC.THETA3` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta3` |
| `ELLIPTIC.THETA4` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta4` |
| `ELLIPTIC.THETA1_PRIME` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta1_prime` |
| `ELLIPTIC.THETA2_PRIME` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta2_prime` |
| `ELLIPTIC.THETA3_PRIME` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta3_prime` |
| `ELLIPTIC.THETA4_PRIME` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `qRe`: Finite real part of dimensionless q = exp(i pi tau), &#124;q&#124; <= 0.6.; `qIm`: Finite imaginary part of dimensionless q, &#124;q&#124; <= 0.6. | `theta4_prime` |
| `ELLIPTIC.THETA_TAU` | `zRe`: Finite real part of z, radians.; `zIm`: Finite imaginary part of z, radians.; `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `theta_tau` |
| `ELLIPTIC.EISENSTEIN_E4` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `eisenstein_e4` |
| `ELLIPTIC.EISENSTEIN_E6` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `eisenstein_e6` |
| `ELLIPTIC.MODULAR_DISCRIMINANT` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `modular_discriminant` |
| `ELLIPTIC.KLEIN_J` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `klein_j` |
| `ELLIPTIC.WEIERSTRASS_G2` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_g2` |
| `ELLIPTIC.WEIERSTRASS_G3` | `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_g3` |
| `ELLIPTIC.WEIERSTRASS_P` | `zRe`: Finite real part of z, dimensionless lattice units; away from lattice poles.; `zIm`: Finite imaginary part of z, dimensionless lattice units; away from lattice poles.; `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_p` |
| `ELLIPTIC.WEIERSTRASS_P_PRIME` | `zRe`: Finite real part of z, dimensionless lattice units; away from lattice poles.; `zIm`: Finite imaginary part of z, dimensionless lattice units; away from lattice poles.; `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_p_prime` |
| `ELLIPTIC.WEIERSTRASS_ZETA` | `zRe`: Finite real part of z, dimensionless lattice units; away from lattice poles.; `zIm`: Finite imaginary part of z, dimensionless lattice units; away from lattice poles.; `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_zeta` |
| `ELLIPTIC.WEIERSTRASS_SIGMA` | `zRe`: Finite real part of z, dimensionless lattice units.; `zIm`: Finite imaginary part of z, dimensionless lattice units.; `tauRe`: Finite real part of the dimensionless period ratio.; `tauIm`: Finite imaginary part of the dimensionless period ratio, greater than zero. | `weierstrass_sigma` |

The limits above describe accepted domains, not a guarantee that every finite
result can be represented. `ELLIPK(1)` is a pole; `ELLIPE(1)` is 1. Incomplete
integrals can encounter a singular path at endpoint parameters. Poles, overflow,
and unsupported reductions return the errors below. Nome endpoints 0 and 1 are
accepted; inverse nome values at or above 0.9 round to m = 1 in this precision.

## Errors

| Wrapper / core error | Excel cell |
| --- | --- |
| `invalid_input` / `InvalidInput` | `#NUM!` |
| `no_value` / `NoValue` (pole or non-finite result) | `#NUM!` |
| `unsupported` / `Unsupported` | `#VALUE!` |
| `no_convergence` / `NoConvergence` | `#VALUE!` |
| `bad_call` (wrapper ABI error) | `#VALUE!` |

The mapping uses the low-byte kind of the C status, so a named argument keeps
its error kind. Hover over an error cell to see `input <name>: <reason>` when
an input is named, or the reason alone otherwise. For example, `ELLIPK(2)` gives
`#NUM!` with `input m: outside the domain of the function`.
`THETA3(0,0,0.7,0)` gives `#VALUE!` because this valid nome is unsupported.
`#N/A` is in the error-factory type but no current core error maps to it.
Unexpected JavaScript exceptions pass through; they are not mapped core errors.

## How it works

[`excel/src/functions.html`](../excel/src/functions.html) is the shared runtime
page. It loads Office.js and `register.js`. On `Office.onReady`, the registration
module fetches `ricemath_elliptic_modular_wasm.wasm`, calls `load` and `setEngine`,
sets the `CustomFunctions.Error` factory, and associates every function ID.
Each custom function calls the wrapper's `f64` member. The wrapper preserves the
Rust result bits; the Excel layer arranges complex and tuple results into rows.
Spreadsheet display formatting can show fewer digits.

The manifest selects namespace `ELLIPTIC` and points to the page, script, and
[`excel/generated/functions.json`](../excel/generated/functions.json). The JSON
is generated from JSDoc in `excel/src/`; never edit it by hand. Check it with
`node excel/tools/addin.mjs functions-json --check`. After an authorized function
change, `node excel/tools/addin.mjs functions-json` regenerates it. The Rust
`wasm/` crate calls the core crate using its C ABI and shared error details;
there are no JavaScript math imports. The add-in has no runtime npm dependency.

## Build and sideload

Owner steps (not run by the gate): install and trust a local HTTPS certificate,
serve the built directory, and sideload in an Excel host that supports custom
functions and SharedRuntime 1.1. No hosted add-in is provided. All manifest URLs
under `https://localhost:3000` are placeholders for the owner's local HTTPS
server; replace them for an authorized hosted deployment.

From the repository root, with Node 22 or later and the host tools on PATH:

```sh
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm target/wasm/elliptic-modular.wasm
node excel/tools/addin.mjs build target/excel/dist
```

The owner installs `wasm32-unknown-unknown` once with
`rustup target add wasm32-unknown-unknown`. The gate also builds the add-in as an
offline check, but never serves or sideloads it.

1. Serve **the root `target/excel/dist`** over HTTPS on `localhost:3000`, with
   JavaScript and wasm MIME types. Keep its directory layout: the manifest page
   URL is `https://localhost:3000/excel/src/functions.html`, not `/functions.html`.
2. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. The owner checks host support and local
   certificate trust if this upload option is unavailable.
3. Enter `=ELLIPTIC.ELLIPK(0.5)` and try the spilling formulas below after runtime
   initialization. The build includes rewritten JavaScript imports, the wrapper,
   metadata, manifest, page, and wasm module.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
command is a separate owner check, after installing that tool. It is not an
offline gate step and was not run for this document. The local manifest check
validates XML structure, namespace, version, and resource references; it does not
replace the online validation or an actual Excel sideload check.

## Lint and tests

Install host tools outside the repository (owner setup, never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Set `RICEMATH_JS_TOOLS` to use another host tool prefix. The default is
`~/.local/share/ricemath-js-tools`. The add-in uses erasable TypeScript, strict
checking, typed callbacks, and explicit function return types. A necessary lint
exception must have the form
`// eslint-disable-next-line <rule> -- <reason>`; do not disable a whole file.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `functions-json --check`: generated metadata agrees with the JSDoc.
- `tsc -p excel/tsconfig.json --noEmit` and the strict Node-test type check.
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  and `prettier --config excel/package.json --check excel`, plus exception checks.
- `node excel/tools/addin.mjs check-manifest`: local manifest validation.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: every Node
  test, including the checked example, registration, dispatch and fixture replay.
- `node excel/tools/addin.mjs build target/excel/dist`: offline add-in build.

The earlier wasm gate step supplies `target/wasm/elliptic-modular.wasm` and
native `target/wasm/fixture_results.tsv`. The Node step sets
`RICEMATH_ELLIPTIC_MODULAR_WASM` and `RICEMATH_ELLIPTIC_MODULAR_RESULTS` to their
absolute paths. Fixture replay compares every bound f64 result bit and error
with native Rust output; it uses generated reference fixtures without changing
them. The full gate ends with `GATE GREEN` on success.

For the focused documentation checks, after building the wasm module:

```sh
RICEMATH_ELLIPTIC_MODULAR_WASM="$PWD/target/wasm/elliptic-modular.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` runs the example, compares its output line by line with this
page, and compares the embedded source byte for byte. It checks every metadata
ID and the required sections. Mutation checks change each output line in memory
and verify that failure names the document line; missing and extra output also
fail. Each test runs in under a minute, without Excel.

## Example

Run the [source](../excel/examples/example.ts) from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/elliptic-modular.wasm
```

The table shows five formulas from different modules and two error cells, with
hover messages in parentheses. Numbers use 12 significant digits for readable
output; the underlying calls use double precision. Each array occupies adjacent
cells from left to right. This Node example loads the same wasm module and calls
`setEngine`; it does not evaluate formula text or start Excel.

<!-- expected output of excel/examples/example.ts -->
```text
Formula                                | Cells (left to right; error hover message)
=ELLIPTIC.ELLIPK(0.5)                  | 1.85407467730
=ELLIPTIC.NOME(0.5)                    | 0.0432139182638
=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)     | 0.293412733168  0.955985861828  0.978240504174
=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)       | 1.17854643132  0.0465511946764
=ELLIPTIC.DEDEKIND_ETA(0,1)            | 0.768225422326  0.00000000000
=ELLIPTIC.ELLIPK(2)                    | #NUM! (input m: outside the domain of the function)
=ELLIPTIC.THETA3(0,0,0.7,0)            | #VALUE! (input q: modulus exceeds THETA_Q_MAX)
```

The complete source follows:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/elliptic-modular.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { dedekind_eta, ellipk, jacobi_sn_cn_dn, nome, theta3 } from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));
setErrorFactory((code, message): Error => {
  const error = new Error(message);
  error.name = code;
  return error;
});

function cell(fn: () => number | number[][]): string {
  try {
    const result = fn();
    if (typeof result === "number") return result.toPrecision(12);
    return result
      .map((row: number[]): string =>
        row.map((value: number): string => value.toPrecision(12)).join("  "),
      )
      .join("; ");
  } catch (error) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    return `${error.name} (${error.message})`;
  }
}

const rows: readonly [string, () => number | number[][]][] = [
  ["=ELLIPTIC.ELLIPK(0.5)", (): number => ellipk(0.5)],
  ["=ELLIPTIC.NOME(0.5)", (): number => nome(0.5)],
  ["=ELLIPTIC.JACOBI_SN_CN_DN(0.3,0.5)", (): number[][] => jacobi_sn_cn_dn(0.3, 0.5)],
  ["=ELLIPTIC.THETA3(0.3,-0.2,0.1,0)", (): number[][] => theta3(0.3, -0.2, 0.1, 0)],
  ["=ELLIPTIC.DEDEKIND_ETA(0,1)", (): number[][] => dedekind_eta(0, 1)],
  ["=ELLIPTIC.ELLIPK(2)", (): number => ellipk(2)],
  ["=ELLIPTIC.THETA3(0,0,0.7,0)", (): number[][] => theta3(0, 0, 0.7, 0)],
];
console.log(`${"Formula".padEnd(38)} | Cells (left to right; error hover message)`);
for (const [formula, fn] of rows) console.log(`${formula.padEnd(38)} | ${cell(fn)}`);
```
