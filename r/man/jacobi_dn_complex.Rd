\name{jacobi_dn_complex}
\alias{jacobi_dn_complex}
\alias{jacobi_dn_complex_f32}
\title{jacobi dn complex}
\usage{
jacobi_dn_complex(z, m)
jacobi_dn_complex_f32(z, m)
}
\arguments{
\item{z}{See the description. - z (a complex number, no unit): both parts must be finite.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - z (a complex number, no unit): both parts must be finite.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: A part of z is not finite. m is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.
}
\value{
A complex number.
}
