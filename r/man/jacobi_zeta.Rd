\name{jacobi_zeta}
\alias{jacobi_zeta}
\alias{jacobi_zeta_f32}
\title{jacobi zeta}
\usage{
jacobi_zeta(u, m)
jacobi_zeta_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (double, none): Finite.
- m (double, none): Finite, from 0 to 1.}
\item{m}{See the description. - u (double, none): Finite.
- m (double, none): Finite, from 0 to 1.}
}
\description{
Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The real Jacobi zeta value. No unit.
}
