\name{jacobi_cn}
\alias{jacobi_cn}
\alias{jacobi_cn_f32}
\title{jacobi cn}
\usage{
jacobi_cn(u, m)
jacobi_cn_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: u is not finite. m is not a number from 0 to 1.
}
\value{
A real number from -1 to 1.
}
