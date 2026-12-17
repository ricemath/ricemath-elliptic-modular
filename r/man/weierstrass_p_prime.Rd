\name{weierstrass_p_prime}
\alias{weierstrass_p_prime}
\alias{weierstrass_p_prime_f32}
\title{weierstrass p prime}
\usage{
weierstrass_p_prime(z, tau)
weierstrass_p_prime_f32(z, tau)
}
\arguments{
\item{z}{See the description. - z (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
\item{tau}{See the description. - z (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives the rate of change of Weierstrass p with z. It uses periods 1 and tau.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts, each a real number. No unit.
}
