# Methods: uncertain.rs

Here an input is a value with a standard deviation (`Measured`), and the first-order law gives the standard deviation of the output. The count of public functions is 10 here (the task text says 9; the code decides).

## Measured::new
Makes a measured value from `value` and `std_dev` (both in the unit of the input).
Steps: if `std_dev >= 0` and finite, store both; else `UncertainError::BadStdDev`. The value itself is not checked here; the function that uses it checks its range.
Source: definition of this library.

## Measured::exact
Makes a measured value with `std_dev = 0`. No error. Source: definition of this library.

## Measured::value
Returns the stored value. Source: definition of this library.

## Measured::std_dev
Returns the stored standard deviation. Source: definition of this library.

## propagate_std_dev
Calculates `u_y = sqrt(sum_i sum_j g_i u_i g_j u_j r_ij)` for the gradient `g`, the standard deviations `u` and the correlation matrix `r` (identity when `r` is `None`); `u_y` has the unit of the output.

Steps that the code does:
1. For each input `u_i` must be `>= 0` and finite, else `UncertainError::BadStdDev`. If `u_i > 0`, `g_i` must be finite, else `UncertainError::Unavailable`; the weight is `w_i = g_i u_i` (an input with `u_i = 0` has weight 0, so an infinite gradient there does not matter).
2. Sum `w_i w_j r_ij` in `f64` over all pairs; with no matrix only the diagonal, with `r_ii = 1`. A negative sum (rounding) is set to 0.
3. The result is `sqrt(sum)` in `f64`, rounded once to `T`; a non-finite value gives `UncertainError::Unavailable`.

Derivation: let `y = f(x)` and expand to first order, `y - y0 = sum_i g_i (x_i - x0_i)`. Then `Var(y) = E[(sum_i g_i d_i)^2] = sum_i sum_j g_i g_j Cov(x_i, x_j)` and `Cov(x_i, x_j) = r_ij u_i u_j`. Taking the square root gives the formula. It is exact for a linear `f` and a first-order approximation otherwise. The matrix `r` is not checked here; use `check_correlation`.

## check_correlation
Checks that `r` is a correlation matrix: finite, unit diagonal, symmetric and positive semidefinite (tolerance `1e-12`, no unit).

Steps that the code does:
1. Copy `r` to `f64`; a value that is not finite gives `UncertainError::BadCorrelation`.
2. The diagonal must be 1 and `r_ij = r_ji` within the tolerance; else `BadCorrelation`.
3. A Cholesky-style pass by columns `j`: `d = r_jj - sum_k l_jk^2`; `d < -tol` is refused. If `d <= tol` the pivot is zero and each `r_ij - sum_k l_ik l_jk` below must be within the tolerance of 0, else refused; if not, `l_jj = sqrt d` and `l_ij = (r_ij - sum_k l_ik l_jk) / l_jj`.

Derivation: a symmetric matrix is positive semidefinite exactly when a factorization `r = L L^T` with real `L` exists. Column by column, `l_jj^2 = r_jj - sum_k l_jk^2` must be `>= 0`. If it is 0, the column of `L` below the pivot must be 0, so `r_ij = sum_k l_ik l_jk` must hold, which is the test of step 3. The tolerance lets rounding errors pass.

## near_limit
Calculates a warning for a nominal input that comes within two standard deviations of a limit.
Steps: `check_range(nominal, lo, hi)` (error `UncertainError` for a value outside); if `nominal - 2 u < lo` or `nominal + 2 u > hi` return the warning `NearLimit` for the input, else `None`.
Source: definition of this library (the factor 2 is a rule of the library, not a published constant).

## seam
Decides what the output std_dev is when the value has a step (a seam between two methods) near the nominal input.
Steps: `s = |step|`; if `s` and `u` are finite and `s <= 0.01 u`, the result is a `Corner`: `std_dev = u + s`, `scale = (u + s) / u` (1 when `u = 0`) and a `NearLimit` warning; else `Jump`, an `Unavailable` error "the value jumps across a seam".
Source: definition of this library (the 0.01 is a rule of the library).

## require_slope
Checks that an input with `std_dev > 0` has a finite derivative.
Steps: if `std_dev > 0` and the derivative is not finite, return `Unavailable` with a reason that names the input (`m`, `n`, `phi`, `x`, `y`, `z`, `p`, or a general text); else `Ok`.
Source: definition of this library.

## round_once
Converts an `f64` value to `T` with one rounding (`T::from_f64`). No error. Source: definition of this library.
