\name{theta3}
\alias{theta3}
\alias{theta3_f32}
\title{theta3}
\usage{
theta3(z, q)
theta3_f32(z, q)
}
\arguments{
\item{z}{See the description. - z (a complex number, no unit): both parts must be finite.
- q (the nome, no unit): a complex number. Its size must be 0.6 or less (THETA_Q_MAX).}
\item{q}{See the description. - z (a complex number, no unit): both parts must be finite.
- q (the nome, no unit): a complex number. Its size must be 0.6 or less (THETA_Q_MAX).}
}
\description{
Tells you the value of the theta function number 3 at the point z. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: q has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of q is more than 0.6 (not supported in this release).
}
\value{
A complex number.
}
