\name{jacobi_sn}
\alias{jacobi_sn}
\alias{jacobi_sn_f32}
\title{jacobi sn}
\usage{
jacobi_sn(u, m)
jacobi_sn_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: u is not finite. m is not a number from 0 to 1.
}
\value{
A real number from -1 to 1.
}
