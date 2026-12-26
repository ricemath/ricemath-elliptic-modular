\name{curve_point_count_bsgs}
\alias{curve_point_count_bsgs}
\title{curve_point_count_bsgs}
\usage{
curve_point_count_bsgs(a, b, p)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
}
\description{
Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

It fails with an elliptic_error when: An input is outside its limits, for example p is not prime. The curve is singular.
}
\value{
A real number that holds the whole number of points.
}
