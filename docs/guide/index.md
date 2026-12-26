# Choose an elliptic or modular function

Find a Rust how-to guide for complete elliptic integrals, the elliptic nome, Jacobi elliptic and theta functions, or modular functions of a period ratio tau.

## What you can compute

These task groups follow the [README](../../README.md#what-you-can-compute).

- [Compute complete elliptic integrals K and E from parameter m](complete-elliptic-integrals-from-parameter.md): Evaluate the first-kind and second-kind complete integrals by the AGM.
- [Convert between elliptic nome q and parameter m](elliptic-nome-and-parameter.md): Convert a real parameter to a nome or recover the parameter with theta-null sums.
- [Compute real Jacobi sn, cn, dn and amplitude](real-jacobi-elliptic-functions.md): Evaluate the real elliptic sine, cosine, delta amplitude and continuous amplitude by descending Landen steps.
- [Compute complex Jacobi sn, cn and dn](complex-jacobi-elliptic-functions.md): Evaluate a complex elliptic argument with Jacobi addition formulas.
- [Compute Jacobi theta functions from a complex nome](jacobi-theta-functions-from-nome.md): Sum θ₁ through θ₄ using a complex angle and nome.
- [Reduce tau to the modular fundamental domain](reduce-tau-to-fundamental-domain.md): Obtain the reduced period ratio, integer matrix and eta-root index for SL(2, Z).
- [Compute Dedekind eta, Eisenstein series, discriminant and Klein j](modular-functions-from-tau.md): Evaluate η, E4, E6, Δ and the j-invariant at the original tau using reduction internally.

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a standard deviation and get the standard deviation of the result.

## Which function do I need?

| Question or search terms | Function to call | Guide |
|---|---|---|
| How do I compute the complete elliptic integral of the first or second kind, K(m) or E(m), using the arithmetic-geometric mean? | `ellipk`, `ellipe` | [Complete integrals from parameter m](complete-elliptic-integrals-from-parameter.md) |
| I have a modulus k. Where do I pass k squared, the parameter m? | `ellipk`, `ellipe` take m = k² | [Parameter and modulus conventions](complete-elliptic-integrals-from-parameter.md) |
| How do I convert m to elliptic nome q, or invert q to m? | `nome`, `parameter_from_nome` | [Nome and parameter conversion](elliptic-nome-and-parameter.md) |
| How do I compute real elliptic sine sn, elliptic cosine cn, delta amplitude dn, or the inverse-F amplitude am? | `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am` | [Real Jacobi functions and amplitude](real-jacobi-elliptic-functions.md) |
| How do I evaluate Jacobi sn, cn and dn at z = x + iy? | `jacobi_sn_cn_dn_complex`, `jacobi_sn_complex`, `jacobi_cn_complex`, `jacobi_dn_complex` | [Complex Jacobi functions](complex-jacobi-elliptic-functions.md) |
| How do I compute Jacobi theta1, theta2, theta3, theta4, or θ₁ through θ₄ from q = exp(iπ tau)? | `theta1`, `theta2`, `theta3`, `theta4` | [Theta functions from nome](jacobi-theta-functions-from-nome.md) |
| How do I find the SL(2, Z) fundamental domain, Möbius matrix or eta multiplier root for a period ratio? | `reduce_tau`, then `Reduced::automorphy_factor` | [Reduce tau and inspect the matrix](reduce-tau-to-fundamental-domain.md) |
| How do I evaluate Dedekind eta η, normalized Eisenstein E4 and E6, modular discriminant Delta, or the Klein j-invariant? | `dedekind_eta`, `eisenstein_e4`, `eisenstein_e6`, `modular_discriminant`, `klein_j` | [Modular functions from tau](modular-functions-from-tau.md) |

All README task groups have pages. Each page lists input units, domains, errors, measured fixture accuracy and a runnable example.
For installation, input types and no_std, see the [README](../../README.md#handle-errors-and-choose-input-types).
For validation routes and conventions, see the [plan](../../PLAN.md#sources-and-validation-routes) and [validation report](../validation-report.json).
