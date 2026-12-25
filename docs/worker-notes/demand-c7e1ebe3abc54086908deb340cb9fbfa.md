Plan: fix Ada theta (combined exponent for large imag arg) and Ada zeta/sigma precision per owner answer; keep tests, gate pieces only.
theta.adb: added combined-exponent branch for N=1 when 2H|Im W|>1 (done). next: build+run ada tests
ada tests: theta fix made 17/18 pass; doc example fails only on cwd target/ada (mkdir fixes)
theta fix already in HEAD via snapshot c5d2c611; Ada 18/18 pass. Next: gate steps for Ada format, Epsilon, rust ada_coverage clippy
rust ada_coverage: 3 pass; gnatformat fixed weierstrass_tests.adb
last: committing gnatformat fix; 18/18 Ada, ada_coverage 3 pass, clippy clean
