\name{euler_factor}
\alias{euler_factor}
\title{euler_factor}
\usage{
euler_factor(a_p, p, good, s)
}
\arguments{
\item{a_p}{a_p, the Frobenius trace: a whole number.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
\item{good}{good: 1 for a prime of good reduction, 0 for a bad prime.}
\item{s}{s, a finite real number.}
}
\description{
Gives the local factor of the L-series at the prime p and the real number s.

It fails with an elliptic_error when: An input is outside its limits, for example good is not 0 or 1.
}
\value{
A real number, no unit.
}
