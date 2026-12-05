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
