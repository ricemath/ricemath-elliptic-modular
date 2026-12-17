\name{modular_discriminant}
\alias{modular_discriminant}
\alias{modular_discriminant_f32}
\title{modular discriminant}
\usage{
modular_discriminant(tau)
modular_discriminant_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.}
}
\description{
Tells you the modular discriminant at tau. It is zero nowhere in the upper half plane, so you can divide by it.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: tau is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
}
\value{
A complex number.
}
