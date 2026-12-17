\name{jacobi_dn}
\alias{jacobi_dn}
\alias{jacobi_dn_f32}
\title{jacobi dn}
\usage{
jacobi_dn(u, m)
jacobi_dn_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: u is not finite. m is not a number from 0 to 1.
}
\value{
A real number. It is never less than the square root of 1 - m.
}
