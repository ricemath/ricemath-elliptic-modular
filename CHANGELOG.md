# Changelog

## Unreleased

- Local Python ctypes package in f64 and f32, with fixture replay, thread checks, and a checked example in `docs/python.md` (not published, no wheel).
- WebAssembly module and private JavaScript wrapper in f64 and f32, with build instructions and a gate-checked Node example in `docs/wasm.md` (not published).
- C library `capi/` (stateless, static and shared library, `no_std` static library, error details, generated header `capi/include/ricemath_elliptic.h`, the functions listed in `docs/c-api.md` in f64 and f32, not published).

## 0.1.0 (not yet published)

- Complete elliptic integrals: `ellipk`, `ellipe` for finite `m <= 1`.
- Nome and inverse: `nome`, `parameter_from_nome`.
- Real Jacobi functions: `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am`.
- Complex Jacobi functions: `jacobi_sn_cn_dn_complex`, `jacobi_sn_complex`,
  `jacobi_cn_complex`, `jacobi_dn_complex`.
- Theta functions: `theta1`, `theta2`, `theta3`, `theta4` for complex arguments and `abs(q) <= 0.6`.
- Modular functions: `reduce_tau`, `dedekind_eta`, `eisenstein_e4`, `eisenstein_e6`,
  `modular_discriminant`, `klein_j`.
- All 23 functions exported at the crate root and in their modules; sealed `Float` trait,
  `Complex`, `Error`, and `THETA_Q_MAX`; f32 and f64, no allocation, libm, and no_std support.
- [Validation report](docs/validation-report.json): measured route O fixture errors for both types;
  the gate reproduces and compares it. Fixtures also support independent route S checks in the
  generator, scipy route X where available, and route P property tests in Rust.
- [Owner release checklist](docs/release-checklist-0.1.md); publishing remains disabled.
