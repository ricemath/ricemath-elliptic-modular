\name{klein_j}
\alias{klein_j}
\alias{klein_j_f32}
\title{klein j}
\usage{
klein_j(tau)
klein_j_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.}
}
\description{
Tells you the Klein j-invariant at tau. You need it to know if two lattices have the same shape: equal shapes give equal j.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: tau is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
}
\value{
A complex number. It is 1728 at tau = i.
}
