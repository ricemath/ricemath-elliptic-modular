Plan: port Error.pm, Fixture.pm, Complex.pm and t/12-complex.t in perl/ only.
No fixture row names a complex function (values.tsv has none), so 0 complex rows replay; the test checks the fixture reader row counts and the Rust unit test edge inputs.
- Read src/error.rs, src/complex.rs, tests/common/mod.rs. Next: write the four files, edit EllipticModular.pm and MANIFEST, run the gate.
- 2026-12-03T07:47:17Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-66f09698abf54faf8dc3f41cb19009ed.md, perl/MANIFEST, perl/lib/Math/RiceMath/EllipticModular.pm, perl/lib/Math/RiceMath/EllipticModular/Complex.pm, perl/lib/Math/RiceMath/EllipticModular/Error.pm, perl/t/12-complex.t, perl/t/lib/Fixture.pm.
