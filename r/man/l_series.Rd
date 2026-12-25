\name{l_series}
\alias{l_series}
\title{l_series}
\usage{
l_series(coeffs, s)
}
\arguments{
\item{coeffs}{coeffs, the coefficients a(1) to a(n): a vector of whole numbers.}
\item{s}{s, a finite real number.}
}
\description{
Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.

It fails with an elliptic_error when: s is not finite or coeffs is empty.
}
\value{
A list with value and tail_bound, two real numbers.
}
