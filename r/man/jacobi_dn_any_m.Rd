\name{jacobi_dn_any_m}
\alias{jacobi_dn_any_m}
\alias{jacobi_dn_any_m_f32}
\title{jacobi dn any m}
\usage{
jacobi_dn_any_m(u, m)
jacobi_dn_any_m_f32(u, m)
}
\arguments{
\item{u}{See the description. - u (double, none): Finite; its scaled value must also be finite.
- m (double, none): Any finite number.}
\item{m}{See the description. - u (double, none): Finite; its scaled value must also be finite.
- m (double, none): Any finite number.}
}
\description{
Gives the Jacobi dn value for any finite parameter m. Use it when m can lie outside 0 to 1.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits, or the Landen iteration reaches its limit.
}
\value{
The real Jacobi dn value. No unit.
}
