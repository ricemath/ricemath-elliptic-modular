\name{curve_add}
\alias{curve_add}
\title{curve_add}
\usage{
curve_add(a, b, p, p1, p2)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
\item{p1}{p1, a point: a list with x and y (whole numbers below p), or list(infinity = TRUE) for the point at infinity.}
\item{p2}{p2, a point: a list with x and y (whole numbers below p), or list(infinity = TRUE) for the point at infinity.}
}
\description{
Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

It fails with an elliptic_error when: An input is outside its limits, for example p is not prime. A point is not on the curve.
}
\value{
A point: a list with infinity (0 or 1), x and y.
}
