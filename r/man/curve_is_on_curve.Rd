\name{curve_is_on_curve}
\alias{curve_is_on_curve}
\title{curve_is_on_curve}
\usage{
curve_is_on_curve(a, b, p, pt)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
\item{pt}{pt, a point: a list with x and y (whole numbers below p), or list(infinity = TRUE) for the point at infinity.}
}
\description{
Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements.

It fails with an elliptic_error when: An input is outside its limits, for example p is not prime.
}
\value{
TRUE when the point is on the curve, else FALSE.
}
