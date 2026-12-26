// Given the reference file tests/data/curve.tsv (read in place), when each curve function of the
// WebAssembly module runs through the JavaScript package, then it matches the file with the
// tolerances of go/curve_test.go, and each function refuses an invalid input.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as wrapper from '../js/elliptic-modular.js';

const wasm = process.argv[2] ?? process.env.RICEMATH_ELLIPTIC_MODULAR_WASM ?? 'target/wasm/elliptic-modular.wasm';
const m = await wrapper.load(readFileSync(wasm));
const f = m.f64;
const rows = {};
for (const line of readFileSync(new URL('../../tests/data/curve.tsv', import.meta.url), 'utf8').split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const cells = line.split('\t');
  (rows[cells[0]] ??= []).push(cells);
}
const big = (s) => BigInt(s);
const pt = (x, y) => ({x: big(x), y: big(y)});
const near = (got, want, tol, row) => assert.ok(Math.abs(got - want) <= tol, `${row}: ${got}`);

for (const r of rows.curve) {
  assert.equal(f.curveDiscriminant(big(r[1]), big(r[2])), big(r[3]), r.join(' '));
  const j = f.curveJInvariantFraction(big(r[1]), big(r[2]));
  assert.deepEqual([j.num, j.den], [big(r[4]), big(r[5])], r.join(' '));
}
near(f.curveJInvariant(-16, 16), 110592 / 37, 1e-9, 'j');

assert.ok(rows.count.length >= 2000);
for (const r of rows.count) {
  const [a, b, p, want] = [big(r[1]), big(r[2]), big(r[3]), big(r[4])];
  assert.equal(f.curvePointCount(a, b, p), want, r.join(' '));
  if (p <= 2000n) assert.equal(f.curvePointCountLegendre(a, b, p), want, r.join(' '));
  if (p >= 101n) assert.equal(f.curvePointCountBsgs(a, b, p), want, r.join(' '));
}

for (const r of rows.trace) {
  const [a, b] = r[1] === '37a1' ? [-16n, 16n] : [-13392n, -1080432n];
  const p = big(r[2]);
  assert.equal(f.frobeniusTrace(p, f.curvePointCount(a, b, p)), big(r[3]), r.join(' '));
}

for (const r of rows.big) {
  const [a, b, p] = [big(r[1]), big(r[2]), big(r[3])];
  const n = f.curvePointCount(a, b, p);
  for (let i = 4; i + 1 < r.length; i += 2) {
    const q = pt(r[i], r[i + 1]);
    assert.ok(f.curveIsOnCurve(a, b, p, q), r.slice(0, 4).join(' '));
    assert.ok(f.curveScalarMul(a, b, p, q, n).infinity);
    assert.ok(!f.curveScalarMul(a, b, p, q, n + 1n).infinity);
  }
}
for (const r of rows.mul) {
  const [a, b, p] = [big(r[1]), big(r[2]), big(r[3])];
  const q = pt(r[4], r[5]);
  const got = f.curveScalarMul(a, b, p, q, big(r[6]));
  if (r[7] === 'inf') assert.ok(got.infinity, r.join(' '));
  else assert.deepEqual([got.infinity, got.x, got.y], [false, big(r[7]), big(r[8])], r.join(' '));
  assert.ok(f.curveIsOnCurve(a, b, p, got));
  assert.ok(f.curveAdd(a, b, p, got, f.curveNeg(a, b, p, got)).infinity);
  assert.deepEqual(f.curveDouble(a, b, p, q), f.curveAdd(a, b, p, q, q));
}

for (const r of rows.angle) near(f.satoTateAngle(big(r[1]), big(r[2])), Number(r[3]), 4e-16 * 3.2, r.join(' '));
for (const r of rows.euler) {
  const want = Number(r[5]);
  near(f.eulerFactor(big(r[1]), big(r[2]), r[3] === '1', Number(r[4])), want, 1e-14 * Math.abs(want), r.join(' '));
}
const want = rows.coef11a1.map((r) => big(r[2]));
const bad = want.map((_, i) => i === 10);
assert.deepEqual(f.lCoefficients(want, bad), want);
for (const r of rows.lseries) {
  const s = Number(r[1]), w = Number(r[3]);
  const v = f.lSeries(want, s);
  near(v.value, w, 1e-15 * Math.max(Math.abs(w), 1) * 4, r.join(' '));
  assert.equal(v.tailBound === Infinity, s <= 11 / 6, r.join(' '));
}
const [lv] = rows.lvalue11a1;
const l1 = f.lValueAt1(want, big(lv[1]), Number(lv[2]));
near(l1.value, Number(lv[4]), 1e-15, 'L(E,1)');
assert.ok(l1.tailBound < 1e-15);

// Digits above 2^53 are kept both ways.
assert.equal(f.curvePointCountWorkLen(4611686018427387847n) > 0, true);
assert.ok(f.curveIsPrime(4611686018427387847n));
assert.ok(!f.curveIsPrime(1n << 61n));

// One invalid input for each function.
const invalid = (fn, kind = 'invalid_input') => assert.throws(fn, (e) => e instanceof wrapper.EllipticModularError && e.code === kind, String(fn));
const O = {infinity: true};
invalid(() => f.curveDiscriminant(0n, 0n));
invalid(() => f.curveJInvariant(0n, 0n));
invalid(() => f.curveJInvariantFraction(0n, 0n));
for (const p of [3n, 1n << 62n, 15n, 37n]) {
  invalid(() => f.curveIsOnCurve(-16n, 16n, p, O));
}
invalid(() => f.curveNeg(-16n, 16n, 15n, O));
invalid(() => f.curveAdd(-16n, 16n, 15n, O, O));
invalid(() => f.curveDouble(-16n, 16n, 15n, O));
invalid(() => f.curveScalarMul(-16n, 16n, 15n, O, 2n));
invalid(() => f.curvePointCount(-16n, 16n, 15n));
invalid(() => f.curvePointCountLegendre(-16n, 16n, 15n));
invalid(() => f.curvePointCountBsgs(-16n, 16n, 15n));
invalid(() => f.frobeniusTrace(5n, 100n));
invalid(() => f.satoTateAngle(5n, 5n));
invalid(() => f.eulerFactor(9n, 5n, true, 1));
invalid(() => f.lCoefficients([1n, 2n], [false]));
invalid(() => f.lSeries([1n], 1.5));
invalid(() => f.lValueAt1([1n], 11n, 2));
invalid(() => f.curvePointCountWorkLen(1n << 64n));
invalid(() => f.curveIsPrime(-1n));
// A number with more than 15 digits is refused: use a BigInt. The f32 form has no curve function.
invalid(() => f.curvePointCount(-16, 16, 1e20));
assert.throws(() => m.f32.curveIsPrime(7n), (e) => e.code === 'bad_call');
console.log(`curve check: ${Object.keys(rows).length} row kinds, ${rows.count.length} counts`);
