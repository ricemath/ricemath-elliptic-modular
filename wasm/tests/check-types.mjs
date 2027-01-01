import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as wrapper from '../js/elliptic-modular.js';

const js = readFileSync(new URL('../js/elliptic-modular.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/elliptic-modular.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
assert.doesNotMatch(js, /export\s*(?:\{|default\b)/);
const values = names(js, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(values, names(declarations, /^export\s+(?:const|let|var|class|function)\s+(\w+)/gm));
const body = declarations.match(/export interface Functions extends NumberForms\s*\{([^}]+)\}/s);
const generated = readFileSync(new URL('../js/generated-number-forms.d.ts', import.meta.url), 'utf8');
assert.ok(body, 'Functions interface exists');
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/elliptic-modular.wasm'));
const members = [...new Set(names(body[1] + generated, /^\s*(\w+)\(/gm))]; // overloads repeat a name
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(pkg.private, undefined, 'package.json is publishable');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${values.length} value exports, ${members.length} precision members`);
