\name{jacobi_arcdn}
\alias{jacobi_arcdn}
\alias{jacobi_arcdn_f32}
\title{jacobi arcdn}
\usage{
jacobi_arcdn(x, m)
jacobi_arcdn_f32(x, m)
}
\arguments{
\item{x}{See the description. - x (double, none): Finite, from sqrt(1 - m) to 1.
- m (double, none): Finite, above 0 and at most 1.}
\item{m}{See the description. - x (double, none): Finite, from sqrt(1 - m) to 1.
- m (double, none): Finite, above 0 and at most 1.}
}
\description{
Finds the real argument whose Jacobi dn value is x. It gives the principal inverse, which selects one answer when many answers are possible.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.
}
