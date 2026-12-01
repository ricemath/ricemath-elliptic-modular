# Release 0.1 owner checklist

Release 0.1.0 is prepared but not published. Only the owner performs the first publish.
The repository still has `publish = false`; no publish command or tag was run for this preparation.

1. Review the package inventory below and decide whether to retain `tests/fixtures/`
   (about 300 kB) and `tools/` in the package. Review the remaining validation gaps below.
2. Remove `publish = false` from `Cargo.toml` when ready to publish.
3. Run `tools/gate.sh`; require exit 0 and final line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` from the clean release checkout and review its files.
5. Run `cargo publish --dry-run` and review the result.
6. Run `cargo publish` for the first release.
7. Tag the published release `v0.1.0`.

## Remaining validation gaps

From PLAN.md's "Not measured or not done in the seed": the former stub tolerances
are now exercised by crate implementations and the committed validation report. The
following limitations remain:

- `cn` and `dn` near `m = 1` and odd multiples of `K` retain the larger tolerance
  factor `k = 2^17` (C10). Improving that method is later work.
- No comparison with a second elliptic-function package beyond mpmath and scipy.
- The microcontroller no_std build for `thumbv7em-none-eabihf` is skipped when that
  target is not installed; host tests without default features still exercise no_std mode.
  The preparation gate successfully built this target on the current host.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, without
  a build using the 1.85 toolchain.
- Speed is not measured. A release CI workflow now exists in
  `.github/workflows/release-ci.yml`; review its results using `docs/platforms.md`.
  No completed platform result table is recorded there yet.
- The preparation gate exits 0 with `GATE GREEN`, but its lint standard step
  reports existing exception-count baseline mismatches for
  `examples/validation_report.rs` and `tests/jacobi_complex.rs`. Review these
  before publishing; this release row leaves those protected files unchanged.

## Later scope

PLAN.md defers Weierstrass `p`, `p'`, `g2`, `g3`; theta modular transformations
above `abs(q) = 0.6`; Jacobi parameters outside `[0, 1]`; incomplete elliptic
integrals; theta derivatives; `E2`; lattice sums; the Python package, calculator
pages, C ABI and other languages; and the owner's platform matrix (release CI is configured, with results still to record).

## Package inventory

Captured with `cargo package --offline --locked --list --allow-dirty` during preparation.
Cargo generates `Cargo.toml.orig` for the archive. Recheck from the clean release
checkout after the owner makes any packaging changes.

Both `tests/fixtures/` and `tools/` are included in this package inventory.
The fixture files are about 300 kB; the owner decides whether to keep them.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.github/workflows/release-ci.yml`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/platforms.md`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-a95ce2a1b5e34ad7b41e0fd8b077fa2c.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/dedekind_eta.yaml`
- `spec/eisenstein.yaml`
- `spec/ellipe.yaml`
- `spec/ellipk.yaml`
- `spec/jacobi.yaml`
- `spec/jacobi_am.yaml`
- `spec/jacobi_complex.yaml`
- `spec/klein_j.yaml`
- `spec/nome.yaml`
- `spec/parameter_from_nome.yaml`
- `spec/reduce_tau.yaml`
- `spec/theta.yaml`
- `src/complete.rs`
- `src/complex.rs`
- `src/error.rs`
- `src/eta.rs`
- `src/float.rs`
- `src/jacobi.rs`
- `src/jacobi_complex.rs`
- `src/lib.rs`
- `src/modular.rs`
- `src/modular_group.rs`
- `src/nome.rs`
- `src/theta.rs`
- `tests/common/mod.rs`
- `tests/complete.rs`
- `tests/eta.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/reduce.tsv`
- `tests/fixtures/reduce_f32.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/jacobi.rs`
- `tests/jacobi_complex.rs`
- `tests/modular.rs`
- `tests/modular_group.rs`
- `tests/nome.rs`
- `tests/replay_guard.rs`
- `tests/theta.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
- `tools/oracle/oracle.py`
