\name{jacobi_sn_cn_dn}
\alias{jacobi_sn_cn_dn}
\alias{jacobi_sn_cn_dn_f32}
\title{jacobi sn cn dn}
\usage{
jacobi_sn_cn_dn(u, m)
jacobi_sn_cn_dn_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - u (the argument, no unit): any finite real number.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: u is not finite. m is not a number from 0 to 1. It can fail when the iteration does not settle.
}
\value{
Three real numbers: sn, cn and dn.
}
