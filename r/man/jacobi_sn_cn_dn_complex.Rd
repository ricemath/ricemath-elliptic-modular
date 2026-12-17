\name{jacobi_sn_cn_dn_complex}
\alias{jacobi_sn_cn_dn_complex}
\alias{jacobi_sn_cn_dn_complex_f32}
\title{jacobi sn cn dn complex}
\usage{
jacobi_sn_cn_dn_complex(z, m)
jacobi_sn_cn_dn_complex_f32(z, m)
}
\arguments{
\item{z}{See the description. - z (a complex number, no unit): both parts must be finite.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
\item{m}{See the description. - z (a complex number, no unit): both parts must be finite.
- m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: A part of z is not finite. m is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.
}
\value{
Three complex numbers: sn, cn and dn.
}
