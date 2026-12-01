# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. Start it from the Actions page or run
`gh workflow run release-ci.yml --ref <branch>` for the desired branch.

The workflow has three jobs:

- `gate` runs `tools/gate.sh` on `ubuntu-latest` and checks that its last line
  is `GATE GREEN`. It sets up Rust with clippy, rustfmt, the microcontroller
  and WebAssembly targets, and Node.js 22. Optional tools that are absent
  keep the gate's own `SKIPPED` behavior.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  When `capi/tests/smoke.c` exists, each runner also builds the C static
  library and compiles and runs the C smoke test with its native compiler.
- `emulated` uses cross-rs with QEMU user emulation in Docker images on
  `ubuntu-latest` to run the root crate's release tests and fixture replay
  on `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository. The workflow publishes nothing.

The result table of each run is added to this page by hand after the run.
