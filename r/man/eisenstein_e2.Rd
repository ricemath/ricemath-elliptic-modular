\name{eisenstein_e2}
\alias{eisenstein_e2}
\alias{eisenstein_e2_f32}
\title{eisenstein e2}
\usage{
eisenstein_e2(tau)
eisenstein_e2_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives the Eisenstein series E2 at tau. You need it for formulas that include a correction under a modular step.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields re and im are the real and imaginary parts, each a real number. No unit.
}
