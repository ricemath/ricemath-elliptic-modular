/^| D3.1 |/c\| D3.1 | SKIPPED | the matrix is run for ellipk, ellipe, nome, parameter_from_nome and the real Jacobi functions only; the full per-argument grid of every signature is not written; see finding F3 |
/^| D3.2 |/c\| D3.2 | yes | k_e_edges_both_types passes f64+f32 (K(1) NoValue, E(1)=1, m>1 and nonfinite InvalidInput, tiny, very negative, 1-eps) |
/^| D3.3 |/c\| D3.3 | yes | nome_edges_both_types passes f64+f32 (0, neighbours of 1/2, 1, q=0.9, out-of-domain InvalidInput m or q) |
/^| D3.4 |/c\| D3.4 | yes | jacobi_real_edges_both_types passes f64+f32 (m=0, m=1, m=0.99, u near K, 3K and 40) |
/^| D3.7 |/c\| D3.7 | yes | theta_large_z_both_types passes f64+f32 (shifts by n*pi up to n=20, sign and phase kept) |
/^| D3.9 |/c\| D3.9 | SKIPPED | error_witnesses_both_types shows the Unsupported tau witness at 2^MANTISSA_DIGITS; no NoConvergence witness was found, so the iteration bound is unresolved |
/^| D3.12 |/c\| D3.12 | yes | error_witnesses_both_types: InvalidInput, Unsupported and NoValue have public inputs; NoConvergence reachability is reported unresolved (no witness found) |
/^| D4.1 |/c\| D4.1 | yes | k_e_identities_both_types passes f64+f32 (K rises, E falls on 39 points); k_e_edges_both_types checks K(0)=E(0)=pi/2 and E(1)=1 |
/^| D4.2 |/c\| D4.2 | yes | k_e_identities_both_types passes f64+f32 (Legendre relation on 39 points) |
/^| D4.5 |/c\| D4.5 | yes | jacobi_real_edges_both_types passes f64+f32 (parity, periods 4K and 2K, sin am, cos am, am(u+2K)); conjugation by complex_jacobi_edges_both_types |
/^| D4.8 |/c\| D4.8 | yes | eta_identities_both_types passes f64+f32 (eta(tau+1), eta(-1/tau), eta(i) against libm tgamma); the root is checked in fresh_reduction |
/^| D4.10 |/c\| D4.10 | yes | eta_identities_both_types passes f64+f32 (Delta=eta^24, 1728 Delta=E4^3-E6^2) |
/^| D4.20 |/c\| D4.20 | yes | complex_ops_both_types passes f64+f32 (conj, abs, sqrt branch, exp/ln, scaled division near MAX/2) |
