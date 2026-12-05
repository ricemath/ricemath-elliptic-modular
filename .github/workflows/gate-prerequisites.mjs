import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { after, test } from 'node:test';

const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'eslint', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'prettier', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const gate = resolve('tools/gate.sh');

function checkActions(folder) {
  let files;
  try { files = readdirSync(folder); } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    for (const line of readFileSync(join(folder, file), 'utf8').split('\n')) {
      if (/^\s*(?:-\s*)?uses:/.test(line)
          && !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        throw new Error(`${file}: action must be pinned by full commit hash: ${line.trim()}`);
      }
    }
  }
}

if (process.argv[2] === '--check-actions') {
  try { checkActions(process.argv[3] ?? '.github/workflows'); } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else {
  const temporaryFolders = [];
  after(() => {
    for (const folder of temporaryFolders) rmSync(folder, { recursive: true, force: true });
  });
  function temporaryFolder(prefix) {
    const folder = mkdtempSync(join(tmpdir(), prefix));
    temporaryFolders.push(folder);
    return folder;
  }
  function runGate({ missingTool, missingTarget, rustupFails, moduleMissing, pythonModuleMissing, missingPackage, component } = {}) {
    const home = temporaryFolder('gate-prerequisites-');
    const bin = join(home, 'bin');
    mkdirSync(bin);
    const jsTools = join(home, '.local/share/ricemath-js-tools');
    for (const name of ['typescript', 'typescript-eslint', '@types/node']) {
      if (name !== missingPackage) mkdirSync(join(jsTools, 'node_modules', name), { recursive: true });
    }
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools.filter((name) => name !== missingTool)) {
      let body = 'exit 0';
      if (tool === 'cargo') body = component
        ? `if [[ "$*" == '${component} --version' ]]; then exit 9; fi\nif [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then exit 0; fi\necho 'unexpected cargo invocation' >&2\nexit 73`
        : "echo 'unexpected cargo invocation' >&2\nexit 73";
      if (tool === 'rustup') body = rustupFails ? 'exit 9'
        : `printf '%s\\n' ${targets.filter((name) => name !== missingTarget).join(' ')}`;
      if (tool === 'perl' && moduleMissing) body = 'exit 9';
      if (tool === 'python3' && pythonModuleMissing) body = 'exit 9';
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [gate], {
      env: { HOME: home, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  }

  function rejected(options, message) {
    const result = runGate(options);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  for (const tool of tools) test(`missing tool ${tool}`, () => {
    rejected({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
  for (const target of targets) test(`missing target ${target}`, () => {
    rejected({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
  test('rustup failure', () => rejected({ rustupFails: true }, 'cannot list installed Rust targets'));
  test('missing Test2::V0', () => rejected({ moduleMissing: true }, 'required Perl module Test2::V0 is missing'));
  // Given missing merged prerequisites, when the gate starts, then it fails before build checks.
  test('missing pytest', () => rejected({ pythonModuleMissing: true }, 'required Python module pytest is missing'));
  for (const missingPackage of ['typescript', 'typescript-eslint', '@types/node']) test(`missing ${missingPackage} package`, () => {
    rejected({ missingPackage }, `required JavaScript package ${missingPackage} is missing`);
  });
  for (const component of ['fmt', 'clippy']) test(`missing ${component} component`, () => {
    rejected({ component }, `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is missing`);
  });
  for (const [label, line, status] of [
    ['unpinned', '      - uses: actions/checkout@v4', 1],
    ['pinned', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', 0],
  ]) test(`${label} workflow action`, () => {
    const folder = temporaryFolder('gate-actions-');
    writeFileSync(join(folder, 'test.yml'), `${line}\n`);
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-actions', folder], { encoding: 'utf8' });
    assert.equal(result.status, status, result.stderr);
  });
  test('absent workflow folder', () => checkActions(join(temporaryFolder('gate-actions-'), 'absent')));
  test('repository actions are pinned', () => checkActions('.github/workflows'));
  test('tool and target skip paths are removed', () => {
    const source = readFileSync(gate, 'utf8');
    assert.doesNotMatch(source, /\bhave(?:_go)?\s*\(|\bif have(?:_go)?\b|SKIPPED:.*(?:not installed|rust target)/);
    assert.match(source, /step "workflow actions are pinned by full commit hash"/);
  });
  // Given required XLL checks, when CI provisions the gate, then its tools and Rust target are installed.
  test('CI provisions XLL prerequisites', () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    assert.match(source, /sudo apt-get install[^\n]*\bgcc-mingw-w64-x86-64\b/);
    assert.match(source, /sudo apt-get install[^\n]*\bwine\b/);
    assert.match(source, /rustup target add[^\n]*\bx86_64-pc-windows-gnu\b/);
  });
  test('CI provisions and runs the gate directly', () => {
    const source = readFileSync('.github/workflows/release-ci.yml', 'utf8');
    assert.match(source, /run: bash \.github\/workflows\/gate-setup\.sh/);
    assert.match(source, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
    assert.match(source, /run: nice -n 10 tools\/gate\.sh\n/);
  });
}

// Given release metadata, when the gate step runs, then only blank owner fields pass.
function releaseCheck(folder) {
  const source = readFileSync(gate, 'utf8');
  const block = source.match(/step "release files: CITATION\.cff and \.zenodo\.json"\n([\s\S]*?)(?=\nstep ")/);
  assert.ok(block, 'release metadata gate step exists');
  return spawnSync('/bin/bash', ['-euc', block[1]], {
    cwd: folder, encoding: 'utf8', timeout: 5000,
  });
}

if (!process.argv[2]) {
  test('real release files pass the gate step', () => {
    const result = releaseCheck(resolve('.'));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
  const cases = [
    ['filled doi in CITATION.cff', 'CITATION.cff', (source) => source + '\ndoi: "10.example/filled"\n', /owner field.*doi/],
    ['filled doi in .zenodo.json', '.zenodo.json', (source) => source.replace('"doi": ""', '"doi": "10.example/filled"'), /owner field.*doi/],
    ['filled publication date', '.zenodo.json', (source) => source.replace('"publication_date": ""', '"publication_date": "2026-12-04"'), /owner field.*publication_date/],
    ['filled creator orcid', '.zenodo.json', (source) => source.replace('"orcid": ""', '"orcid": "filled"'), /owner field.*orcid/],
    ['filled author orcid', 'CITATION.cff', (source) => source.replace('authors:', 'orcid: "filled"\nauthors:'), /owner field.*orcid/],
    ['filled date-released', 'CITATION.cff', (source) => source + '\ndate-released: "2026-12-04"\n', /owner field.*date-released/],
    ['mismatched title', '.zenodo.json', (source) => source.replace('ricemath-elliptic-modular', 'other'), /titles differ/],
    ['wrong Zenodo license', '.zenodo.json', (source) => source.replace('MIT OR Apache-2.0', 'other'), /license mismatch/],
    ['wrong citation license', 'CITATION.cff', (source) => source.replace('MIT OR Apache-2.0', 'other'), /license mismatch/],
    ['wrong CFF version', 'CITATION.cff', (source) => source.replace('1.2.0', '1.1.0'), /cff-version/],
    ['missing citation title', 'CITATION.cff', (source) => source.replace(/^title:.*\n/m, ''), /needs a title/],
    ['invalid JSON', '.zenodo.json', () => '{', /JSONDecodeError/],
    ['explicit empty citation fields', 'CITATION.cff', (source) => source + '\norcid: ""\ndoi: ""\ndate-released: ""\n', null],
  ];
  for (const [label, file, mutate, error] of cases) {
    test(`${label}: release gate ${error ? 'rejects' : 'accepts'}`, (context) => {
      const folder = mkdtempSync(join(tmpdir(), 'gate-release-'));
      context.after(() => rmSync(folder, { recursive: true, force: true }));
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        const source = readFileSync(name, 'utf8');
        writeFileSync(join(folder, name), name === file ? mutate(source) : source);
      }
      const result = releaseCheck(folder);
      assert.equal(result.error, undefined);
      assert.equal(result.status, error ? 1 : 0, result.stdout + result.stderr);
      if (error) assert.match(result.stderr, error);
    });
  }
  test('push and pull request workflow provisions and runs the gate', () => {
    const source = readFileSync('.github/workflows/ci.yml', 'utf8');
    assert.match(source, /^name: gate$/m);
    assert.match(source, /^on: \[push, pull_request\]$/m);
    assert.match(source, /permissions:\n  contents: read/);
    assert.match(source, /runs-on: ubuntu-24\.04/);
    assert.match(source, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n/);
    assert.match(source, /rustup default 1\.100\.1\n/);
    assert.doesNotMatch(source, /dtolnay\/rust-toolchain/);
    assert.match(source, /node-version: 22/);
    assert.match(source, /go-version: '1\.26\.11'/);
    assert.match(source, /cache: false/);
    assert.match(source, /run: bash \.github\/workflows\/gate-setup\.sh/);
    assert.match(source, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
    assert.match(source, /run: nice -n 10 tools\/gate\.sh\n/);
    checkActions('.github/workflows');
  });
}
