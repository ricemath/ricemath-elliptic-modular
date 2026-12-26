\name{curve_discriminant}
\alias{curve_discriminant}
\title{curve_discriminant}
\usage{
curve_discriminant(a, b)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
}
\description{
Gives the discriminant of the curve y^2 = x^3 + a x + b. A curve is smooth when this number is not 0.

It fails with an elliptic_error when: It does not fail for whole numbers within the limits.
}
\value{
A real number: the exact whole number as a double (exact up to 2^53).
}
