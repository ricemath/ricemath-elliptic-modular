\name{automorphy_factor}
\alias{automorphy_factor}
\alias{automorphy_factor_f32}
\title{automorphy factor}
\usage{
automorphy_factor(r, tau)
automorphy_factor_f32(r, tau)
}
\arguments{
\item{r}{See the description. - tau (a complex number, no unit): the original point that you gave to reduce_tau. Both parts must be finite.}
\item{tau}{See the description. - tau (a complex number, no unit): the original point that you gave to reduce_tau. Both parts must be finite.}
}
\description{
Gives the number c * tau + d for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: It does not return an error.
}
\value{
A complex number.
}
