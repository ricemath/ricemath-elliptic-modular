\name{weierstrass_g3}
\alias{weierstrass_g3}
\alias{weierstrass_g3_f32}
\title{weierstrass g3}
\usage{
weierstrass_g3(tau)
weierstrass_g3_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives the lattice value g3 for periods 1 and tau. Use it with g2 in the equation for the Weierstrass function.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts, each a real number. No unit.
}
