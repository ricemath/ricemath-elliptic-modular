\name{ellipf}
\alias{ellipf}
\alias{ellipf_f32}
\title{ellipf}
\usage{
ellipf(phi, m)
ellipf_f32(phi, m)
}
\arguments{
\item{phi}{See the description. - phi (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- m (double, none): Finite and at most 1.}
\item{m}{See the description. - phi (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- m (double, none): Finite and at most 1.}
}
\description{
Gives the first-kind elliptic integral up to the angle phi. You can use it when you need only part of the complete integral.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
