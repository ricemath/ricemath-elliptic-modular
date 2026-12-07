# @ricemath/elliptic-modular

Elliptic integrals, Jacobi elliptic functions, theta functions and modular forms for JavaScript. The
package holds a WebAssembly module (`elliptic-modular.wasm`, built from the Rust crate
`ricemath-elliptic-modular`) and a plain wrapper that computes nothing itself.

## Install

```sh
npm install @ricemath/elliptic-modular
```

Node 22 or later.

## Example (Node)

```js
import {load, EllipticModularError} from "@ricemath/elliptic-modular";

// load() with no argument reads the elliptic-modular.wasm file of the package.
const m = await load();
console.log("K(0.5) =", m.f64.ellipk(0.5));
try {
  m.f64.ellipk(2);
} catch (error) {
  if (error instanceof EllipticModularError) console.log(error.code, error.reason);
}
```

`load(bytes)` also accepts the module bytes (an `ArrayBuffer` or a typed array) or a compiled
`WebAssembly.Module`. In a browser, `load()` fetches the .wasm file next to `elliptic-modular.js`.

Full documentation: [docs/wasm.md](https://github.com/ricemath/ricemath-elliptic-modular-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
