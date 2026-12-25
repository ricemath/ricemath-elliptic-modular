\name{sato_tate_angle}
\alias{sato_tate_angle}
\title{sato_tate_angle}
\usage{
sato_tate_angle(a_p, p)
}
\arguments{
\item{a_p}{a_p, the Frobenius trace: a whole number.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
}
\description{
Gives the angle whose cosine is a_p / (2 sqrt(p)). Over many primes these angles follow the Sato-Tate law.

It fails with an elliptic_error when: The trace is larger than 2 sqrt(p) in size, or p is not prime.
}
\value{
A real number in radians, from 0 to pi.
}
