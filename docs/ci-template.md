# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The workflows use the ricemath-roots template at commit
`15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each workflow has an `env` block at the top. This library uses these values.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-elliptic-modular` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-elliptic-modular-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_elliptic_modular_capi` | all three |
| `LIB_HEADER` | `ricemath_elliptic.h` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER_UNCERTAIN` | `ricemath_elliptic_uncertain.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-elliptic-modular-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathellipticmodular` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
This library keeps its existing publish job, package name, and URL.

## Fixture replay

Both wheel build routes run `python/tests/test_replay.py` on the installed wheel.
The wasm example `fixture_results` writes `target/fixture_results.tsv`.
The replay checks the wheel and the C library against those results.
The platform workflow keeps the native, musl, and emulated jobs.
It also keeps this library's gate job.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

The separate `release.yml` workflow keeps this library's crate release steps.
It checks a `v*` tag and runs the gate before the publish job.
The publish job uses the `crates-io` environment and the organisation token.

The `jobs:` part of `docs/sources/ci-template/c-release.yml` follows `.github/workflows/c-release.yml`
(owner decision D214): it adds the Windows ARM64 archive, the `x86-64-v3` and `x86-64-v4` archives and the replay step.

## Tests of the package

Each platform job tests the core crate from the unpacked package: `cargo package --no-verify --allow-dirty --locked`,
one `.crate` file (the native and Alpine jobs check this), `tar -xzf` into a folder outside the repository,
then `cargo test --release` there (`cross test` in the emulated job, with `CROSS_CONFIG` set to `.github/cross.toml`).
On Windows the path goes through `cygpath -u`. The other crates of the workspace keep their function tests on the
native systems and in Alpine. Tests that check files of the repository stay out of the package.
