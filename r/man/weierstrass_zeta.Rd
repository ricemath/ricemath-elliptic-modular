\name{weierstrass_zeta}
\alias{weierstrass_zeta}
\alias{weierstrass_zeta_f32}
\title{weierstrass zeta}
\usage{
weierstrass_zeta(z, tau)
weierstrass_zeta_f32(z, tau)
}
\arguments{
\item{z}{See the description. - z (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
\item{tau}{See the description. - z (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives the Weierstrass zeta value at z for periods 1 and tau. Its rate of change is minus Weierstrass p.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts, each a real number. No unit.
}
