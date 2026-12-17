\name{jacobi_sn_cn_dn_any_m}
\alias{jacobi_sn_cn_dn_any_m}
\alias{jacobi_sn_cn_dn_any_m_f32}
\title{jacobi sn cn dn any m}
\usage{
jacobi_sn_cn_dn_any_m(u, m)
jacobi_sn_cn_dn_any_m_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (double, none): Finite; its scaled value must also be finite.
- m (double, none): Any finite number.}
\item{m}{See the description. - u (double, none): Finite; its scaled value must also be finite.
- m (double, none): Any finite number.}
}
\description{
Gives the three Jacobi values sn, cn and dn for any finite parameter m. Use it when m can lie outside 0 to 1.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits, or the Landen iteration reaches its limit.
}
\value{
Fields sn, cn and dn are the three real Jacobi values, each a real number. No unit.
}
