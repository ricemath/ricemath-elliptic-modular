import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, EllipticModularError} from '../js/elliptic-modular.js';

const module = await WebAssembly.compile(readFileSync(process.argv[3] ?? 'target/wasm/elliptic-modular.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module has no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const encode = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const decode = text => {
  assert.match(text, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${text}`), true);
  return view.getFloat64(0, true);
};
const list = text => text === '-' ? [] : text.split(',').map(decode);
let count = 0, end = false, differences = 0;
const seen = new Set();
for (const line of readFileSync(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n')) {
  assert.equal(end, false, 'END must be last');
  if (line.startsWith('END ')) {
    assert.match(line, /^END [0-9]+$/);
    assert.equal(Number(line.slice(4)), count, 'END count');
    end = true;
    continue;
  }
  const [tag, kind, number, name, input, output, status, field, extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.ok(kind === 'f32' || kind === 'f64');
  assert.equal(extra, undefined);
  assert.match(number, /^(0|[1-9][0-9]*)$/);
  const fn = m.functionNames[Number(number)];
  assert.ok(fn, 'known function number');
  assert.match(status, /^(0|[1-9][0-9]*)$/);
  const resultBits = output === '-' ? [] : output.split(',');
  for (const bits of resultBits) assert.match(bits, /^[0-9a-f]{16}$/);
  const expected = [Number(status), resultBits, field];
  let actual;
  try {
    actual = [0, m[kind].call(fn, list(input)).map(encode), '-'];
  } catch (e) {
    if (!(e instanceof EllipticModularError)) throw e;
    actual = [e.status, [], e.input || '-'];
  }
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    if (differences++ < 20) console.error(`${kind} ${number} ${name}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
  }
  seen.add(`${kind}:${number}`);
  count++;
}
assert.equal(end, true, 'missing END');
for (const kind of ['f64', 'f32']) {
  for (const [i, name] of m.functionNames.entries()) {
    // Reserved function 27 has no mathematical fixture and must reject calls.
    if (name === 'automorphy_factor') {
      assert.throws(() => m[kind].call(name, []), e => e instanceof EllipticModularError && e.status === 100);
    } else if (i >= 54) {
      // Curve functions (54 on) have no fixture here: wasm/tests/curve.mjs replays tests/data/curve.tsv.
      // They have a double form only; the single form answers bad_call.
      if (kind === 'f32') assert.throws(() => m.f32.call(name, []), e => e instanceof EllipticModularError && e.status === 100);
    } else assert.ok(seen.has(`${kind}:${i}`), `missing ${kind} function ${i}: ${name}`);
  }
  const p = m[kind];
  assert.deepEqual([p.ellipk(0.5)].map(encode), p.call('ellipk', [0.5]).map(encode));
  const z = p.theta3(0.2, 0.1, 0.3, 0);
  assert.deepEqual([z.re, z.im].map(encode), p.call('theta3', [0.2, 0.1, 0.3, 0]).map(encode));
  const r = p.reduceTau(1.2, 0.4);
  assert.deepEqual([r.tau.re, r.tau.im, r.a, r.b, r.c, r.d, r.eta_root].map(encode), p.call('reduce_tau', [1.2, 0.4]).map(encode));
}
// D5.4: the STATUS map covers kinds 5 to 7 and an error built from them keeps its status.
{
  const {STATUS} = await import('../js/elliptic-modular.js');
  assert.equal(STATUS.NULL_POINTER, 5);
  assert.equal(STATUS.PANIC, 6);
  assert.equal(STATUS.UNKNOWN_ERROR, 7);
  assert.equal(STATUS.BAD_CALL, 100);
  for (const [status, code] of [[5, 'null_pointer'], [6, 'panic'], [7, 'unknown_error']]) {
    const e = new EllipticModularError(status, code, 'x', 'why');
    assert.equal(e.status, status);
    assert.ok(e instanceof Error);
  }
}
// D5.12: one fresh input, not in any fixture, gives the same bits by call and by name.
for (const kind of ['f64', 'f32']) {
  const p = m[kind];
  assert.deepEqual([p.ellipk(0.123456789)].map(encode), p.call('ellipk', [0.123456789]).map(encode));
}
assert.equal(differences, 0,`${differences} fixture differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
