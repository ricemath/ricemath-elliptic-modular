import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { after, test } from 'node:test';

const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'dotnet', 'eslint', 'fpm', 'g++', 'gcc', 'gfortran', 'gnat', 'gnatcheck', 'gnatformat', 'gnatprove', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'gprbuild', 'gprls', 'maturin', 'pyright', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'prettier', 'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const gate = resolve('tools/gate.sh');

// Given a workflow file, when a uses line pins a sha that does not exist (or is not 40 hex), then the gate fails.
// pypa/gh-action-pypi-publish v1.14.3 is 7245906fb61fa33a13554f9d5fb856fe61758086; aef6c9b6 does not exist upstream.
const RETIRED_PINS = ['pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b'];
function checkActions(folder) {
  let files;
  try { files = readdirSync(folder); } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    readFileSync(join(folder, file), 'utf8').split('\n').forEach((line, index) => {
      const where = `${file}: line ${index + 1}`;
      for (const pin of RETIRED_PINS) {
        if (line.includes(pin)) throw new Error(`${where}: action pins a commit that does not exist upstream (use pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3): ${line.trim()}`);
      }
      if (/^\s*(?:-\s*)?uses:/.test(line)
          && !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        throw new Error(`${where}: action must be pinned by full commit hash: ${line.trim()}`);
      }
    });
  }
}

// Given the workflow files, when one names a retired macOS runner, then the gate fails.
// GitHub retired macos-13 and macos-14. Use macos-15-intel (x86_64) and macos-15 (arm64).
function checkRunners(folder) {
  let files;
  try { files = readdirSync(folder); } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  for (const file of files.filter((name) => name.endsWith('.yml') || name.endsWith('.yaml'))) {
    const lines = readFileSync(join(folder, file), 'utf8').split('\n');
    lines.forEach((line, index) => {
      if (/\bmacos-1[34]\b/.test(line)) {
        throw new Error(`${file}: line ${index + 1}: retired macOS runner (use macos-15-intel or macos-15): ${line.trim()}`);
      }
    });
  }
}

// Given wheels.yml, when the gate reads it, then it publishes on py-v* tags only, with trusted publishing.
function checkWheels(file) {
  const text = readFileSync(file, 'utf8');
  const fail = (message) => { throw new Error(`${file}: ${message}`); };
  checkActions(dirname(file));
  if (!/^\s*tags: \["py-v\*"\]\s*$/m.test(text)) fail('tag trigger must be py-v*');
  if (/"v\*"/.test(text)) fail('the v* tag trigger must be removed');
  if (!/^  workflow_dispatch:\s*$/m.test(text)) fail('workflow_dispatch trigger is missing');
  const publish = text.match(/^  publish:\n([\s\S]*)$/m);
  if (!publish) fail('job publish is missing');
  const body = publish[1];
  if (!/^    needs: wheels\s*$/m.test(body)) fail('job publish must need the build jobs');
  if (!/^    runs-on: ubuntu-24\.04\s*$/m.test(body)) fail('job publish must run on ubuntu-24.04');
  if (!/if: \$\{\{ startsWith\(github\.ref, 'refs\/tags\/py-v'\) \}\}/.test(body)) fail('job publish must run only on py-v tags');
  if (!/name: pypi\n\s+url: https:\/\/pypi\.org\/p\/pyrmathellipticmodular\s*\n/.test(body)) fail('environment pypi with the project url is missing');
  if (!/permissions:\n\s+id-token: write\n\s+contents: read/.test(body)) fail('job publish needs id-token: write');
  if (!/Check that the version matches the tag/.test(body)) fail('the version check step is missing');
  if (!/pypa\/gh-action-pypi-publish@[a-f0-9]{40} # v[\d.]+\n\s+with:\n\s+packages-dir: dist/.test(body)) fail('publish step with packages-dir dist is missing');
  const before = text.slice(0, publish.index);
  if (/id-token/.test(before)) fail('only the publish job may have id-token: write');
}

if (process.argv[2] === '--check-wheels') {
  try { checkWheels(process.argv[3] ?? '.github/workflows/wheels.yml'); } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else if (process.argv[2] === '--check-runners') {
  try { checkRunners(process.argv[3] ?? '.github/workflows'); } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else if (process.argv[2] === '--check-actions') {
  try { checkActions(process.argv[3] ?? '.github/workflows'); } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else {
  // Given a PATH without gprbuild, when the Ada gate preflight runs, then it fails and names gprbuild.
  test('Ada gate fails when gprbuild is missing', () => {
    const result = spawnSync('/bin/bash', [gate, '--check-ada-gprbuild'], {
      encoding: 'utf8',
      env: { ...process.env, HOME: tmpdir(), PATH: '' },
    });
    assert.notEqual(result.status, 0);
    assert.match(`${result.stdout}${result.stderr}`, /gprbuild/);
    assert.match(`${result.stdout}${result.stderr}`, /Ada package/);
  });

  // Given the local workflows, when inspected, then all jobs stay local and use portable targets.
  test('platform workflows use local jobs and portable build flags', () => {
    for (const file of readdirSync('.github/workflows').filter((name) => /\.ya?ml$/.test(name))) {
      const source = readFileSync(join('.github/workflows', file), 'utf8');
      assert.doesNotMatch(source, /uses:\s*[^\s]+\/\.github\/workflows\//, file);
      assert.doesNotMatch(source, /macos-1[34]\b|-march=native|target-cpu=native/, file);
    }
    checkActions('.github/workflows');
  });

  // Given the adapted template, when its guide is read, then the table gives this library's values.
  test('platform template guide records library values and pinned source', () => {
    const guide = readFileSync('docs/ci-template.md', 'utf8');
    for (const [name, value] of [
      ['LIB_CRATE', 'ricemath-elliptic-modular'],
      ['LIB_CAPI_PACKAGE', 'ricemath-elliptic-modular-capi'],
      ['LIB_CAPI_FILE', 'ricemath_elliptic_modular_capi'],
      ['LIB_HEADER', 'ricemath_elliptic.h'],
      ['LIB_WASM_PACKAGE', 'ricemath-elliptic-modular-wasm'],
      ['LIB_PYTHON_PACKAGE', 'pyrmathellipticmodular'],
      ['LIB_REPLAY_EXAMPLE', 'fixture_results'],
    ]) assert.ok(guide.includes(`| \`${name}\` | \`${value}\` |`), name);
    assert.ok(guide.includes('15fc77b485c44db343662499f8178473234f911f'));
  });

  // Given the pinned template copies, when adapted, then platform jobs and the wheel matrix keep their template definitions.
  test('platform jobs and wheel matrix match the pinned template copies', () => {
    const read = (folder, file) => readFileSync(join(folder, file), 'utf8');
    const local = '.github/workflows';
    const template = 'docs/sources/ci-template';
    const release = read(local, 'release-ci.yml');
    const releaseTemplate = read(template, 'release-ci.yml');
    const nativeSoname = `      - name: Check the shared C library SONAME on Linux
        if: hashFiles('capi/tests/soname.rs') != '' && runner.os == 'Linux'
        run: cargo test --release --locked -p "$LIB_CAPI_PACKAGE" --test soname
`;
    const muslSoname = '              cargo test --release --locked -p "$LIB_CAPI_PACKAGE" --test soname\n';
    const emulatedSoname = [
      '',
      '      - name: Build and check the C library SONAME',
      '        run: |',
      '          cross build --release --locked -p "$LIB_CAPI_PACKAGE" --target ${{ matrix.target }}',
      '          cross test --release --locked -p "$LIB_CAPI_PACKAGE" --test soname --target ${{ matrix.target }}',
      '',
    ].join('\n');
    assert.ok(release.includes(nativeSoname), 'native soname test is missing');
    assert.ok(release.includes(muslSoname), 'musl soname test is missing');
    assert.ok(release.includes(emulatedSoname), 'emulated soname test is missing');
    const releaseForTemplate = release
      .replace(nativeSoname, '')
      .replace(muslSoname, '')
      .replace(emulatedSoname, '');
    assert.equal(releaseForTemplate.slice(releaseForTemplate.indexOf('  native:')), releaseTemplate.slice(releaseTemplate.indexOf('  native:')));
    assert.equal(release.split('env:')[0], releaseTemplate.split('env:')[0]);
    const cRelease = read(local, 'c-release.yml');
    const cTemplate = read(template, 'c-release.yml');
    assert.equal(cRelease.slice(cRelease.indexOf('jobs:')), cTemplate.slice(cTemplate.indexOf('jobs:')));
    const matrix = (source) => source.split('        include:\n')[1].split('    steps:\n')[0];
    assert.equal(matrix(read(local, 'wheels.yml')), matrix(read(template, 'wheels.yml')));
    for (const file of ['release-ci.yml', 'wheels.yml', 'c-release.yml']) {
      const source = read(local, file);
      for (const line of source.split('env:\n')[1].split('\n')) {
        if (/^\S/.test(line)) break;
        if (!line.startsWith('  LIB_')) continue;
        const [name, value] = line.trim().split(': ');
        if (name === 'LIB_MUSL_IMAGE') continue;
        assert.ok(readFileSync('docs/ci-template.md', 'utf8').includes(`| \`${name}\` | \`${value}\` |`), name);
      }
    }
  });

  // Given the wheel matrix, when built on Linux or a native runner, then both routes replay this library's fixtures.
  test('wheel template preserves the library fixture replay on both routes and the free-threaded job', () => {
    const source = readFileSync('.github/workflows/wheels.yml', 'utf8');
    assert.doesNotMatch(source, /--features catalog|catalog_results|wheel_replay\.py|pyrmathroots/);
    assert.match(source, /LIB_REPLAY_EXAMPLE: fixture_results/);
    assert.equal(source.match(/python\/tests\/test_replay\.py/g)?.length, 3);
    assert.equal(source.match(/RICEMATH_ELLIPTIC_MODULAR_REQUIRE_PYO3=wheel/g)?.length, 3);
    checkWheels('.github/workflows/wheels.yml');
  });

  // Given nuget.yml, when read, then it builds and tests the package, uploads the artifact nuget-package, and has no publish step and no key.
  test('nuget workflow builds the package and publishes nothing', () => {
    const source = readFileSync('.github/workflows/nuget.yml', 'utf8');
    assert.match(source, /tags: \['v\*'\]/);
    assert.match(source, /name: nuget-package/);
    assert.match(source, /bash csharp\/pack\.sh target\/csharp\/native/);
    assert.doesNotMatch(source, /dotnet nuget push|NUGET_API_KEY|environment:|secrets\.|id-token/);
    assert.doesNotMatch(source, /uses:\s*ricemath\//);
    for (const rid of ['linux-x64', 'linux-arm64', 'osx-x64', 'osx-arm64', 'win-x64']) assert.match(source, new RegExp(`rid: ${rid}`));
    checkActions('.github/workflows');
  });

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
      if (tool === 'cobc') body = "echo 'cobc (GnuCOBOL) 3.2.0'";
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
    ['pinned', '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1', 0],
  ]) test(`${label} workflow action`, () => {
    const folder = temporaryFolder('gate-actions-');
    writeFileSync(join(folder, 'test.yml'), `${line}\n`);
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-actions', folder], { encoding: 'utf8' });
    assert.equal(result.status, status, result.stderr);
  });
  // Given a workflow file that names a retired macOS runner, when the gate checks runners, then it fails.
  for (const [label, line, status] of [
    ['macos-13', '        os: macos-13', 1],
    ['macos-14', '          - { os: macos-14, target: x }', 1],
    ['macos-15-intel', '        os: macos-15-intel', 0],
    ['macos-15', '        os: macos-15', 0],
    ['macos-latest', '        os: macos-latest', 0],
  ]) test(`runner check on ${label}`, () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-runners-'));
    writeFileSync(join(folder, 'other.yml'), `${line}\n`);
    after(() => rmSync(folder, { recursive: true, force: true }));
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-runners', folder], { encoding: 'utf8' });
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status === 1) assert.ok(result.stderr.includes('retired macOS runner'), result.stderr);
  });
  test('repository workflows name no retired macOS runner', () => {
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-runners'], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
  });
  test('absent workflow folder', () => checkActions(join(temporaryFolder('gate-actions-'), 'absent')));
  test('repository actions are pinned', () => checkActions('.github/workflows'));
  // Given a workflow file that pins the missing publish commit, when the gate checks actions, then it fails and names the file and line.
  test('action check rejects the missing publish pin with file and line', () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-badpin-'));
    after(() => rmSync(folder, { recursive: true, force: true }));
    writeFileSync(join(folder, 'wheels.yml'), 'name: x\n\n      - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n');
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-actions', folder], { encoding: 'utf8' });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes('wheels.yml: line 3'), result.stderr);
    assert.ok(result.stderr.includes('does not exist upstream'), result.stderr);
  });
  test('action check accepts the real publish pin', () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-goodpin-'));
    after(() => rmSync(folder, { recursive: true, force: true }));
    writeFileSync(join(folder, 'wheels.yml'), '      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n');
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-actions', folder], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
  // Given a PATH without one tool, when the check function runs, then it fails and prints MISSING TOOL with the name.
  test('check function names every missing tool at once', () => {
    const result = spawnSync('/bin/bash', [gate, '--check-tools', 'bash', 'no-such-tool-a', 'no-such-tool-b'], { encoding: 'utf8', timeout: 5000 });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes('MISSING TOOL: no-such-tool-a'), result.stderr);
    assert.ok(result.stderr.includes('MISSING TOOL: no-such-tool-b'), result.stderr);
    assert.ok(!result.stderr.includes('MISSING TOOL: bash'), result.stderr);
  });
  // Given the gate scripts, when searched for SKIPPED, then no line is about a missing tool.
  test('no SKIPPED line remains in the gate scripts', () => {
    for (const file of [gate, ...readdirSync('tools/gate.d').map((name) => `tools/gate.d/${name}`), 'tools/lint.sh']) {
      assert.doesNotMatch(readFileSync(file, 'utf8'), /SKIPPED/, file);
    }
  });
  test('tool and target skip paths are removed', () => {
    const source = readFileSync(gate, 'utf8');
    assert.doesNotMatch(source, /\bhave(?:_go)?\s*\(|\bif have(?:_go)?\b|SKIPPED:.*(?:not installed|rust target)/);
    assert.match(source, /step "workflow actions are pinned by full commit hash"/);
  });
  // Given the gate job of ci.yml and release-ci.yml, when read, then it runs in the shared image by digest, with a full checkout and safe.directory.
  test('gate jobs run in the shared image with a full checkout', () => {
    const image = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
    for (const file of ['ci.yml', 'release-ci.yml']) {
      const source = readFileSync(`.github/workflows/${file}`, 'utf8');
      const job = source.slice(source.indexOf('\n  gate:'));
      assert.match(job, new RegExp(`^    container:\\n      image: ${image.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\n`, 'm'), `${file}: gate image digest`);
      assert.match(job, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/, `${file}: fetch-depth 0`);
      assert.match(job, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m, `${file}: safe.directory`);
      assert.match(job, /^      - run: nice -n 10 tools\/gate\.sh$/m, `${file}: gate step`);
    }
  });
  // Given gate-setup.sh, when read, then it installs no tool, language or package manager.
  test('gate-setup.sh installs no tool', () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    assert.doesNotMatch(source, /\b(apt-get|apt|npm|pip3?|go install|cargo install|rustup|dotnet|gem|cpanm|sudo|curl|wget)\b/);
  });
  // Given each Cargo.lock of the repository, when the setup is read, then it fetches that lock.
  test('setup fetches every Cargo.lock', () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    assert.match(source, /^for lock in \$\(git ls-files '\*Cargo\.lock'\); do$/m);
    assert.match(source, /^  cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"$/m);
    const locks = spawnSync('git', ['ls-files', '--', 'Cargo.lock', '**/Cargo.lock'], { encoding: 'utf8' }).stdout
      .split('\n').filter(Boolean);
    assert.ok(locks.length > 0, 'no Cargo.lock found');
  });
  test('CI provisions and runs the gate directly', () => {
    const source = readFileSync('.github/workflows/release-ci.yml', 'utf8');
    assert.match(source, /run: bash \.github\/workflows\/gate-setup\.sh/);
    assert.match(source, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
    assert.match(source, /run: nice -n 10 tools\/gate\.sh\n/);
  });
  // Given release-ci.yml, when its jobs are read, then native, Alpine and emulated test the unpacked package.
  test('release-ci tests the unpacked package in the native, Alpine and emulated jobs', () => {
    const source = readFileSync('.github/workflows/release-ci.yml', 'utf8');
    const job = (name, next) => {
      const start = source.indexOf(`\n  ${name}:`);
      assert.ok(start >= 0, `job ${name} exists`);
      const end = next ? source.indexOf(`\n  ${next}:`) : source.length;
      return source.slice(start, end);
    };
    const jobs = { native: job('native', 'musl'), musl: job('musl', 'emulated'), emulated: job('emulated') };
    for (const [name, text] of Object.entries(jobs)) {
      assert.match(text, /cargo package --no-verify --allow-dirty --locked/, name);
      assert.match(text, /tar -xzf /, name);
      assert.match(text, /package-test/, name);
      assert.match(text, /\$LIB_CRATE"-\*/, name);
    }
    for (const name of ['native', 'musl']) {
      assert.match(jobs[name], /expected exactly one \.crate file/, name);
    }
    assert.match(jobs.native, /cygpath -u/);
    assert.match(jobs.native, /RUNNER_OS" = Windows/);
    assert.match(jobs.emulated, /cross test --release --target \$\{\{ matrix\.target \}\}/);
    assert.match(jobs.emulated, /CROSS_CONFIG: \$\{\{ github\.workspace \}\}\/\.github\/cross\.toml/);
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
  test('repository wheels workflow publishes on py-v tags', () => {
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-wheels'], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
  });
  for (const [label, edit, message] of [
    ['missing publish job', (source) => source.replace(/^  publish:\n[\s\S]*$/m, ''), 'job publish is missing'],
    ['unpinned publish action', (source) => source.replace('pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086', 'pypa/gh-action-pypi-publish@v1'), 'action must be pinned'],
    ['v* tag trigger', (source) => source.replace('tags: ["py-v*"]', 'tags: ["v*"]'), 'tag trigger must be py-v*'],
  ]) test(`wheels workflow fails without: ${label}`, () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-wheels-'));
    const file = join(folder, 'wheels.yml');
    writeFileSync(file, edit(readFileSync('.github/workflows/wheels.yml', 'utf8')));
    after(() => rmSync(folder, { recursive: true, force: true }));
    const result = spawnSync(process.execPath, [import.meta.filename, '--check-wheels', file], { encoding: 'utf8' });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
  });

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
    assert.match(source, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
    assert.match(source, /^concurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: /m);
    assert.match(source, /permissions:\n  contents: read/);
    assert.match(source, /runs-on: ubuntu-24\.04/);
    assert.match(source, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n/m);
    assert.doesNotMatch(source, /rustup|dtolnay\/rust-toolchain|setup-node|setup-go/);
    assert.match(source, /run: bash \.github\/workflows\/gate-setup\.sh/);
    assert.match(source, /run: node --test \.github\/workflows\/gate-prerequisites\.mjs/);
    assert.match(source, /run: nice -n 10 tools\/gate\.sh\n/);
    checkActions('.github/workflows');
  });

  // Given a cargo file list, when the crates.io package gate step runs, then only the allowed list passes.
  const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], { encoding: 'utf8' });
  function packageCheck(context, list, exitCode = 0) {
    const block = readFileSync(gate, 'utf8').match(/step "crates\.io package: file list and size"\n([\s\S]*?)(?=\nstep ")/);
    assert.ok(block, 'crates.io package gate step exists');
    const folder = mkdtempSync(join(tmpdir(), 'gate-package-'));
    context.after(() => rmSync(folder, { recursive: true, force: true }));
    mkdirSync(join(folder, 'bin'));
    writeFileSync(join(folder, 'list.txt'), list);
    writeFileSync(join(folder, 'bin', 'cargo'), `#!/bin/bash\ncat "${join(folder, 'list.txt')}"\nexit ${exitCode}\n`, { mode: 0o755 });
    return spawnSync('/bin/bash', ['-euc', block[1]], {
      cwd: folder, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, PATH: `${join(folder, 'bin')}:${process.env.PATH}` },
    });
  }
  for (const [label, mutate, exitCode, error] of [
    ['list of this repository', (list) => list, 0, null],
    ['extra path tools/gate.sh', (list) => `${list}tools/gate.sh\n`, 0, /path not allowed in the package: tools\/gate\.sh/],
    ['list without LICENSE-MIT', (list) => list.replace(/^LICENSE-MIT\n/m, ''), 0, /required path missing from the package: LICENSE-MIT/],
    ['cargo that exits 1', (list) => list, 1, /cargo package --list failed with exit code 1/],
  ]) test(`crates.io package gate step: ${label} ${error ? 'fails' : 'passes'}`, (context) => {
    assert.equal(packageList.status, 0, packageList.stderr);
    const result = packageCheck(context, mutate(packageList.stdout), exitCode);
    assert.equal(result.error, undefined);
    assert.equal(result.status, error ? 1 : 0, result.stdout + result.stderr);
    if (error) assert.match(result.stderr, error);
    else assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });

  // Given the release workflow, when read, then it publishes only from a v tag through trusted publishing, with no secret.
  function checkReleaseWorkflow(source) {
    assert.match(source, /^name: release$/m);
    assert.match(source, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
    assert.doesNotMatch(source, /secrets\./);
    assert.match(source, /^# Publishes to crates\.io when a v\* tag is pushed\./);
    const [, check, publish] = source.split(/^  (?=check:|publish-crate:)/m);
    assert.ok(check.startsWith('check:') && publish.startsWith('publish-crate:'));
    assert.match(publish, /^    needs: check$/m);
    assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /^    environment: crates-io$/m);
    assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:/m);
    assert.doesNotMatch(check, /tools\/gate\.sh/);
    assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(check, /run: cargo package --locked/);
    assert.match(publish, /id: exists/);
    assert.match(publish, /curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
    assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v\S+\n/);
    assert.match(publish, /run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
    for (const line of source.split('\n').filter((text) => /^\s*(?:-\s*)?uses:/.test(text))) {
      assert.match(line, /@[a-f0-9]{40} # (v\S+|stable)$/);
    }
  }

  test('release workflow uses a tag trigger and trusted publishing without a secret', () => {
    checkReleaseWorkflow(readFileSync('.github/workflows/release.yml', 'utf8'));
  });

  // Given a release workflow with a stored token at job level or in a second step, when checked, then it fails.
  test('release workflow with a stored token at job level or in a second step fails', () => {
    const source = readFileSync('.github/workflows/release.yml', 'utf8');
    const jobLevel = source.replace('    environment: crates-io\n', '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
    const secondStep = source + '      - run: echo token\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
    assert.notEqual(jobLevel, source);
    assert.throws(() => checkReleaseWorkflow(jobLevel));
    assert.throws(() => checkReleaseWorkflow(secondStep));
  });
}
