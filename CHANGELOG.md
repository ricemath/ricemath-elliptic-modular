# Changelog

## Unreleased

- Repository seeded from the ricemath-cosmo seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), the `Complex` type, `Error` with its input checks.
- `ellipk` and `ellipe` (AGM) for every finite `m <= 1`, and `reduce_tau` (reduction to the fundamental
  domain of the modular group, with the matrix and the eta root), with unit tests and the replay of every
  fixture row (f64 and f32).
- Stub modules and specs for the other 20 functions; fixtures for all of them with an mpmath oracle, an
  independent second route, scipy values and tolerance factors from a float mirror; fixture and spec checks
  in the gate.
