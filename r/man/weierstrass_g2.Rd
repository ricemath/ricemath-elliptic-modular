\name{weierstrass_g2}
\alias{weierstrass_g2}
\alias{weierstrass_g2_f32}
\title{weierstrass g2}
\usage{
weierstrass_g2(tau)
weierstrass_g2_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives the lattice value g2 for periods 1 and tau. Use it as a coefficient in the equation for the Weierstrass function.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts, each a real number. No unit.
}
