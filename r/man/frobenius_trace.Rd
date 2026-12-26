\name{frobenius_trace}
\alias{frobenius_trace}
\title{frobenius_trace}
\usage{
frobenius_trace(p, count)
}
\arguments{
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
\item{count}{count, the number of points: a whole number from 0 to 2^53.}
}
\description{
Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.

It fails with an elliptic_error when: The trace is larger than 2 sqrt(p) in size, or p is not prime.
}
\value{
A real number that holds a whole number.
}
