\name{curve_double}
\alias{curve_double}
\title{curve_double}
\usage{
curve_double(a, b, p, pt)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
\item{pt}{pt, a point: a list with x and y (whole numbers below p), or list(infinity = TRUE) for the point at infinity.}
}
\description{
Gives twice a point of the curve over the field with p elements.

It fails with an elliptic_error when: An input is outside its limits, for example p is not prime. The point is not on the curve.
}
\value{
A point: a list with infinity (0 or 1), x and y.
}
