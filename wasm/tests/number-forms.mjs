import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {load, EllipticModularError} from '../js/elliptic-modular.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/elliptic-modular.wasm'));
const readme = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/elliptic-modular.d.ts', import.meta.url), 'utf8');
const table = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8').trimEnd().split('\n');
const columns = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const rounded = value => {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value)) return value.map(rounded);
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, rounded(v)]));
  return value;
};
const invalid = fn => assert.throws(fn, e => e instanceof EllipticModularError && (e.status & 255) === 1);

function example(row, member) {
  let text = row.example;
  if (!text) {
    const start = readme.indexOf(`\n### \`${member}\``);
    assert.ok(start >= 0, `${row.function}: no example`);
    const block = readme.slice(start).match(/```js\n([\s\S]*?)```/)[1];
    const match = block.match(new RegExp(`m.f64.${member}\\(([^\\n)]*)\\)`));
    assert.ok(match, `${member}: no readable example`);
    text = match[1];
  }
  const args = JSON.parse(`[${text.replace(/Complex::new\(([^)]*)\)/g, '$1').replace(/_f64|_f32|&/g, '')}]`);
  if (member === 'eulerFactor' || member === 'satoTateAngle') {
    args[0] = BigInt(args[0]); args[1] = BigInt(args[1]);
  }
  if (member === 'lSeries') args[0] = args[0].map(BigInt);
  return args;
}

function realPositions(member) {
  const signature = types.match(new RegExp(`^  ${member}\\(([^\\n]*)\\):`, 'm'))[1];
  const positions = signature.split(', ').flatMap((p, i) => p.endsWith(': number') ? [i] : []);
  return member.endsWith('Complex') ? [positions.at(-1)] : positions;
}

function asRatio(value) {
  // Examples in the table have at most two decimal places, so this is exact decimal parsing.
  const text = String(value), parts = text.split('.');
  const den = 10n ** BigInt(parts[1]?.length ?? 0);
  const num = BigInt(parts.join(''));
  return den === 1n ? num : {num, den};
}

test('Given a listed form, When coverage runs, Then it exists with a tested example or a page reason', () => {
  let checked = 0, absent = 0;
  for (const row of rows) {
    const member = camel(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (typeof m.f64[member] !== 'function') {
        if (row[column] !== '-') {
          assert.ok(readme.includes(`\`${row.function}\``), `${row.function}${suffix}: missing page reason`);
          absent++;
        }
        continue;
      }
      if (row[column] === '-') {
        assert.equal(m.f64[member + suffix], undefined, member + suffix);
        continue;
      }
      const args = example(row, member), reals = realPositions(member);
      for (const precision of [m.f64, m.f32]) {
        assert.equal(typeof precision[member + suffix], 'function', member + suffix);
        if (suffix === 'F32') {
          const inputs = args.map((v, i) => reals.includes(i) ? Math.fround(v) : v);
          const expected = rounded((row.f32 === 'native' ? m.f32 : m.f64)[member](...inputs));
          assert.deepEqual(precision[member + suffix](...args), expected, member + suffix);
        } else if (suffix === 'Ratio') {
          const inputs = args.map((v, i) => reals.includes(i) ? asRatio(v) : v);
          assert.deepEqual(precision[member + suffix](...inputs), m.f64[member](...args), member + suffix);
          // Every real parameter validates independently before the underlying call.
          for (const i of reals) {
            for (const bad of [9007199254740993n, -(2n ** 63n) - 1n, 2n ** 63n,
              {num: 1n, den: 0n}, {num: 1n, den: 2n ** 63n}, {num: 1, den: 2n}]) {
              const badArgs = [...inputs]; badArgs[i] = bad;
              invalid(() => precision[member + suffix](...badArgs));
            }
          }
        } else {
          const inputs = args.map((v, i) => reals.includes(i) ? BigInt(Math.trunc(v)) : v);
          const plain = inputs.map((v, i) => reals.includes(i) ? Number(v) : v);
          // A table example can leave the domain when truncated: compare the errors too.
          let expected;
          try { expected = {value: m.f64[member](...plain)}; }
          catch (error) { expected = {error}; }
          if ('error' in expected) {
            assert.throws(() => precision[member + suffix](...inputs), e => e.status === expected.error.status);
          } else assert.deepEqual(precision[member + suffix](...inputs), expected.value, member + suffix);
          for (const i of reals) {
            const bad = [...inputs]; bad[i] = 9007199254740993n;
            invalid(() => precision[member + suffix](...bad));
          }
        }
      }
      checked++;
    }
  }
  assert.ok(checked > 110, `only ${checked} forms checked`);
  assert.ok(absent > 10, 'unbound table entries must have page reasons');
});

test('Given rounded ratio inputs, When converted, Then integer bounds and one rounding are preserved', () => {
  const f = m.f64.carlsonRcRatio;
  const exact = 2n ** 53n;
  assert.equal(f(exact, exact), m.f64.carlsonRc(Number(exact), Number(exact)));
  invalid(() => f(exact + 1n, 1n));
  invalid(() => f({num: 2n * (exact + 1n), den: 2n}, 1n));
  invalid(() => f({num: -exact - 1n, den: -1n}, 1n));
  assert.equal(f({num: -1n, den: -2n}, 1n), m.f64.carlsonRc(0.5, 1));
  // The exact fraction rounds to 1; dividing two independently rounded parts gives 1 + 2^-52.
  assert.equal(f(1n, {num: 2n, den: 1n}), m.f64.carlsonRc(1, 2));
  const ratio = {num: exact + 3n, den: exact + 2n};
  assert.equal(f(ratio, 1n), m.f64.carlsonRc(1, 1));
  assert.equal(f({num: 2n * exact + 3n, den: 2n * exact}, 1n),
    m.f64.carlsonRc(1 + Number.EPSILON, 1));
  assert.equal(m.f64.ellipeRatio({num: 0n, den: -(2n ** 63n)}), m.f64.ellipe(0));
});

test('Given f32 forms, When inputs overflow or need rounding, Then f32 semantics apply', () => {
  invalid(() => m.f64.ellipkF32(2 ** 128));
  invalid(() => m.f64.ellipkF32(-(2 ** 128)));
  assert.equal(m.f64.ellipeF32(0.30000000001), m.f32.ellipe(Math.fround(0.30000000001)));
  assert.equal(m.f64.eulerFactorF32(-2n, 5n, true, 2.00000001),
    Math.fround(m.f64.eulerFactor(-2n, 5n, true, Math.fround(2.00000001))));
});
