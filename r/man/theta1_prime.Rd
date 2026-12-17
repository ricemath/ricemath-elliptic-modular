\name{theta1_prime}
\alias{theta1_prime}
\alias{theta1_prime_f32}
\title{theta1 prime}
\usage{
theta1_prime(z, q)
theta1_prime_f32(z, q)
}
\arguments{
\item{z}{See the description. - z (rm_elliptic_complex, none): Both parts finite.
- q (rm_elliptic_complex, none): Both parts finite; size at most 0.6.}
\item{q}{See the description. - z (rm_elliptic_complex, none): Both parts finite.
- q (rm_elliptic_complex, none): Both parts finite; size at most 0.6.}
}
\description{
Gives the rate of change of theta 1 with z. Use it when you need a derivative in a theta formula.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts of the derivative, each a real number. No unit.
}
