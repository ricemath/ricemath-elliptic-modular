# Expansion after release 0.1 (row ELLIPTIC-SVERIF-3-EXPAND)

Docs only: no code, no fixture, no new file in `spec/`. Inputs read: `AGENTS.md`, `PLAN.md`, `PROVENANCE.md`, `spec/`,
the public items of `src/`. SKIPPED: download of upstream docstrings (not tried; the names of the upstream
functions come from the PLAN.md and spec/ texts, no upstream text was read). No reference value is typed here.

State at this base: every function of the PLAN.md "Later, not in 0.1" list that has a spec in `spec/` is
`status: implemented` (Weierstrass, incomplete integrals, theta derivatives, `E2`, `m` outside `[0, 1]`,
theta in tau). The siblings that remain are in the table (S rows) with the reason of PLAN.md and whether it holds.

Licences: mpmath, scipy, numpy are BSD-3-Clause (route O or X values only, no code read). DLMF (NIST) is a
formula source; its terms of use need one owner check before any text or table is quoted. No candidate needs data
with its own terms.

Size unit: one row = size m. "R" = Rust function with spec, oracle and fixtures. "B" = the done-bar bindings
(C, wasm, Go pure, Go cgo, ctypes, pyo3) for the function: 1 extra row for a function with a scalar signature.

| # | Kind | Name and signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `ellipk_modulus<T>(k: T) -> Result<T,Error>`, `ellipe_modulus`, `ellipk_complement<T>(m: T)` (K'(m) = K(1-m)) | Texts and tables give the modulus k or K', not m = k^2 (textbook topic; scipy `ellipkm1` is the same idea) | scipy 1.16.3 BSD-3 (route X: `ellipkm1`), O: mpmath `ellipk` | O, X | R 1 + B 1 | none |
| 2 | Convenience | `jacobi_twelve<T>(u: T, m: T) -> Result<[T;12],Error>` or `jacobi_pq(kind, u, m)` for cd, sd, nd, dc, nc, sc, ns, ds, cs, dn... | The other 9 Jacobi functions are quotients of sn, cn, dn; users want them without a lost digit near a zero (upstream mpmath `ellipfun` takes all 12 names) | mpmath 1.3.0 BSD-3; DLMF ch. 22 | O | R 2 + B 2 | a kind enum in the C API (owner check of the ABI) |
| 3 | Convenience | `jacobi_sn_cn_dn_nome<T>(u, q)` | Theta users hold q, not m (mpmath `ellipfun` has a `q=` input) | mpmath BSD-3 | O | R 1 + B 1 | none (calls `parameter_from_nome`) |
| 4 | Convenience | `weierstrass_p_periods<T>(z, w1, w2) -> Complex<T>` (and `p'`, `zeta`, `sigma`) | Users hold the periods of a lattice, not tau; p(z; w1, w2) = p(z/w1; tau)/w1^2 with tau = w2/w1 | DLMF ch. 23 (homogeneity) | O, P | R 2 + B 2 | tau = w2/w1 with Im > 0 check; sign of orientation decided by owner |
| 5 | Convenience | `weierstrass_p_invariants<T>(z, g2, g3)`, `lattice_from_invariants(g2, g3) -> (w1, w2)` | Elliptic-curve and ODE users hold g2, g3 (`y'^2 = 4x^3 - g2 x - g3`) | DLMF ch. 23; mpmath BSD-3 (O via its `ellipk`, `kleinj`) | O, P | R 3 + B 2 | complex AGM or the inverse of `klein_j` (candidate 11); research of branch choice |
| 6 | Convenience | `eisenstein_e4_nome<T>(q)`, `e6`, `delta`: input q = exp(2 pi i tau) | q-expansion users hold q (catalog scope word "q-expansions") | PLAN.md section scope; DLMF ch. 23 | O | R 1 + B 1 | none |
| 7 | Convenience | slice forms `ellipk_slice(&[T], &mut [T]) -> Result<(),Error>` (no allocation) for the complete integrals and the Jacobi functions | Batch calls from C, wasm and Go save the call cost (numpy ufunc style) | numpy 2.3.5 BSD-3, shape only | O | R 1 + B 2 | C ABI for arrays; error rule per element decided by owner |
| 8 | Sibling | `theta_nome_far<T>(z, q)` for 0.6 < \|q\| < 1 by the modular transformation | PLAN.md: `Unsupported` for \|q\| > 0.6 (theta series too slow). Reason holds for the q input; the tau input (`theta_tau`) already covers it | DLMF ch. 20 | O, P | R 2 + B 1 | `reduce_tau` exactness for tau = log(q)/(i pi) |
| 9 | Sibling | `jacobi_sn_cn_dn_complex_m` (complex m) and `ellipk_complex<T>(m: Complex<T>)` | PLAN.md: m is real. Reason (no oracle plan, branch cuts) still holds; mpmath `ellipk`, `ellipfun` take complex m | mpmath 1.3.0 BSD-3 | O | R 3 + B 2 | branch rule decision (owner); research |
| 10 | Sibling | lattice sums: `eisenstein_lattice<T>(k, w1, w2)` for all even k >= 4, with the q-series coefficients | PLAN.md: lattice sums later. Reason (not in the first scope) holds; only E4, E6, E2 exist | DLMF ch. 23 | O, P | R 2 + B 1 | k bound (no allocation: closed series by Bernoulli-free recursion needs a design) |
| 11 | Adjacent | `klein_j_inverse<T>(j: Complex<T>) -> Result<Complex<T>,Error>` (tau in the fundamental domain) | Users hold j (a curve's j-invariant), want tau (textbook topic: complex multiplication) | DLMF ch. 23; mpmath BSD-3 (O: root find of `kleinj`) | O, P | R 2 + B 1 | root-finding design; Newton with `klein_j` as P route |
| 12 | Adjacent | `heuman_lambda<T>(phi, m)`, `jacobi_zeta` exists; `legendre_chi` | Heuman Lambda gives the magnetic field of a loop and torsion (frequent use); no mpmath or scipy function | DLMF ch. 19 (formula via `carlson_rj`) | P, S only (no O) | R 1 + B 1 | an oracle: mpmath quad of the definition (new generator in `tools/oracle`, owner row) |
| 13 | Adjacent | `ellipse_perimeter(a, b)`, `pendulum_period(theta0, l, g)`, `arc_length` | The two most common uses of K and E; belongs to a geometry or physics crate, not here | textbook topics | O | R 1 + B 1 | owner choice of the crate (catalog crate for geometry or mechanics) |
| 14 | Adjacent | Arithmetic-geometric mean `agm(a, b)` public, real and complex | Used by every algorithm here; a user wants it (mpmath `agm`, scipy none) | mpmath 1.3.0 BSD-3 | O | R 1 + B 1 | owner choice: this crate or a special-functions-basics crate |
| 15 | Adjacent | Elliptic curve group law, point counts | Crypto and number theory users | textbooks | none here | not sized | belongs to a number-theory or crypto crate (not DISC-3); no work here |
| 16 | Adjacent | Hypergeometric 2F1 and Mathieu functions | K = pi/2 2F1(1/2,1/2;1;m); neighbours in the catalog | DLMF ch. 15, 28 | not here | not sized | other crates (hypergeometric, Mathieu); only a cross-check of K here |

Candidates 1, 3, 6 and 14 are pure wrappers: no new method, so the oracle exists and the fixtures come from the
existing generators with new column names (done by the owner's tools row; a function row may not touch `tools/`).

## Ranked list (best use per size first)

Draft specs are in `docs/sverif/proposed/`. Each line says what must be decided before work starts.

1. `ellipk_modulus` (cand. 1, `proposed/ellipk_modulus.yaml`): decide the names and whether `ellipk_complement` keeps full accuracy for m near 0 (needs the 1-m form).
2. `jacobi_from_nome` (cand. 3, `proposed/jacobi_from_nome.yaml`): decide whether `q >= 0.9` follows `parameter_from_nome` (value 1) or returns `NoValue`.
3. `jacobi_twelve` (cand. 2, `proposed/jacobi_twelve.yaml`): decide the C ABI form (array of 12 or a kind enum) and the zero-denominator rule.
4. `weierstrass_periods` (cand. 4, `proposed/weierstrass_periods.yaml`): decide the orientation rule when Im(w2/w1) < 0 (swap or error).
5. `weierstrass_invariants` (cand. 5, `proposed/weierstrass_invariants.yaml`): decide the branch of the lattice for g2, g3 and the oracle (owner check of candidate 11 first).
6. `heuman_lambda` (cand. 12, `proposed/heuman_lambda.yaml`): decide the oracle (quad of the definition), which needs a new generator.
7. Candidates 6, 7, 14 (no draft): wrappers; decide the owner's ABI rule for arrays (7) and the crate for `agm` (14).
8. Candidates 8, 9, 10, 11 (no draft): each needs research or a branch rule first.
9. Candidates 13, 15, 16: other crates; no work here until the owner names the crate.
