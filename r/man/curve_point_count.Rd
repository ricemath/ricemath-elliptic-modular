\name{curve_point_count}
\alias{curve_point_count}
\title{curve_point_count}
\usage{
curve_point_count(a, b, p)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
}
\description{
Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

It fails with an elliptic_error when: An input is outside its limits, for example p is not prime. The curve is singular.
}
\value{
A real number that holds the whole number of points.
}
