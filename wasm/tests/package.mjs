// npm package test (node --test wasm/tests/package.mjs, under 1 minute with a warm cargo cache):
// build-npm.sh output, npm pack file list, offline install of the tarball, load() with no argument
// and load(bytes) against the recorded fixture results.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, before, test} from 'node:test';
import {fileURLToPath, pathToFileURL} from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const tmp = mkdtempSync(join(tmpdir(), 'elliptic-npm-'));
const npmEnv = {...process.env, npm_config_cache: join(tmp, 'cache'), npm_config_update_notifier: 'false'};
const run = (cmd, args, cwd) => execFileSync(cmd, args, {cwd, env: npmEnv, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit']});

let packed, installed, results;
before(() => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
  const app = join(tmp, 'app');
  run('mkdir', ['-p', app], tmp);
  writeFileSync(join(app, 'package.json'), JSON.stringify({name: 'probe', private: true, type: 'module'}));
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);
  // A module inside the install folder resolves the bare name through the package "exports" map.
  writeFileSync(join(app, 'probe.mjs'), "export * from '@ricemath/elliptic-modular';\n");
  installed = join(app, 'node_modules', '@ricemath', 'elliptic-modular');
  const recorded = process.env.RICEMATH_ELLIPTIC_MODULAR_RESULTS;
  results = recorded ? readFileSync(recorded, 'utf8') : run('cargo',
    ['run', '--locked', '--quiet', '-p', 'ricemath-elliptic-modular-wasm', '--example', 'fixture_results'], root);
});
after(() => rmSync(tmp, {recursive: true, force: true}));

test('build-npm.sh puts the module and the licence files into wasm/js/', () => {
  for (const name of ['elliptic-modular.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, name)), name);
  }
  assert.deepEqual([...readFileSync(join(pkgDir, 'elliptic-modular.wasm')).subarray(0, 4)], [0, 0x61, 0x73, 0x6d]);
  const ignored = run('git', ['check-ignore', 'wasm/js/elliptic-modular.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], root).trim().split('\n');
  assert.equal(ignored.length, 4, 'copied files are git-ignored');
});

test('package.json is publishable and its version equals the root Cargo.toml version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/elliptic-modular');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(cargo);
  assert.equal(pkg.version, cargo[1]);
  assert.deepEqual(pkg.publishConfig, {access: 'public'});
  assert.equal(pkg.repository.directory, 'wasm/js');
});

const OLD_REPOSITORY = 'ricemath-elliptic-modular-rust';
const rootCargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const cargoRepository = rootCargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
const cargoVersion = rootCargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];

test('package.json repository.url is "git+" + the root Cargo.toml repository + ".git"', () => {
  assert.ok(cargoRepository, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${cargoRepository}.git`, 'repository.url');
  assert.equal(pkg.repository.directory, 'wasm/js', 'repository.directory');
});

test('package.json homepage and bugs.url start with the root Cargo.toml repository', () => {
  assert.ok(cargoRepository, 'root Cargo.toml has a repository field');
  assert.equal(typeof pkg.homepage, 'string', 'homepage is present');
  assert.ok(pkg.homepage.startsWith(cargoRepository), 'homepage does not start with the repository');
  assert.equal(typeof pkg.bugs?.url, 'string', 'bugs.url is present');
  assert.ok(pkg.bugs.url.startsWith(cargoRepository), 'bugs.url does not start with the repository');
});

test('package.json keywords and version match the root Cargo.toml', () => {
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords is a non-empty list');
  assert.ok(cargoVersion, 'root Cargo.toml has a version field');
  assert.equal(pkg.version, cargoVersion, 'version does not equal the root Cargo.toml version');
});

test('no file of the packed tarball names the retired repository', () => {
  for (const file of packed.files) {
    const bytes = readFileSync(join(installed, file.path));
    assert.ok(!bytes.includes(Buffer.from(OLD_REPOSITORY)),
      `${file.path} names the retired repository ${OLD_REPOSITORY}`);
  }
});

test('the tarball lists the .wasm file and no file outside "files"', () => {
  const paths = packed.files.map(f => f.path).sort();
  assert.ok(paths.includes('elliptic-modular.wasm'));
  assert.deepEqual(paths, [...pkg.files, 'package.json'].sort());
});

test('load() with no argument and load(bytes) give the recorded fixture result', async () => {
  const wrapper = await import(pathToFileURL(join(tmp, 'app', 'probe.mjs')).href);
  const fromPackage = await wrapper.load();
  const fromBytes = await wrapper.load(readFileSync(join(installed, 'elliptic-modular.wasm')));
  const view = new DataView(new ArrayBuffer(8));
  const decode = text => {
    view.setBigUint64(0, BigInt(`0x${text}`), true);
    return view.getFloat64(0, true);
  };
  const row = results.split('\n').map(line => line.split('\t'))
    .find(f => f[0] === 'R' && f[1] === 'f64' && f[6] === '0' && f[4] !== '-' && f[5] !== '-');
  assert.ok(row, 'a recorded f64 result with status 0');
  const [, , number, , input, output] = row;
  const name = fromPackage.functionNames[Number(number)];
  assert.ok(name);
  const expected = output.split(',').map(decode);
  const args = input.split(',').map(decode);
  assert.deepEqual(fromPackage.f64.call(name, args), expected);
  assert.deepEqual(fromBytes.f64.call(name, args), expected);
  assert.equal(fromPackage.version, fromBytes.version);
});
