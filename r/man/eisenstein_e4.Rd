\name{eisenstein_e4}
\alias{eisenstein_e4}
\alias{eisenstein_e4_f32}
\title{eisenstein e4}
\usage{
eisenstein_e4(tau)
eisenstein_e4_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.}
}
\description{
Tells you the Eisenstein series E4 at tau. You need it when you build the j-invariant or the shape of a lattice.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: tau is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
}
\value{
A complex number.
}
