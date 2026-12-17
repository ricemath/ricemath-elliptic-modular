\name{jacobi_am}
\alias{jacobi_am}
\alias{jacobi_am_f32}
\title{jacobi am}
\usage{
jacobi_am(u, m)
jacobi_am_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Tells you the angle of the swing, in radians, that matches the input u. You need it when you want an angle and not a position.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: u is not finite. m is not a number from 0 to 1.
}
\value{
A real number, in radians.
}
