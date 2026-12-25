Plan: fix Ada theta (combined exponent for large imag arg) and Ada zeta/sigma precision per owner answer; keep tests, gate pieces only.
theta.adb: added combined-exponent branch for N=1 when 2H|Im W|>1 (done). next: build+run ada tests
ada tests: theta fix made 17/18 pass; doc example fails only on cwd target/ada (mkdir fixes)
