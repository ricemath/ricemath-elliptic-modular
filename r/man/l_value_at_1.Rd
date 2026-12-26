\name{l_value_at_1}
\alias{l_value_at_1}
\title{l_value_at_1}
\usage{
l_value_at_1(coeffs, conductor, root_number)
}
\arguments{
\item{coeffs}{coeffs, the coefficients a(1) to a(n): a vector of whole numbers.}
\item{conductor}{conductor, the conductor of the curve: a whole number above 0.}
\item{root_number}{root_number: 1 or -1.}
}
\description{
Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).

It fails with an elliptic_error when: The root number is not 1 or -1, or the conductor is 0.
}
\value{
A list with value and tail_bound, two real numbers.
}
