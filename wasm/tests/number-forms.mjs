import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, EllipticModularError} from '../js/elliptic-modular.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/elliptic-modular.wasm'));
assert.equal(typeof m.f64.ellipkRatio, 'function');
assert.throws(() => m.f64.ellipkRatio(9007199254740993n), EllipticModularError);
console.log('number forms: boundary checks passed');
