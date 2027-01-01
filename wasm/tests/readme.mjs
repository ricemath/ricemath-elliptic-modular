// README test (node --test wasm/tests/readme.mjs): runs the first "## Example (Node)" block of
// wasm/js/README.md on the built wrapper and module, and checks the section order and the links.
// The module comes from RICEMATH_ELLIPTIC_MODULAR_WASM or target/wasm/elliptic-modular.wasm.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const OLD_REPOSITORY = 'ricemath-elliptic-modular-rust';
const SECTIONS = ['# @ricemath/elliptic-modular, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Numbers with an uncertainty', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

export function checkReadme(text) {
  const lines = text.split('\n');
  let inFence = false;
  const headings = [];
  lines.forEach((line, i) => {
    if (line.startsWith('```')) inFence = !inFence;
    else if (!inFence && /^#{1,2} /.test(line)) headings.push([line, i + 1]);
  });
  assert.deepEqual(headings.map(h => h[0]), SECTIONS, 'section order');
  lines.forEach((line, i) => {
    assert.ok(!line.includes(OLD_REPOSITORY), `line ${i + 1} names ${OLD_REPOSITORY}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|(?:href|src)="([^"]*)"|(\b[a-z][a-z0-9+.-]*:\/\/\S+|\bwww\.\S+)/g)) {
      const url = m[1] ?? m[2] ?? m[3];
      assert.ok(url.startsWith('https://') || url.startsWith('#'), `line ${i + 1}: link does not start with https://: ${url}`);
    }
  });
}

const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');

test('README sections are in order and every link starts with https://', () => checkReadme(readme));

test('a line that names the retired repository fails the check and is named', () => {
  assert.throws(() => checkReadme(`${readme}\nSee ${OLD_REPOSITORY} here.\n`), /line \d+ names ricemath-elliptic-modular-rust/);
});

test('the Node quick start runs on the built package and prints its expected output', () => {
  const start = readme.indexOf('### Node');
  const block = readme.slice(start).match(/```js\n([\s\S]*?)```/)[1];
  runBlock(block, true);
});

test('every function example runs on the built package and prints its expected output', () => {
  const part = readme.slice(readme.indexOf('\n## Functions'), readme.indexOf('\n## Errors'));
  const blocks = [...part.matchAll(/\n### `(\w+)`\n[\s\S]*?```js\n([\s\S]*?)```/g)];
  assert.ok(blocks.length >= 50, 'each function has an example');
  for (const [, name, code] of blocks) {
    assert.ok(code.includes(`.${name}(`), `the example of ${name} calls ${name}`);
    runBlock(`import {load} from "@ricemath/elliptic-modular";\nconst m = await load();\n${code}`, false);
  }
});

test('number type examples run and print the documented outputs', () => {
  const part = readme.slice(readme.indexOf('\n## Number types'), readme.indexOf('\n## Accuracy'));
  for (const [, block] of part.matchAll(/```js\n([\s\S]*?)```/g)) {
    runBlock(`import {load} from "@ricemath/elliptic-modular";\nconst m = await load();\n${block}`, false);
  }
});

function runBlock(block, node) {
  const expected = block.split('\n').filter(l => l.startsWith('  // > ') || l.startsWith('// > '))
    .map(l => l.replace(/^\s*\/\/ > /, ''));
  assert.ok(expected.length >= 1, 'the example has expected output comments');
  const dir = mkdtempSync(join(tmpdir(), 'elliptic-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'elliptic-modular.js'), join(dir, 'elliptic-modular.js'));
    copyFileSync(join(root, 'wasm', 'js', 'generated-number-forms.js'), join(dir, 'generated-number-forms.js'));
    copyFileSync(process.env.RICEMATH_ELLIPTIC_MODULAR_WASM ?? join(root, 'target', 'wasm', 'elliptic-modular.wasm'),
      join(dir, 'elliptic-modular.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
    writeFileSync(join(dir, 'example.mjs'), block.replace('"@ricemath/elliptic-modular"', '"./elliptic-modular.js"'));
    const out = execFileSync('node', [join(dir, 'example.mjs')], {encoding: 'utf8'});
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
}
