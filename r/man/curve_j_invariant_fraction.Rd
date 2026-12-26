\name{curve_j_invariant_fraction}
\alias{curve_j_invariant_fraction}
\title{curve_j_invariant_fraction}
\usage{
curve_j_invariant_fraction(a, b)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
}
\description{
Gives the j-invariant of the curve as a reduced fraction of two whole numbers.

It fails with an elliptic_error when: The curve is singular (the discriminant is 0).
}
\value{
A list with num and den, each a real number that holds a whole number. den is above 0.
}
