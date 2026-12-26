\name{l_coefficients}
\alias{l_coefficients}
\title{l_coefficients}
\usage{
l_coefficients(ap, bad)
}
\arguments{
\item{ap}{ap, the traces at the indices 1 to n: a vector of whole numbers.}
\item{bad}{bad, a vector as long as ap: 1 for a bad prime, else 0.}
}
\description{
Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i.

It fails with an elliptic_error when: A flag of bad is not 0 or 1.
}
\value{
A vector of n real numbers that hold whole numbers.
}
