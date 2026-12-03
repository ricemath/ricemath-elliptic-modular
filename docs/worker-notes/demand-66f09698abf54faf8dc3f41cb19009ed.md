Plan: port Error.pm, Fixture.pm, Complex.pm and t/12-complex.t in perl/ only.
No fixture row names a complex function (values.tsv has none), so 0 complex rows replay; the test checks the fixture reader row counts and the Rust unit test edge inputs.
- Read src/error.rs, src/complex.rs, tests/common/mod.rs. Next: write the four files, edit EllipticModular.pm and MANIFEST, run the gate.
