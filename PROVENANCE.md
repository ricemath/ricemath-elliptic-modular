# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S: `ellipk`, `ellipe`, `qfrom`, `mfrom`, `ellipfun`, `ellipf`, `jtheta`, `kleinj`, `eta`, `agm`, `diff`), imported by `tools/oracle/oracle.py`; source not read |
| scipy (`scipy.special`) | 1.16.3 | BSD-3-Clause | documentation | route X values (`ellipk`, `ellipe`, `ellipj`); source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| NIST Digital Library of Mathematical Functions, chapters 19 to 23 | as published | not code | text | source of definitions (facts and formulas only; no text is copied). Planned reading of sections 19.2, 19.8, 19.16, 19.25, 20.2, 20.4, 20.7, 20.9, 22.2, 22.5, 22.6, 22.8, 22.15 to 22.17, 22.20, 23.2, 23.6, 23.9, 23.10, 23.15, 23.18 and 27.14. Date of the reading: none yet. On 2026-12-24 dlmf.nist.gov was not an allowed host, so no page was read and every DLMF citation stays `read: none` |
| Silverman, The Arithmetic of Elliptic Curves, 2nd ed. 2009; Cohen, A Course in Computational Algebraic Number Theory, 1993; Schoof, Math. Comp. 44, 1985 | as published | not code | not read | named in `spec/curve.yaml` with `read: via` (the formulas come from the work description); no text was opened |

The Rust code is written new from the mathematical definitions (the AGM form of the complete elliptic
integrals, the descending Landen transformation, the addition formulas of the Jacobi functions, the theta
series and their quasi-periodicity, the q-series of the Eisenstein series, the eta product and the
transformations under the modular group). No upstream code is ported. The code of mpmath and scipy was not
read and is not written from memory.

There is no independent elliptic-function package among the validation routes other than mpmath and scipy.
Route S of the generator (a second calculation in mpmath that does not use the same mpmath function) takes
that place.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL
and any other GPL or LGPL code. Their existence may be named;
their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of mpmath or of scipy while writing this repository. Nothing was downloaded.

## Citations

The specifications in `spec/` record each citation with its source, locator and read state.
All citations record `read: none` at this time. These citations do not claim that the source text was read.

| Source | Used for | Locator | Read |
|---|---|---|---|
| NIST Digital Library of Mathematical Functions, chapters 19, 20, 22, 23 and 27 as the specs name them | definitions | missing | none |
| Standard AGM, descending Landen, Jacobi addition and imaginary transformations, theta-null formulas and quasi-periodicity, modular reduction, eta product and Eisenstein q-series | named mathematical definitions | missing | none |
| mpmath 1.3.0 (BSD-3-Clause): ellipk, ellipe, qfrom, mfrom, ellipfun, ellipf, jtheta, kleinj and eta | reference values and generator cross-checks only | missing | none |
| scipy.special 1.16.3 (BSD-3-Clause): ellipk, ellipe and ellipj | reference values only | missing | none |
| NumPy 2.3.5 (BSD-3-Clause) | float mirror for tolerance factors; a role, not a source-text citation | not applicable | none |

Licence: **MIT OR Apache-2.0**, as `Cargo.toml` declares. See `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

### DLMF: not yet checked at the source

The 21 specs `dedekind_eta`, `eisenstein`, `eisenstein_e2`, `ellipe`, `ellipk`, `incomplete`, `jacobi`, `jacobi_am`,
`jacobi_any_m`, `jacobi_complex`, `jacobi_inverse`, `klein_j`, `nome`, `parameter_from_nome`, `reduce_tau`, `theta`,
`theta_prime`, `theta_tau`, `third_kind`, `weierstrass` and `weierstrass_zeta` cite the DLMF. None of these
citations is checked at the source yet: the formula and the code were not compared with an equation of the DLMF,
and no equation number is written. Each stays `read: none`. A later run that can read the pages sets
`read: direct` and the locator `Eq. <number>, https://dlmf.nist.gov/<section>#E<n>` per spec.
| https://dlmf.nist.gov/19.2 | 2026-12-26 | c1b6abeba20982ec43ffb545c6de4f196793374117250e0e91a53bf3bde53ea2 | not kept: docs/sources/dlmf/19.2.html |
| https://dlmf.nist.gov/19.4 | 2026-12-26 | 4ec5533e8f0026aeaf0542ce9433311eb5931aaccc62527f975cd4f7f7bc12b2 | not kept: docs/sources/dlmf/19.4.html |
| https://dlmf.nist.gov/19.7 | 2026-12-26 | cc2bde323d05cfdefaa2f3e53f3f36eecb2f64b22b823dfa239880c14b6d28ad | not kept: docs/sources/dlmf/19.7.html |
| https://dlmf.nist.gov/20.2 | 2026-12-26 | f587a8f466f75362de869a85d06e35ec1d0bb7fce373e80aac9a2a0e68ac4b1a | not kept: docs/sources/dlmf/20.2.html |
| https://dlmf.nist.gov/20.4 | 2026-12-26 | 7c331bf921a6dc0a1809c140120b42f24f9be367337f13d6a7b3f4d6a72e82bc | not kept: docs/sources/dlmf/20.4.html |
| https://dlmf.nist.gov/20.9 | 2026-12-26 | bc818cef942cde3d06b7d37beffbcad540d7465ef34d9fab9229cc1b27234c01 | not kept: docs/sources/dlmf/20.9.html |
| https://dlmf.nist.gov/22.2 | 2026-12-26 | c8be3eb79f8940f0b145f4aefdd99ff8ffc1e641283719ad1e9cb1e8b954d067 | not kept: docs/sources/dlmf/22.2.html |
| https://dlmf.nist.gov/22.3 | 2026-12-26 | 88c915b15d89a5f53039fc5cb3e5b845c175364ca7a186d09f690810557c44bf | not kept: docs/sources/dlmf/22.3.html |
| https://dlmf.nist.gov/22.4 | 2026-12-26 | 22884f6a4c76de99a7d5a4e2aa416d4c707d434fc0ccfeb69f40630f28bf6018 | not kept: docs/sources/dlmf/22.4.html |
| https://dlmf.nist.gov/22.15 | 2026-12-26 | 902c8a1869fa49dae7c50e024f005efbb691d3cc4f53f16e4c731dcc9147e3b2 | not kept: docs/sources/dlmf/22.15.html |
| https://dlmf.nist.gov/22.16 | 2026-12-26 | b946700cc14e2eeb955457580cf0a969b1e1b8efab2995735d7b18aba92ae210 | not kept: docs/sources/dlmf/22.16.html |
| https://dlmf.nist.gov/22.10 | 2026-12-26 | 12cd5bf8f2b36e07494b77c60678af0b4c39f7a4d336bd0e5d0f13cb09734cb1 | not kept: docs/sources/dlmf/22.10.html |
| https://dlmf.nist.gov/23.2 | 2026-12-26 | 5853a23ac9bc7e88bea677c81ae5b30d3d98ae7970920667a5b1d7890f1fefdf | not kept: docs/sources/dlmf/23.2.html |
| https://dlmf.nist.gov/23.3 | 2026-12-26 | 0bc080bf0ce0d1774103ab4bdfab7400c0c4c2b2d7f267d1fe622488a13976dc | not kept: docs/sources/dlmf/23.3.html |
| https://dlmf.nist.gov/23.4 | 2026-12-26 | fc179f9168c0d0a61dba2fe4d6d520d281d20f0934b0db0ee9d376d5e15c40e8 | not kept: docs/sources/dlmf/23.4.html |
| https://dlmf.nist.gov/23.6 | 2026-12-26 | de84aba78f8d5a776c581eb999ab7d25c6dd16e0e625b5a40fc2d240996a5481 | not kept: docs/sources/dlmf/23.6.html |
| https://dlmf.nist.gov/23.15 | 2026-12-26 | b8616a1436cd1b0cdb1386eeb266ba1f8c44d99f574cc45fb7f00543f5c544eb | not kept: docs/sources/dlmf/23.15.html |
| https://dlmf.nist.gov/23.17 | 2026-12-26 | b0a126fdd0f02aa02667534a28e216b992bb3822b80927cf8a636d1a4a3b0b21 | not kept: docs/sources/dlmf/23.17.html |
| https://dlmf.nist.gov/23.20 | 2026-12-26 | a481d21ebfe0574914097837d97df6807967815cce24a60925958cafa3f5ed8d | not kept: docs/sources/dlmf/23.20.html |
| https://dlmf.nist.gov/23.22 | 2026-12-26 | f31839f74f5520ac8eada47cb54823bc276d3b6afe54dfc3b663b0510756f37c | not kept: docs/sources/dlmf/23.22.html |
| https://dlmf.nist.gov/19.2 | 2026-12-26 | 38245d47c6281480ae5fa0db5328b5b49c3bcaa003a5745a1141eff5dc48cf68 | not kept: docs/sources/dlmf/19.2.html |
| https://dlmf.nist.gov/19.4 | 2026-12-26 | c1a812313b3be11621da3fe80a6f4f136ee9887513c3b528d553d4f53558ecb6 | not kept: docs/sources/dlmf/19.4.html |
| https://dlmf.nist.gov/19.7 | 2026-12-26 | a8e51bb48b22bbefa55409279041c6cb5212e1a7a32a0adfe30f0646af0c64d4 | not kept: docs/sources/dlmf/19.7.html |
| https://dlmf.nist.gov/20.2 | 2026-12-26 | 0ba6b7d6c0d79debdf7e9dde6575389c194f22a2e303a3354f580e1e6da2cfc8 | not kept: docs/sources/dlmf/20.2.html |
| https://dlmf.nist.gov/20.4 | 2026-12-26 | 02ff658296a9dd1a6be4355b8289c273836716822c6cd6c8a8a17eb27cfc0199 | not kept: docs/sources/dlmf/20.4.html |
| https://dlmf.nist.gov/20.9 | 2026-12-26 | d9193cca466b648d4241e7783872655db24a3752f85d6d7e360e3dce645e2728 | not kept: docs/sources/dlmf/20.9.html |
| https://dlmf.nist.gov/22.2 | 2026-12-26 | 1722a1143031597538c817fceb37e4c82a358d530d6579e0e3ffd59143ac2cd7 | not kept: docs/sources/dlmf/22.2.html |
| https://dlmf.nist.gov/22.3 | 2026-12-26 | 0de1b7872b5e2be4d570d04648697ca6bae55649d2d6b03d38c789b1f8c4f8bc | not kept: docs/sources/dlmf/22.3.html |
| https://dlmf.nist.gov/22.4 | 2026-12-26 | 39fdeb090cba76df5c6444f7ea67347874fdf8b174bbd48e76e306a60742486e | not kept: docs/sources/dlmf/22.4.html |
| https://dlmf.nist.gov/22.15 | 2026-12-26 | f509732f8b68307c380bf5d73ad79c025802f778351d4dfb3874e3c7a8efea38 | not kept: docs/sources/dlmf/22.15.html |
| https://dlmf.nist.gov/22.16 | 2026-12-26 | da4318b810b09806da6565703f5f1b3c7c7d9cf2c42bfdfd53d9c04c050fd41e | not kept: docs/sources/dlmf/22.16.html |
| https://dlmf.nist.gov/22.10 | 2026-12-26 | a9710981df34ab7a9531254e345894334343b5600c395b8e2cb86eebaf8765fc | not kept: docs/sources/dlmf/22.10.html |
| https://dlmf.nist.gov/23.2 | 2026-12-26 | 8ddc6e1e3fca85ba7994b91fb44f9dc66ce89282d4736a7b5d34a22b188da626 | not kept: docs/sources/dlmf/23.2.html |
| https://dlmf.nist.gov/23.3 | 2026-12-26 | 5bb5385b030a5ad6ad61ff0b2fd73b5de8ac18bfbbeb30a07d1bac2af4e49bce | not kept: docs/sources/dlmf/23.3.html |
| https://dlmf.nist.gov/23.4 | 2026-12-26 | d870b2853e38724dd97e18c9cb831270f4b3b6c01c81810b02861d294d385910 | not kept: docs/sources/dlmf/23.4.html |
| https://dlmf.nist.gov/23.6 | 2026-12-26 | 455a7936529f973b0cf1ec0d62565b1a4805ad9898cd757c24921dc83815d809 | not kept: docs/sources/dlmf/23.6.html |
| https://dlmf.nist.gov/23.15 | 2026-12-26 | d57d5497df1bf076fe8c17a8cc40d899834dd8ce29f97a4133d84845c3138421 | not kept: docs/sources/dlmf/23.15.html |
| https://dlmf.nist.gov/23.17 | 2026-12-26 | a911cea23a191a413042e1f4b2a11baea41c8daa99c0b7af3508cc4c56a1b3e8 | not kept: docs/sources/dlmf/23.17.html |
| https://dlmf.nist.gov/23.20 | 2026-12-26 | f96a1d18d8619657322f03307ac948e13997c86fea87130254eeadfcbdeba5ef | not kept: docs/sources/dlmf/23.20.html |
| https://dlmf.nist.gov/23.22 | 2026-12-26 | 46a702016bedc4fd5d54514c8cfeeb1f368d21cf1a3c133f523eb28f8051fd02 | not kept: docs/sources/dlmf/23.22.html |
