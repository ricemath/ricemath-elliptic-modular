\name{ellipe_incomplete}
\alias{ellipe_incomplete}
\alias{ellipe_incomplete_f32}
\title{ellipe incomplete}
\usage{
ellipe_incomplete(phi, m)
ellipe_incomplete_f32(phi, m)
}
\arguments{
\item{phi}{See the description. - phi (double, radians): Finite.
- m (double, none): Finite and at most 1.}
\item{m}{See the description. - phi (double, radians): Finite.
- m (double, none): Finite and at most 1.}
}
\description{
Gives the second-kind elliptic integral up to the angle phi. You can use it when you need only part of the complete integral.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
