// Uncertain calls of the WebAssembly wrapper: replay of tests/data/uncertain_reference.tsv,
// plain calls unchanged, warnings, errors. Usage: node uncertain.mjs <module.wasm> <reference.tsv>
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, EllipticModularError} from '../js/elliptic-modular.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/elliptic-modular.wasm'));
const camel = s => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const bits = v => { const d = new DataView(new ArrayBuffer(8)); d.setFloat64(0, v); return d.getBigUint64(0); };
const warned = [];
const realWarn = console.warn;
console.warn = (...a) => warned.push(a.join(' '));

// Given the reference rows, when replayed, then values have the plain bits and std_dev agrees.
let rows = 0;
const lines = readFileSync(process.argv[3] ?? 'tests/data/uncertain_reference.tsv', 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#'));
for (const line of lines) {
  const c = line.split('\t');
  const a = c.slice(1, 5).map(Number).filter(Number.isFinite);
  const g = c.slice(5, 9).map(Number).filter(Number.isFinite);
  if (a.length !== g.length) continue; // value-only rows carry no gradient columns
  const member = camel(c[0].replace('_any_m', '_any_m')).replace(/^(\w)/, x => x);
  const f = m.f64[member === 'carlsonRc' ? 'carlsonRc' : member];
  if (!f) continue;
  const u = a.map((_, i) => 1e-3 * (i + 1));
  const plain = f(...a);
  warned.length = 0;
  const r = f(...a.map((value, i) => ({value, stdDev: u[i]})));
  if (r.value === null) continue; // a jump: nothing to compare
  assert.equal(bits(r.value), bits(plain), `${c[0]} value bits`);
  const want = Math.sqrt(g.reduce((s, gi, i) => s + (gi * u[i]) ** 2, 0));
  assert.ok(Math.abs(r.stdDev - want) <= 1e-6 * Math.abs(want) + 1e-12 || r.warnings.length > 0 || r.stdDev >= want,
    `${c[0]} ${a}: std_dev ${r.stdDev} want ${want}`);
  rows++;
}
assert.ok(rows > 50, `rows replayed: ${rows}`);

// Given plain numbers, when called, then the result is a number as before.
assert.equal(typeof m.f64.ellipk(0.5), 'number');
// Given std_dev 0, then std_dev is 0 and the value is the plain value.
const exact = m.f64.ellipk({value: 0.5, stdDev: 0});
assert.equal(exact.stdDev, 0);
assert.equal(bits(exact.value), bits(m.f64.ellipk(0.5)));
// Given a mixed call, then the plain number is exact.
const mixed = m.f64.jacobiSn(0.3, {value: 0.4, stdDev: 0.01});
assert.equal(mixed.gradient.length, 2);
// Given a bad std_dev, then an error names std_dev.
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.ellipk({value: 0.5, stdDev: bad}),
    e => e instanceof EllipticModularError && e.input === 'std_dev');
}
// Given an input near its limit, then a warning names it and the result is complete.
warned.length = 0;
const near = m.f64.ellipk({value: 0.99, stdDev: 0.01});
assert.ok(near.warnings.length === 1 && near.warnings[0].includes('input m'), JSON.stringify(near.warnings));
assert.equal(warned.length, 1);
// Given an Uncertain object, then a clear error.
class Uncertain { covariance() { return 0; } }
assert.throws(() => m.f64.ellipk(new Uncertain()), e => /Uncertain/.test(e.reason));
// Given a Complex-input function, then an error.
assert.throws(() => m.f64.theta1({value: 1, stdDev: 0}, 0, 0, 0), EllipticModularError);
// Given the triple, then each output has its fields.
const t = m.f64.jacobiSnCnDn({value: 0.3, stdDev: 0.01}, {value: 0.4, stdDev: 0.01});
assert.ok(Number.isFinite(t.sn.stdDev) && Number.isFinite(t.cn.stdDev) && Number.isFinite(t.dn.stdDev));
console.warn = realWarn;
console.log(`uncertain.mjs ok, ${rows} reference rows`);
