# Methods: theta.rs

Convention: nome `q = exp(i pi tau)`, principal branch `q^(1/4) = exp(ln(q) / 4)`; `z` is in radians; `q` and `tau` have no unit.
`theta1 = 2 q^(1/4) sum_{j>=0} (-1)^j q^(j(j+1)) sin((2j+1) z)`, `theta2 = 2 q^(1/4) sum_{j>=0} q^(j(j+1)) cos((2j+1) z)`,
`theta3 = 1 + 2 sum_{j>=1} q^(j^2) cos(2 j z)`, `theta4 = 1 + 2 sum_{j>=1} (-1)^j q^(j^2) cos(2 j z)`.

All functions share one private evaluator `theta(n, z, q, derivative, log_factor)`; the steps below are its steps.

Steps of the evaluator:
1. Inputs: `q` finite with `|q| < 1` (else `InvalidInput "q"`); `z` finite (else `InvalidInput "z"`); `|q| > 0.6` gives `Unsupported "q"`. `q = 0` returns `0, 0, 1, 1` for theta1 to theta4 and 0 for each derivative.
2. Reduction: `l = ln q`, `lam = -Re l`, `k = round(Im z / lam)`, `w = z + i k l`, `n1 = round(Re w / pi)`, `Re w = Re w - n1 pi`.
3. Series: each term is one complex `exp` of `l h^2 +- i 2h w` with `h = j + 1/2` (theta1, theta2) or `h = j` (theta3, theta4); the sum starts at 0 (theta1, theta2) or 1 (theta3, theta4). It stops after term `j >= 1` when `lam j (j-1) >= (MANTISSA_DIGITS + 4) ln 2` (plus `ln(1 + 2h)` for a derivative); after 200 terms `Error::NoConvergence`.
4. Factor: `f = exp(-k^2 l - 2 i k w)`, sign `(-1)^k` for theta1 and theta4, times `(-1)^n1` for theta1 and theta2. For a derivative the sum is `S' - 2 i k S`. The result is `f S` with the sign; a non-finite part gives `Error::NoValue`.

Source: the series are the definitions of the four functions in the convention above; the shift rules of step 2 and 4 follow from `theta(z + pi)` and `theta(z + pi tau)` quasi-periodicity. No source text was read for them yet, so each function stays in docs/missing-citations.txt.

## theta1
Calculates `theta1(z, q)` (odd, sine series). Evaluator with `n = 1`; terms `(a - b)(0, -1)` with `(-1)^j`. Range: finite `z`, `|q| <= 0.6`; errors `InvalidInput`, `Unsupported`, `NoConvergence`, `NoValue`.

## theta2
Calculates `theta2(z, q)` (half-integer cosine series). Evaluator with `n = 2`; terms `a + b`. Range and errors as theta1.

## theta3
Calculates `theta3(z, q)`. Evaluator with `n = 3`; terms `a + b`, start 1. Range and errors as theta1.

## theta4
Calculates `theta4(z, q)`. Evaluator with `n = 4`; terms `(a + b)(-1)^j`, start 1. Range and errors as theta1.

## theta1_prime
Calculates `d theta1 / dz`. Evaluator with `n = 1` and `derivative = true`; terms `(a + b) 2h`. Range and errors as theta1; `q = 0` gives 0.

## theta2_prime
Calculates `d theta2 / dz`. Evaluator with `n = 2`, `derivative = true`; terms `(a - b) 2 i h`. Range and errors as theta1; `q = 0` gives 0.

## theta3_prime
Calculates `d theta3 / dz`. Evaluator with `n = 3`, `derivative = true`; terms `(a - b) 2 i h`. Range and errors as theta1; `q = 0` gives 0.

## theta4_prime
Calculates `d theta4 / dz`. Evaluator with `n = 4`, `derivative = true`; terms `(a - b) 2 i h (-1)^j`. Range and errors as theta1; `q = 0` gives 0.

## theta_tau
Calculates the four values `[theta1, theta2, theta3, theta4](z, exp(i pi tau))` for any `tau` with `Im tau > 0`, also when `|q| > 0.6`.

Steps that the code does:
1. `tau` and `z` must be finite and `Im tau > 0` (else `InvalidInput "tau"` or `"z"`).
2. Repeat at most 64 times: shift `Re tau` to `[-1/2, 1/2]` by `shift = round(Re tau)`. The factor of theta1 and theta2 gets `i pi (shift mod 8) / 4`; an odd shift exchanges theta3 and theta4.
3. If `Im tau >= 0.17`: evaluate the four series with `ln q = i pi tau` given directly to the evaluator (no `q` checks), and return.
4. Else apply the inversion `tau -> -1/tau`, `z -> z / tau`: the factor gets `-ln(-i tau) / 2 - i z^2 / (pi tau)` (the Poisson sum form), theta1 gets `+ i pi / 2` more, and theta2 and theta4 exchange. A non-finite value gives `Error::NoValue`.
5. After 64 rounds: `Error::Unsupported "tau"`.

Range and errors: `InvalidInput`, `NoValue`, `Unsupported`, and the evaluator errors.
Source: the inversion is the Poisson summation of `exp(i pi tau x^2 + 2 i z x)`; no source text was read for it yet.

