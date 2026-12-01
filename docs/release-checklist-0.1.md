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
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, without
  a build using the 1.85 toolchain.
- No CI workflow; adding one remains an owner step. Speed is not measured.

## Later scope

PLAN.md defers Weierstrass `p`, `p'`, `g2`, `g3`; theta modular transformations
above `abs(q) = 0.6`; Jacobi parameters outside `[0, 1]`; incomplete elliptic
integrals; theta derivatives; `E2`; lattice sums; the Python package, calculator
pages, C ABI and other languages; and the owner's platform matrix.

## Package inventory

Captured with `cargo package --offline --locked --list --allow-dirty` during preparation.
Cargo generates `Cargo.toml.orig` for the archive. Recheck from the clean release
checkout after the owner makes any packaging changes.

