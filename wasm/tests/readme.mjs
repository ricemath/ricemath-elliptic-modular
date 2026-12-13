// README test (node --test wasm/tests/readme.mjs): runs the first block of "## Quick start", replays each function example of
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
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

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
    for (const m of line.matchAll(/\]\(([^)]*)\)|(?:href|src)="([^"]*)"|([a-z][a-z0-9+.-]*:\/\/[^\s)`]+|\bwww\.[^\s)`]+)/g)) {
      const url = m[1] ?? m[2] ?? m[3];
      assert.ok(url.startsWith('https://') || url.startsWith('#'), `line ${i + 1}: link does not start with https:// or #: ${url}`);
    }
  });
}

const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');

test('README sections are in order and every link starts with https://', () => checkReadme(readme));

test('a line that names the retired repository fails the check and is named', () => {
  assert.throws(() => checkReadme(`${readme}\nSee ${OLD_REPOSITORY} here.\n`), /line \d+ names ricemath-elliptic-modular-rust/);
});

test('the first Node example runs on the built package and prints its expected output', () => {
  const start = readme.indexOf('## Quick start');
  const block = readme.slice(start).match(/```js\n([\s\S]*?)```/)[1];
  const expected = block.split('\n').filter(l => l.startsWith('  // > ') || l.startsWith('// > '))
    .map(l => l.replace(/^\s*\/\/ > /, ''));
  assert.ok(expected.length >= 3, 'the example has expected output comments');
  const dir = mkdtempSync(join(tmpdir(), 'elliptic-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'elliptic-modular.js'), join(dir, 'elliptic-modular.js'));
    copyFileSync(process.env.RICEMATH_ELLIPTIC_MODULAR_WASM ?? join(root, 'target', 'wasm', 'elliptic-modular.wasm'),
      join(dir, 'elliptic-modular.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
    writeFileSync(join(dir, 'example.mjs'), block.replace('"@ricemath/elliptic-modular"', '"./elliptic-modular.js"'));
    const out = execFileSync('node', [join(dir, 'example.mjs')], {encoding: 'utf8'});
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
});

test('each function section has the parts of the page form and an example that prints the shown result', () => {
  const start = readme.indexOf('\n## Functions');
  const end = readme.indexOf('\n## Errors');
  const parts = readme.slice(start, end).split('\n### ').slice(1);
  assert.ok(parts.length >= 50, `function sections: ${parts.length}`);
  const dir = mkdtempSync(join(tmpdir(), 'elliptic-readme-fn-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'elliptic-modular.js'), join(dir, 'elliptic-modular.js'));
    copyFileSync(process.env.RICEMATH_ELLIPTIC_MODULAR_WASM ?? join(root, 'target', 'wasm', 'elliptic-modular.wasm'),
      join(dir, 'elliptic-modular.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
    const cases = [];
    let program = 'import {load} from "./elliptic-modular.js";\nconst m = await load();\n';
    for (const part of parts) {
      const name = part.split('\n')[0].replaceAll('`', '');
      for (const label of ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**']) {
        assert.ok(part.includes(label), `${name}: no ${label}`);
      }
      const match = part.match(/- \*\*Example:\*\*\n\n```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/);
      assert.ok(match, `${name}: no example with its printed result`);
      cases.push([name, match[2].trimEnd()]);
      program += `console.log("@@${name}");\n{\n${match[1]}}\n`;
    }
    writeFileSync(join(dir, 'examples.mjs'), program);
    const out = execFileSync('node', [join(dir, 'examples.mjs')], {encoding: 'utf8'});
    const got = new Map(out.split(/^@@/m).slice(1).map(chunk => {
      const i = chunk.indexOf('\n');
      return [chunk.slice(0, i), chunk.slice(i + 1).trimEnd()];
    }));
    for (const [name, expected] of cases) assert.equal(got.get(name), expected, `${name}: printed result differs`);
  } finally {
    rmSync(dir, {recursive: true, force: true});
  }
});
