\name{curve_j_invariant}
\alias{curve_j_invariant}
\title{curve_j_invariant}
\usage{
curve_j_invariant(a, b)
}
\arguments{
\item{a}{a of y^2 = x^3 + a x + b: a whole number, no unit.}
\item{b}{b of y^2 = x^3 + a x + b: a whole number, no unit.}
}
\description{
Gives the j-invariant of the curve y^2 = x^3 + a x + b as a real number. Two curves over the complex numbers have the same shape when their j-invariants are equal.

It fails with an elliptic_error when: The curve is singular (the discriminant is 0).
}
\value{
A real number, no unit.
}
