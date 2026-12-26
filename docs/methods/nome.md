# Methods: nome.rs

The nome of the parameter `m` is `q = exp(-pi K(1-m) / K(m))`; both `m` and `q` have no unit. The functions `nome_u`, `nome_propagate`, `parameter_from_nome_u` and `parameter_from_nome_propagate` are the uncertain forms and have the entries of their plain functions.

## nome
Calculates `q(m) = exp(-pi K'(m) / K(m))`, with `K(m) = K` and `K'(m) = K(1-m)` the complete integral of the first kind of parameter `m`.

Steps that the code does:
1. `m` must be finite and in `[0, 1]`, else `Error::InvalidInput` `"m"`. For `m = 0` and `m = 1` the result is `m` (exact).
2. For `m <= 1/2` (series branch): `kp = sqrt(1 - m)`, `r = sqrt(kp)`, `lam = m / (2 (1 + kp) (1 + r)^2)` (this is `l = (1 - sqrt kp) / (2 (1 + sqrt kp))`), then `q = l (1 + 2 l^4 + 15 l^8 + 150 l^12 + 1707 l^16)` by Horner's rule in `l^4`.
3. For `m > 1/2` (AGM branch): `g1 = agm(1, sqrt(1 - m))`, `g2 = agm(1, sqrt(m))`, `q = exp(-pi g1 / g2)`. Here `K = pi / (2 g1)` and `K' = pi / (2 g2)`, so `K'/K = g1 / g2`. Errors of `agm` pass through.
4. A non-finite result gives `Error::NoValue`.

Range and errors: `InvalidInput m`, `NoConvergence` or `NoValue` from the AGM, `NoValue`.
Source: the series in `l` and the AGM form of `K` are the textbook forms that the spec names (DLMF chapters 20 and 22). The identity `1 - kp = m / (1 + kp)` links the written form of `l` to the form in the code. No source text was read for the series coefficients yet, so the function stays in docs/missing-citations.txt.

## parameter_from_nome
Calculates the inverse `m(q) = (theta2(0, q) / theta3(0, q))^4` for a real nome `q` in `[0, 1]`.

Steps that the code does:
1. `q` must be finite and in `[0, 1]`, else `Error::InvalidInput` `"q"`. `q = 0` gives exactly 0; `q >= 0.9` gives exactly 1.
2. Sums with the powers `q^(n^2)` and `q^(n(n+1))`: `s3 = 1 + 2 sum_{n>=1} q^(n^2)` and `s2 = sum_{n>=0} q^(n(n+1))`; at most 60 terms, stop when `q^(n^2) < EPSILON / 8`; else `Error::NoConvergence`.
3. `theta2(0, q) = 2 q^(1/4) s2`, so `m = 16 q (s2 / s3)^4`.
4. A non-finite result gives `Error::NoValue`.

Range and errors: `InvalidInput q`, `NoConvergence`, `NoValue`. Near 1 the result rounds to 1, so a round trip through `nome` can differ.
Source: the theta-null quotient is the definition of the modulus in terms of the nome (DLMF chapter 20); no source text was read for it yet.
