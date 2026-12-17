\name{jacobi_epsilon}
\alias{jacobi_epsilon}
\alias{jacobi_epsilon_f32}
\title{jacobi epsilon}
\usage{
jacobi_epsilon(u, m)
jacobi_epsilon_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (double, none): Finite.
- m (double, none): Finite, from 0 to 1.}
\item{m}{See the description. - u (double, none): Finite.
- m (double, none): Finite, from 0 to 1.}
}
\description{
Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The real Jacobi epsilon value. No unit.
}
